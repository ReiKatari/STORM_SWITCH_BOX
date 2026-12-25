//! Shared AppController & IPC command dispatcher used identically by Windows desktop & Android JNI.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::hac::keys::SwitchKeySet;
use crate::hac::nca::OpenedNca;
use crate::hac::nup::inspect_nup;
use crate::hac::pfs0::Pfs0Header;
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::OpenedXci;
use crate::hacpack::patch_container_control_in_place;
use crate::models::{
    AppSettings, AuditFinding, CatalogItem, CustomTitleOverride, HistoryEntry, ProcessingTask,
    UpdateInfo, UserEvent,
};
use crate::n3ds::formats::{inspect_3ds_file, patch_ncch_smdh_in_place};
use crate::services::console_sender::{self, ConsoleSenderState};
use crate::services::{auditor, catalog, rutracker, tasks as task_svc, temp_cleanup, updater};
use crate::storage::{self, StoragePaths};

pub trait HostBridge: Send + Sync {
    fn platform(&self) -> &'static str;
    fn emit_event(&self, event: UserEvent);
    fn pick_files(&self, ctrl: AppController, mode: String);
    fn pick_folder(&self, ctrl: AppController, target: String);
    fn open_external(&self, url: String);
    fn open_turnstile_dialog(&self, url: String);
    fn window_cmd(&self, cmd: String);
    fn install_update_file(&self, path: String);
    fn set_clipboard(&self, text: String);
    fn show_in_folder(&self, path: String);
}

#[derive(Debug, Clone, Deserialize)]
pub struct IpcMessage {
    pub id: Option<Value>,
    pub cmd: String,
    #[serde(default)]
    pub args: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct IpcResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub struct AppInner {
    pub paths: StoragePaths,
    pub settings: AppSettings,
    pub tasks: Vec<ProcessingTask>,
    pub history: Vec<HistoryEntry>,
    pub catalog: Vec<CatalogItem>,
    pub audit_findings: Vec<AuditFinding>,
    pub last_update: Option<UpdateInfo>,
    pub paused: AtomicBool,
    pub cancel_flag: AtomicBool,
    pub active_count: usize,
}

#[derive(Clone)]
pub struct AppController {
    pub inner: Arc<Mutex<AppInner>>,
    pub host: Arc<dyn HostBridge>,
    pub rt: Arc<tokio::runtime::Runtime>,
    pub sender_state: Arc<Mutex<ConsoleSenderState>>,
}

impl AppController {
    pub fn new(
        paths: StoragePaths,
        os_lang: Option<&str>,
        host: Arc<dyn HostBridge>,
        rt: Arc<tokio::runtime::Runtime>,
    ) -> Self {
        let _ = temp_cleanup::purge_stale_temp_directories();
        let settings = storage::load_settings(&paths, os_lang);
        let tasks = storage::load_tasks(&paths);
        let history = storage::load_history(&paths);
        let inner = Arc::new(Mutex::new(AppInner {
            paths,
            settings,
            tasks,
            history,
            catalog: Vec::new(),
            audit_findings: Vec::new(),
            last_update: None,
            paused: AtomicBool::new(false),
            cancel_flag: AtomicBool::new(false),
            active_count: 0,
        }));
        let ctrl = Self {
            inner,
            host,
            rt,
            sender_state: Arc::new(Mutex::new(ConsoleSenderState::default())),
        };
        // Warm embedded RuTracker offline index in background (~15ms)
        ctrl.rt.spawn_blocking(|| {
            let _ = rutracker::cached_offline_index();
        });
        ctrl
    }

    pub fn state_snapshot(&self) -> Value {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let keys = task_svc::resolve_switch_keys(&g.settings, false);
        let s2_keys = task_svc::resolve_switch_keys(&g.settings, true);
        let sender = self.sender_state.lock().unwrap_or_else(|e| e.into_inner());
        json!({
            "version": crate::models::APP_VERSION,
            "platform": self.host.platform(),
            "settings": g.settings,
            "keysStatus": {
                "switchValid": keys.is_valid(),
                "switchSummary": keys.summary(),
                "switch2Valid": s2_keys.is_valid(),
                "switch2Summary": s2_keys.summary(),
            },
            "tasks": g.tasks,
            "history": g.history,
            "catalog": g.catalog,
            "auditFindings": g.audit_findings,
            "rutrackerCount": rutracker::cached_offline_index().len(),
            "systems": catalog::NINTENDO_SYSTEMS,
            "lastUpdate": g.last_update,
            "paused": g.paused.load(Ordering::Relaxed),
            "activeCount": g.active_count,
            "sender": {
                "running": sender.running,
                "port": sender.port,
                "localIp": sender.local_ip,
                "files": sender.files,
            }
        })
    }

    pub fn push_state(&self) {
        let snap = self.state_snapshot();
        self.host.emit_event(UserEvent::PushState(Box::new(snap)));
    }

    pub fn toast(&self, kind: &str, text: &str) {
        self.host.emit_event(UserEvent::Toast {
            kind: kind.to_string(),
            text: text.to_string(),
        });
    }

    pub fn add_paths_as_tasks(&self, paths: Vec<String>, operation: &str, target_fmt: &str, platform_override: Option<&str>) {
        if paths.is_empty() { return; }
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        for p in paths {
            let pb = PathBuf::from(&p);
            let ext = pb.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let plat = platform_override.map(|s| s.to_string()).unwrap_or_else(|| {
                if matches!(ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "3dsx" | "zcci" | "zcxi" | "zcia" | "z3dsx" | "bcci" | "bcxi" | "bcia") {
                    "3ds".into()
                } else if ext == "nup" || crate::hac::switch2::is_dump_directory(&pb) {
                    "switch2".into()
                } else {
                    "switch".into()
                }
            });
            let name = pb.file_name().unwrap_or_default().to_string_lossy().to_string();
            let stem = pb.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let in_sz = std::fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
            let tgt = if target_fmt.is_empty() {
                match plat.as_str() {
                    "3ds" => g.settings.default_format3ds.clone(),
                    "switch2" => g.settings.switch2_output_format.clone(),
                    _ => "nsz".into(),
                }
            } else {
                target_fmt.to_string()
            };
            let out_dir = if plat == "3ds" && !g.settings.output_folder3ds.is_empty() {
                PathBuf::from(&g.settings.output_folder3ds)
            } else if plat == "switch2" && !g.settings.output_folder_switch2.is_empty() {
                PathBuf::from(&g.settings.output_folder_switch2)
            } else if !g.settings.output_folder.is_empty() {
                PathBuf::from(&g.settings.output_folder)
            } else {
                pb.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| g.paths.downloads_dir.clone())
            };
            let out_path = if operation == "unpack" {
                out_dir.join(format!("{stem}_unpacked"))
            } else {
                out_dir.join(format!("{stem}.{tgt}"))
            };
            let id = format!("t_{}_{}", Utc::now().timestamp_millis(), rand::random::<u16>());
            let build_mode = g.settings.multi_content_build_mode.clone();
            let delete_source = g.settings.delete_source_on_success;
            g.tasks.push(ProcessingTask {
                id,
                name,
                platform: plat,
                operation: operation.to_string(),
                input_paths: vec![p],
                output_path: out_path.to_string_lossy().to_string(),
                source_format: if ext.is_empty() { "DIR".into() } else { ext.to_ascii_uppercase() },
                target_format: tgt.to_ascii_uppercase(),
                status: "pending".into(),
                progress: 0.0,
                input_size: in_sz,
                output_size: 0,
                logs: String::new(),
                title_en: String::new(),
                title_ru: String::new(),
                publisher: String::new(),
                title_id: String::new(),
                icon_base64: String::new(),
                build_mode,
                delete_source,
                created_at: Utc::now().format("%d.%m.%Y %H:%M").to_string(),
            });
        }
        let _ = storage::save_tasks(&g.paths, &g.tasks);
        drop(g);
        self.push_state();
    }

    pub fn start_all_tasks(&self) {
        let pending_ids: Vec<String> = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.paused.store(false, Ordering::Relaxed);
            g.cancel_flag.store(false, Ordering::Relaxed);
            g.tasks
                .iter()
                .filter(|t| t.status == "pending" || t.status == "paused")
                .map(|t| t.id.clone())
                .collect()
        };
        if pending_ids.is_empty() {
            return;
        }
        let ctrl = self.clone();
        self.rt.spawn_blocking(move || {
            for id in pending_ids {
                if ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).cancel_flag.load(Ordering::Relaxed) {
                    break;
                }
                while ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paused.load(Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    if ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).cancel_flag.load(Ordering::Relaxed) {
                        return;
                    }
                }
                let (task_snap, settings_snap) = {
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let task_clone = {
                        let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) else { continue; };
                        t.status = "running".into();
                        t.progress = 5.0;
                        t.clone()
                    };
                    g.active_count += 1;
                    (task_clone, g.settings.clone())
                };
                ctrl.push_state();

                let progress_ctrl = ctrl.clone();
                let tid = id.clone();
                let res = task_svc::execute_task(&task_snap, &settings_snap, &|pct, log_str| {
                    if let Ok(mut g) = progress_ctrl.inner.lock() {
                        if let Some(t) = g.tasks.iter_mut().find(|x| x.id == tid) {
                            t.progress = pct;
                            t.logs = log_str.to_string();
                        }
                    }
                    progress_ctrl.host.emit_event(UserEvent::TaskProgress {
                        id: tid.clone(),
                        progress: pct,
                        status: "running".into(),
                        log_tail: log_str.to_string(),
                    });
                });

                {
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    g.active_count = g.active_count.saturating_sub(1);
                    let mut hist = None;
                    if let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) {
                        match res {
                            Ok((out_sz, log_str)) => {
                                t.status = "completed".into();
                                t.progress = 100.0;
                                t.output_size = out_sz;
                                t.logs = log_str.clone();
                                hist = Some(task_svc::make_history_entry(t, "completed", out_sz, log_str));
                            }
                            Err(e) => {
                                t.status = "failed".into();
                                t.logs = format!("{}\nERROR: {e}", t.logs);
                                hist = Some(task_svc::make_history_entry(t, "failed", 0, t.logs.clone()));
                            }
                        }
                    }
                    if let Some(h) = hist {
                        g.history.insert(0, h);
                        let _ = storage::save_history(&g.paths, &g.history);
                    }
                    let _ = storage::save_tasks(&g.paths, &g.tasks);
                }
                ctrl.push_state();
            }
        });
    }

    pub fn active_summary(&self) -> (usize, String) {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let running: Vec<_> = g.tasks.iter().filter(|t| t.status == "running" || t.status == "pending").collect();
        if running.is_empty() {
            (0, String::new())
        } else {
            let first = running[0];
            (running.len(), format!("{} ({:.0}%)", first.name, first.progress))
        }
    }

    pub fn pause_all(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.paused.store(true, Ordering::Relaxed);
        for t in &mut g.tasks {
            if t.status == "running" || t.status == "pending" {
                t.status = "paused".into();
            }
        }
        drop(g);
        self.push_state();
    }

    pub fn cancel_all(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.cancel_flag.store(true, Ordering::Relaxed);
        for t in &mut g.tasks {
            if t.status == "running" || t.status == "pending" || t.status == "paused" {
                t.status = "cancelled".into();
            }
        }
        g.active_count = 0;
        let _ = storage::save_tasks(&g.paths, &g.tasks);
        drop(g);
        self.push_state();
    }

    pub fn stop_console_sender(&self) {
        let mut s = self.sender_state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(tx) = s.stop_tx.take() {
            let _ = tx.send(());
        }
        s.running = false;
        s.files.clear();
    }
}

pub async fn handle_ipc(ctrl: AppController, msg: IpcMessage) -> IpcResponse {
    let a = &msg.args;
    let s = |k: &str| a.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();

    match msg.cmd.as_str() {
        "get_state" => IpcResponse { ok: true, data: Some(ctrl.state_snapshot()), error: None },

        "save_settings" => {
            if let Ok(mut new_s) = serde_json::from_value::<AppSettings>(a.clone()) {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                new_s.ru_tracker_cookie = storage::protect_secret(&new_s.ru_tracker_cookie);
                new_s.ru_tracker_cf_clearance = storage::protect_secret(&new_s.ru_tracker_cf_clearance);
                let _ = storage::save_settings(&g.paths, &new_s);
                g.settings = new_s;
                drop(g);
                ctrl.push_state();
                return IpcResponse { ok: true, data: None, error: None };
            }
            IpcResponse { ok: false, data: None, error: Some("Invalid settings payload".into()) }
        }

        "pick_files" => {
            ctrl.host.pick_files(ctrl.clone(), s("mode"));
            IpcResponse { ok: true, data: None, error: None }
        }
        "pick_folder" => {
            ctrl.host.pick_folder(ctrl.clone(), s("target"));
            IpcResponse { ok: true, data: None, error: None }
        }
        "window_cmd" => {
            ctrl.host.window_cmd(s("action"));
            IpcResponse { ok: true, data: None, error: None }
        }
        "open_external" => {
            ctrl.host.open_external(s("url"));
            IpcResponse { ok: true, data: None, error: None }
        }
        "open_turnstile" => {
            ctrl.host.open_turnstile_dialog(s("url"));
            IpcResponse { ok: true, data: None, error: None }
        }
        "show_in_folder" => {
            ctrl.host.show_in_folder(s("path"));
            IpcResponse { ok: true, data: None, error: None }
        }
        "copy_text" => {
            ctrl.host.set_clipboard(s("text"));
            IpcResponse { ok: true, data: None, error: None }
        }

        "add_tasks" => {
            let paths: Vec<String> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }).unwrap_or_default();
            let op = s("operation");
            let tgt = s("targetFormat");
            let plat = a.get("platform").and_then(|v| v.as_str());
            ctrl.add_paths_as_tasks(paths, if op.is_empty() { "convert" } else { &op }, &tgt, plat);
            IpcResponse { ok: true, data: None, error: None }
        }
        "start_all_tasks" => { ctrl.start_all_tasks(); IpcResponse { ok: true, data: None, error: None } }
        "pause_all_tasks" => { ctrl.pause_all(); IpcResponse { ok: true, data: None, error: None } }
        "cancel_all_tasks" => { ctrl.cancel_all(); IpcResponse { ok: true, data: None, error: None } }
        "clear_tasks" => {
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.tasks.clear();
            let _ = storage::save_tasks(&g.paths, &g.tasks);
            drop(g);
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "remove_task" => {
            let id = s("id");
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.tasks.retain(|t| t.id != id);
            let _ = storage::save_tasks(&g.paths, &g.tasks);
            drop(g);
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "update_task" => {
            let id = s("id");
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) {
                if let Some(tf) = a.get("targetFormat").and_then(|v| v.as_str()) {
                    t.target_format = tf.to_ascii_uppercase();
                    let pb = PathBuf::from(&t.output_path);
                    if let Some(parent) = pb.parent() {
                        let stem = pb.file_stem().unwrap_or_default().to_string_lossy().to_string();
                        t.output_path = parent.join(format!("{stem}.{}", tf.to_ascii_lowercase())).to_string_lossy().to_string();
                    }
                }
                if let Some(en) = a.get("titleEn").and_then(|v| v.as_str()) { t.title_en = en.to_string(); }
                if let Some(ru) = a.get("titleRu").and_then(|v| v.as_str()) { t.title_ru = ru.to_string(); }
                if let Some(pb) = a.get("publisher").and_then(|v| v.as_str()) { t.publisher = pb.to_string(); }
                if let Some(ds) = a.get("deleteSource").and_then(|v| v.as_bool()) { t.delete_source = ds; }
                let _ = storage::save_tasks(&g.paths, &g.tasks);
            }
            drop(g);
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "clear_history" => {
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.history.clear();
            let _ = storage::save_history(&g.paths, &g.history);
            drop(g);
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }

        "scan_catalog" => {
            let bg = ctrl.clone();
            let items = tokio::task::spawn_blocking(move || {
                let s = bg.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
                let keys = task_svc::resolve_switch_keys(&s, false);
                catalog::scan_local_catalog(&s, &keys)
            }).await.unwrap_or_default();
            {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.catalog = items;
            }
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "rename_catalog_item" => {
            let path = s("path");
            let tid = s("titleId");
            let en = s("titleEn");
            let ru = s("titleRu");
            {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let ov = CustomTitleOverride { title_en: en.clone(), title_ru: ru.clone() };
                if !path.is_empty() { g.settings.custom_title_overrides.insert(path.clone(), ov.clone()); }
                if !tid.is_empty() { g.settings.custom_title_overrides.insert(tid.clone(), ov); }
                for item in &mut g.catalog {
                    if item.path == path || (!tid.is_empty() && item.title_id == tid) {
                        if !en.is_empty() { item.title_en = en.clone(); }
                        if !ru.is_empty() { item.title_ru = ru.clone(); }
                    }
                }
                let _ = storage::save_settings(&g.paths, &g.settings);
            }
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "skip_catalog_update" => {
            let tid = s("titleId").to_ascii_uppercase();
            let sig = s("signature");
            let clear = a.get("clear").and_then(|v| v.as_bool()).unwrap_or(false);
            {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                if clear {
                    g.settings.skipped_ru_tracker_updates.remove(&tid);
                } else {
                    g.settings.skipped_ru_tracker_updates.insert(tid.clone(), sig);
                }
                let _ = storage::save_settings(&g.paths, &g.settings);
            }
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "check_catalog_updates" => {
            let found = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let topics = rutracker::cached_offline_index();
                let skipped = g.settings.skipped_ru_tracker_updates.clone();
                rutracker::check_catalog_updates(&mut g.catalog, topics, &skipped)
            };
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "found": found })), error: None }
        }

        "library_query" => {
            let sys = s("system");
            let q = s("query");
            let res = tokio::task::spawn_blocking(move || {
                catalog::load_nintendo_library(Some(&sys), Some(&q), 120)
            }).await.unwrap_or_default();
            IpcResponse { ok: true, data: Some(json!(res)), error: None }
        }
        "error_codes" => {
            let list = catalog::lookup_error_codes(&s("query"));
            IpcResponse { ok: true, data: Some(json!(list)), error: None }
        }

        "rutracker_search" => {
            let q = s("query");
            let idx = rutracker::cached_offline_index();
            let hits = rutracker::search_topics(idx, &q, 100);
            IpcResponse { ok: true, data: Some(json!({ "total": idx.len(), "hits": hits })), error: None }
        }
        "rutracker_download" => {
            let info_hash = s("infoHash");
            let title = s("title");
            let cloud_url = s("cloudUrl");
            let dl_dir = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                PathBuf::from(&g.settings.ru_tracker_download_folder)
            };
            let _ = std::fs::create_dir_all(&dl_dir);
            if !cloud_url.is_empty() {
                let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(300)).build().unwrap_or_default();
                let direct = match rutracker::resolve_cloud_direct_url(&client, &cloud_url).await {
                    Ok(u) => u,
                    Err(_) => cloud_url.clone(),
                };
                let fname = direct.split('/').last().unwrap_or("download.bin").split('?').next().unwrap_or("download.bin");
                let dest = dl_dir.join(fname);
                let bg = ctrl.clone();
                tokio::spawn(async move {
                    if let Ok(resp) = client.get(&direct).send().await {
                        if let Ok(bytes) = resp.bytes().await {
                            let _ = std::fs::write(&dest, bytes);
                            bg.toast("ok", &format!("Downloaded: {}", dest.display()));
                        }
                    }
                });
                return IpcResponse { ok: true, data: Some(json!({ "mode": "cloud", "target": dl_dir })), error: None };
            }
            #[cfg(target_os = "windows")]
            {
                if info_hash.is_empty() {
                    return IpcResponse { ok: false, data: None, error: Some("Missing infoHash".into()) };
                }
                let magnet = format!("magnet:?xt=urn:btih:{info_hash}&dn={}", url::form_urlencoded::byte_serialize(title.as_bytes()).collect::<String>());
                let dl_dir_c = dl_dir.clone();
                match librqbit::Session::new(dl_dir_c).await {
                    Ok(sess) => {
                        let req = librqbit::AddTorrent::from_url(magnet);
                        match sess.add_torrent(req, None).await {
                            Ok(resp) => {
                                let name = resp.into_handle().and_then(|h| h.name()).unwrap_or(title);
                                return IpcResponse { ok: true, data: Some(json!({ "mode": "torrent", "name": name, "dir": dl_dir })), error: None };
                            }
                            Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                        }
                    }
                    Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                let magnet = format!("magnet:?xt=urn:btih:{info_hash}");
                ctrl.host.open_external(magnet);
                return IpcResponse { ok: true, data: Some(json!({ "mode": "external_magnet" })), error: None };
            }
        }
        "resolve_cloud" => {
            let u = s("url");
            let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).build().unwrap_or_default();
            match rutracker::resolve_cloud_direct_url(&client, &u).await {
                Ok(direct) => IpcResponse { ok: true, data: Some(json!({ "directUrl": direct })), error: None },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "inspect_romfs" => {
            let fp = PathBuf::from(s("path"));
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            let res = tokio::task::spawn_blocking(move || inspect_virtual_tree(&fp, &settings_snap)).await;
            match res {
                Ok(Ok(v)) => IpcResponse { ok: true, data: Some(v), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "patch_control_inplace" => {
            let in_p = PathBuf::from(s("inputPath"));
            let out_p = PathBuf::from(s("outputPath"));
            let en = s("titleEn");
            let ru = s("titleRu");
            let pub_s = s("publisher");
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            let res = tokio::task::spawn_blocking(move || {
                let ext = in_p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                if matches!(ext.as_str(), "cxi" | "3ds" | "cci") {
                    if in_p != out_p { std::fs::copy(&in_p, &out_p)?; }
                    patch_ncch_smdh_in_place(&out_p, (!en.is_empty()).then_some(&en), (!ru.is_empty()).then_some(&ru), (!pub_s.is_empty()).then_some(&pub_s))
                } else {
                    let keys = task_svc::resolve_switch_keys(&settings_snap, false);
                    patch_container_control_in_place(&in_p, &out_p, (!en.is_empty()).then_some(&en), (!ru.is_empty()).then_some(&ru), (!pub_s.is_empty()).then_some(&pub_s), None, &keys)
                }
            }).await;
            match res {
                Ok(Ok(())) => IpcResponse { ok: true, data: None, error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "audit_library" => {
            let folders = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.catalog_folders.clone();
            let findings = tokio::task::spawn_blocking(move || auditor::audit_folders(&folders)).await.unwrap_or_default();
            ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).audit_findings = findings.clone();
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!(findings)), error: None }
        }

        "build_multicart" => {
            let inputs: Vec<PathBuf> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(PathBuf::from)).collect()
            }).unwrap_or_default();
            let out_p = PathBuf::from(s("outputPath"));
            match tokio::task::spawn_blocking(move || auditor::build_multi_game_xci(&inputs, &out_p)).await {
                Ok(Ok(cnt)) => IpcResponse { ok: true, data: Some(json!({ "entries": cnt })), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "start_console_sender" => {
            let inputs: Vec<PathBuf> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(PathBuf::from)).collect()
            }).unwrap_or_default();
            let port = a.get("port").and_then(|v| v.as_u64()).unwrap_or(8765) as u16;
            match console_sender::start_http_sender(ctrl.sender_state.clone(), inputs, port) {
                Ok((p, ip, files)) => {
                    let qr = files.first().and_then(|f| console_sender::generate_qr_svg(&f.url).ok()).unwrap_or_default();
                    ctrl.push_state();
                    IpcResponse { ok: true, data: Some(json!({ "port": p, "ip": ip, "files": files, "qrSvg": qr })), error: None }
                }
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "stop_console_sender" => {
            ctrl.stop_console_sender();
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "ftp_upload" => {
            let host = s("host");
            let port = a.get("port").and_then(|v| v.as_u64()).unwrap_or(5000) as u16;
            let remote = s("remotePath");
            let local = PathBuf::from(s("localPath"));
            match tokio::task::spawn_blocking(move || console_sender::ftp_upload_file(&host, port, &remote, &local)).await {
                Ok(Ok(())) => IpcResponse { ok: true, data: None, error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "check_updates" => {
            let info = updater::check_for_updates().await;
            ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).last_update = Some(info.clone());
            ctrl.host.emit_event(UserEvent::UpdateCheckDone(info.clone()));
            IpcResponse { ok: true, data: Some(json!(info)), error: None }
        }
        "download_update" => {
            let url = s("url");
            let name = s("assetName");
            let notes = s("notes");
            let dest = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.updates_dir.join(if name.is_empty() { "STORM_SWITCH_BOX_Setup.exe" } else { &name });
            let bg = ctrl.clone();
            tokio::spawn(async move {
                let res = updater::download_and_verify_asset(&url, &dest, &notes, |d, t, p| {
                    bg.host.emit_event(UserEvent::UpdateDownloadProgress {
                        downloaded: d,
                        total: t,
                        percent: p,
                        status: "downloading".into(),
                    });
                }).await;
                match res {
                    Ok(path) => {
                        bg.host.emit_event(UserEvent::UpdateDownloadProgress { downloaded: 1, total: 1, percent: 100.0, status: "ready".into() });
                        bg.host.install_update_file(path.to_string_lossy().to_string());
                    }
                    Err(e) => {
                        bg.host.emit_event(UserEvent::UpdateDownloadProgress { downloaded: 0, total: 0, percent: 0.0, status: format!("error: {e}") });
                    }
                }
            });
            IpcResponse { ok: true, data: None, error: None }
        }
        "purge_temp" => {
            let n = tokio::task::spawn_blocking(temp_cleanup::purge_stale_temp_directories).await.unwrap_or(0);
            IpcResponse { ok: true, data: Some(json!({ "removed": n })), error: None }
        }
        _ => IpcResponse { ok: false, data: None, error: Some(format!("Unknown command: {}", msg.cmd)) },
    }
}

fn inspect_virtual_tree(path: &Path, settings: &AppSettings) -> anyhow::Result<Value> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "nup" {
        let info = inspect_nup(path)?;
        let entries: Vec<Value> = info.files.iter().map(|f| json!({
            "path": f.rel_path,
            "size": f.raw_size,
            "storedSize": f.stored_size,
            "codec": if f.codec == 1 { "Zstd" } else { "Raw" },
        })).collect();
        return Ok(json!({ "container": "NUP v1.0", "tocValid": info.toc_hash_valid, "entries": entries }));
    }
    if matches!(ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "3dsx" | "zcci" | "zcxi" | "zcia" | "z3dsx") {
        let info = inspect_3ds_file(path)?;
        return Ok(json!({
            "container": info.format,
            "titleId": format!("{:016X}", info.title_id),
            "titleEn": info.title_en,
            "titleRu": info.title_ru,
            "publisher": info.publisher,
            "encrypted": info.is_encrypted,
            "entries": []
        }));
    }
    let keys: SwitchKeySet = task_svc::resolve_switch_keys(settings, false);
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow::anyhow!("Missing secure partition"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let harvested_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, &keys);
    let keys = harvested_keys;
    let mut tree = Vec::new();
    for (name, est) in entries {
        let mut sub_files = Vec::new();
        let mut nca_type = String::new();
        if name.to_ascii_lowercase().ends_with(".nca") && keys.is_valid() {
            if let Ok(nca) = OpenedNca::open(est.clone(), &keys) {
                nca_type = format!("{:?}", nca.header.content_type);
                for fh in &nca.header.fs_headers {
                    if fh.fs_type == 0 {
                        if let Ok(rfs) = nca.open_romfs(fh.index, None) {
                            if let Ok(list) = rfs.list_files() {
                                for rf in list.into_iter().take(400) {
                                    sub_files.push(json!({"path": rf.path, "size": rf.size}));
                                }
                            }
                        }
                    } else if fh.fs_type == 1 {
                        if let Ok((pfs, _)) = nca.open_pfs0(fh.index) {
                            for pe in pfs.entries.into_iter().take(200) {
                                sub_files.push(json!({"path": pe.name, "size": pe.size}));
                            }
                        }
                    }
                }
            }
        }
        tree.push(json!({ "name": name, "size": est.size(), "type": nca_type, "files": sub_files }));
    }
    Ok(json!({ "container": ext.to_ascii_uppercase(), "entries": tree }))
}
