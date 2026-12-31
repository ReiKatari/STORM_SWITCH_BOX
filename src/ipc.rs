//! Unified IPC command router shared between Windows (WebView2/axum) and Android (JNI/WebView/axum).
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::hac::keys::SwitchKeySet;
use crate::hac::nca::{NcaContentType, OpenedNca};
use crate::hac::nup::{extract_nup, inspect_nup};
use crate::hac::pfs0::Pfs0Header;
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::OpenedXci;
use crate::hacpack::{
    patch_container_control_in_place, patch_container_control_in_place_ext,
    patch_container_control_with_mods, read_control_metadata_from_container,
};
use crate::models::{
    AppSettings, AuditFinding, CatalogItem, CustomTitleOverride, HistoryEntry, ProcessingTask,
    RuTrackerTransfer, SnapMaxRect, UpdateInfo, UserEvent,
};
use crate::n3ds::formats::{
    inspect_3ds_file, patch_ncch_banner_audio_in_place, patch_ncch_smdh_in_place,
    patch_ncch_smdh_in_place_ext,
};
use crate::services::console_sender::ConsoleSenderState;
use crate::services::{
    auditor, catalog, console_sender, keys as keys_svc, rutracker, tasks as task_svc,
    temp_cleanup, ticket_harvester, updater,
    watch_folder,
};
use crate::storage::{self, StoragePaths};

#[derive(Debug, Deserialize)]
pub struct IpcMessage {
    pub cmd: String,
    #[serde(default)]
    pub args: Value,
}

#[derive(Debug, Serialize)]
pub struct IpcResponse {
    pub ok: bool,
    pub data: Option<Value>,
    pub error: Option<String>,
}

pub trait HostBridge: Send + Sync + 'static {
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
    fn on_settings_changed(&self, _lang: &str, _theme: &str, _accent: &str) {}
    fn on_snap_max_rect(&self, _rect: SnapMaxRect) {}
}

pub struct AppInner {
    pub paths: StoragePaths,
    pub settings: AppSettings,
    pub tasks: Vec<ProcessingTask>,
    pub history: Vec<HistoryEntry>,
    pub catalog: Vec<CatalogItem>,
    pub audit_findings: Vec<AuditFinding>,
    pub transfers: Vec<RuTrackerTransfer>,
    pub last_update: Option<UpdateInfo>,
    pub cached_keys_status: Option<Value>,
    pub last_emitted_transfers_json: String,
    pub paused: Arc<AtomicBool>,
    pub cancel_flag: AtomicBool,
    pub catalog_cancel: Arc<AtomicBool>,
    pub catalog_scanning: Arc<AtomicBool>,
    pub active_count: usize,
    pub pending_pick_hint: Option<(String, String)>,
    pub task_controls: HashMap<String, Arc<task_svc::TaskControl>>,
    pub observed_peak_bps: AtomicU64,
    pub transfers_rev: u64,
    pub last_emitted_transfers_rev: u64,
    #[cfg(target_os = "windows")]
    pub rqbit_session: Option<Arc<librqbit::Session>>,
    #[cfg(target_os = "windows")]
    pub rqbit_handles: HashMap<String, Arc<librqbit::ManagedTorrent>>,
}

#[derive(Clone)]
pub struct AppController {
    pub inner: Arc<Mutex<AppInner>>,
    pub host: Arc<dyn HostBridge>,
    pub rt: Arc<tokio::runtime::Runtime>,
    pub sender_state: Arc<Mutex<ConsoleSenderState>>,
    pub task_semaphore: Arc<tokio::sync::Mutex<(usize, Arc<tokio::sync::Semaphore>)>>,
    #[cfg(target_os = "windows")]
    pub rqbit_init_lock: Arc<tokio::sync::Mutex<()>>,
}

impl AppController {
    pub fn new(
        paths: StoragePaths,
        os_lang: Option<&str>,
        host: Arc<dyn HostBridge>,
        rt: Arc<tokio::runtime::Runtime>,
    ) -> Self {
        catalog::register_online_titledb_dir(&paths.cache_dir);
        let settings = storage::load_settings(&paths, os_lang);
        let init_conc = settings.concurrent_tasks.clamp(1, 8) as usize;
        let tasks = storage::load_tasks(&paths);
        let history = storage::load_history(&paths);
        let cached_catalog = catalog::load_catalog_cache(&paths.cache_dir);
        let need_auto_scan = cached_catalog.is_empty() && !settings.catalog_folders.is_empty();
        let inner = Arc::new(Mutex::new(AppInner {
            paths,
            settings,
            tasks,
            history,
            catalog: cached_catalog,
            audit_findings: Vec::new(),
            transfers: Vec::new(),
            last_update: None,
            cached_keys_status: None,
            last_emitted_transfers_json: String::new(),
            paused: Arc::new(AtomicBool::new(false)),
            cancel_flag: AtomicBool::new(false),
            catalog_cancel: Arc::new(AtomicBool::new(false)),
            catalog_scanning: Arc::new(AtomicBool::new(false)),
            active_count: 0,
            pending_pick_hint: None,
            task_controls: HashMap::new(),
            observed_peak_bps: AtomicU64::new(0),
            transfers_rev: 0,
            last_emitted_transfers_rev: 0,
            #[cfg(target_os = "windows")]
            rqbit_session: None,
            #[cfg(target_os = "windows")]
            rqbit_handles: HashMap::new(),
        }));
        let ctrl = Self {
            inner,
            host,
            rt,
            sender_state: Arc::new(Mutex::new(ConsoleSenderState::default())),
            task_semaphore: Arc::new(tokio::sync::Mutex::new((
                init_conc,
                Arc::new(tokio::sync::Semaphore::new(init_conc)),
            ))),
            #[cfg(target_os = "windows")]
            rqbit_init_lock: Arc::new(tokio::sync::Mutex::new(())),
        };
        ctrl.rt.spawn_blocking(|| {
            let _ = temp_cleanup::purge_stale_temp_directories();
            let _ = rutracker::cached_offline_index();
            let _ = catalog::get_titledb_rich_arc();
        });
        watch_folder::spawn_watch_folder_loop(ctrl.clone());
        if need_auto_scan {
            ctrl.trigger_catalog_scan();
        }
        #[cfg(target_os = "windows")]
        {
            ctrl.spawn_transfer_poller();
            ctrl.restore_persisted_seeding();
        }
        ctrl
    }

    pub fn trigger_catalog_scan(&self) -> bool {
        let scan_flag = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.catalog_scanning.clone()
        };
        if scan_flag
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return false;
        }
        let ctrl = self.clone();
        self.rt.spawn(async move {
            struct ResetScanFlag(Arc<AtomicBool>);
            impl Drop for ResetScanFlag {
                fn drop(&mut self) {
                    self.0.store(false, Ordering::SeqCst);
                }
            }
            let _guard = ResetScanFlag(scan_flag);
            let bg = ctrl.clone();
            let items = tokio::task::spawn_blocking(move || {
                let (s, icons_dir, cache_dir, prev_items) = {
                    let g = bg.inner.lock().unwrap_or_else(|e| e.into_inner());
                    (
                        g.settings.clone(),
                        g.paths.icons_dir.clone(),
                        g.paths.cache_dir.clone(),
                        g.catalog.clone(),
                    )
                };
                let keys = task_svc::resolve_switch_keys(&s, false);
                let last_pct = AtomicU64::new(u64::MAX);
                let cb_ctrl = bg.clone();
                let res = catalog::scan_local_catalog_incremental(
                    &s,
                    &keys,
                    &icons_dir,
                    &prev_items,
                    Some(move |done: usize, total: usize, phase: &str| {
                        let pct = if total > 0 {
                            ((done.saturating_mul(100)) / total).min(100) as u64
                        } else {
                            100
                        };
                        let prev = last_pct.load(Ordering::Relaxed);
                        if done == 0 || done == total || prev == u64::MAX || pct >= prev.saturating_add(2) {
                            last_pct.store(pct, Ordering::Relaxed);
                            cb_ctrl.host.emit_event(UserEvent::Toast {
                                kind: "__CATALOG_SCAN_PROGRESS__".into(),
                                text: json!({
                                    "done": done,
                                    "total": total,
                                    "pct": pct,
                                    "phase": phase,
                                })
                                .to_string(),
                            });
                        }
                    }),
                );
                let _ = catalog::save_catalog_cache(&cache_dir, &res);
                res
            })
            .await
            .unwrap_or_default();
            let total = items.len();
            {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.catalog = items;
            }
            ctrl.host.emit_event(UserEvent::Toast {
                kind: "__CATALOG_SCAN_PROGRESS__".into(),
                text: json!({ "done": total, "total": total, "pct": 100, "phase": "done" }).to_string(),
            });
            ctrl.push_state();
        });
        true
    }

    #[cfg(target_os = "windows")]
    fn restore_persisted_seeding(&self) {
        let (auto_seed, state_path, dl_dir) = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (
                g.settings.ru_tracker_auto_seed,
                g.paths.local_dir.join("rutracker_seeding_state.json"),
                PathBuf::from(&g.settings.ru_tracker_download_folder),
            )
        };
        if !auto_seed || !state_path.is_file() {
            return;
        }
        let records = rutracker::load_seeding_state(&state_path);
        if records.is_empty() {
            return;
        }
        let ctrl = self.clone();
        self.rt.spawn(async move {
            let Ok(sess) = get_or_init_rqbit(&ctrl, dl_dir).await else { return; };
            for rec in records {
                if rec.info_hash.is_empty() || !Path::new(&rec.content_dir).is_dir() { continue; }
                let src = if !rec.torrent_file_path.is_empty() && Path::new(&rec.torrent_file_path).is_file() {
                    match librqbit::AddTorrent::from_local_filename(&rec.torrent_file_path) {
                        Ok(r) => r,
                        Err(_) => continue,
                    }
                } else {
                    let mag = if !rec.magnet_link.is_empty() {
                        rec.magnet_link.clone()
                    } else {
                        build_rutracker_magnet(&rec.info_hash, &rec.display_title)
                    };
                    librqbit::AddTorrent::from_url(mag)
                };
                let mut opts = librqbit::AddTorrentOptions::default();
                opts.output_folder = Some(rec.content_dir.clone());
                opts.paused = rec.is_paused;
                if let Ok(resp) = sess.add_torrent(src, Some(opts)).await {
                    if let Some(h) = resp.into_handle() {
                        let id = format!("tr_{}", h.id());
                        let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        g.rqbit_handles.insert(id.clone(), h);
                        g.transfers.push(RuTrackerTransfer {
                            id,
                            info_hash: rec.info_hash,
                            title: rec.display_title,
                            stage: if rec.is_paused { "paused".into() } else { "seeding".into() },
                            total: rec.total_size_bytes,
                            downloaded: rec.total_size_bytes,
                            uploaded: rec.total_uploaded_bytes,
                            progress: 100.0,
                            paused: rec.is_paused,
                            seeding: !rec.is_paused,
                            save_dir: rec.content_dir,
                            ..Default::default()
                        });
                    }
                }
            }
            ctrl.emit_transfers();
        });
    }

    #[cfg(target_os = "windows")]
    fn spawn_transfer_poller(&self) {
        let ctrl = self.clone();
        self.rt.spawn(async move {
            let mut seed_flush_ticks: u32 = 0;
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                seed_flush_ticks = seed_flush_ticks.wrapping_add(1);
                let mut to_auto_build: Vec<(String, String, Option<bool>, Vec<String>, Vec<String>, String, HashMap<String, usize>)> = Vec::new();
                let mut total_down_bps = 0u64;
                let mut peak_updated: Option<(Arc<librqbit::Session>, librqbit::limits::LimitsConfig)> = None;
                let changed = {
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    if g.rqbit_handles.is_empty() && g.transfers.iter().all(|t| !t.is_cloud || t.stage == "completed" || t.stage == "failed") {
                        false
                    } else {
                        let handles: Vec<(String, Arc<librqbit::ManagedTorrent>)> =
                            g.rqbit_handles.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                        for (id, h) in handles {
                            let st = h.stats();
                            if let Some(tr) = g.transfers.iter_mut().find(|x| x.id == id) {
                                tr.total = st.total_bytes;
                                tr.downloaded = st.progress_bytes;
                                tr.uploaded = st.uploaded_bytes;
                                tr.progress = if st.total_bytes > 0 {
                                    ((st.progress_bytes as f64 / st.total_bytes as f64) * 100.0) as f32
                                } else {
                                    0.0
                                };
                                tr.ratio = if st.progress_bytes > 0 {
                                    st.uploaded_bytes as f32 / st.progress_bytes as f32
                                } else {
                                    0.0
                                };
                                if let Some(live) = st.live {
                                    tr.down_bps = (live.download_speed.mbps * 125_000.0) as u64;
                                    tr.up_bps = (live.upload_speed.mbps * 125_000.0) as u64;
                                    tr.peers = live.snapshot.peer_stats.live as u32;
                                    if !st.finished && !h.is_paused() {
                                        total_down_bps = total_down_bps.saturating_add(tr.down_bps);
                                    }
                                } else {
                                    tr.down_bps = 0;
                                    tr.up_bps = 0;
                                }
                                tr.paused = h.is_paused();
                                tr.seeding = st.finished && !h.is_paused();
                                if let Some(n) = h.name() {
                                    if !n.is_empty() { tr.title = n; }
                                }
                                tr.stage = if let Some(err) = st.error {
                                    tr.error = err;
                                    "failed".into()
                                } else if h.is_paused() {
                                    "paused".into()
                                } else if st.finished {
                                    if tr.auto_build && !tr.auto_built {
                                        tr.auto_built = true;
                                        to_auto_build.push((
                                            tr.save_dir.clone(),
                                            tr.target_format.clone(),
                                            Some(tr.delete_source),
                                            tr.cloud_paths.clone(),
                                            tr.local_paths.clone(),
                                            tr.slots_json.clone(),
                                            tr.file_slot_map.clone(),
                                        ));
                                    }
                                    "seeding".into()
                                } else if st.total_bytes == 0 {
                                    "metadata".into()
                                } else {
                                    "downloading".into()
                                };
                            }
                        }
                        if total_down_bps > 0 {
                            let prev = g.observed_peak_bps.load(Ordering::Relaxed);
                            if total_down_bps > prev {
                                g.observed_peak_bps.store(total_down_bps, Ordering::Relaxed);
                                if let Some(ref sess) = g.rqbit_session {
                                    let cfg = compute_rqbit_limits(&g.settings, total_down_bps);
                                    peak_updated = Some((sess.clone(), cfg));
                                }
                            }
                        }
                        true
                    }
                };
                if let Some((sess, cfg)) = peak_updated {
                    sess.ratelimits.set_download_bps(cfg.download_bps);
                    sess.ratelimits.set_upload_bps(cfg.upload_bps);
                }
                let to_auto_resume_final: Vec<Arc<librqbit::ManagedTorrent>> = {
                    let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let max_dl = g.settings.ru_tracker_max_concurrent_downloads.clamp(1, 16) as usize;
                    let active_dl = g.transfers.iter().filter(|t| t.stage == "downloading" || t.stage == "metadata").count();
                    if active_dl < max_dl {
                        g.transfers.iter()
                            .filter(|t| t.stage == "paused" && t.progress < 99.9 && t.error.is_empty())
                            .take(max_dl - active_dl)
                            .filter_map(|t| g.rqbit_handles.get(&t.id).cloned())
                            .collect()
                    } else {
                        Vec::new()
                    }
                };
                if !to_auto_resume_final.is_empty() {
                    let sess_opt = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).rqbit_session.clone();
                    if let Some(sess) = sess_opt {
                        for h in to_auto_resume_final {
                            let _ = sess.unpause(&h).await;
                        }
                    }
                }
                if changed {
                    ctrl.emit_transfers_if_changed();
                }
                if seed_flush_ticks % 30 == 0 {
                    ctrl.persist_seeding_state();
                }
                for (save_dir, tgt_fmt, del_src, cloud_paths, local_paths, slots_json, file_slot_map) in to_auto_build {
                    let bg = ctrl.clone();
                    tokio::spawn(async move {
                        bg.spawn_auto_build_job_ext(save_dir, tgt_fmt, del_src, cloud_paths, local_paths, slots_json, file_slot_map).await;
                    });
                }
            }
        });
    }

    pub fn emit_transfers(&self) {
        let payload = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if g.transfers.len() > 250 {
                let mut completed_kept = 0usize;
                let mut keep = Vec::with_capacity(g.transfers.len());
                for tr in g.transfers.drain(..).rev() {
                    let is_done = matches!(tr.stage.as_str(), "completed" | "failed" | "cancelled" | "done");
                    if is_done {
                        if completed_kept < 200 {
                            completed_kept += 1;
                            keep.push(tr);
                        }
                    } else {
                        keep.push(tr);
                    }
                }
                keep.reverse();
                g.transfers = keep;
            }
            let json_s = serde_json::to_string(&g.transfers).unwrap_or_else(|_| "[]".into());
            g.transfers_rev = g.transfers_rev.wrapping_add(1);
            g.last_emitted_transfers_rev = g.transfers_rev;
            g.last_emitted_transfers_json = json_s.clone();
            json_s
        };
        self.host.emit_event(UserEvent::Toast {
            kind: "__TRANSFERS__".into(),
            text: payload,
        });
    }

    pub fn emit_transfers_if_changed(&self) {
        let maybe_payload = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let json_s = serde_json::to_string(&g.transfers).unwrap_or_else(|_| "[]".into());
            if json_s == g.last_emitted_transfers_json {
                None
            } else {
                g.last_emitted_transfers_json = json_s.clone();
                Some(json_s)
            }
        };
        if let Some(payload) = maybe_payload {
            self.host.emit_event(UserEvent::Toast {
                kind: "__TRANSFERS__".into(),
                text: payload,
            });
        }
    }

    pub fn persist_seeding_state(&self) {
        let (sp, auto_seed, updates): (PathBuf, bool, Vec<(String, String, String, u64, u64, bool)>) = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let list = g
                .transfers
                .iter()
                .filter(|t| !t.info_hash.is_empty() && !t.is_cloud)
                .map(|t| (t.info_hash.clone(), t.title.clone(), t.save_dir.clone(), t.total, t.uploaded, t.paused))
                .collect();
            (g.paths.local_dir.join("rutracker_seeding_state.json"), g.settings.ru_tracker_auto_seed, list)
        };
        if !updates.is_empty() && (sp.is_file() || auto_seed) {
            let mut recs = rutracker::load_seeding_state(&sp);
            let mut dirty = false;
            for (ih, title, save_dir, total, up, paused) in updates {
                if let Some(rec) = recs.iter_mut().find(|r| r.info_hash.eq_ignore_ascii_case(&ih)) {
                    if total > rec.total_size_bytes {
                        rec.total_size_bytes = total;
                        dirty = true;
                    }
                    if up > rec.total_uploaded_bytes {
                        rec.total_uploaded_bytes = up;
                        dirty = true;
                    }
                    if rec.is_paused != paused {
                        rec.is_paused = paused;
                        dirty = true;
                    }
                } else if auto_seed && !save_dir.is_empty() {
                    recs.push(crate::models::PersistedSeedingRecord {
                        info_hash: ih,
                        display_title: title,
                        content_dir: save_dir,
                        added_at: chrono::Utc::now().to_rfc3339(),
                        total_size_bytes: total,
                        total_uploaded_bytes: up,
                        is_paused: paused,
                        ..Default::default()
                    });
                    dirty = true;
                }
            }
            if dirty {
                let _ = rutracker::save_seeding_state(&sp, &recs);
            }
        }
    }

    pub fn invalidate_keys_cache(&self) {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).cached_keys_status = None;
    }

    fn compute_keys_status(settings: &AppSettings) -> Value {
        let keys = task_svc::resolve_switch_keys(settings, false);
        let s2_keys = task_svc::resolve_switch_keys(settings, true);
        let n3ds_keys = task_svc::resolve_3ds_keys(settings);
        json!({
            "switchValid": keys.is_valid(),
            "switchSummary": keys.summary(),
            "switch2Valid": s2_keys.is_valid(),
            "switch2Summary": s2_keys.summary(),
            "threeDsValid": n3ds_keys.is_valid(),
            "threeDsSummary": n3ds_keys.summary(),
        })
    }

    pub async fn spawn_auto_build_job(
        &self,
        save_dir: String,
        tgt_fmt: String,
        del_src: bool,
        cloud_paths: Vec<String>,
        local_paths: Vec<String>,
        slots_json: String,
        file_slot_map: HashMap<String, usize>,
    ) {
        self.spawn_auto_build_job_ext(save_dir, tgt_fmt, Some(del_src), cloud_paths, local_paths, slots_json, file_slot_map).await;
    }

    pub async fn spawn_auto_build_job_ext(
        &self,
        save_dir: String,
        tgt_fmt: String,
        del_src_override: Option<bool>,
        cloud_paths: Vec<String>,
        local_paths: Vec<String>,
        slots_json: String,
        file_slot_map: HashMap<String, usize>,
    ) {
        let save_dir_ref = save_dir.clone();
        let paths = tokio::task::spawn_blocking(move || {
            let mut all = Vec::new();
            let sd = Path::new(&save_dir_ref);
            if sd.is_dir() {
                all.extend(collect_buildable_paths_with_extract(sd));
            }
            for cp in cloud_paths {
                let p = PathBuf::from(&cp);
                if p.is_file() && is_extractable_archive(&p) {
                    all.extend(extract_archive_if_possible(&p));
                } else if p.exists() {
                    all.push(cp);
                }
            }
            for lp in local_paths {
                let p = PathBuf::from(&lp);
                if p.is_file() && is_extractable_archive(&p) {
                    all.extend(extract_archive_if_possible(&p));
                } else if p.exists() {
                    all.push(lp);
                }
            }
            all
        }).await.unwrap_or_default();

        let slot_plans: Vec<crate::models::RuTrackerSlotPlan> = if !slots_json.trim().is_empty() {
            serde_json::from_str(&slots_json).unwrap_or_default()
        } else {
            Vec::new()
        };
        let has_extra_links = slot_plans.iter().any(|p| p.extra_links.iter().any(|u| !u.trim().is_empty()));
        if paths.is_empty() && !has_extra_links {
            return;
        }

        let (settings_snap, dl_fallback) = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (g.settings.clone(), g.paths.downloads_dir.clone())
        };
        let effective_del_src = del_src_override.unwrap_or(settings_snap.ru_tracker_delete_source_on_success)
            && !settings_snap.ru_tracker_auto_seed;
        let slot_base_dir = if !save_dir.trim().is_empty() && Path::new(&save_dir).is_dir() {
            PathBuf::from(&save_dir)
        } else if !settings_snap.ru_tracker_download_folder.trim().is_empty() {
            PathBuf::from(&settings_snap.ru_tracker_download_folder)
        } else {
            dl_fallback
        };
        let sw_keys = task_svc::resolve_switch_keys(&settings_snap, false);

        let apply_slot_plan = |task: &mut ProcessingTask, plan: &crate::models::RuTrackerSlotPlan, fmt: &str, out_dir_hint: &str, extra_attached: &[String]| {
            for ep in extra_attached {
                if !task.input_paths.contains(ep) {
                    task.input_paths.push(ep.clone());
                    task.input_size = task.input_size.saturating_add(std::fs::metadata(ep).map(|m| m.len()).unwrap_or(0));
                    task.files_count = task.files_count.saturating_add(1);
                }
            }
            let mut wants_ctrl = false;
            if !plan.title_en.trim().is_empty() { task.title_en = plan.title_en.trim().to_string(); wants_ctrl = true; }
            if !plan.title_ru.trim().is_empty() { task.title_ru = plan.title_ru.trim().to_string(); wants_ctrl = true; }
            if !plan.publisher.trim().is_empty() { task.publisher = plan.publisher.trim().to_string(); wants_ctrl = true; }
            if !plan.title_id.trim().is_empty() { task.title_id = plan.title_id.trim().to_string(); }
            if !plan.display_version.trim().is_empty() { task.display_version = plan.display_version.trim().to_string(); }
            if !plan.icon_base64.trim().is_empty() { task.icon_base64 = plan.icon_base64.trim().to_string(); }
            if !plan.icon_path.trim().is_empty() { task.custom_icon_path = plan.icon_path.trim().to_string(); wants_ctrl = true; }
            if !plan.badge_preset.trim().is_empty() { task.badge_preset = plan.badge_preset.trim().to_string(); wants_ctrl = true; }
            if !plan.badge_text.trim().is_empty() { task.badge_text = plan.badge_text.trim().to_string(); wants_ctrl = true; }
            if !plan.audio_path.trim().is_empty() { task.audio_path = plan.audio_path.trim().to_string(); wants_ctrl = true; }
            if !plan.mod_name_romfs.trim().is_empty() { task.mod_name_romfs = plan.mod_name_romfs.trim().to_string(); wants_ctrl = true; }
            if !plan.mod_name_exefs.trim().is_empty() { task.mod_name_exefs = plan.mod_name_exefs.trim().to_string(); wants_ctrl = true; }
            if !plan.build_mode.trim().is_empty() { task.build_mode = plan.build_mode.trim().to_string(); }
            if wants_ctrl { task.rename_control = true; }

            if plan.stitch_dlc_unlocker && task.platform == "switch" && sw_keys.is_valid() {
                let tid_src = if !plan.title_id.trim().is_empty() { plan.title_id.trim() } else { task.title_id.trim() };
                if let Some(unlocker_path) = try_build_slot_dlc_unlocker(tid_src, &task.input_paths, &slot_base_dir, settings_snap.key_generation.max(1) as u8, &sw_keys) {
                    let up_s = unlocker_path.to_string_lossy().to_string();
                    if !task.input_paths.contains(&up_s) {
                        task.input_size = task.input_size.saturating_add(std::fs::metadata(&unlocker_path).map(|m| m.len()).unwrap_or(0));
                        task.files_count = task.files_count.saturating_add(1);
                        task.input_paths.push(up_s);
                    }
                }
            }

            let ext = fmt.split('+').last().unwrap_or(fmt).trim().to_ascii_lowercase();
            let parent = if !out_dir_hint.trim().is_empty() {
                PathBuf::from(out_dir_hint.trim())
            } else {
                PathBuf::from(&task.output_path).parent().map(|p| p.to_path_buf()).unwrap_or_else(std::env::temp_dir)
            };
            let base_stem = if !plan.output_filename.trim().is_empty() {
                let clean = sanitize_download_filename(plan.output_filename.trim());
                Path::new(&clean).file_stem().and_then(|x| x.to_str()).unwrap_or(&clean).to_string()
            } else {
                Path::new(&task.output_path).file_stem().and_then(|x| x.to_str()).unwrap_or("output").to_string()
            };
            let final_stem = if plan.append_auto_tags {
                let has_rus = !task.title_ru.trim().is_empty()
                    || task.badge_preset.to_ascii_lowercase().contains("rus")
                    || task.badge_text.to_ascii_lowercase().contains("rus")
                    || task.input_paths.iter().any(|p| {
                        let low = p.to_ascii_lowercase();
                        low.contains("rus") || low.contains("рус")
                    });
                let has_mod = !task.mod_paths.is_empty()
                    || !task.mod_name_romfs.trim().is_empty()
                    || !task.mod_name_exefs.trim().is_empty()
                    || task.badge_preset.to_ascii_lowercase().contains("mod")
                    || task.badge_text.to_ascii_lowercase().contains("mod")
                    || task.input_paths.iter().any(|p| {
                        let low = p.to_ascii_lowercase();
                        low.contains("romfs") || low.contains("exefs") || low.contains("_mod")
                    });
                let dlc_count = task.input_paths.iter().filter(|p| is_dlc_title_id_in_path(p)).count();
                let ver = if !plan.display_version.trim().is_empty() { plan.display_version.trim() } else { task.display_version.trim() };
                rutracker::format_auto_tags(&base_stem, has_rus, has_mod, dlc_count, ver)
            } else {
                base_stem
            };
            if !plan.output_filename.trim().is_empty() || plan.append_auto_tags {
                task.output_path = parent.join(format!("{final_stem}.{ext}")).to_string_lossy().to_string();
            }
        };

        let mut sorted_paths = paths.clone();
        sorted_paths.sort();
        let active_plans: Vec<&crate::models::RuTrackerSlotPlan> = slot_plans.iter().filter(|x| x.enabled).collect();
        let plans_ref: Vec<&crate::models::RuTrackerSlotPlan> = if active_plans.is_empty() { slot_plans.iter().collect() } else { active_plans };

        let mut any_added = false;
        if !plans_ref.is_empty() && !file_slot_map.is_empty() {
            let mut grouped: HashMap<usize, Vec<String>> = HashMap::new();
            for (idx, p_str) in sorted_paths.iter().enumerate() {
                let fname = Path::new(p_str).file_name().and_then(|x| x.to_str()).unwrap_or("");
                let idx_key = idx.to_string();
                let slot_idx = file_slot_map.get(p_str)
                    .or_else(|| file_slot_map.get(fname))
                    .or_else(|| file_slot_map.get(&idx_key))
                    .copied()
                    .unwrap_or(0);
                grouped.entry(slot_idx).or_default().push(p_str.clone());
            }
            for (sidx, mut spaths) in grouped {
                let sp = slot_plans.get(sidx).or_else(|| plans_ref.first().copied());
                let mut extra_attached = Vec::new();
                if let Some(plan) = sp {
                    if !plan.extra_links.is_empty() {
                        let extra_dir = slot_base_dir.join(format!("extra_slot_{sidx}"));
                        let (dl_paths, errs) = download_extra_links(&plan.extra_links, &extra_dir, &settings_snap).await;
                        for err in errs {
                            self.toast("warn", &format!("Extra link failed: {err}"));
                        }
                        extra_attached = dl_paths;
                    }
                }
                if spaths.is_empty() {
                    spaths.extend(extra_attached.iter().cloned());
                }
                if spaths.is_empty() { continue; }
                let fmt = sp.map(|x| x.format.as_str()).filter(|x| !x.is_empty()).unwrap_or(&tgt_fmt);
                let added_ids = self.add_paths_as_tasks_internal(spaths, "multi", fmt, None, false);
                let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                let out_hint = g.settings.output_folder.clone();
                for task in g.tasks.iter_mut().filter(|t| added_ids.contains(&t.id)) {
                    task.delete_source = effective_del_src;
                    if let Some(plan) = sp {
                        apply_slot_plan(task, plan, fmt, &out_hint, &extra_attached);
                    }
                }
                any_added = true;
            }
        } else {
            let sp = plans_ref.first().copied();
            let mut extra_attached = Vec::new();
            if let Some(plan) = sp {
                if !plan.extra_links.is_empty() {
                    let extra_dir = slot_base_dir.join("extra_slot_0");
                    let (dl_paths, errs) = download_extra_links(&plan.extra_links, &extra_dir, &settings_snap).await;
                    for err in errs {
                        self.toast("warn", &format!("Extra link failed: {err}"));
                    }
                    extra_attached = dl_paths;
                }
            }
            if sorted_paths.is_empty() {
                sorted_paths.extend(extra_attached.iter().cloned());
            }
            if sorted_paths.is_empty() { return; }
            let fmt = sp.map(|x| x.format.as_str()).filter(|x| !x.is_empty()).unwrap_or(&tgt_fmt);
            let added_ids = self.add_paths_as_tasks_internal(sorted_paths, "multi", fmt, None, false);
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let out_hint = g.settings.output_folder.clone();
            for task in g.tasks.iter_mut().filter(|t| added_ids.contains(&t.id)) {
                task.delete_source = effective_del_src;
                if let Some(plan) = sp {
                    apply_slot_plan(task, plan, fmt, &out_hint, &extra_attached);
                }
            }
            any_added = true;
        }
        if any_added {
            let (ps, ts) = {
                let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            self.push_state();
        }
        self.start_all_tasks();
    }

    pub fn state_snapshot(&self) -> Value {
        // Compute keysStatus outside inner mutex lock if cache is cold (P1-016)
        let cached_opt = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            match &g.cached_keys_status {
                Some(v) => Ok(v.clone()),
                None => Err(g.settings.clone()),
            }
        };
        let keys_status = match cached_opt {
            Ok(v) => v,
            Err(settings_snap) => {
                let computed = Self::compute_keys_status(&settings_snap);
                let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.cached_keys_status = Some(computed.clone());
                computed
            }
        };
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let sender = self.sender_state.lock().unwrap_or_else(|e| e.into_inner());
        let mut settings_pub = g.settings.clone();
        // Never leak raw encrypted blobs as editable plaintext secrets
        settings_pub.ru_tracker_cookie = if settings_pub.ru_tracker_cookie.is_empty() { String::new() } else { "***".into() };
        settings_pub.ru_tracker_cf_clearance = if settings_pub.ru_tracker_cf_clearance.is_empty() { String::new() } else { "***".into() };
        let history_slim: Vec<HistoryEntry> = g
            .history
            .iter()
            .map(|h| {
                let mut c = h.clone();
                c.has_log = !h.logs.is_empty() || h.has_log;
                c.logs.clear();
                c
            })
            .collect();
        json!({
            "version": crate::models::APP_VERSION,
            "osLang": storage::detect_os_language(),
            "platform": self.host.platform(),
            "isPortable": g.paths.is_portable,
            "dataDir": g.paths.local_dir.to_string_lossy(),
            "settings": settings_pub,
            "keysStatus": keys_status,
            "tasks": g.tasks,
            "history": history_slim,
            "catalog": g.catalog,
            "catalogScanning": g.catalog_scanning.load(Ordering::Relaxed),
            "auditFindings": g.audit_findings,
            "transfers": g.transfers,
            "rutrackerCount": rutracker::cached_offline_index().len(),
            "systems": catalog::nintendo_systems_json(),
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

    pub fn take_pick_hint(&self) -> (Option<String>, String) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        match g.pending_pick_hint.take() {
            Some((plat, fmt)) => (if plat.is_empty() { None } else { Some(plat) }, fmt),
            None => (None, String::new()),
        }
    }

    pub fn add_paths_as_tasks(
        &self,
        paths: Vec<String>,
        operation: &str,
        target_fmt: &str,
        platform_override: Option<&str>,
    ) {
        self.add_paths_as_tasks_internal(paths, operation, target_fmt, platform_override, true);
    }

    fn add_paths_as_tasks_internal(
        &self,
        paths: Vec<String>,
        operation: &str,
        target_fmt: &str,
        platform_override: Option<&str>,
        save_and_push: bool,
    ) -> Vec<String> {
        if paths.is_empty() { return Vec::new(); }
        let (settings_snap, icons_dir, downloads_dir, keys_dir, is_portable) = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (g.settings.clone(), g.paths.icons_dir.clone(), g.paths.downloads_dir.clone(), g.paths.keys_dir.clone(), g.paths.is_portable)
        };
        // Automatically unpack .zip/.7z/.rar archives and group release subfolders when complex_folders is enabled
        let mut grouped_entries: Vec<(Vec<String>, Vec<String>, Option<String>)> = Vec::new();
        for raw_p in paths {
            let pb = PathBuf::from(&raw_p);
            if pb.is_file() && is_extractable_archive(&pb) {
                let unpacked = extract_archive_if_possible(&pb);
                for u in unpacked {
                    grouped_entries.push((vec![u], Vec::new(), None));
                }
                continue;
            }
            if settings_snap.complex_folders && pb.is_dir() && !crate::hac::switch2::is_dump_directory(&pb) {
                let sub_groups = collect_complex_folder_groups(&pb);
                if !sub_groups.is_empty() {
                    grouped_entries.extend(sub_groups);
                    continue;
                }
            }
            grouped_entries.push((vec![raw_p], Vec::new(), None));
        }
        // Harvest common .tik entries silently into <data>/keys/title.keys (and ~/.switch/title.keys when NOT portable)
        let all_harvest_paths: Vec<PathBuf> = grouped_entries
            .iter()
            .flat_map(|(ips, _, _)| ips.iter().map(PathBuf::from))
            .collect();
        ticket_harvester::harvest_tickets_background_ext(all_harvest_paths, keys_dir, is_portable);
        let keys = task_svc::resolve_switch_keys(&settings_snap, false);
        let mut new_tasks = Vec::new();

        for (mut input_group, mod_group, group_name_opt) in grouped_entries {
            if input_group.is_empty() { continue; }
            let p = input_group[0].clone();
            let pb = PathBuf::from(&p);
            let ext = pb.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let fn_tid = rutracker::extract_title_id(&p);
            let mut plat = platform_override.map(|s| s.to_string()).unwrap_or_else(|| {
                if matches!(ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "3dsx" | "zcci" | "zcxi" | "zcia" | "z3dsx" | "bcci" | "bcxi" | "bcia") {
                    "3ds".into()
                } else if ext == "nup" || crate::hac::switch2::is_dump_directory(&pb) || fn_tid.starts_with("0400") {
                    "switch2".into()
                } else {
                    "switch".into()
                }
            });
            let effective_op = if input_group.len() > 1 && matches!(operation, "convert" | "update" | "multi") {
                "multi"
            } else {
                operation
            };
            let name = group_name_opt
                .clone()
                .unwrap_or_else(|| pb.file_name().unwrap_or_default().to_string_lossy().to_string());
            let stem = group_name_opt
                .clone()
                .unwrap_or_else(|| pb.file_stem().unwrap_or_default().to_string_lossy().to_string());
            let in_sz: u64 = input_group
                .iter()
                .map(|ip| std::fs::metadata(ip).map(|m| m.len()).unwrap_or(0))
                .sum();
            let tgt = if target_fmt.is_empty() {
                match plat.as_str() {
                    "3ds" => settings_snap.default_format3ds.clone(),
                    "switch2" => settings_snap.switch2_output_format.clone(),
                    _ => "nsz".into(),
                }
            } else {
                target_fmt.to_string()
            };
            let remembered_out = settings_snap
                .last_out_paths
                .get(&format!("{plat}:{effective_op}"))
                .or_else(|| settings_snap.last_out_paths.get(effective_op))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty() && Path::new(s).is_dir())
                .map(PathBuf::from);
            let out_dir = if let Some(rem) = remembered_out {
                rem
            } else if plat == "3ds" && !settings_snap.output_folder3ds.is_empty() {
                PathBuf::from(&settings_snap.output_folder3ds)
            } else if plat == "switch2" && !settings_snap.output_folder_switch2.is_empty() {
                PathBuf::from(&settings_snap.output_folder_switch2)
            } else if !settings_snap.output_folder.is_empty() {
                PathBuf::from(&settings_snap.output_folder)
            } else {
                pb.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| downloads_dir.clone())
            };
            let primary_ext = tgt.split('+').last().unwrap_or(&tgt).trim().to_ascii_lowercase();
            let out_path = if effective_op == "unpack" {
                out_dir.join(format!("{stem}_unpacked"))
            } else {
                out_dir.join(format!("{stem}.{primary_ext}"))
            };

            let mut title_en = String::new();
            let mut title_ru = String::new();
            let mut publisher = String::new();
            let mut title_id = String::new();
            let mut icon_url = String::new();
            let mut display_version = String::new();
            let mut files_count = 1u32;
            let mut has_romfs = false;
            let mut has_exefs = false;

            if plat == "3ds" && pb.is_file() {
                if let Ok(info) = inspect_3ds_file(&pb) {
                    if info.title_id != 0 { title_id = format!("{:016X}", info.title_id); }
                    title_en = info.title_en;
                    title_ru = info.title_ru;
                    publisher = info.publisher;
                    if let Some(png) = info.icon_png {
                        icon_url = cache_icon_url(&icons_dir, &png, "png");
                    }
                }
            } else if plat == "switch2" && ext == "nup" && pb.is_file() {
                if let Ok(info) = inspect_nup(&pb) {
                    files_count = info.files.len() as u32;
                    if let Some(pkg) = info.packages.first() {
                        if pkg.title_id != 0 { title_id = format!("{:016X}", pkg.title_id); }
                        title_en = pkg.title.clone();
                        publisher = pkg.publisher.clone();
                        display_version = pkg.display_version.clone();
                        if let Some(ref ic) = pkg.icon {
                            icon_url = cache_icon_url(&icons_dir, ic, "jpg");
                        }
                    }
                }
            }
            let mut has_saves = false;
            if plat != "3ds" && !(plat == "switch2" && ext == "nup") && pb.is_file() && keys.is_valid() {
                if let Ok((_, nacp_opt, ic_opt)) = read_control_metadata_from_container(&pb, &keys) {
                    if let Some(raw_nacp) = nacp_opt {
                        if let Ok(nacp) = crate::hac::nacp::NacpInfo::parse(&raw_nacp) {
                            if title_en.is_empty() { title_en = nacp.primary_title().to_string(); }
                            if title_ru.is_empty() { title_ru = nacp.russian_title().to_string(); }
                            if publisher.is_empty() { publisher = nacp.primary_publisher().to_string(); }
                            if display_version.is_empty() { display_version = nacp.display_version; }
                        }
                        // Check actual NACP user_account_save_data_size (offset 0x3080, u64 LE)
                        if raw_nacp.len() >= 0x3088 {
                            let sz = crate::hac::read_u64_le(&raw_nacp, 0x3080);
                            has_saves = sz > 0;
                        }
                    }
                    if icon_url.is_empty() {
                        if let Some(j) = ic_opt {
                            icon_url = cache_icon_url(&icons_dir, &j, "jpg");
                        }
                    }
                }
                if let Ok(fs_st) = FileStorage::open(&pb) {
                    let st: Arc<dyn VirtualStorage> = Arc::new(fs_st);
                    let ents: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
                        OpenedXci::open(st).ok().and_then(|x| {
                            let s = x.secure_hfs0.as_ref()?;
                            Some(s.entries.iter().map(|e| (e.name.clone(), s.open_entry(x.storage.clone(), e))).collect())
                        }).unwrap_or_default()
                    } else {
                        Pfs0Header::parse(st.as_ref()).ok().map(|pf| {
                            pf.entries.iter().map(|e| (e.name.clone(), pf.open_entry(st.clone(), e))).collect()
                        }).unwrap_or_default()
                    };
                    files_count = ents.len() as u32;
                    let hk = crate::hac::ticket::harvest_tickets_into_keys(&ents, &keys);
                    for (ename, est) in ents {
                        let low_e = ename.to_ascii_lowercase();
                        if !low_e.ends_with(".nca") && !low_e.ends_with(".ncz") { continue; }
                        if low_e.ends_with(".nca") {
                            if let Ok(nca) = OpenedNca::open(est, &hk) {
                                match nca.header.content_type {
                                    NcaContentType::Control if title_id.is_empty() => {
                                        title_id = format!("{:016X}", nca.header.title_id);
                                    }
                                    NcaContentType::Program => {
                                        if title_id.is_empty() { title_id = format!("{:016X}", nca.header.title_id); }
                                        for fh in &nca.header.fs_headers {
                                            if fh.fs_type == 0 { has_romfs = true; }
                                            if fh.fs_type == 1 { has_exefs = true; }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        } else {
                            has_romfs = true;
                        }
                    }
                }
            }

            if title_id.is_empty() && !fn_tid.is_empty() {
                title_id = fn_tid.clone();
            }
            if title_id.to_ascii_uppercase().starts_with("0400") && plat == "switch" {
                plat = "switch2".to_string();
            }

            let id = format!("t_{}_{}", Utc::now().timestamp_millis(), rand::random::<u16>());
            let comp_label = if tgt.eq_ignore_ascii_case("nsz") || tgt.eq_ignore_ascii_case("xcz") {
                format!("Zstd {}", settings_snap.compression_level)
            } else {
                "-".into()
            };
            let total_files_count = if input_group.len() > 1 {
                files_count.max(input_group.len() as u32)
            } else {
                files_count
            };
            input_group.sort();
            let is_switch2_task = plat == "switch2";
            new_tasks.push(ProcessingTask {
                id,
                name,
                platform: plat,
                operation: effective_op.to_string(),
                input_paths: input_group,
                output_path: out_path.to_string_lossy().to_string(),
                source_format: if ext.is_empty() { "DIR".into() } else { ext.to_ascii_uppercase() },
                target_format: tgt.to_ascii_uppercase(),
                status: "pending".into(),
                progress: 0.0,
                input_size: in_sz,
                output_size: 0,
                logs: String::new(),
                title_en,
                title_ru,
                publisher,
                title_id,
                icon_base64: icon_url,
                build_mode: settings_snap.multi_content_build_mode.clone(),
                delete_source: if is_switch2_task {
                    settings_snap.switch2_delete_source_on_success
                } else {
                    settings_snap.delete_source_on_success
                },
                created_at: Utc::now().format("%d.%m.%Y %H:%M").to_string(),
                mod_paths: mod_group,
                speed_bps: 0,
                eta_secs: 0,
                files_count: total_files_count,
                has_romfs,
                has_exefs,
                compression_label: comp_label,
                display_version,
                verify_ok: None,
                verify_type: if ext.is_empty() { "DIR".into() } else { ext.to_ascii_uppercase() },
                verify_structure: String::new(),
                verify_detail: String::new(),
                has_saves,
                custom_icon_path: String::new(),
                badge_preset: String::new(),
                badge_text: String::new(),
                audio_path: String::new(),
                mod_name_romfs: String::new(),
                mod_name_exefs: String::new(),
                rename_control: false,
            });
        }

        // SmartProcessing grouping: merge Base + Update + DLC + Mod sharing same Base TitleID into 1 task
        if settings_snap.smart_processing && matches!(operation, "multi" | "update") && new_tasks.len() > 1 {
            let mut merged: Vec<ProcessingTask> = Vec::new();
            for t in new_tasks {
                let base_key = if t.title_id.len() == 16 && (t.title_id.starts_with("0100") || t.title_id.starts_with("0400")) {
                    u64::from_str_radix(&t.title_id, 16).ok().map(|v| format!("{:016X}", v & 0xFFFF_FFFF_FFFF_E000)).unwrap_or_default()
                } else {
                    String::new()
                };
                if !base_key.is_empty() {
                    if let Some(existing) = merged.iter_mut().find(|m| {
                        m.title_id.len() == 16
                            && u64::from_str_radix(&m.title_id, 16).ok().map(|v| format!("{:016X}", v & 0xFFFF_FFFF_FFFF_E000)).unwrap_or_default() == base_key
                            && m.platform == t.platform
                    }) {
                        for ip in t.input_paths {
                            if !existing.input_paths.contains(&ip) { existing.input_paths.push(ip); }
                        }
                        existing.input_size = existing.input_size.saturating_add(t.input_size);
                        existing.files_count = existing.files_count.saturating_add(t.files_count);
                        existing.has_romfs |= t.has_romfs;
                        existing.has_exefs |= t.has_exefs;
                        existing.has_saves |= t.has_saves;
                        if existing.icon_base64.is_empty() && !t.icon_base64.is_empty() { existing.icon_base64 = t.icon_base64; }
                        if existing.title_en.is_empty() && !t.title_en.is_empty() { existing.title_en = t.title_en; }
                        if existing.title_ru.is_empty() && !t.title_ru.is_empty() { existing.title_ru = t.title_ru; }
                        continue;
                    }
                }
                merged.push(t);
            }
            new_tasks = merged;
        }

        let added_ids: Vec<String> = new_tasks.iter().map(|t| t.id.clone()).collect();
        let save_snap = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.tasks.extend(new_tasks);
            save_and_push.then(|| (g.paths.clone(), g.tasks.clone()))
        };
        if let Some((paths_s, tasks_s)) = save_snap {
            if let Err(e) = storage::save_tasks(&paths_s, &tasks_s) {
                eprintln!("[ipc] warn: save_tasks failed: {e}");
            }
            self.push_state();
        }
        added_ids
    }

    pub fn start_all_tasks(&self) {
        let pending_ids: Vec<String> = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.paused.store(false, Ordering::Relaxed);
            g.cancel_flag.store(false, Ordering::Relaxed);
            let mut to_spawn = Vec::new();
            let tc_opt: Vec<(String, Arc<task_svc::TaskControl>)> =
                g.task_controls.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            for t in &mut g.tasks {
                if t.status == "pending" || t.status == "paused" {
                    if let Some((_, tc)) = tc_opt.iter().find(|(k, _)| k == &t.id) {
                        tc.paused.store(false, Ordering::Relaxed);
                        t.status = "running".into();
                    } else {
                        to_spawn.push(t.id.clone());
                    }
                }
            }
            to_spawn
        };
        if pending_ids.is_empty() {
            self.push_state();
            return;
        }
        self.spawn_tasks_for_ids(pending_ids);
    }

    pub fn spawn_tasks_for_ids(&self, pending_ids: Vec<String>) {
        if pending_ids.is_empty() { return; }
        let (max_conc, pre_controls) = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.cancel_flag.store(false, Ordering::Relaxed);
            let base = g.settings.concurrent_tasks.clamp(1, 8) as usize;
            let rt_cap = g.settings.ru_tracker_max_concurrent_builds.clamp(1, 8) as usize;
            let cap = if g.transfers.iter().any(|tr| tr.auto_build) { base.min(rt_cap) } else { base };
            let mut registered = Vec::new();
            for id in pending_ids {
                if let Some(tc) = g.task_controls.get(&id) {
                    tc.paused.store(false, Ordering::Relaxed);
                    if let Some(t) = g.tasks.iter_mut().find(|x| x.id == id && x.status == "paused") {
                        t.status = "running".into();
                    }
                    continue;
                }
                let ctl = Arc::new(task_svc::TaskControl {
                    paused: Arc::new(AtomicBool::new(false)),
                    cancelled: Arc::new(AtomicBool::new(false)),
                });
                g.task_controls.insert(id.clone(), ctl.clone());
                registered.push((id, ctl));
            }
            (cap, registered)
        };
        if pre_controls.is_empty() {
            self.push_state();
            return;
        }

        let sem_holder = self.task_semaphore.clone();
        for (id, task_ctl) in pre_controls {
            let ctrl = self.clone();
            let sem_holder_c = sem_holder.clone();
            self.rt.spawn(async move {
                let sem_c = {
                    let mut sg = sem_holder_c.lock().await;
                    if sg.0 != max_conc {
                        if max_conc > sg.0 {
                            sg.1.add_permits(max_conc - sg.0);
                            sg.0 = max_conc;
                        } else {
                            while sg.0 > max_conc {
                                let ok = match sg.1.try_acquire() {
                                    Ok(p) => { p.forget(); true }
                                    Err(_) => false,
                                };
                                if ok {
                                    sg.0 -= 1;
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                    sg.1.clone()
                };
                let Ok(_permit) = sem_c.acquire_owned().await else {
                    ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).task_controls.remove(&id);
                    return;
                };
                if task_ctl.cancelled.load(Ordering::Relaxed)
                    || ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).cancel_flag.load(Ordering::Relaxed)
                {
                    ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).task_controls.remove(&id);
                    return;
                }
                while task_ctl.paused.load(Ordering::Relaxed) {
                    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                    if task_ctl.cancelled.load(Ordering::Relaxed)
                        || ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).cancel_flag.load(Ordering::Relaxed)
                    {
                        ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).task_controls.remove(&id);
                        return;
                    }
                }
                let (task_snap, settings_snap) = {
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let task_clone = {
                        let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) else {
                            g.task_controls.remove(&id);
                            return;
                        };
                        if t.status == "cancelled" {
                            g.task_controls.remove(&id);
                            return;
                        }
                        t.status = "running".into();
                        t.progress = 5.0;
                        let mut tc = t.clone();
                        for mp in &t.mod_paths {
                            if !tc.input_paths.contains(mp) { tc.input_paths.push(mp.clone()); }
                        }
                        tc
                    };
                    g.active_count += 1;
                    (task_clone, g.settings.clone())
                };
                ctrl.push_state();

                let progress_ctrl = ctrl.clone();
                let tid = id.clone();
                let started = std::time::Instant::now();
                let total_in = task_snap.input_size;
                let ctl_for_bg = (*task_ctl).clone();
                let res = tokio::task::spawn_blocking(move || {
                    task_svc::execute_task_with_control(&task_snap, &settings_snap, &ctl_for_bg, &|pct, log_str| {
                        let elapsed = started.elapsed().as_secs_f64().max(0.2);
                        let done_bytes = (total_in as f64 * (pct as f64 / 100.0)) as u64;
                        let speed = (done_bytes as f64 / elapsed) as u64;
                        let eta = if speed > 0 && total_in > done_bytes {
                            (total_in - done_bytes) / speed
                        } else { 0 };
                        let tail = if log_str.len() > 16_000 {
                            let mut start = log_str.len() - 16_000;
                            while start < log_str.len() && !log_str.is_char_boundary(start) { start += 1; }
                            log_str[start..].to_string()
                        } else {
                            log_str.to_string()
                        };
                        if let Ok(mut g) = progress_ctrl.inner.lock() {
                            if let Some(t) = g.tasks.iter_mut().find(|x| x.id == tid) {
                                t.progress = pct;
                                t.speed_bps = speed;
                                t.eta_secs = eta;
                                t.logs = tail.clone();
                            }
                        }
                        progress_ctrl.host.emit_event(UserEvent::TaskProgress {
                            id: tid.clone(),
                            progress: pct,
                            status: "running".into(),
                            log_tail: tail,
                        });
                    })
                }).await.unwrap_or_else(|e| Err(anyhow::anyhow!(e.to_string())));

                let (notify_sound, final_status, active_left, save_snap) = {
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    g.active_count = g.active_count.saturating_sub(1);
                    let was_cancelled = task_ctl.cancelled.load(Ordering::Relaxed)
                        || g.cancel_flag.load(Ordering::Relaxed);
                    g.task_controls.remove(&id);
                    let ns = g.settings.enable_sound_notifications && !was_cancelled;
                    let mut hist = None;
                    let mut fs_str = "completed";
                    if let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) {
                        t.speed_bps = 0;
                        t.eta_secs = 0;
                        if was_cancelled {
                            fs_str = "cancelled";
                            t.status = "cancelled".into();
                            t.logs = format!("{}\nCancelled by user.", t.logs);
                            hist = Some(task_svc::make_history_entry(t, "cancelled", 0, t.logs.clone()));
                        } else {
                        match res {
                            Ok((out_sz, log_str)) => {
                                fs_str = "completed";
                                t.status = "completed".into();
                                t.progress = 100.0;
                                t.output_size = out_sz;
                                if t.operation == "verify" {
                                    t.verify_ok = Some(true);
                                    t.verify_type = t.source_format.clone();
                                    t.verify_structure = "OK".into();
                                    t.verify_detail = log_str.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("Verified").to_string();
                                }
                                t.logs = log_str.clone();
                                hist = Some(task_svc::make_history_entry(t, "completed", out_sz, log_str));
                            }
                            Err(e) => {
                                fs_str = "failed";
                                t.status = "failed".into();
                                if t.operation == "verify" {
                                    t.verify_ok = Some(false);
                                    t.verify_type = t.source_format.clone();
                                    t.verify_structure = "ERR".into();
                                    t.verify_detail = e.to_string();
                                }
                                t.logs = format!("{}\nERROR: {e}", t.logs);
                                hist = Some(task_svc::make_history_entry(t, "failed", 0, t.logs.clone()));
                            }
                        }
                        }
                    }
                    let hist_to_save = if let Some(h) = hist {
                        g.history.insert(0, h);
                        if g.history.len() > 2000 { g.history.truncate(2000); }
                        Some(g.history.clone())
                    } else {
                        None
                    };
                    (ns, fs_str, g.active_count, (g.paths.clone(), g.tasks.clone(), hist_to_save))
                };
                let _ = tokio::task::spawn_blocking(move || {
                    let (paths_s, tasks_s, hist_s) = save_snap;
                    if let Some(h) = hist_s {
                        if let Err(e) = storage::save_history(&paths_s, &h) {
                            eprintln!("[ipc] warn: save_history failed: {e}");
                        }
                    }
                    if let Err(e) = storage::save_tasks(&paths_s, &tasks_s) {
                        eprintln!("[ipc] warn: save_tasks failed: {e}");
                    }
                }).await;
                let tb_status = if active_left == 0 && final_status != "failed" { "idle" } else { final_status };
                ctrl.host.emit_event(UserEvent::TaskProgress {
                    id: id.clone(),
                    progress: if final_status == "completed" { 100.0 } else { 0.0 },
                    status: tb_status.into(),
                    log_tail: String::new(),
                });
                if notify_sound {
                    ctrl.host.emit_event(UserEvent::Toast { kind: "__SOUND__".into(), text: "done".into() });
                }
                ctrl.push_state();
            });
        }
    }

    pub fn active_summary(&self) -> (usize, String) {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let running: Vec<_> = g.tasks.iter().filter(|t| t.status == "running" || t.status == "pending").collect();
        if running.is_empty() { (0, String::new()) } else {
            let first = running[0];
            (running.len(), format!("{} ({:.0}%)", first.name, first.progress))
        }
    }

    pub fn pause_all(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.paused.store(true, Ordering::Relaxed);
        for tc in g.task_controls.values() {
            tc.paused.store(true, Ordering::Relaxed);
        }
        for t in &mut g.tasks {
            if t.status == "running" || t.status == "pending" { t.status = "paused".into(); }
        }
        let (ps, ts) = (g.paths.clone(), g.tasks.clone());
        drop(g);
        let _ = storage::save_tasks(&ps, &ts);
        self.push_state();
    }

    pub fn cancel_all(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.cancel_flag.store(true, Ordering::Relaxed);
        for tc in g.task_controls.values() {
            tc.cancelled.store(true, Ordering::Relaxed);
        }
        for t in &mut g.tasks {
            if t.status == "running" || t.status == "pending" || t.status == "paused" {
                t.status = "cancelled".into();
            }
        }
        g.active_count = 0;
        let (paths_s, tasks_s) = (g.paths.clone(), g.tasks.clone());
        drop(g);
        if let Err(e) = storage::save_tasks(&paths_s, &tasks_s) {
            eprintln!("[ipc] warn: cancel_all save_tasks failed: {e}");
        }
        self.host.emit_event(UserEvent::TaskProgress {
            id: String::new(),
            progress: 0.0,
            status: "idle".into(),
            log_tail: String::new(),
        });
        self.push_state();
    }

    pub fn stop_console_sender(&self) {
        let mut s = self.sender_state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(tx) = s.stop_tx.take() { let _ = tx.send(()); }
        s.running = false;
        s.files.clear();
    }

    pub fn shutdown(&self) {
        self.stop_console_sender();
        let (shutdown_paths, shutdown_tasks) = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.cancel_flag.store(true, Ordering::Relaxed);
            g.catalog_cancel.store(true, Ordering::Relaxed);
            for tc in g.task_controls.values() {
                tc.cancelled.store(true, Ordering::Relaxed);
            }
            for t in &mut g.tasks {
                if t.status == "running" {
                    t.status = "cancelled".into();
                    t.speed_bps = 0;
                    t.eta_secs = 0;
                }
            }
            g.active_count = 0;
            (g.paths.clone(), g.tasks.clone())
        };
        let _ = storage::save_tasks(&shutdown_paths, &shutdown_tasks);
        self.persist_seeding_state();
    }
}

fn cache_icon_url(icons_dir: &Path, bytes: &[u8], ext: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    let dig = h.finalize();
    let name = format!("{}.{}", crate::hac::hex_encode(&dig[..8]), ext);
    let p = icons_dir.join(&name);
    if !p.is_file() {
        let _ = std::fs::create_dir_all(icons_dir);
        if let Err(e) = storage::atomic_write_bytes(&p, bytes) {
            eprintln!("[ipc] warn: cache_icon_url atomic write failed: {e}");
        }
    }
    format!("/api/icon/{name}")
}

pub(crate) fn compute_effective_dl_bps(settings: &AppSettings, observed_peak_bps: u64) -> Option<u32> {
    let to_bps = |mbps: f64| -> Option<u32> {
        if mbps <= 0.0 { return None; }
        Some((mbps * 125_000.0).round().clamp(1.0, u32::MAX as f64) as u32)
    };
    let mode = settings.ru_tracker_speed_limit_mode.as_str();
    if mode.eq_ignore_ascii_case("Unlimited") {
        return None;
    }
    if mode.eq_ignore_ascii_case("AutoHeadroom") {
        let floor_mbps = settings.ru_tracker_max_download_mbps.max(0) as f64;
        let peak_mbps = (observed_peak_bps as f64) / 125_000.0;
        let reserve = settings.ru_tracker_reserve_mbps.max(0.0) as f64;
        if peak_mbps <= 0.0 && floor_mbps <= 0.0 {
            return None; // Uncapped during initial probe so real peak can be measured
        }
        let base = peak_mbps.max(floor_mbps);
        return to_bps((base - reserve).max(1.0));
    }
    if mode.eq_ignore_ascii_case("Manual") || mode.eq_ignore_ascii_case("Custom") {
        if settings.ru_tracker_global_speed_limit_mb_per_sec > 0.0 {
            let bps = (settings.ru_tracker_global_speed_limit_mb_per_sec * 1_048_576.0)
                .round()
                .clamp(1.0, u32::MAX as f64) as u32;
            return Some(bps);
        }
        return to_bps(settings.ru_tracker_max_download_mbps.max(0) as f64);
    }
    to_bps(settings.ru_tracker_max_download_mbps.max(0) as f64)
}

#[cfg(target_os = "windows")]
fn compute_rqbit_limits(settings: &AppSettings, observed_peak_bps: u64) -> librqbit::limits::LimitsConfig {
    let mode = settings.ru_tracker_speed_limit_mode.as_str();
    if mode.eq_ignore_ascii_case("Unlimited") {
        return librqbit::limits::LimitsConfig::default();
    }
    let ul_bps = {
        let mbps = settings.ru_tracker_max_upload_mbps.max(0) as f64;
        if mbps <= 0.0 {
            None
        } else {
            std::num::NonZeroU32::new((mbps * 125_000.0).round().clamp(1.0, u32::MAX as f64) as u32)
        }
    };
    librqbit::limits::LimitsConfig {
        download_bps: compute_effective_dl_bps(settings, observed_peak_bps).and_then(std::num::NonZeroU32::new),
        upload_bps: ul_bps,
    }
}

pub fn build_rutracker_magnet(info_hash: &str, title: &str) -> String {
    let ih = info_hash.trim();
    let dn: String = url::form_urlencoded::byte_serialize(title.as_bytes()).collect();
    format!(
        "magnet:?xt=urn:btih:{ih}&dn={dn}&tr=http%3A%2F%2Fbt.t-ru.org%2Fann%3Fmagnet&tr=http%3A%2F%2Fbt2.t-ru.org%2Fann%3Fmagnet&tr=http%3A%2F%2Fbt3.t-ru.org%2Fann%3Fmagnet&tr=http%3A%2F%2Fbt4.t-ru.org%2Fann%3Fmagnet"
    )
}

#[cfg(target_os = "windows")]
async fn get_or_init_rqbit(ctrl: &AppController, dl_dir: PathBuf) -> anyhow::Result<Arc<librqbit::Session>> {
    if let Some(s) = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).rqbit_session.clone() {
        return Ok(s);
    }
    let _init_guard = ctrl.rqbit_init_lock.lock().await;
    if let Some(s) = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).rqbit_session.clone() {
        return Ok(s);
    }
    let (limits, local_dir) = {
        let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
        (
            compute_rqbit_limits(&g.settings, g.observed_peak_bps.load(Ordering::Relaxed)),
            g.paths.local_dir.clone(),
        )
    };
    let _ = std::fs::create_dir_all(&dl_dir);
    let _ = std::fs::create_dir_all(&local_dir);
    let mut opts = librqbit::SessionOptions::default();
    opts.ratelimits = limits;
    let mut dht_cfg = librqbit::DhtSessionConfig::default();
    dht_cfg.persistence = Some(librqbit::dht::DhtPersistenceConfig {
        dump_interval: Some(std::time::Duration::from_secs(60)),
        config_filename: Some(local_dir.join("seeding_dht.state")),
    });
    opts.dht = Some(dht_cfg);
    let sess = librqbit::Session::new_with_opts(dl_dir, opts).await?;
    ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).rqbit_session = Some(sess.clone());
    Ok(sess)
}

fn is_extractable_archive(path: &Path) -> bool {
    let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
    matches!(ext.as_str(), "zip" | "7z" | "rar")
}

fn is_game_container_ext(ext: &str) -> bool {
    matches!(
        ext,
        "nsp" | "nsz" | "xci" | "xcz" | "nup" | "3ds" | "cci" | "cia" | "cxi"
            | "zcci" | "zcxi" | "zcia" | "3dsx" | "nro" | "bcci" | "bcxi" | "bcia"
    )
}

fn is_mod_dir_name(name: &str) -> bool {
    matches!(name.to_ascii_lowercase().as_str(), "romfs" | "exefs" | "atmosphere" | "luma" | "cheats")
}

fn collect_extracted_targets(out_dir: &Path) -> Vec<String> {
    let mut containers = Vec::new();
    let mut has_mod_tree = false;
    for e in walkdir::WalkDir::new(out_dir).max_depth(3).into_iter().filter_map(|x| x.ok()) {
        if e.file_type().is_dir() {
            if let Some(n) = e.file_name().to_str() {
                if is_mod_dir_name(n) {
                    has_mod_tree = true;
                }
            }
            continue;
        }
        let ex = e.path().extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        if is_game_container_ext(&ex) {
            containers.push(e.path().to_string_lossy().to_string());
        }
    }
    if !containers.is_empty() && !has_mod_tree {
        containers.sort();
        return containers;
    }
    vec![out_dir.to_string_lossy().to_string()]
}

fn collect_complex_folder_groups(root: &Path) -> Vec<(Vec<String>, Vec<String>, Option<String>)> {
    let Ok(rd) = std::fs::read_dir(root) else { return Vec::new(); };
    let mut subdirs = Vec::new();
    let mut root_files = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            subdirs.push(p);
        } else if p.is_file() {
            root_files.push(p);
        }
    }
    if subdirs.is_empty() {
        // Flat folder: flatten individual containers/archives so SmartProcessing merges by TitleID
        let mut out = Vec::new();
        for f in root_files {
            if is_extractable_archive(&f) {
                for u in extract_archive_if_possible(&f) {
                    out.push((vec![u], Vec::new(), None));
                }
            } else {
                let ex = f.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
                if is_game_container_ext(&ex) {
                    out.push((vec![f.to_string_lossy().to_string()], Vec::new(), None));
                }
            }
        }
        return out;
    }

    subdirs.sort();
    let mut groups: Vec<(Vec<String>, Vec<String>, Option<String>)> = Vec::new();
    for sub in subdirs {
        let sub_name = sub.file_name().unwrap_or_default().to_string_lossy().to_string();
        if is_mod_dir_name(&sub_name) {
            continue;
        }
        let mut containers = Vec::new();
        let mut mods = Vec::new();
        for e in walkdir::WalkDir::new(&sub).max_depth(3).into_iter().filter_map(|x| x.ok()) {
            let ep = e.path();
            if e.file_type().is_dir() {
                if let Some(n) = ep.file_name().and_then(|s| s.to_str()) {
                    if is_mod_dir_name(n) {
                        let parent_mod = ep.parent().unwrap_or(&sub);
                        let ms = parent_mod.to_string_lossy().to_string();
                        if !mods.contains(&ms) {
                            mods.push(ms);
                        }
                    }
                }
                continue;
            }
            if is_extractable_archive(ep) {
                for u in extract_archive_if_possible(ep) {
                    let up = PathBuf::from(&u);
                    if up.is_dir() {
                        if !mods.contains(&u) { mods.push(u); }
                    } else if !containers.contains(&u) {
                        containers.push(u);
                    }
                }
                continue;
            }
            let ex = ep.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
            if is_game_container_ext(&ex) {
                let s = ep.to_string_lossy().to_string();
                if !containers.contains(&s) {
                    containers.push(s);
                }
            }
        }
        if !containers.is_empty() {
            containers.sort();
            let gname = if containers.len() > 1 { Some(sub_name) } else { None };
            groups.push((containers, mods, gname));
        }
    }
    for f in root_files {
        if is_extractable_archive(&f) {
            for u in extract_archive_if_possible(&f) {
                groups.push((vec![u], Vec::new(), None));
            }
        } else {
            let ex = f.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
            if is_game_container_ext(&ex) {
                groups.push((vec![f.to_string_lossy().to_string()], Vec::new(), None));
            }
        }
    }
    groups
}

fn extract_archive_if_possible(archive_path: &Path) -> Vec<String> {
    let ext = archive_path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
    let stem = sanitize_download_filename(&archive_path.file_stem().unwrap_or_default().to_string_lossy());
    let out_dir = std::env::temp_dir().join(format!("STORM_MOD_{}_{}", stem, rand::random::<u32>()));

    if matches!(ext.as_str(), "7z" | "rar" | "zip") {
        let _ = std::fs::create_dir_all(&out_dir);
        match crate::services::archive::extract_archive_native(archive_path, &out_dir) {
            Ok(extracted) if extracted > 0 => {
                return collect_extracted_targets(&out_dir);
            }
            Ok(_) => {
                let targets = collect_extracted_targets(&out_dir);
                if !targets.is_empty() {
                    return targets;
                }
            }
            Err(_) => {
                #[cfg(target_os = "android")]
                if let Some(Ok(files)) = crate::android::android_extract_archive(archive_path, &out_dir) {
                    if !files.is_empty() {
                        return collect_extracted_targets(&out_dir);
                    }
                }
            }
        }
    }

    vec![archive_path.to_string_lossy().to_string()]
}

fn is_dlc_title_id_in_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    for i in 0..bytes.len().saturating_sub(15) {
        let slice = &bytes[i..i + 16];
        if slice.iter().all(|b| b.is_ascii_hexdigit()) {
            if let Ok(s) = std::str::from_utf8(slice) {
                let up = s.to_ascii_uppercase();
                if up.starts_with("0100") || up.starts_with("0400") {
                    if let Ok(v) = u64::from_str_radix(&up, 16) {
                        if (v & 0x1FFF) >= 0x1000 {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

fn try_build_slot_dlc_unlocker(
    tid_hex: &str,
    existing_inputs: &[String],
    out_dir: &Path,
    key_gen: u8,
    keys: &SwitchKeySet,
) -> Option<PathBuf> {
    let clean = tid_hex.trim();
    if clean.len() != 16 { return None; }
    let up = clean.to_ascii_uppercase();
    if !up.starts_with("0100") && !up.starts_with("0400") { return None; }
    let val = u64::from_str_radix(&up, 16).ok()?;
    let base_tid = val & 0xFFFF_FFFF_FFFF_E000;
    let existing_blob = existing_inputs.join(" ").to_ascii_uppercase();
    let mut dlc_tid = base_tid + 0x1001;
    for off in 0x1001u64..=0x1020u64 {
        let cand = base_tid + off;
        let cand_hex = format!("{cand:016X}");
        if !existing_blob.contains(&cand_hex) {
            dlc_tid = cand;
            break;
        }
    }
    let _ = std::fs::create_dir_all(out_dir);
    let out_p = out_dir.join(format!("{dlc_tid:016X}_dlc_unlocker.nsp"));
    crate::hacpack::pack_dlc_unlocker_nsp(dlc_tid, base_tid, key_gen.max(1), &out_p, keys)
        .ok()
        .map(|()| out_p)
}

fn atomic_rename_temp_file(part: &Path, dest: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{
            MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
        };
        let src_w: Vec<u16> = part.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let dst_w: Vec<u16> = dest.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let ok = unsafe {
            MoveFileExW(
                src_w.as_ptr(),
                dst_w.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::fs::rename(part, dest)
    }
}

async fn download_extra_links(
    urls: &[String],
    dest_dir: &Path,
    settings: &AppSettings,
) -> (Vec<String>, Vec<String>) {
    let mut saved = Vec::new();
    let mut errors = Vec::new();
    let client = match rutracker::build_rt_client(settings) {
        Ok(c) => c,
        Err(e) => {
            return (saved, vec![format!("Failed to build HTTP client: {e}")]);
        }
    };
    for raw in urls {
        let u = raw.trim();
        if u.is_empty() { continue; }
        // Reject local filesystem paths and non-HTTPS / private-IP URLs (P0-019)
        if !u.to_ascii_lowercase().starts_with("https://") {
            errors.push(format!("{u}: only HTTPS cloud URLs are allowed in extra_links"));
            continue;
        }
        if let Err(e) = catalog::validate_safe_https_url(u) {
            errors.push(format!("{u}: {e}"));
            continue;
        }
        let _ = std::fs::create_dir_all(dest_dir);
        let res: anyhow::Result<PathBuf> = async {
            if rutracker::is_mega_url(u) {
                let (mid, mkey) = rutracker::parse_mega_file_url(u)
                    .ok_or_else(|| anyhow::anyhow!("Invalid Mega URL"))?;
                let mi = rutracker::resolve_mega_download(&client, &mid, &mkey).await?;
                let fname = sanitize_download_filename(&mi.filename);
                let dest = dest_dir.join(&fname);
                let part = dest_dir.join(format!("{fname}.part"));
                if let Err(e) = rutracker::download_mega_stream_to_file(&client, &mi, &part).await {
                    let _ = std::fs::remove_file(&part);
                    return Err(e);
                }
                atomic_rename_temp_file(&part, &dest)?;
                return Ok(dest);
            }
            let direct = rutracker::resolve_cloud_direct_url(&client, u).await?;
            let resp = client.get(&direct).send().await?.error_for_status()?;
            let content_type = resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            let cd_name = resp
                .headers()
                .get(reqwest::header::CONTENT_DISPOSITION)
                .and_then(|v| v.to_str().ok())
                .and_then(rutracker::filename_from_content_disposition);
            if rutracker::looks_like_html_error_page(&content_type, &[]) {
                return Err(anyhow::anyhow!("Cloud host returned HTML page instead of binary file"));
            }
            let url_fname = direct
                .split('/')
                .last()
                .unwrap_or("extra.bin")
                .split('?')
                .next()
                .unwrap_or("extra.bin");
            let fname = sanitize_download_filename(cd_name.as_deref().unwrap_or(url_fname));
            let dest = dest_dir.join(&fname);
            let part = dest_dir.join(format!("{fname}.part"));
            let mut file = std::fs::File::create(&part)?;
            use futures_util::StreamExt;
            let mut stream = resp.bytes_stream();
            let mut checked_first = false;
            while let Some(chunk) = stream.next().await {
                let bytes = match chunk {
                    Ok(b) => b,
                    Err(e) => {
                        drop(file);
                        let _ = std::fs::remove_file(&part);
                        return Err(e.into());
                    }
                };
                if !checked_first && !bytes.is_empty() {
                    checked_first = true;
                    if rutracker::looks_like_html_error_page(&content_type, &bytes) {
                        drop(file);
                        let _ = std::fs::remove_file(&part);
                        return Err(anyhow::anyhow!("Cloud host returned HTML error/challenge page"));
                    }
                }
                if let Err(e) = file.write_all(&bytes) {
                    drop(file);
                    let _ = std::fs::remove_file(&part);
                    return Err(e.into());
                }
            }
            file.flush()?;
            drop(file);
            atomic_rename_temp_file(&part, &dest)?;
            Ok(dest)
        }.await;
        match res {
            Ok(p) => {
                if p.is_file() && is_extractable_archive(&p) {
                    saved.extend(extract_archive_if_possible(&p));
                } else {
                    saved.push(p.to_string_lossy().to_string());
                }
            }
            Err(e) => errors.push(format!("{u}: {e}")),
        }
    }
    (saved, errors)
}

fn open_dir_in_os(ctrl: &AppController, dir: &Path) -> std::io::Result<String> {
    std::fs::create_dir_all(dir)?;
    let path_s = dir.to_string_lossy().to_string();
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer")
            .arg(&path_s)
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        ctrl.host.show_in_folder(path_s.clone());
    }
    #[cfg(target_os = "windows")]
    let _ = ctrl;
    Ok(path_s)
}

fn decode_image_payload(data_url: &str, raw_b64: &str, file_path: &str) -> anyhow::Result<Vec<u8>> {
    if !data_url.trim().is_empty() {
        let trimmed = data_url.trim();
        let b64 = if let Some((_, rest)) = trimmed.split_once(',') {
            rest.trim()
        } else {
            trimmed
        };
        return STANDARD
            .decode(b64)
            .map_err(|e| anyhow::anyhow!("Invalid data URL base64: {e}"));
    }
    if !raw_b64.trim().is_empty() {
        return STANDARD
            .decode(raw_b64.trim())
            .map_err(|e| anyhow::anyhow!("Invalid base64 image payload: {e}"));
    }
    if !file_path.trim().is_empty() {
        let p = Path::new(file_path.trim());
        if !p.is_file() {
            return Err(anyhow::anyhow!("Image file not found: {}", p.display()));
        }
        return std::fs::read(p).map_err(|e| anyhow::anyhow!(e.to_string()));
    }
    Err(anyhow::anyhow!("Missing dataUrl, base64, or path"))
}

fn collect_buildable_paths_with_extract(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for e in walkdir::WalkDir::new(dir).max_depth(3).into_iter().filter_map(|x| x.ok()) {
        if !e.file_type().is_file() { continue; }
        let p = e.path();
        let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        if matches!(ext.as_str(), "nsp" | "nsz" | "xci" | "xcz" | "nup" | "3ds" | "cci" | "cxi" | "cia") {
            out.push(p.to_string_lossy().to_string());
        } else if is_extractable_archive(p) {
            out.extend(extract_archive_if_possible(p));
        }
    }
    out
}

fn detect_installed_emulators() -> Vec<String> {
    let mut found = Vec::new();
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let candidates = [
        format!("{appdata}\\eden\\keys"),
        format!("{appdata}\\citron\\keys"),
        format!("{appdata}\\sudachi\\keys"),
        format!("{appdata}\\yuzu\\keys"),
        format!("{appdata}\\Ryujinx\\system"),
        format!("{appdata}\\Azahar\\sysdata"),
        format!("{appdata}\\Lime3DS\\sysdata"),
        format!("{appdata}\\Citra\\sysdata"),
        format!("{local}\\eden\\keys"),
        format!("{home}\\.switch"),
        "E:\\STORM SWITCH\\keys".into(),
        "E:\\STORM 3DS\\sysdata".into(),
    ];
    for c in candidates {
        let p = Path::new(&c);
        if p.is_dir() && !found.iter().any(|x: &String| x.eq_ignore_ascii_case(&c)) {
            found.push(c);
        }
    }
    found
}

fn appearance_settings_changed(old: &AppSettings, new: &AppSettings) -> bool {
    storage::normalize_theme_id(&old.app_theme) != storage::normalize_theme_id(&new.app_theme)
        || storage::normalize_accent_id(&old.accent_color_theme) != storage::normalize_accent_id(&new.accent_color_theme)
        || storage::normalize_font_id(&old.app_font) != storage::normalize_font_id(&new.app_font)
        || old.language != new.language
        || old.ui_scale != new.ui_scale
        || storage::normalize_nav_structure(&old.nav_structure) != storage::normalize_nav_structure(&new.nav_structure)
        || storage::normalize_icon_pack(&old.icon_pack) != storage::normalize_icon_pack(&new.icon_pack)
        || storage::normalize_layout_view(&old.layout_view) != storage::normalize_layout_view(&new.layout_view)
        || old.icon_only_nav != new.icon_only_nav
        || old.reduced_motion != new.reduced_motion
        || (!old.sync_ecosystem_profile && new.sync_ecosystem_profile)
}

fn keys_settings_changed(old: &AppSettings, new: &AppSettings) -> bool {
    old.keys_path != new.keys_path
        || old.switch2_keys_path != new.switch2_keys_path
        || old.switch2_title_keys_path != new.switch2_title_keys_path
        || old.keys_path3ds != new.keys_path3ds
        || old.emulator_directories != new.emulator_directories
}

struct ControlPatchReq {
    in_p: PathBuf,
    out_p: PathBuf,
    en: String,
    ru: String,
    pub_s: String,
    icon_p: String,
    badge_txt: String,
    badge_pos: String,
    effective_badge_preset: String,
    mod_name_romfs: String,
    mod_name_exefs: String,
    audio_p: String,
}

async fn execute_control_patch(req: ControlPatchReq, settings_snap: AppSettings) -> anyhow::Result<()> {
    tokio::task::spawn_blocking(move || {
        let ext = req.in_p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let icon_bytes: Option<Vec<u8>> = if !req.icon_p.is_empty() && Path::new(&req.icon_p).is_file() {
            Some(std::fs::read(&req.icon_p)?)
        } else {
            None
        };
        if matches!(ext.as_str(), "cxi" | "3ds" | "cci" | "cia" | "zcci" | "zcxi" | "zcia") {
            if req.in_p != req.out_p { std::fs::copy(&req.in_p, &req.out_p)?; }
            let mut tokens_3ds: Vec<String> = req.effective_badge_preset
                .split([',', ';'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect();
            if !req.mod_name_romfs.trim().is_empty() && !tokens_3ds.iter().any(|t| t.eq_ignore_ascii_case("MOD")) {
                tokens_3ds.push("MOD".to_string());
            }
            if !req.mod_name_exefs.trim().is_empty() {
                let ex_tok = if req.mod_name_exefs.to_ascii_lowercase().contains("60") { "60FPS" } else { "EXEFS" };
                if !tokens_3ds.iter().any(|t| t.eq_ignore_ascii_case(ex_tok)) {
                    tokens_3ds.push(ex_tok.to_string());
                }
            }
            if !req.badge_txt.trim().is_empty() && tokens_3ds.is_empty() {
                tokens_3ds.push(req.badge_pos.clone());
            }
            let combined_3ds = (!tokens_3ds.is_empty()).then(|| tokens_3ds.join(","));
            patch_ncch_smdh_in_place_ext(
                &req.out_p,
                (!req.en.is_empty()).then_some(req.en.as_str()),
                (!req.ru.is_empty()).then_some(req.ru.as_str()),
                (!req.pub_s.is_empty()).then_some(req.pub_s.as_str()),
                icon_bytes.as_deref(),
                combined_3ds.as_deref(),
                (!req.badge_txt.trim().is_empty()).then_some(req.badge_txt.trim()),
            )?;
            if !req.audio_p.is_empty() && Path::new(&req.audio_p).is_file() {
                let wav = std::fs::read(&req.audio_p)?;
                patch_ncch_banner_audio_in_place(&req.out_p, &wav)?;
            }
            Ok(())
        } else {
            let keys = task_svc::resolve_switch_keys(&settings_snap, false);
            if !req.mod_name_romfs.trim().is_empty() || !req.mod_name_exefs.trim().is_empty() {
                patch_container_control_with_mods(
                    &req.in_p,
                    &req.out_p,
                    (!req.en.is_empty()).then_some(req.en.as_str()),
                    (!req.ru.is_empty()).then_some(req.ru.as_str()),
                    (!req.pub_s.is_empty()).then_some(req.pub_s.as_str()),
                    icon_bytes.as_deref(),
                    (!req.effective_badge_preset.is_empty()).then_some(req.effective_badge_preset.as_str()),
                    (!req.badge_txt.trim().is_empty()).then_some(req.badge_txt.trim()),
                    &req.mod_name_romfs,
                    &req.mod_name_exefs,
                    &keys,
                )
            } else {
                patch_container_control_in_place_ext(
                    &req.in_p,
                    &req.out_p,
                    (!req.en.is_empty()).then_some(req.en.as_str()),
                    (!req.ru.is_empty()).then_some(req.ru.as_str()),
                    (!req.pub_s.is_empty()).then_some(req.pub_s.as_str()),
                    icon_bytes.as_deref(),
                    (!req.effective_badge_preset.is_empty()).then_some(req.effective_badge_preset.as_str()),
                    (!req.badge_txt.trim().is_empty()).then_some(req.badge_txt.trim()),
                    &keys,
                )
            }
        }
    })
    .await
    .map_err(|e| anyhow::anyhow!(e.to_string()))?
}

fn handle_add_tasks_action(ctrl: &AppController, a: &Value, from_drop: bool) -> IpcResponse {
    let s = |k: &str| a.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let paths: Vec<String> = a
        .get("paths")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let count = paths.len();
    let raw_op = s("operation");
    let op = if raw_op.is_empty() { "convert" } else { raw_op.as_str() };
    let tgt = if from_drop {
        let f = s("format");
        if f.is_empty() { s("targetFormat") } else { f }
    } else {
        let f = s("targetFormat");
        if f.is_empty() { s("format") } else { f }
    };
    let plat_raw = s("platform");
    let plat = (!plat_raw.is_empty()).then_some(plat_raw.as_str());
    let t_en = s("titleEn");
    let t_ru = s("titleRu");
    let t_pub = s("publisher");
    let has_custom = !t_en.is_empty() || !t_ru.is_empty() || !t_pub.is_empty();
    let added_ids = ctrl.add_paths_as_tasks_internal(paths, op, &tgt, plat, !has_custom);
    if has_custom && !added_ids.is_empty() {
        let (paths_s, tasks_s) = {
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            for task in g.tasks.iter_mut().filter(|t| added_ids.contains(&t.id)) {
                if !t_en.is_empty() { task.title_en = t_en.clone(); }
                if !t_ru.is_empty() { task.title_ru = t_ru.clone(); }
                if !t_pub.is_empty() { task.publisher = t_pub.clone(); }
            }
            (g.paths.clone(), g.tasks.clone())
        };
        if let Err(e) = storage::save_tasks(&paths_s, &tasks_s) {
            eprintln!("[ipc] warn: save_tasks failed: {e}");
        }
        ctrl.push_state();
    }
    IpcResponse {
        ok: true,
        data: if from_drop { Some(json!({ "added": count })) } else { None },
        error: None,
    }
}

async fn handle_fetch_online_info(title: &str, cover_only: bool) -> IpcResponse {
    if cover_only {
        match catalog::fetch_eshop_cover(title).await {
            Ok(Some(url)) => IpcResponse { ok: true, data: Some(json!({ "url": url })), error: None },
            Ok(None) => IpcResponse { ok: false, data: None, error: Some("No eShop cover found".into()) },
            Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
        }
    } else {
        match catalog::search_eshop_game_info(title).await {
            Ok(Some(info)) => IpcResponse { ok: true, data: Some(json!(info)), error: None },
            Ok(None) => IpcResponse { ok: false, data: None, error: Some("No matching eShop game found".into()) },
            Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
        }
    }
}

async fn handle_rutracker_inspect_topic(ctrl: &AppController, tid: &str) -> IpcResponse {
    let s_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
    match rutracker::inspect_topic_live(tid, &s_snap).await {
        Ok(v) => IpcResponse { ok: true, data: Some(v), error: None },
        Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
    }
}

pub async fn handle_ipc(ctrl: AppController, msg: IpcMessage) -> IpcResponse {
    let a = &msg.args;
    let s = |k: &str| a.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();

    match msg.cmd.as_str() {
        "get_state" => IpcResponse { ok: true, data: Some(ctrl.state_snapshot()), error: None },

        "set_max_btn_rect" => {
            let rect = SnapMaxRect {
                x: a.get("x").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                y: a.get("y").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                w: a.get("w").or_else(|| a.get("width")).and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                h: a.get("h").or_else(|| a.get("height")).and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                visible: a.get("visible").and_then(|v| v.as_bool()).unwrap_or(true),
            };
            ctrl.host.on_snap_max_rect(rect);
            IpcResponse { ok: true, data: Some(json!(rect)), error: None }
        }

        "save_settings" => {
            if let Ok(mut new_s) = serde_json::from_value::<AppSettings>(a.clone()) {
                let explicit_geom = a.get("explicitWindowGeometry").and_then(|v| v.as_bool()).unwrap_or(false);
                let (lang, theme, accent);
                {
                    let (sync_eco, keys_dirty, paths_s, new_s_save) = {
                        let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    if !explicit_geom {
                        new_s.window_width = g.settings.window_width;
                        new_s.window_height = g.settings.window_height;
                        new_s.window_x = g.settings.window_x;
                        new_s.window_y = g.settings.window_y;
                        new_s.window_maximized = g.settings.window_maximized;
                    }
                    // Preserve masked DPAPI secrets when UI sends placeholder "***" or when platform encryption fails (P1-014)
                    if new_s.ru_tracker_cookie == "***" {
                        new_s.ru_tracker_cookie = g.settings.ru_tracker_cookie.clone();
                    } else if !new_s.ru_tracker_cookie.is_empty() {
                        match storage::try_protect_secret(&new_s.ru_tracker_cookie) {
                            Ok(enc) => new_s.ru_tracker_cookie = enc,
                            Err(e) => {
                                return IpcResponse {
                                    ok: false,
                                    data: None,
                                    error: Some(format!("Failed to encrypt RuTracker cookie (existing secret preserved): {e}")),
                                };
                            }
                        }
                    }
                    if new_s.ru_tracker_cf_clearance == "***" {
                        new_s.ru_tracker_cf_clearance = g.settings.ru_tracker_cf_clearance.clone();
                    } else if !new_s.ru_tracker_cf_clearance.is_empty() {
                        match storage::try_protect_secret(&new_s.ru_tracker_cf_clearance) {
                            Ok(enc) => new_s.ru_tracker_cf_clearance = enc,
                            Err(e) => {
                                return IpcResponse {
                                    ok: false,
                                    data: None,
                                    error: Some(format!("Failed to encrypt Cloudflare clearance (existing secret preserved): {e}")),
                                };
                            }
                        }
                    }
                    new_s.app_theme = storage::normalize_theme_id(&new_s.app_theme);
                    new_s.nav_structure = storage::normalize_nav_structure(&new_s.nav_structure);
                    new_s.icon_pack = storage::normalize_icon_pack(&new_s.icon_pack);
                    new_s.layout_view = storage::normalize_layout_view(&new_s.layout_view);

                    let sync_eco = appearance_settings_changed(&g.settings, &new_s);
                    let keys_dirty = keys_settings_changed(&g.settings, &new_s);
                    lang = new_s.language.clone();
                    theme = new_s.app_theme.clone();
                    accent = new_s.accent_color_theme.clone();
                        (sync_eco, keys_dirty, g.paths.clone(), new_s.clone())
                    };
                    let save_res = tokio::task::spawn_blocking(move || {
                        if sync_eco {
                            storage::save_settings_and_sync_ecosystem(&paths_s, &new_s_save)
                        } else {
                            storage::save_settings_local_only(&paths_s, &new_s_save)
                        }
                    }).await;
                    match save_res {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                        Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                    }
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    g.settings = new_s;
                    if keys_dirty {
                        g.cached_keys_status = None;
                    }
                    #[cfg(target_os = "windows")]
                    if let Some(ref sess) = g.rqbit_session {
                        let cfg = compute_rqbit_limits(&g.settings, g.observed_peak_bps.load(Ordering::Relaxed));
                        sess.ratelimits.set_download_bps(cfg.download_bps);
                        sess.ratelimits.set_upload_bps(cfg.upload_bps);
                    }
                }
                #[cfg(not(target_os = "windows"))]
                {
                    let (dl_bps, ul_bps, mode, reserve_mbps) = {
                        let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        let peak = g.observed_peak_bps.load(Ordering::Relaxed);
                        let m = g.settings.ru_tracker_speed_limit_mode.clone();
                        let res = g.settings.ru_tracker_reserve_mbps.max(0.0) as f64;
                        let ul = if m.eq_ignore_ascii_case("Unlimited") {
                            0i64
                        } else {
                            (g.settings.ru_tracker_max_upload_mbps.max(0) as i64) * 125_000
                        };
                        let dl = if m.eq_ignore_ascii_case("Unlimited") {
                            0i64
                        } else if m.eq_ignore_ascii_case("AutoHeadroom") {
                            compute_effective_dl_bps(&g.settings, peak).map(|v| v as i64).unwrap_or(-1)
                        } else {
                            compute_effective_dl_bps(&g.settings, peak).map(|v| v as i64).unwrap_or(0)
                        };
                        (dl, ul, m, res)
                    };
                    ctrl.host.emit_event(UserEvent::EvalJs(json!({
                        "action": "torrentLimits",
                        "dlBps": dl_bps,
                        "ulBps": ul_bps,
                        "mode": mode,
                        "reserveMbps": reserve_mbps
                    }).to_string()));
                }
                ctrl.host.on_settings_changed(&lang, &theme, &accent);
                ctrl.push_state();
                return IpcResponse { ok: true, data: None, error: None };
            }
            IpcResponse { ok: false, data: None, error: Some("Invalid settings payload".into()) }
        }

        "pick_files" => {
            let plat = s("platform");
            let fmt = s("targetFormat");
            if !plat.is_empty() || !fmt.is_empty() {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.pending_pick_hint = Some((plat, fmt));
            }
            ctrl.host.pick_files(ctrl.clone(), s("mode"));
            IpcResponse { ok: true, data: None, error: None }
        }
        "pick_folder" => { ctrl.host.pick_folder(ctrl.clone(), s("target")); IpcResponse { ok: true, data: None, error: None } }
        "window_cmd" => { ctrl.host.window_cmd(s("action")); IpcResponse { ok: true, data: None, error: None } }
        "confirm_exit" => { ctrl.host.window_cmd("exit_now".into()); IpcResponse { ok: true, data: None, error: None } }
        "open_external" => { ctrl.host.open_external(s("url")); IpcResponse { ok: true, data: None, error: None } }
        "open_turnstile" => {
            let raw = s("url");
            let target_url = if raw.trim().is_empty() {
                let m = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.ru_tracker_mirror.trim().to_string();
                if m.is_empty() { "https://rutracker.org".to_string() } else { m }
            } else {
                raw.trim().to_string()
            };
            if !rutracker::is_valid_https_mirror(&target_url) {
                return IpcResponse { ok: false, data: None, error: Some("Blocked unsafe Turnstile URL".into()) };
            }
            ctrl.host.open_turnstile_dialog(target_url);
            IpcResponse { ok: true, data: None, error: None }
        }
        "show_in_folder" => { ctrl.host.show_in_folder(s("path")); IpcResponse { ok: true, data: None, error: None } }
        "copy_text" => { ctrl.host.set_clipboard(s("text")); IpcResponse { ok: true, data: None, error: None } }

        "add_tasks" | "add_paths_from_drop" => {
            handle_add_tasks_action(&ctrl, &a, msg.cmd == "add_paths_from_drop")
        }
        "start_all_tasks" => { ctrl.start_all_tasks(); IpcResponse { ok: true, data: None, error: None } }
        "pause_all_tasks" => { ctrl.pause_all(); IpcResponse { ok: true, data: None, error: None } }
        "cancel_all_tasks" => { ctrl.cancel_all(); IpcResponse { ok: true, data: None, error: None } }
        "clear_tasks" => {
            let (paths_s, tasks_s) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                for tc in g.task_controls.values() {
                    tc.cancelled.store(true, Ordering::Relaxed);
                }
                g.task_controls.clear();
                g.tasks.clear();
                g.active_count = 0;
                (g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || {
                if let Err(e) = storage::save_tasks(&paths_s, &tasks_s) {
                    eprintln!("[ipc] warn: clear_tasks save failed: {e}");
                }
            }).await;
            ctrl.host.emit_event(UserEvent::TaskProgress {
                id: String::new(),
                progress: 0.0,
                status: "idle".into(),
                log_tail: String::new(),
            });
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "pause_task" => {
            let id = s("id");
            let (ps, ts) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let tc_opt = g.task_controls.get(&id).cloned();
                let found = if let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) {
                    if let Some(tc) = tc_opt {
                        tc.paused.store(true, Ordering::Relaxed);
                    }
                    if matches!(t.status.as_str(), "running" | "pending") {
                        t.status = "paused".into();
                    }
                    true
                } else {
                    false
                };
                if !found {
                    return IpcResponse { ok: false, data: None, error: Some("Task not found".into()) };
                }
                (g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "id": id, "status": "paused" })), error: None }
        }
        "resume_task" => {
            let id = s("id");
            let (found, need_spawn, status_out, resume_save) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let tc_opt = g.task_controls.get(&id).cloned();
                let global_paused = g.paused.clone();
                let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) else {
                    return IpcResponse { ok: false, data: None, error: Some("Task not found".into()) };
                };
                if let Some(tc) = tc_opt {
                    tc.paused.store(false, Ordering::Relaxed);
                    global_paused.store(false, Ordering::Relaxed);
                    t.status = "running".into();
                    (true, false, "running", Some((g.paths.clone(), g.tasks.clone())))
                } else if matches!(t.status.as_str(), "paused" | "pending" | "failed" | "cancelled") {
                    global_paused.store(false, Ordering::Relaxed);
                    t.status = "pending".into();
                    (true, true, "pending", Some((g.paths.clone(), g.tasks.clone())))
                } else {
                    (true, false, "unchanged", None)
                }
            };
            if let Some((ps, ts)) = resume_save {
                let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            }
            if !found {
                return IpcResponse { ok: false, data: None, error: Some("Task not found".into()) };
            }
            if need_spawn {
                ctrl.spawn_tasks_for_ids(vec![id.clone()]);
            } else {
                ctrl.push_state();
            }
            IpcResponse { ok: true, data: Some(json!({ "id": id, "status": status_out })), error: None }
        }
        "cancel_task" => {
            let id = s("id");
            let (ps, ts) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let tc_opt = g.task_controls.get(&id).cloned();
                let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) else {
                    return IpcResponse { ok: false, data: None, error: Some("Task not found".into()) };
                };
                if let Some(tc) = tc_opt {
                    tc.cancelled.store(true, Ordering::Relaxed);
                }
                if matches!(t.status.as_str(), "running" | "pending" | "paused") {
                    t.status = "cancelled".into();
                    t.speed_bps = 0;
                    t.eta_secs = 0;
                }
                (g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "id": id, "status": "cancelled" })), error: None }
        }
        "set_task_build_mode" => {
            let id = s("id");
            let raw_mode = {
                let bm = s("buildMode");
                if bm.is_empty() { s("mode") } else { bm }
            };
            let canonical = match raw_mode.trim().to_ascii_lowercase().as_str() {
                "smart" => "Smart",
                "hardpatch" | "hard_patch" => "HardPatch",
                "multicontent" | "multi_content" | "multi" => "MultiContent",
                "individual" => "Individual",
                _ => return IpcResponse { ok: false, data: None, error: Some(format!("Invalid build mode: {raw_mode}")) },
            };
            let (ps, ts) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) else {
                    return IpcResponse { ok: false, data: None, error: Some("Task not found".into()) };
                };
                t.build_mode = canonical.to_string();
                (g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "id": id, "buildMode": canonical })), error: None }
        }
        "remove_task_input_file" => {
            let id = s("id");
            let path_to_remove = s("path");
            let idx_opt = a.get("index").and_then(|v| v.as_u64()).map(|n| n as usize);
            let (remaining, input_size, ps, ts) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) else {
                    return IpcResponse { ok: false, data: None, error: Some("Task not found".into()) };
                };
                let mut removed = false;
                if !path_to_remove.is_empty() {
                    let before_in = t.input_paths.len();
                    t.input_paths.retain(|p| !p.eq_ignore_ascii_case(&path_to_remove));
                    let before_mod = t.mod_paths.len();
                    t.mod_paths.retain(|p| !p.eq_ignore_ascii_case(&path_to_remove));
                    removed = t.input_paths.len() < before_in || t.mod_paths.len() < before_mod;
                } else if let Some(idx) = idx_opt {
                    if idx < t.input_paths.len() {
                        t.input_paths.remove(idx);
                        removed = true;
                    }
                }
                if !removed {
                    return IpcResponse { ok: false, data: None, error: Some("Input file not found in task".into()) };
                }
                t.input_size = t.input_paths.iter().map(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)).sum();
                t.files_count = t.input_paths.len() as u32;
                (t.input_paths.len(), t.input_size, g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "id": id, "remaining": remaining, "inputSize": input_size })), error: None }
        }
        "remove_task" => {
            let id = s("id");
            let (ps, ts) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(tc) = g.task_controls.remove(&id) {
                    tc.cancelled.store(true, Ordering::Relaxed);
                }
                g.tasks.retain(|t| t.id != id);
                (g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "retry_task" => {
            let id = s("id");
            let (ps, ts) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) {
                    t.status = "pending".into();
                    t.progress = 0.0;
                    t.logs.clear();
                }
                (g.paths.clone(), g.tasks.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_tasks(&ps, &ts)).await;
            ctrl.start_all_tasks();
            IpcResponse { ok: true, data: None, error: None }
        }
        "update_task" => {
            let id = s("id");
            let ut_save = {
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            let comp_lvl = g.settings.compression_level;
            if let Some(t) = g.tasks.iter_mut().find(|x| x.id == id) {
                if let Some(tf) = a.get("targetFormat").and_then(|v| v.as_str()) {
                    t.target_format = tf.to_ascii_uppercase();
                    let pb = PathBuf::from(&t.output_path);
                    if let Some(parent) = pb.parent() {
                        let stem = pb.file_stem().unwrap_or_default().to_string_lossy().to_string();
                        let primary_ext = tf.split('+').last().unwrap_or(tf).trim().to_ascii_lowercase();
                        t.output_path = parent.join(format!("{stem}.{primary_ext}")).to_string_lossy().to_string();
                    }
                    t.compression_label = if tf.eq_ignore_ascii_case("nsz") || tf.eq_ignore_ascii_case("xcz") {
                        format!("Zstd {comp_lvl}")
                    } else { "-".into() };
                }
                if let Some(op) = a.get("operation").and_then(|v| v.as_str()) { t.operation = op.to_string(); }
                if let Some(bm) = a.get("buildMode").and_then(|v| v.as_str()) { t.build_mode = bm.to_string(); }
                let mut remember_dir: Option<(String, String)> = None;
                if let Some(op) = a.get("outputPath").and_then(|v| v.as_str()) {
                    t.output_path = op.to_string();
                    if let Some(parent) = Path::new(op).parent().filter(|p| !p.as_os_str().is_empty()) {
                        let p_str = parent.to_string_lossy().to_string();
                        if !p_str.is_empty() {
                            remember_dir = Some((t.operation.clone(), p_str));
                        }
                    }
                }
                if let Some(en) = a.get("titleEn").and_then(|v| v.as_str()) { t.title_en = en.to_string(); }
                if let Some(ru) = a.get("titleRu").and_then(|v| v.as_str()) { t.title_ru = ru.to_string(); }
                if let Some(pb) = a.get("publisher").and_then(|v| v.as_str()) { t.publisher = pb.to_string(); }
                if let Some(tid) = a.get("titleId").and_then(|v| v.as_str()) { t.title_id = tid.to_string(); }
                if let Some(ds) = a.get("deleteSource").and_then(|v| v.as_bool()) { t.delete_source = ds; }
                if let Some(ic) = a.get("customIconPath").and_then(|v| v.as_str()) { t.custom_icon_path = ic.to_string(); t.rename_control = true; }
                if let Some(bp) = a.get("badgePreset").and_then(|v| v.as_str()) { t.badge_preset = bp.to_string(); t.rename_control = true; }
                if let Some(bt) = a.get("badgeText").and_then(|v| v.as_str()) { t.badge_text = bt.to_string(); t.rename_control = true; }
                if let Some(ap) = a.get("audioPath").and_then(|v| v.as_str()) { t.audio_path = ap.to_string(); t.rename_control = true; }
                if let Some(mr) = a.get("modNameRomFs").or_else(|| a.get("mod_name_romfs")).and_then(|v| v.as_str()) {
                    t.mod_name_romfs = mr.to_string();
                    if !mr.trim().is_empty() { t.rename_control = true; }
                }
                if let Some(me) = a.get("modNameExeFs").or_else(|| a.get("mod_name_exefs")).and_then(|v| v.as_str()) {
                    t.mod_name_exefs = me.to_string();
                    if !me.trim().is_empty() { t.rename_control = true; }
                }
                if let Some(rc) = a.get("renameControl").and_then(|v| v.as_bool()) { t.rename_control = rc; }
                if a.get("titleEn").is_some() || a.get("titleRu").is_some() || a.get("publisher").is_some() {
                    t.rename_control = true;
                }
                if let Some(mp) = a.get("modPaths").and_then(|v| v.as_array()) {
                    t.mod_paths = mp.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                }
                let (ps_t, ts_snap) = (g.paths.clone(), g.tasks.clone());
                let st_snap = if let Some((op_key, dir_str)) = remember_dir {
                    g.settings.last_out_paths.insert(op_key, dir_str);
                    Some(g.settings.clone())
                } else {
                    None
                };
                Some((ps_t, ts_snap, st_snap))
            } else {
                None
            }
            };
            if let Some((ps_t, ts_snap, st_snap)) = ut_save {
                let _ = tokio::task::spawn_blocking(move || {
                    let _ = storage::save_tasks(&ps_t, &ts_snap);
                    if let Some(st) = st_snap {
                        let _ = storage::save_settings(&ps_t, &st);
                    }
                }).await;
            }
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "apply_task_control_now" => {
            let id = s("id");
            let (task_opt, s_snap) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.tasks.iter().find(|x| x.id == id).cloned(), g.settings.clone())
            };
            let Some(task) = task_opt else {
                return IpcResponse { ok: false, data: None, error: Some("Task not found".into()) };
            };
            let target_file = if !task.output_path.is_empty() && Path::new(&task.output_path).is_file() {
                PathBuf::from(&task.output_path)
            } else if let Some(first) = task.input_paths.first() {
                PathBuf::from(first)
            } else {
                return IpcResponse { ok: false, data: None, error: Some("No file found for task".into()) };
            };
            let dst_file = if !task.output_path.is_empty() && target_file != PathBuf::from(&task.output_path) && task.status == "completed" {
                PathBuf::from(&task.output_path)
            } else {
                target_file.clone()
            };
            let req = ControlPatchReq {
                in_p: target_file,
                out_p: dst_file.clone(),
                en: task.title_en.trim().to_string(),
                ru: task.title_ru.trim().to_string(),
                pub_s: task.publisher.trim().to_string(),
                icon_p: task.custom_icon_path.trim().to_string(),
                badge_txt: task.badge_text.trim().to_string(),
                badge_pos: "bottom_right".to_string(),
                effective_badge_preset: task.badge_preset.trim().to_string(),
                mod_name_romfs: task.mod_name_romfs.trim().to_string(),
                mod_name_exefs: task.mod_name_exefs.trim().to_string(),
                audio_p: task.audio_path.trim().to_string(),
            };
            match execute_control_patch(req, s_snap).await {
                Ok(()) => {
                    ctrl.toast("ok", &format!("Updated metadata: {}", dst_file.file_name().unwrap_or_default().to_string_lossy()));
                    IpcResponse { ok: true, data: Some(json!({ "path": dst_file.to_string_lossy() })), error: None }
                }
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "read_control_metadata" => {
            let fp = PathBuf::from(s("path"));
            let s_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            let res = tokio::task::spawn_blocking(move || {
                let ext = fp.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                if matches!(ext.as_str(), "cxi" | "3ds" | "cci" | "cia" | "3dsx" | "zcci" | "zcxi" | "zcia" | "z3dsx") {
                    let info = inspect_3ds_file(&fp)?;
                    let icon_url = info.icon_png.map(|b| format!("data:image/png;base64,{}", STANDARD.encode(b))).unwrap_or_default();
                    Ok::<Value, anyhow::Error>(json!({
                        "format": info.format,
                        "titleId": format!("{:016X}", info.title_id),
                        "titleEn": info.title_en,
                        "titleRu": info.title_ru,
                        "publisher": info.publisher,
                        "displayVersion": "",
                        "iconDataUrl": icon_url
                    }))
                } else {
                    let keys = task_svc::resolve_switch_keys(&s_snap, false);
                    let (tid, nacp_opt, icon_opt) = read_control_metadata_from_container(&fp, &keys)?;
                    let (en, ru, pub_s, ver) = if let Some(nb) = nacp_opt {
                        if let Ok(info) = crate::hac::nacp::NacpInfo::parse(&nb) {
                            (
                                info.primary_title().to_string(),
                                info.russian_title().to_string(),
                                info.publishers.iter().find(|x| !x.is_empty()).cloned().unwrap_or_default(),
                                info.display_version,
                            )
                        } else { (String::new(), String::new(), String::new(), String::new()) }
                    } else { (String::new(), String::new(), String::new(), String::new()) };
                    let icon_url = icon_opt.map(|b| format!("data:image/jpeg;base64,{}", STANDARD.encode(b))).unwrap_or_default();
                    Ok::<Value, anyhow::Error>(json!({
                        "format": ext.to_ascii_uppercase(),
                        "titleId": format!("{tid:016X}"),
                        "titleEn": en,
                        "titleRu": ru,
                        "publisher": pub_s,
                        "displayVersion": ver,
                        "iconDataUrl": icon_url
                    }))
                }
            }).await;
            match res {
                Ok(Ok(v)) => IpcResponse { ok: true, data: Some(v), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "delete_history_item" => {
            let id = s("id");
            let (ps, hs) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.history.retain(|h| h.id != id);
                (g.paths.clone(), g.history.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_history(&ps, &hs)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "clear_history" => {
            let (ps, hs) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.history.clear();
                (g.paths.clone(), g.history.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_history(&ps, &hs)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "get_history_log" => {
            let id = s("id");
            let logs = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.history
                    .iter()
                    .find(|h| h.id == id)
                    .map(|h| h.logs.clone())
                    .unwrap_or_default()
            };
            IpcResponse { ok: true, data: Some(json!({ "id": id, "logs": logs })), error: None }
        }

        "scan_catalog" => {
            let wait = a.get("wait").and_then(|v| v.as_bool()).unwrap_or(false);
            if wait {
                let bg = ctrl.clone();
                let items = tokio::task::spawn_blocking(move || {
                    let (s, icons_dir, cache_dir, prev_items) = {
                        let g = bg.inner.lock().unwrap_or_else(|e| e.into_inner());
                        (
                            g.settings.clone(),
                            g.paths.icons_dir.clone(),
                            g.paths.cache_dir.clone(),
                            g.catalog.clone(),
                        )
                    };
                    let keys = task_svc::resolve_switch_keys(&s, false);
                    let res = catalog::scan_local_catalog_incremental(
                        &s,
                        &keys,
                        &icons_dir,
                        &prev_items,
                        None::<fn(usize, usize, &str)>,
                    );
                    let _ = catalog::save_catalog_cache(&cache_dir, &res);
                    res
                })
                .await
                .unwrap_or_default();
                let count = items.len();
                ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).catalog = items;
                ctrl.push_state();
                IpcResponse { ok: true, data: Some(json!({ "count": count, "started": true })), error: None }
            } else {
                let started = ctrl.trigger_catalog_scan();
                IpcResponse { ok: true, data: Some(json!({ "started": started })), error: None }
            }
        }
        "sync_titledb" => {
            let cache_dir = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.cache_dir.clone();
            let cb_ctrl = ctrl.clone();
            let progress_cb = move |pct: u32, phase: &str| {
                cb_ctrl.host.emit_event(UserEvent::Toast {
                    kind: "__CATALOG_SCAN_PROGRESS__".into(),
                    text: json!({
                        "done": pct,
                        "total": 100,
                        "pct": pct,
                        "phase": format!("titledb:{phase}"),
                    })
                    .to_string(),
                });
            };
            match catalog::sync_titledb_online_with_progress(&cache_dir, Some(progress_cb)).await {
                Ok(n) => {
                    let updated = {
                        let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        let ov = g.settings.version_overrides.clone();
                        let u = catalog::check_catalog_against_titledb_with_overrides(&mut g.catalog, &ov);
                        let _ = catalog::save_catalog_cache(&g.paths.cache_dir, &g.catalog);
                        u
                    };
                    ctrl.push_state();
                    IpcResponse { ok: true, data: Some(json!({ "count": n, "updated": updated })), error: None }
                }
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "clear_covers_cache" => {
            let (icons_dir, covers_dir) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.paths.icons_dir.clone(), g.paths.covers_dir.clone())
            };
            let _ = std::fs::remove_dir_all(&icons_dir);
            let _ = std::fs::remove_dir_all(&covers_dir);
            let _ = std::fs::create_dir_all(&icons_dir);
            let _ = std::fs::create_dir_all(&covers_dir);
            IpcResponse { ok: true, data: None, error: None }
        }
        "enrich_catalog_media" => {
            let tid = s("titleId");
            let en = s("titleEn");
            let ru = s("titleRu");
            let lang = {
                let l = s("lang");
                if l.is_empty() {
                    ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.language.clone()
                } else {
                    l
                }
            };
            let (cache_dir, existing_shots, existing_intro, existing_desc) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let matched = g.catalog.iter().find(|it| {
                    (!tid.is_empty() && it.title_id.eq_ignore_ascii_case(&tid))
                        || (!en.is_empty() && it.title_en.eq_ignore_ascii_case(&en))
                });
                (
                    g.paths.cache_dir.clone(),
                    matched.map(|m| m.screenshots.clone()).unwrap_or_default(),
                    matched.map(|m| m.intro.clone()).unwrap_or_default(),
                    matched.map(|m| m.description.clone()).unwrap_or_default(),
                )
            };
            let (media, cached) = catalog::enrich_catalog_media(
                &cache_dir,
                &tid,
                &en,
                &ru,
                &existing_shots,
                &existing_intro,
                &existing_desc,
                &lang,
            ).await;
            if !media.screenshots.is_empty() {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let mut changed = false;
                for it in &mut g.catalog {
                    if (!tid.is_empty() && it.title_id.eq_ignore_ascii_case(&tid))
                        || (!en.is_empty() && it.title_en.eq_ignore_ascii_case(&en))
                    {
                        if it.screenshots != media.screenshots {
                            it.screenshots = media.screenshots.clone();
                            changed = true;
                        }
                    }
                }
                if changed {
                    let _ = catalog::save_catalog_cache(&g.paths.cache_dir, &g.catalog);
                }
            }
            IpcResponse {
                ok: true,
                data: Some(json!({
                    "screenshots": media.screenshots,
                    "introRu": media.intro_ru,
                    "descriptionRu": media.description_ru,
                    "source": media.source,
                    "cached": cached,
                })),
                error: None,
            }
        }
        "fetch_cover_eshop" | "fetch_online_game_info" => {
            handle_fetch_online_info(&s("title"), msg.cmd == "fetch_cover_eshop").await
        }
        "rename_catalog_item" => {
            let path = s("path");
            let tid = s("titleId");
            let en = s("titleEn");
            let ru = s("titleRu");
            let pub_s = s("publisher");
            let new_fname = s("newFileName");
            let patch_file = a.get("patchFile").and_then(|v| v.as_bool()).unwrap_or(false);
            let mut active_path = path.clone();

            if patch_file && !path.is_empty() {
                let s_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
                let pb = PathBuf::from(&path);
                let en_c = en.clone();
                let ru_c = ru.clone();
                let pub_c = pub_s.clone();
                let patch_res = tokio::task::spawn_blocking(move || {
                    let ext = pb.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                    if matches!(ext.as_str(), "cxi" | "3ds" | "cci" | "cia" | "zcci" | "zcxi" | "zcia") {
                        patch_ncch_smdh_in_place(&pb, (!en_c.is_empty()).then_some(&en_c), (!ru_c.is_empty()).then_some(&ru_c), (!pub_c.is_empty()).then_some(&pub_c))
                    } else {
                        let keys = task_svc::resolve_switch_keys(&s_snap, false);
                        patch_container_control_in_place(&pb, &pb, (!en_c.is_empty()).then_some(&en_c), (!ru_c.is_empty()).then_some(&ru_c), (!pub_c.is_empty()).then_some(&pub_c), None, &keys)
                    }
                }).await;
                match patch_res {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                    Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                }
            }

            if !new_fname.trim().is_empty() && !path.is_empty() {
                let old_pb = PathBuf::from(&path);
                if old_pb.is_file() {
                    let ext = old_pb.extension().and_then(|e| e.to_str()).unwrap_or("");
                    let only_name = Path::new(new_fname.trim())
                        .file_name()
                        .and_then(|x| x.to_str())
                        .unwrap_or(new_fname.trim());
                    let clean = sanitize_download_filename(only_name);
                    let stem = strip_matching_ext(&clean, ext);
                    if let Some(parent) = old_pb.parent() {
                        let target = parent.join(if ext.is_empty() { stem.to_string() } else { format!("{stem}.{ext}") });
                        if !target.to_string_lossy().eq_ignore_ascii_case(&old_pb.to_string_lossy()) {
                            if let Err(e) = std::fs::rename(&old_pb, &target) {
                                return IpcResponse { ok: false, data: None, error: Some(e.to_string()) };
                            }
                            active_path = target.to_string_lossy().to_string();
                        }
                    }
                }
            }

            let new_meta = std::fs::metadata(&active_path).ok();
            let new_size = new_meta.as_ref().map(|m| m.len());
            let new_mtime = new_meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());

            let (ps, st, cat) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let ov = CustomTitleOverride { title_en: en.clone(), title_ru: ru.clone() };
                if !active_path.is_empty() {
                    if !path.is_empty() && !path.eq_ignore_ascii_case(&active_path) {
                        g.settings.custom_title_overrides.remove(&path);
                    }
                    g.settings.custom_title_overrides.insert(active_path.clone(), ov.clone());
                }
                if !tid.is_empty() { g.settings.custom_title_overrides.insert(tid.clone(), ov); }
                for item in &mut g.catalog {
                    if item.path.eq_ignore_ascii_case(&path) || (!tid.is_empty() && item.title_id.eq_ignore_ascii_case(&tid)) {
                        item.path = active_path.clone();
                        if !en.is_empty() { item.title_en = en.clone(); }
                        if !ru.is_empty() { item.title_ru = ru.clone(); item.has_rus = true; }
                        if !pub_s.is_empty() { item.publisher = pub_s.clone(); }
                        if let Some(sz) = new_size { item.size = sz; }
                        if let Some(mt) = new_mtime { item.mtime_secs = mt; }
                    }
                }
                (g.paths.clone(), g.settings.clone(), g.catalog.clone())
            };
            let _ = tokio::task::spawn_blocking(move || {
                let _ = storage::save_settings(&ps, &st);
                let _ = catalog::save_catalog_cache(&ps.cache_dir, &cat);
            }).await;
            ctrl.push_state();
            IpcResponse {
                ok: true,
                data: Some(json!({
                    "path": active_path,
                    "titleEn": en,
                    "titleRu": ru,
                    "publisher": pub_s,
                })),
                error: None,
            }
        }
        "skip_catalog_update" => {
            let tid = s("titleId").to_ascii_uppercase();
            let base_tid = crate::hac::normalize_base_title_id_hex(&tid);
            let sig = s("signature");
            let clear = a.get("clear").and_then(|v| v.as_bool()).unwrap_or(false);
            let (ps, st) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                if clear {
                    if tid.is_empty() {
                        g.settings.skipped_ru_tracker_updates.clear();
                        for it in &mut g.catalog { it.update_skipped = false; }
                    } else {
                        g.settings.skipped_ru_tracker_updates.remove(&tid);
                        g.settings.skipped_ru_tracker_updates.remove(&base_tid);
                        for it in &mut g.catalog {
                            let it_tid = it.title_id.to_ascii_uppercase();
                            if it_tid == tid || crate::hac::normalize_base_title_id_hex(&it_tid) == base_tid {
                                it.update_skipped = false;
                            }
                        }
                    }
                } else {
                    g.settings.skipped_ru_tracker_updates.insert(base_tid.clone(), sig);
                    for it in &mut g.catalog {
                        let it_tid = it.title_id.to_ascii_uppercase();
                        if it_tid == tid || crate::hac::normalize_base_title_id_hex(&it_tid) == base_tid {
                            it.update_skipped = true;
                        }
                    }
                }
                (g.paths.clone(), g.settings.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "set_catalog_version_override" => {
            let tid = s("titleId").trim().to_ascii_uppercase();
            let path = s("path").trim().to_string();
            let ver = s("version").trim().trim_start_matches(['v', 'V']).to_string();
            let clear = a.get("clear").and_then(|v| v.as_bool()).unwrap_or(false);
            let key = if !tid.is_empty() { tid.clone() } else { path.clone() };
            if key.is_empty() {
                return IpcResponse { ok: false, data: None, error: Some("Missing titleId or path".into()) };
            }
            let (ps_ov, st_ov, mut cat_snap, skipped, overrides) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                if clear || ver.is_empty() {
                    g.settings.version_overrides.remove(&key);
                } else {
                    g.settings.version_overrides.insert(key.clone(), ver.clone());
                }
                for it in &mut g.catalog {
                    if (!tid.is_empty() && it.title_id.eq_ignore_ascii_case(&tid)) || (!path.is_empty() && it.path == path) {
                        if !clear && !ver.is_empty() {
                            it.display_version = ver.clone();
                        }
                    }
                }
                (g.paths.clone(), g.settings.clone(), g.catalog.clone(), g.settings.skipped_ru_tracker_updates.clone(), g.settings.version_overrides.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps_ov, &st_ov)).await;
            let topics = rutracker::cached_offline_index();
            let _ = catalog::check_catalog_against_titledb_with_overrides(&mut cat_snap, &overrides);
            for item in &mut cat_snap {
                let slice = std::slice::from_mut(item);
                let _ = rutracker::check_catalog_updates_with_overrides(slice, topics, &skipped, &overrides);
                if let Some(ov) = overrides.get(&item.title_id.to_ascii_uppercase()).or_else(|| overrides.get(&item.path)) {
                    let clean_ov = ov.trim().trim_start_matches(['v', 'V']);
                    if !clean_ov.is_empty() && item.available_update_version.trim_start_matches(['v', 'V']).eq_ignore_ascii_case(clean_ov) {
                        item.is_outdated = false;
                        item.available_update_version.clear();
                    }
                }
            }
            ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).catalog = cat_snap;
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "key": key, "version": if clear { String::new() } else { ver } })), error: None }
        }
        "accept_catalog_version" => {
            let tid = s("titleId").to_ascii_uppercase();
            let ver = s("version");
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            for it in &mut g.catalog {
                if it.title_id.eq_ignore_ascii_case(&tid) {
                    if !ver.is_empty() { it.display_version = ver.clone(); }
                    it.available_update_version.clear();
                    it.is_outdated = false;
                    it.update_skipped = false;
                }
            }
            drop(g);
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "cancel_catalog_updates" => {
            let flag = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).catalog_cancel.clone();
            flag.store(true, Ordering::Relaxed);
            IpcResponse { ok: true, data: None, error: None }
        }
        "check_catalog_updates" => {
            let flag = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).catalog_cancel.clone();
            flag.store(false, Ordering::Relaxed);
            let bg = ctrl.clone();
            let res = tokio::task::spawn_blocking(move || {
                let (mut cat_snap, skipped, overrides) = {
                    let g = bg.inner.lock().unwrap_or_else(|e| e.into_inner());
                    (
                        g.catalog.clone(),
                        g.settings.skipped_ru_tracker_updates.clone(),
                        g.settings.version_overrides.clone(),
                    )
                };
                let topics = rutracker::cached_offline_index();
                let total = cat_snap.len();
                let _ = catalog::check_catalog_against_titledb_with_overrides(&mut cat_snap, &overrides);
                let mut cancelled = false;
                let mut checked = total;
                for i in 0..total {
                    if flag.load(Ordering::Relaxed) {
                        cancelled = true;
                        checked = i;
                        break;
                    }
                    let slice = std::slice::from_mut(&mut cat_snap[i]);
                    let _ = rutracker::check_catalog_updates_with_overrides(slice, topics, &skipped, &overrides);
                    if i % 8 == 0 || i + 1 == total {
                        let cur_found = cat_snap
                            .iter()
                            .filter(|c| !c.update_skipped && (!c.available_update_version.is_empty() || c.is_outdated || c.available_update_dlc > c.dlc_count))
                            .count();
                        bg.host.emit_event(UserEvent::Toast {
                            kind: "__CATALOG_PROGRESS__".into(),
                            text: json!({ "checked": i + 1, "total": total, "found": cur_found, "done": false }).to_string(),
                        });
                    }
                }
                let updated_titles: Vec<String> = cat_snap
                    .iter()
                    .filter(|c| !c.update_skipped && (!c.available_update_version.is_empty() || c.is_outdated || c.available_update_dlc > c.dlc_count))
                    .map(|c| if !c.title_en.is_empty() { c.title_en.clone() } else { c.title_ru.clone() })
                    .collect();
                let found = updated_titles.len();
                if cancelled {
                    bg.host.emit_event(UserEvent::Toast {
                        kind: "__CATALOG_PROGRESS__".into(),
                        text: json!({ "checked": checked, "total": total, "found": found, "updatedTitles": updated_titles, "done": true, "cancelled": true }).to_string(),
                    });
                    return json!({ "ok": true, "found": found, "updatedTitles": updated_titles, "cancelled": true });
                }
                {
                    // Merge update-check fields by stable key (path / title_id) under lock instead of clobbering concurrent catalog edits (P1-016)
                    let mut by_path: HashMap<String, CatalogItem> = HashMap::with_capacity(cat_snap.len());
                    let mut by_tid: HashMap<String, CatalogItem> = HashMap::new();
                    for c in cat_snap {
                        if !c.title_id.is_empty() {
                            by_tid.entry(c.title_id.to_ascii_uppercase()).or_insert_with(|| c.clone());
                        }
                        by_path.insert(c.path.clone(), c);
                    }
                    let mut g = bg.inner.lock().unwrap_or_else(|e| e.into_inner());
                    for cur in &mut g.catalog {
                        let matched = by_path
                            .get(&cur.path)
                            .or_else(|| (!cur.title_id.is_empty()).then(|| by_tid.get(&cur.title_id.to_ascii_uppercase())).flatten());
                        if let Some(upd) = matched {
                            cur.available_update_version = upd.available_update_version.clone();
                            cur.available_update_dlc = upd.available_update_dlc;
                            cur.update_topic_id = upd.update_topic_id.clone();
                            cur.update_skipped = upd.update_skipped;
                            cur.latest_version = upd.latest_version.clone();
                            cur.latest_version_code = upd.latest_version_code;
                            cur.is_outdated = upd.is_outdated;
                            cur.update_source = upd.update_source.clone();
                        }
                    }
                }
                bg.push_state();
                bg.host.emit_event(UserEvent::Toast {
                    kind: "__CATALOG_PROGRESS__".into(),
                    text: json!({ "checked": total, "total": total, "found": found, "updatedTitles": updated_titles, "done": true }).to_string(),
                });
                json!({ "ok": true, "found": found, "updatedTitles": updated_titles })
            })
            .await
            .unwrap_or_else(|_| json!({ "ok": true, "found": 0, "updatedTitles": [] }));
            IpcResponse { ok: true, data: Some(res), error: None }
        }
        "toggle_catalog_recursive" => {
            let folder = s("folder");
            let (ps, st) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(pos) = g.settings.catalog_recursive_folders.iter().position(|x| x.eq_ignore_ascii_case(&folder)) {
                    g.settings.catalog_recursive_folders.remove(pos);
                } else if !folder.is_empty() {
                    g.settings.catalog_recursive_folders.push(folder);
                }
                (g.paths.clone(), g.settings.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: None, error: None }
        }
        "add_catalog_folder" => {
            let folder = s("folder").trim().to_string();
            let recursive = a.get("recursive").and_then(|v| v.as_bool()).unwrap_or(false);
            if folder.is_empty() {
                return IpcResponse { ok: false, data: None, error: Some("Empty folder path".into()) };
            }
            let (ps, st) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                if !g.settings.catalog_folders.iter().any(|x| x.eq_ignore_ascii_case(&folder)) {
                    g.settings.catalog_folders.push(folder.clone());
                }
                g.settings.catalog_recursive_folders.retain(|x| !x.eq_ignore_ascii_case(&folder));
                if recursive {
                    g.settings.catalog_recursive_folders.push(folder.clone());
                }
                (g.paths.clone(), g.settings.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
            ctrl.push_state();
            ctrl.trigger_catalog_scan();
            IpcResponse { ok: true, data: Some(json!({ "folder": folder, "recursive": recursive })), error: None }
        }
        "set_library_enabled" => {
            let enabled = a.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
            let (ps, st) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.settings.library_enabled = enabled;
                (g.paths.clone(), g.settings.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
            if !enabled {
                catalog::invalidate_library_cache();
            }
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "enabled": enabled })), error: None }
        }
        "replace_catalog_cover" => {
            let path = s("path");
            let tid = s("titleId");
            let local_img = s("imagePath");
            let remote_url = s("imageUrl");
            let patch_file = a.get("patchFile").and_then(|v| v.as_bool()).unwrap_or(false);
            let covers_dir = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.covers_dir.clone();
            let img_bytes: Result<Vec<u8>, anyhow::Error> = if !local_img.is_empty() && Path::new(&local_img).is_file() {
                std::fs::read(&local_img).map_err(|e| anyhow::anyhow!(e.to_string()))
            } else if !remote_url.is_empty() {
                if let Err(e) = catalog::validate_safe_https_url(&remote_url) {
                    return IpcResponse { ok: false, data: None, error: Some(e.to_string()) };
                }
                let c = match catalog::build_safe_https_client(std::time::Duration::from_secs(12)) {
                    Ok(cl) => cl,
                    Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                };
                match c.get(&remote_url).send().await {
                    Ok(r) if r.status().is_success() => catalog::read_capped_bytes(r, 16 * 1024 * 1024)
                        .await
                        .ok_or_else(|| anyhow::anyhow!("Cover image exceeded 16 MiB cap or failed")),
                    Ok(r) => Err(anyhow::anyhow!("HTTP {}", r.status())),
                    Err(e) => Err(anyhow::anyhow!(e.to_string())),
                }
            } else {
                Err(anyhow::anyhow!("Missing imagePath or imageUrl"))
            };
            match img_bytes {
                Ok(bytes) if bytes.len() > 64 => {
                    let ext = if bytes.starts_with(b"\x89PNG") { "png" } else { "jpg" };
                    let new_url = cache_icon_url(&covers_dir, &bytes, ext);
                    {
                        let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        for it in &mut g.catalog {
                            if it.path == path || (!tid.is_empty() && it.title_id == tid) {
                                it.icon_url = new_url.clone();
                            }
                        }
                    }
                    if patch_file && !path.is_empty() {
                        let s_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
                        let pb = PathBuf::from(&path);
                        let patch_res = tokio::task::spawn_blocking(move || {
                            let keys = task_svc::resolve_switch_keys(&s_snap, false);
                            let tmp = pb.with_extension("storm_cov_tmp");
                            let r = patch_container_control_in_place(&pb, &tmp, None, None, None, Some(&bytes), &keys);
                            if r.is_ok() {
                                storage::replace_file_atomically(&tmp, &pb)?;
                            } else {
                                let _ = std::fs::remove_file(&tmp);
                            }
                            r
                        }).await;
                        match patch_res {
                            Ok(Ok(_)) => {}
                            Ok(Err(e)) => {
                                return IpcResponse { ok: false, data: Some(json!({ "iconUrl": new_url })), error: Some(format!("Cover cached, but container patch failed: {e}")) };
                            }
                            Err(e) => {
                                return IpcResponse { ok: false, data: Some(json!({ "iconUrl": new_url })), error: Some(format!("Cover patch task failed: {e}")) };
                            }
                        }
                    }
                    ctrl.push_state();
                    IpcResponse { ok: true, data: Some(json!({ "iconUrl": new_url })), error: None }
                }
                Ok(_) => IpcResponse { ok: false, data: None, error: Some("Invalid image data".into()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "patch_emulator_exe" | "restore_emulator_exe" => {
            let is_restore = msg.cmd == "restore_emulator_exe";
            let raw_p = {
                let p = s("path");
                if p.is_empty() { s("exePath") } else { p }
            };
            if raw_p.trim().is_empty() {
                return IpcResponse {
                    ok: false,
                    data: None,
                    error: Some(if is_restore {
                        "Missing emulator executable or backup path".into()
                    } else {
                        "Missing emulator executable path".into()
                    }),
                };
            }
            let pb = PathBuf::from(raw_p.trim());
            match tokio::task::spawn_blocking(move || {
                if is_restore {
                    crate::services::switch2::restore_emulator_exe(&pb)
                } else {
                    crate::services::switch2::patch_emulator_exe(&pb)
                }
            }).await {
                Ok(Ok(msg)) => {
                    ctrl.toast("ok", &msg);
                    IpcResponse { ok: true, data: Some(json!({ "message": msg })), error: None }
                }
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "auto_detect_switch2_keys" => {
            match tokio::task::spawn_blocking(crate::services::switch2::auto_detect_switch2_keys).await {
                Ok((prod_opt, title_opt)) => {
                    let mut saved = false;
                    if prod_opt.is_some() || title_opt.is_some() {
                        let (ps, st) = {
                            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                            if let Some(ref p) = prod_opt {
                                g.settings.switch2_keys_path = p.clone();
                            }
                            if let Some(ref t) = title_opt {
                                g.settings.switch2_title_keys_path = t.clone();
                            }
                            g.cached_keys_status = None;
                            (g.paths.clone(), g.settings.clone())
                        };
                        saved = true;
                        let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
                        ctrl.push_state();
                    }
                    IpcResponse {
                        ok: true,
                        data: Some(json!({ "prodKeys": prod_opt, "titleKeys": title_opt, "saved": saved })),
                        error: None,
                    }
                }
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "open_covers_folder" | "open_logs_folder" | "open_patches_folder" => {
            let dir = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                match msg.cmd.as_str() {
                    "open_covers_folder" => g.paths.covers_dir.clone(),
                    "open_logs_folder" => g.paths.local_dir.join("logs"),
                    _ => g.paths.local_dir.join("patches"),
                }
            };
            match open_dir_in_os(&ctrl, &dir) {
                Ok(p) => IpcResponse { ok: true, data: Some(json!({ "path": p })), error: None },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "copy_image_to_clipboard" => {
            let data_url = s("dataUrl");
            let raw_b64 = s("base64");
            let file_path = s("path");
            let res = tokio::task::spawn_blocking(move || {
                let bytes = decode_image_payload(&data_url, &raw_b64, &file_path)?;
                let len = bytes.len();
                crate::services::switch2::copy_image_bytes_to_clipboard(&bytes)?;
                Ok::<usize, anyhow::Error>(len)
            }).await;
            match res {
                Ok(Ok(bytes)) => IpcResponse { ok: true, data: Some(json!({ "bytes": bytes })), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "detect_emulators" => {
            let found = detect_installed_emulators();
            let (ps, st) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                for f in &found {
                    if !g.settings.emulator_directories.iter().any(|x| x.eq_ignore_ascii_case(f)) {
                        g.settings.emulator_directories.push(f.clone());
                    }
                }
                g.cached_keys_status = None;
                (g.paths.clone(), g.settings.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "found": found })), error: None }
        }
        "sync_keys_to_emulators" => {
            let (emu_dirs, custom_prod, custom_tk) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.settings.emulator_directories.clone(), g.settings.keys_path.clone(), g.settings.switch2_title_keys_path.clone())
            };
            let (prod_opt, tk_opt) = crate::hac::keys::discover_key_files_ext(
                (!custom_prod.is_empty()).then(|| Path::new(&custom_prod)),
                (!custom_tk.is_empty()).then(|| Path::new(&custom_tk)),
                &emu_dirs,
                false,
            );
            let Some(prod_src) = prod_opt else {
                return IpcResponse { ok: false, data: None, error: Some("No prod.keys found to sync".into()) };
            };
            let mut synced = 0usize;
            let mut warnings: Vec<String> = Vec::new();
            for d in &emu_dirs {
                let dp = Path::new(d);
                if !dp.is_dir() { continue; }
                let dst = dp.join("prod.keys");
                if !dst.eq(&prod_src) {
                    match std::fs::copy(&prod_src, &dst) {
                        Ok(_) => synced += 1,
                        Err(e) => warnings.push(format!("{}: {e}", dst.display())),
                    }
                }
                if let Some(ref tk) = tk_opt {
                    let td = dp.join("title.keys");
                    if !td.eq(tk) {
                        if let Err(e) = std::fs::copy(tk, &td) {
                            warnings.push(format!("{}: {e}", td.display()));
                        }
                    }
                }
            }
            IpcResponse { ok: true, data: Some(json!({ "synced": synced, "warnings": warnings })), error: None }
        }
        "download_online_keys" => {
            let ver = s("version");
            let (kdir, isolated) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.paths.keys_dir.clone(), storage::is_isolated_storage(&g.paths))
            };
            match keys_svc::download_online_switch_keys_ext(&ver, &kdir, isolated).await {
                Ok(res) => {
                    let (ps, st) = {
                        let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        g.settings.keys_path = res.prod_keys_path.clone();
                        g.settings.keys_version = res.version.clone();
                        g.cached_keys_status = None;
                        (g.paths.clone(), g.settings.clone())
                    };
                    let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
                    ctrl.push_state();
                    IpcResponse { ok: true, data: Some(json!(res)), error: None }
                }
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "decrypt_3ds_file" => {
            let src = PathBuf::from(s("path"));
            let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("cci").to_string();
            let stem = src.file_stem().and_then(|e| e.to_str()).unwrap_or("rom").to_string();
            let dst = src.with_file_name(format!("{stem}_decrypted.{ext}"));
            let s_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            match tokio::task::spawn_blocking(move || {
                let ks = task_svc::resolve_3ds_keys(&s_snap);
                crate::n3ds::crypto::decrypt_3ds_container(&src, &dst, &ks).map(|sum| (dst, sum))
            }).await {
                Ok(Ok((dst, sum))) => IpcResponse {
                    ok: true,
                    data: Some(json!({ "outputPath": dst, "format": sum.format, "partitions": sum.partitions_total, "decrypted": sum.decrypted_sections })),
                    error: None,
                },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "save_cover_image" => {
            let url = s("url");
            if let Err(e) = catalog::validate_safe_https_url(&url) {
                return IpcResponse { ok: false, data: None, error: Some(e.to_string()) };
            }
            let fname = sanitize_download_filename(&s("fileName"));
            let out_dir = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.downloads_dir.clone();
            let _ = std::fs::create_dir_all(&out_dir);
            let out_p = out_dir.join(if fname.is_empty() { "cover.png".into() } else { fname });
            let client = match catalog::build_safe_https_client(std::time::Duration::from_secs(15)) {
                Ok(cl) => cl,
                Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            };
            match client.get(&url).send().await {
                Ok(r) if r.status().is_success() => match catalog::read_capped_bytes(r, 16 * 1024 * 1024).await {
                    Some(b) => match storage::atomic_write_bytes(&out_p, &b) {
                        Ok(()) => IpcResponse { ok: true, data: Some(json!({ "path": out_p })), error: None },
                        Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                    },
                    None => IpcResponse { ok: false, data: None, error: Some("Cover image exceeded 16 MiB cap or failed".into()) },
                },
                Ok(r) => IpcResponse { ok: false, data: None, error: Some(format!("HTTP {}", r.status())) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "copy_to_sd_usb" => {
            let paths: Vec<PathBuf> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(PathBuf::from)).collect()
            }).unwrap_or_default();
            let dest_dir = PathBuf::from(s("destDir"));
            if dest_dir.as_os_str().is_empty() {
                return IpcResponse { ok: false, data: None, error: Some("Missing destination folder".into()) };
            }
            let bg = ctrl.clone();
            match tokio::task::spawn_blocking(move || {
                let last_pct = std::sync::atomic::AtomicI32::new(-1);
                console_sender::copy_to_sd_usb(&paths, &dest_dir, &|idx, tot, done, all| {
                    let pct = if all > 0 { ((done as f64 / all as f64) * 100.0).round() as i32 } else { 0 }.clamp(0, 100);
                    let prev = last_pct.load(Ordering::Relaxed);
                    if pct > prev || (pct == 100 && prev < 100) || (done == all && idx == tot && prev < 100) {
                        last_pct.store(pct, Ordering::Relaxed);
                        bg.host.emit_event(UserEvent::Toast {
                            kind: "__COPY_PROGRESS__".into(),
                            text: json!({ "fileIndex": idx, "fileTotal": tot, "copied": done, "total": all, "percent": pct }).to_string(),
                        });
                    }
                })
            }).await {
                Ok(Ok(outs)) => IpcResponse { ok: true, data: Some(json!({ "copied": outs })), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "dbi_usb_install" => {
            let mut list: Vec<PathBuf> = a
                .get("paths")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str())
                        .map(str::trim)
                        .filter(|p| !p.is_empty())
                        .map(PathBuf::from)
                        .collect()
                })
                .unwrap_or_default();
            if list.is_empty() {
                let single = s("path");
                if !single.trim().is_empty() {
                    list.push(PathBuf::from(single.trim()));
                }
            }
            let count = list.len();
            let target = s("target");
            let dbi_ctl = Arc::new(task_svc::TaskControl::default());
            let dbi_key = format!("dbi_usb_{}", rand::random::<u32>());
            {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.task_controls.insert(dbi_key.clone(), dbi_ctl.clone());
            }
            let dbi_ctl_bg = dbi_ctl.clone();
            let res = tokio::task::spawn_blocking(move || {
                console_sender::dbi_usb_install_batch_with_control(&list, &target, Some(&dbi_ctl_bg))
            }).await;
            {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.task_controls.remove(&dbi_key);
            }
            match res {
                Ok(Ok(msg)) => IpcResponse { ok: true, data: Some(json!({ "device": msg, "count": count })), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "scan_switch2_downloads" => {
            let dir = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.switch2_downloads_folder.clone();
            let found = match tokio::task::spawn_blocking(move || {
                let p = Path::new(&dir);
                if !p.is_dir() {
                    return Err("Switch 2 downloads folder not set".to_string());
                }
                let mut items = Vec::new();
                if let Ok(rd) = std::fs::read_dir(p) {
                    for e in rd.filter_map(|e| e.ok()) {
                        let ep = e.path();
                        let ext = ep.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
                        if ext == "nup" || crate::hac::switch2::is_dump_directory(&ep) {
                            items.push(ep.to_string_lossy().to_string());
                        }
                    }
                }
                Ok(items)
            }).await {
                Ok(Ok(items)) => items,
                Ok(Err(msg)) => return IpcResponse { ok: false, data: None, error: Some(msg) },
                Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            };
            let count = found.len();
            ctrl.add_paths_as_tasks(found, "multi", "nsz", Some("switch2"));
            IpcResponse { ok: true, data: Some(json!({ "added": count })), error: None }
        }

        "library_query" => {
            let enabled = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.library_enabled;
            if !enabled {
                return IpcResponse { ok: true, data: Some(json!([])), error: None };
            }
            let sys = s("system");
            let q = s("query");
            let res = tokio::task::spawn_blocking(move || {
                catalog::load_nintendo_library(Some(&sys), Some(&q), 120)
            }).await.unwrap_or_default();
            IpcResponse { ok: true, data: Some(json!(res)), error: None }
        }
        "library_query_paged" => {
            let enabled = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.library_enabled;
            if !enabled {
                return IpcResponse {
                    ok: true,
                    data: Some(json!({
                        "enabled": false,
                        "items": [], "total": 0, "page": 1, "totalPages": 1,
                        "allSystems": catalog::NINTENDO_SYSTEMS,
                        "genres": [], "developers": [], "publishers": [], "languages": [], "regions": []
                    })),
                    error: None,
                };
            }
            let arr_str = |k: &str| -> Vec<String> {
                a.get(k).and_then(|v| v.as_array())
                    .map(|ar| ar.iter().filter_map(|x| x.as_str().map(String::from)).filter(|x| !x.is_empty()).collect())
                    .unwrap_or_default()
            };
            let mut systems = arr_str("systems");
            let single_sys = s("system");
            if systems.is_empty() && !single_sys.is_empty() && !single_sys.eq_ignore_ascii_case("all") {
                systems.push(single_sys);
            }
            let mut genres = arr_str("genres");
            let single_gen = s("genre");
            if genres.is_empty() && !single_gen.is_empty() && !single_gen.eq_ignore_ascii_case("all") {
                genres.push(single_gen);
            }
            let developers = arr_str("developers");
            let publishers = arr_str("publishers");
            let languages = arr_str("languages");
            let region = s("region");
            let q = s("query");
            let sort = s("sort");
            let page = a.get("page").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
            let page_size = a.get("pageSize").and_then(|v| v.as_u64()).unwrap_or(48) as usize;
            let res = tokio::task::spawn_blocking(move || {
                catalog::load_nintendo_library_paged_multi(&systems, &genres, &developers, &publishers, &languages, Some(&region), Some(&q), &sort, page, page_size)
            }).await.unwrap_or(json!({ "items": [], "total": 0, "page": 1, "totalPages": 1, "allSystems": [], "genres": [], "developers": [], "publishers": [], "languages": [], "regions": [] }));
            IpcResponse { ok: true, data: Some(res), error: None }
        }
        "refresh_library_db" => {
            catalog::invalidate_library_cache();
            let res = tokio::task::spawn_blocking(|| {
                let page = catalog::load_nintendo_library_paged_multi(&[], &[], &[], &[], &[], None, None, "", 1, 1);
                let total_games = page.get("total").and_then(|v| v.as_u64()).unwrap_or(0);
                let systems = catalog::NINTENDO_SYSTEMS.len();
                let rt_topics = rutracker::cached_offline_index().len();
                json!({ "systems": systems, "totalGames": total_games, "ruTrackerTopics": rt_topics })
            }).await.unwrap_or_else(|_| json!({ "systems": catalog::NINTENDO_SYSTEMS.len(), "totalGames": 0, "ruTrackerTopics": 0 }));
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(res), error: None }
        }
        "error_codes" => {
            let list = catalog::lookup_error_codes(&s("query"));
            IpcResponse { ok: true, data: Some(json!(list)), error: None }
        }

        "rutracker_search" => {
            let q = s("query");
            let cat = s("category");
            let cache_dir = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.cache_dir.clone();
            let idx = rutracker::cached_offline_index();
            let mut hits = filter_offline_topics_by_category(idx, &q, &cat, 150);
            for h in hits.iter_mut() {
                if h.display_version.is_empty() {
                    if let Some(cached) = rutracker::get_cached_topic_inspect(&h.topic_id) {
                        if let Some(dv) = cached.get("displayVersion").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                            h.display_version = dv.to_string();
                        }
                        if h.internal_version == 0 {
                            if let Some(iv) = cached.get("internalVersion").and_then(|v| v.as_u64()) {
                                h.internal_version = iv as u32;
                            }
                        }
                        if h.title_id.is_empty() {
                            if let Some(tid) = cached.get("titleId").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                                h.title_id = tid.to_string();
                            }
                        }
                    } else if let Some(lp) = catalog::lookup_legacy_parsed_topic(&cache_dir, &h.topic_id) {
                        if !lp.display_version.is_empty() {
                            h.display_version = lp.display_version;
                        }
                    } else if !h.title_id.is_empty() && h.internal_version > 0 {
                        if let Some(kdv) = catalog::lookup_known_display_version(&h.title_id, h.internal_version) {
                            h.display_version = kdv;
                        }
                    }
                }
            }
            IpcResponse { ok: true, data: Some(json!({ "total": idx.len(), "hits": hits })), error: None }
        }
        "rutracker_live_search" => {
            let q = s("query");
            let cat = s("category");
            let s_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            match rutracker::search_live(&q, &cat, &s_snap).await {
                Ok(hits) => IpcResponse { ok: true, data: Some(json!({ "hits": hits, "live": true })), error: None },
                Err(e) => {
                    let idx = rutracker::cached_offline_index();
                    let hits = filter_offline_topics_by_category(idx, &q, &cat, 150);
                    IpcResponse { ok: true, data: Some(json!({ "hits": hits, "live": false, "fallbackReason": e.to_string() })), error: None }
                }
            }
        }
        "rutracker_login" => {
            let user = s("username");
            let pass = s("password");
            let s_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            match rutracker::login_rutracker(&user, &pass, &s_snap).await {
                Ok(bb_cookie) => {
                    let encrypted = match storage::try_protect_secret(&bb_cookie) {
                        Ok(enc) => enc,
                        Err(e) => {
                            return IpcResponse {
                                ok: false,
                                data: None,
                                error: Some(format!("Failed to encrypt RuTracker session cookie: {e}")),
                            };
                        }
                    };
                    let (ps, st) = {
                        let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        g.settings.ru_tracker_username = user;
                        g.settings.ru_tracker_cookie = encrypted;
                        (g.paths.clone(), g.settings.clone())
                    };
                    let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
                    ctrl.push_state();
                    IpcResponse { ok: true, data: Some(json!({ "loggedIn": true })), error: None }
                }
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "rutracker_quick_meta" => {
            let tid = s("topicId");
            let ih = s("infoHash");
            let title = s("title");
            if let Some(mut cached) = rutracker::get_cached_topic_inspect(&tid) {
                if let Some(obj) = cached.as_object_mut() {
                    obj.insert("fromCache".into(), json!(true));
                    obj.insert("quickMeta".into(), json!(true));
                }
                return IpcResponse { ok: true, data: Some(cached), error: None };
            }
            let cache_dir = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.cache_dir.clone();
            let (files, torrent_path) = rutracker::try_load_cached_topic_files_local(&tid, &ih, &cache_dir);
            let offline_topic = rutracker::cached_offline_index().iter().find(|x| x.topic_id == tid);
            let topic_title = if !title.is_empty() {
                title
            } else {
                offline_topic.map(|x| x.title.clone()).unwrap_or_default()
            };
            let mut slots = rutracker::build_game_slots(&topic_title, &files);
            let normalize_tid = |raw: &str| -> String {
                let up = raw.trim().to_ascii_uppercase();
                if up.len() == 16 && (up.starts_with("01") || up.starts_with("04")) {
                    if let Ok(v) = u64::from_str_radix(&up, 16) {
                        return format!("{:016X}", v & 0xFFFF_FFFF_FFFF_E000);
                    }
                }
                up
            };
            let best_tid = files
                .iter()
                .filter(|f| f.kind.eq_ignore_ascii_case("BASE"))
                .find_map(|f| {
                    let t = if !f.title_id.is_empty() { f.title_id.clone() } else { rutracker::extract_title_id(&f.path) };
                    (!t.is_empty()).then(|| normalize_tid(&t))
                })
                .or_else(|| {
                    files.iter().find_map(|f| {
                        let t = if !f.title_id.is_empty() { f.title_id.clone() } else { rutracker::extract_title_id(&f.path) };
                        (!t.is_empty()).then(|| normalize_tid(&t))
                    })
                })
                .or_else(|| {
                    slots.first()
                        .and_then(|sl| sl.get("titleId"))
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(normalize_tid)
                })
                .or_else(|| {
                    let t = rutracker::extract_title_id(&topic_title);
                    (!t.is_empty()).then(|| normalize_tid(&t))
                })
                .or_else(|| offline_topic.map(|x| normalize_tid(&x.title_id)).filter(|s| !s.is_empty()))
                .unwrap_or_default();

            let legacy_parsed = catalog::lookup_legacy_parsed_topic(&cache_dir, &tid);
            let legacy_dv = legacy_parsed.as_ref().map(|x| x.display_version.as_str()).unwrap_or("");
            let legacy_poster = legacy_parsed.as_ref().map(|x| x.poster_url.as_str()).unwrap_or("");
            let has_base_only = files.iter().any(|f| f.kind.eq_ignore_ascii_case("BASE"))
                && !files.iter().any(|f| f.kind.eq_ignore_ascii_case("UPDATE"));

            let (tdb_ver_code, tdb_disp_ver, tdb_dlcs) = catalog::lookup_titledb_meta_and_dlcs(&best_tid);
            let file_int_ver = files.iter().filter_map(|f| rutracker::extract_internal_version(&f.path)).max();
            let internal_ver = file_int_ver
                .or_else(|| rutracker::extract_internal_version(&topic_title))
                .or(tdb_ver_code)
                .unwrap_or(0);
            let topic_disp_ver = {
                let v = rutracker::extract_display_version(&topic_title);
                if rutracker::is_valid_display_version(&v, internal_ver) { v } else { String::new() }
            };
            let file_disp_ver = files
                .iter()
                .filter(|f| f.kind.eq_ignore_ascii_case("UPDATE"))
                .map(|f| rutracker::extract_display_version(&f.path))
                .find(|v| rutracker::is_valid_display_version(v, internal_ver))
                .or_else(|| {
                    files
                        .iter()
                        .filter(|f| f.kind.eq_ignore_ascii_case("BASE"))
                        .map(|f| rutracker::extract_display_version(&f.path))
                        .find(|v| rutracker::is_valid_display_version(v, internal_ver))
                })
                .unwrap_or_default();
            let known_disp_ver = catalog::lookup_known_display_version(&best_tid, internal_ver).unwrap_or_default();
            let legacy_dv_clean = if rutracker::is_valid_display_version(legacy_dv, internal_ver) { legacy_dv } else { "" };
            let display_ver = if !topic_disp_ver.is_empty() {
                topic_disp_ver
            } else if !file_disp_ver.is_empty() {
                file_disp_ver
            } else if !known_disp_ver.is_empty() {
                known_disp_ver
            } else if !legacy_dv_clean.is_empty() {
                legacy_dv_clean.to_string()
            } else if let Some(dv) = tdb_disp_ver.filter(|d| (internal_ver == 0 || tdb_ver_code == Some(internal_ver)) && rutracker::is_valid_display_version(d, internal_ver)) {
                dv
            } else if internal_ver == 0 && has_base_only {
                "1.0.0".to_string()
            } else {
                String::new()
            };
            let game_title = rutracker::clean_title_to_game(&topic_title);
            let dlc_names = rutracker::extract_clean_dlc_names(&files, &best_tid, &game_title, &tdb_dlcs);
            let slots_len = slots.len();
            for sl in slots.iter_mut() {
                if let Some(obj) = sl.as_object_mut() {
                    let stid_raw = obj.get("titleId").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let stid = if stid_raw.is_empty() && slots_len == 1 { best_tid.clone() } else { normalize_tid(&stid_raw) };
                    if obj.get("titleId").and_then(|v| v.as_str()).unwrap_or("").is_empty() && !stid.is_empty() {
                        obj.insert("titleId".into(), json!(stid));
                    }
                    let (sv, sdv, _) = if !stid.is_empty() && stid != best_tid {
                        catalog::lookup_titledb_meta_and_dlcs(&stid)
                    } else {
                        (tdb_ver_code, (!display_ver.is_empty()).then(|| display_ver.clone()), HashMap::new())
                    };
                    let siv = obj.get("internalVersion").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    let eff_iv = if siv > 0 { siv } else if slots_len == 1 && internal_ver > 0 { internal_ver } else { sv.unwrap_or(0) };
                    if siv == 0 && eff_iv > 0 {
                        obj.insert("internalVersion".into(), json!(eff_iv));
                    }
                    let lp_slot_dv = legacy_parsed
                        .as_ref()
                        .and_then(|lp| lp.title_versions.get(&stid).cloned())
                        .unwrap_or_default();
                    let eff_dv = catalog::lookup_known_display_version(&stid, eff_iv)
                        .or_else(|| (slots_len == 1 && !display_ver.is_empty()).then(|| display_ver.clone()))
                        .or_else(|| (!lp_slot_dv.is_empty()).then_some(lp_slot_dv))
                        .or_else(|| sdv.filter(|_| eff_iv == 0 || sv == Some(eff_iv)))
                        .unwrap_or_default();
                    if obj.get("displayVersion").and_then(|v| v.as_str()).unwrap_or("").is_empty() && !eff_dv.is_empty() {
                        obj.insert("displayVersion".into(), json!(eff_dv));
                        obj.insert("version".into(), json!(eff_dv));
                    }
                    if slots_len == 1
                        && obj.get("dlcNames").and_then(|v| v.as_array()).map(|a| a.is_empty()).unwrap_or(true)
                        && !dlc_names.is_empty()
                    {
                        obj.insert("dlcNames".into(), json!(dlc_names));
                    }
                }
            }
            IpcResponse {
                ok: true,
                data: Some(json!({
                    "topicId": tid,
                    "titleId": best_tid,
                    "files": files,
                    "slots": slots,
                    "cloudLinks": [],
                    "posterUrl": legacy_poster,
                    "displayVersion": display_ver,
                    "internalVersion": internal_ver,
                    "dlcNames": dlc_names,
                    "cfChallenge": false,
                    "torrentPath": torrent_path,
                    "fromCache": false,
                    "quickMeta": true,
                })),
                error: None,
            }
        }
        "rutracker_inspect_files" => {
            let tid = s("topicId");
            let ih = s("infoHash");
            let title = s("title");
            let force = a.get("force").and_then(|v| v.as_bool()).unwrap_or(false);
            if !force {
                if let Some(mut cached) = rutracker::get_cached_topic_inspect(&tid) {
                    if let Some(obj) = cached.as_object_mut() {
                        obj.insert("fromCache".into(), json!(true));
                    }
                    return IpcResponse { ok: true, data: Some(cached), error: None };
                }
            }
            let (s_snap, cache_dir, dl_dir) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.settings.clone(), g.paths.cache_dir.clone(), PathBuf::from(&g.settings.ru_tracker_download_folder))
            };
            #[cfg(not(target_os = "windows"))]
            let _ = &dl_dir;
            // Fetch live topic HTML metadata and file list in parallel to halve latency
            let (live_meta_res, files_res) = tokio::join!(
                rutracker::inspect_topic_live(&tid, &s_snap),
                rutracker::fetch_topic_files(&tid, &ih, &s_snap, &cache_dir),
            );
            let live_meta = live_meta_res.unwrap_or_else(|_| json!({}));
            let mut files = Vec::new();
            let mut torrent_path = String::new();
            if let Ok((fl, tp)) = files_res {
                files = fl;
                torrent_path = tp;
            }
            #[cfg(target_os = "windows")]
            if files.is_empty() && !ih.is_empty() {
                if let Ok(sess) = get_or_init_rqbit(&ctrl, dl_dir).await {
                    let magnet = build_rutracker_magnet(&ih, &title);
                    let mut opts = librqbit::AddTorrentOptions::default();
                    opts.list_only = true;
                    if let Ok(Ok(librqbit::AddTorrentResponse::ListOnly(lo))) = tokio::time::timeout(
                        std::time::Duration::from_secs(3),
                        sess.add_torrent(librqbit::AddTorrent::from_url(magnet), Some(opts)),
                    ).await {
                        for fd in lo.info.iter_file_details() {
                            let p_str = fd.filename.to_string();
                            if !p_str.is_empty() {
                                files.push(crate::models::RuTrackerFile {
                                    kind: rutracker::classify_file_kind(&p_str).into(),
                                    title_id: rutracker::extract_title_id(&p_str),
                                    size: fd.len,
                                    path: p_str,
                                });
                            }
                        }
                        if !files.is_empty() {
                            rutracker::save_cached_filetree_json(&cache_dir, &tid, &files);
                        }
                    }
                }
            }
            let offline_topic = rutracker::cached_offline_index().iter().find(|x| x.topic_id == tid);
            let topic_title = if !title.is_empty() {
                title
            } else {
                offline_topic.map(|x| x.title.clone()).unwrap_or_default()
            };
            let mut slots = rutracker::build_game_slots(&topic_title, &files);
            let cloud_links = live_meta.get("cloudLinks").cloned().unwrap_or_else(|| json!([]));
            let live_disp_ver = live_meta
                .get("displayVersion")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            let cf_challenge = live_meta.get("cfChallenge").and_then(|v| v.as_bool()).unwrap_or(false);

            let normalize_tid = |raw: &str| -> String {
                let up = raw.trim().to_ascii_uppercase();
                if up.len() == 16 && (up.starts_with("01") || up.starts_with("04")) {
                    if let Ok(v) = u64::from_str_radix(&up, 16) {
                        return format!("{:016X}", v & 0xFFFF_FFFF_FFFF_E000);
                    }
                }
                up
            };
            let best_tid = files
                .iter()
                .filter(|f| f.kind.eq_ignore_ascii_case("BASE"))
                .find_map(|f| {
                    let t = if !f.title_id.is_empty() { f.title_id.clone() } else { rutracker::extract_title_id(&f.path) };
                    (!t.is_empty()).then(|| normalize_tid(&t))
                })
                .or_else(|| {
                    files.iter().find_map(|f| {
                        let t = if !f.title_id.is_empty() { f.title_id.clone() } else { rutracker::extract_title_id(&f.path) };
                        (!t.is_empty()).then(|| normalize_tid(&t))
                    })
                })
                .or_else(|| {
                    slots.first()
                        .and_then(|sl| sl.get("titleId"))
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(normalize_tid)
                })
                .or_else(|| {
                    let t = rutracker::extract_title_id(&topic_title);
                    (!t.is_empty()).then(|| normalize_tid(&t))
                })
                .or_else(|| offline_topic.map(|x| normalize_tid(&x.title_id)).filter(|s| !s.is_empty()))
                .unwrap_or_default();

            let legacy_parsed = catalog::lookup_legacy_parsed_topic(&cache_dir, &tid);
            let legacy_dv = legacy_parsed.as_ref().map(|x| x.display_version.as_str()).unwrap_or("");
            let poster_url = {
                let live_p = live_meta.get("posterUrl").and_then(|v| v.as_str()).unwrap_or("");
                if !live_p.is_empty() {
                    json!(live_p)
                } else {
                    json!(legacy_parsed.as_ref().map(|x| x.poster_url.as_str()).unwrap_or(""))
                }
            };
            let has_base_only = files.iter().any(|f| f.kind.eq_ignore_ascii_case("BASE"))
                && !files.iter().any(|f| f.kind.eq_ignore_ascii_case("UPDATE"));

            let (tdb_ver_code, tdb_disp_ver, tdb_dlcs) = catalog::lookup_titledb_meta_and_dlcs(&best_tid);
            let tdb_names_arc = catalog::cached_titledb_names();
            let tdb_name_opt = tdb_names_arc.get(&best_tid).map(|x| rutracker::strip_trademarks_and_quotes(&x.0));
            let file_disp_ver = files
                .iter()
                .filter(|f| f.kind.eq_ignore_ascii_case("UPDATE"))
                .map(|f| rutracker::extract_display_version(&f.path))
                .find(|v| rutracker::is_valid_display_version(v, 0))
                .or_else(|| {
                    files
                        .iter()
                        .filter(|f| f.kind.eq_ignore_ascii_case("BASE"))
                        .map(|f| rutracker::extract_display_version(&f.path))
                        .find(|v| rutracker::is_valid_display_version(v, 0))
                })
                .unwrap_or_default();
            let topic_disp_ver = {
                let v = rutracker::extract_display_version(&topic_title);
                if rutracker::is_valid_display_version(&v, 0) { v } else { String::new() }
            };
            let file_int_ver = files
                .iter()
                .filter(|f| f.kind.eq_ignore_ascii_case("UPDATE") || f.kind.eq_ignore_ascii_case("BASE"))
                .filter_map(|f| rutracker::extract_internal_version(&f.path))
                .max();
            let internal_ver = file_int_ver
                .or_else(|| rutracker::extract_internal_version(&topic_title))
                .or_else(|| rutracker::extract_internal_version(live_disp_ver))
                .or(tdb_ver_code)
                .unwrap_or(0);
            let game_title = rutracker::clean_title_to_game(&topic_title);
            let live_disp_clean = if rutracker::is_valid_display_version(live_disp_ver, internal_ver) { live_disp_ver } else { "" };
            let file_disp_clean = if rutracker::is_valid_display_version(&file_disp_ver, internal_ver) { file_disp_ver } else { String::new() };
            let topic_disp_clean = if rutracker::is_valid_display_version(&topic_disp_ver, internal_ver) { topic_disp_ver } else { String::new() };

            let display_ver = if !live_disp_clean.is_empty() {
                live_disp_clean.to_string()
            } else if !topic_disp_clean.is_empty() {
                topic_disp_clean
            } else if !file_disp_clean.is_empty() {
                file_disp_clean
            } else if let Some(known) = catalog::lookup_known_display_version(&best_tid, internal_ver) {
                known
            } else if let Some(online) = rutracker::resolve_display_version_online(
                &best_tid,
                &game_title,
                tdb_name_opt.as_deref(),
                internal_ver,
            ).await {
                online
            } else if !legacy_dv.is_empty() && rutracker::is_valid_display_version(legacy_dv, internal_ver) && (internal_ver == 0 || cf_challenge) {
                legacy_dv.to_string()
            } else if let Some(dv) = tdb_disp_ver.filter(|d| (internal_ver == 0 || tdb_ver_code == Some(internal_ver)) && rutracker::is_valid_display_version(d, internal_ver)) {
                dv
            } else if internal_ver == 0 && has_base_only {
                "1.0.0".to_string()
            } else {
                String::new()
            };

            if !best_tid.is_empty() && internal_ver > 0 && !display_ver.is_empty() {
                catalog::record_known_display_version(Some(&cache_dir), &best_tid, internal_ver, &display_ver);
            }

            let dlc_names = rutracker::extract_clean_dlc_names(&files, &best_tid, &game_title, &tdb_dlcs);
            let slots_len = slots.len();
            let mut online_slot_lookups = 0usize;
            for sl in slots.iter_mut() {
                if let Some(obj) = sl.as_object_mut() {
                    let stid_raw = obj.get("titleId").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let stid = if stid_raw.is_empty() && slots_len == 1 {
                        best_tid.clone()
                    } else {
                        normalize_tid(&stid_raw)
                    };
                    if obj.get("titleId").and_then(|v| v.as_str()).unwrap_or("").is_empty() && !stid.is_empty() {
                        obj.insert("titleId".into(), json!(stid));
                    }
                    let (sv, sdv, _) = if !stid.is_empty() && stid != best_tid {
                        catalog::lookup_titledb_meta_and_dlcs(&stid)
                    } else {
                        (tdb_ver_code, (!display_ver.is_empty()).then(|| display_ver.clone()), HashMap::new())
                    };
                    let siv = obj.get("internalVersion").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    let eff_iv = if siv > 0 {
                        siv
                    } else if slots_len == 1 && internal_ver > 0 {
                        internal_ver
                    } else {
                        sv.unwrap_or(0)
                    };
                    if siv == 0 && eff_iv > 0 {
                        obj.insert("internalVersion".into(), json!(eff_iv));
                    }
                    let lp_slot_dv = legacy_parsed
                        .as_ref()
                        .and_then(|lp| lp.title_versions.get(&stid).cloned())
                        .unwrap_or_default();
                    let mut eff_dv = if slots_len == 1 && !display_ver.is_empty() {
                        display_ver.clone()
                    } else {
                        catalog::lookup_known_display_version(&stid, eff_iv)
                            .or_else(|| (!lp_slot_dv.is_empty()).then_some(lp_slot_dv))
                            .or_else(|| sdv.filter(|_| eff_iv == 0 || sv == Some(eff_iv)))
                            .unwrap_or_default()
                    };
                    if slots_len > 1 && eff_dv.is_empty() && !stid.is_empty() && online_slot_lookups < 6 {
                        online_slot_lookups += 1;
                        let s_title = obj.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let s_tdb_name = tdb_names_arc.get(&stid).map(|x| rutracker::strip_trademarks_and_quotes(&x.0));
                        if let Some(found) = rutracker::resolve_display_version_online(
                            &stid,
                            &s_title,
                            s_tdb_name.as_deref(),
                            eff_iv,
                        ).await {
                            if eff_iv > 0 {
                                catalog::record_known_display_version(Some(&cache_dir), &stid, eff_iv, &found);
                            }
                            eff_dv = found;
                        }
                    }
                    if obj.get("displayVersion").and_then(|v| v.as_str()).unwrap_or("").is_empty() && !eff_dv.is_empty() {
                        obj.insert("displayVersion".into(), json!(eff_dv));
                        obj.insert("version".into(), json!(eff_dv));
                    }
                    if slots_len == 1
                        && obj.get("dlcNames").and_then(|v| v.as_array()).map(|a| a.is_empty()).unwrap_or(true)
                        && !dlc_names.is_empty()
                    {
                        obj.insert("dlcNames".into(), json!(dlc_names));
                    }
                }
            }

            let payload = json!({
                "topicId": tid,
                "titleId": best_tid,
                "files": files,
                "slots": slots,
                "cloudLinks": cloud_links,
                "posterUrl": poster_url,
                "displayVersion": display_ver,
                "internalVersion": internal_ver,
                "dlcNames": dlc_names,
                "cfChallenge": cf_challenge,
                "torrentPath": torrent_path,
                "fromCache": false,
            });
            rutracker::put_cached_topic_inspect(&tid, payload.clone());

            IpcResponse {
                ok: true,
                data: Some(payload),
                error: None,
            }
        }
        "rutracker_inspect_topic" => {
            handle_rutracker_inspect_topic(&ctrl, &s("topicId")).await
        }
        "rutracker_import_torrent" => {
            let fp = PathBuf::from(s("path"));
            match tokio::task::spawn_blocking(move || rutracker::parse_torrent_file(&fp)).await {
                Ok(Ok(v)) => IpcResponse { ok: true, data: Some(v), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "rutracker_download" => {
            let info_hash = s("infoHash");
            let title = s("title");
            let cloud_url = s("cloudUrl");
            let auto_build = a.get("autoBuild").and_then(|v| v.as_bool()).unwrap_or(false);
            let del_src_override = a.get("deleteSource").and_then(|v| v.as_bool());
            let target_fmt = s("targetFormat");
            let slots_json = a.get("slots").map(|v| v.to_string()).unwrap_or_default();
            let file_slot_map: std::collections::HashMap<String, usize> = a.get("fileSlotMap")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            let cloud_paths: Vec<String> = a.get("cloudPaths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }).unwrap_or_default();
            let local_paths: Vec<String> = a.get("localPaths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }).unwrap_or_default();
            let only_files: Option<Vec<usize>> = a.get("onlyFiles").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_u64().map(|n| n as usize)).collect()
            });
            let (dl_dir, max_conc_dl, auto_seed, default_del_src, seed_state_path, settings_snap) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (
                    PathBuf::from(&g.settings.ru_tracker_download_folder),
                    g.settings.ru_tracker_max_concurrent_downloads.clamp(1, 16) as usize,
                    g.settings.ru_tracker_auto_seed,
                    g.settings.ru_tracker_delete_source_on_success,
                    g.paths.local_dir.join("rutracker_seeding_state.json"),
                    g.settings.clone(),
                )
            };
            let del_src = del_src_override.unwrap_or(default_del_src);
            #[cfg(not(target_os = "windows"))]
            let _ = &seed_state_path;
            let topic_dir = if cloud_url.is_empty() && (!title.is_empty() || !info_hash.is_empty()) {
                dl_dir.join(sanitize_folder_name(&title, &info_hash))
            } else {
                dl_dir.clone()
            };
            let _ = std::fs::create_dir_all(&topic_dir);
            let active_dl = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner())
                .transfers.iter().filter(|t| t.stage == "downloading" || t.stage == "metadata").count();
            let start_paused = active_dl >= max_conc_dl;

            if !cloud_url.is_empty() {
                if let Err(e) = catalog::validate_safe_https_url(&cloud_url) {
                    return IpcResponse { ok: false, data: None, error: Some(format!("Blocked unsafe cloud URL: {e}")) };
                }
                let tr_id = format!("cl_{}_{}", Utc::now().timestamp_millis(), rand::random::<u16>());
                let client = match rutracker::build_rt_client(&settings_snap) {
                    Ok(c) => c,
                    Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                };
                let is_mega = rutracker::is_mega_url(&cloud_url);
                let mega_info = if is_mega {
                    match rutracker::parse_mega_file_url(&cloud_url) {
                        Some((mid, mkey)) => match rutracker::resolve_mega_download(&client, &mid, &mkey).await {
                            Ok(mi) => Some(mi),
                            Err(e) => return IpcResponse { ok: false, data: None, error: Some(format!("Mega resolve failed: {e}")) },
                        },
                        None => return IpcResponse { ok: false, data: None, error: Some("Invalid Mega URL".into()) },
                    }
                } else { None };
                let direct = if mega_info.is_some() {
                    String::new()
                } else {
                    match rutracker::resolve_cloud_direct_url(&client, &cloud_url).await {
                        Ok(d) => d,
                        Err(e) => return IpcResponse { ok: false, data: None, error: Some(format!("Cloud link resolve failed: {e}")) },
                    }
                };
                let raw_fname = if let Some(ref mi) = mega_info {
                    mi.filename.clone()
                } else {
                    direct.split('/').last().unwrap_or("download.bin").split('?').next().unwrap_or("download.bin").to_string()
                };
                let fname = sanitize_download_filename(&raw_fname);
                let dl_dir_c = dl_dir.clone();
                {
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    g.transfers.push(RuTrackerTransfer {
                        id: tr_id.clone(),
                        title: if title.is_empty() { fname.clone() } else { title.clone() },
                        stage: "downloading".into(),
                        delete_source: del_src,
                        save_dir: dl_dir.to_string_lossy().to_string(),
                        is_cloud: true,
                        auto_build,
                        target_format: target_fmt.clone(),
                        slots_json: slots_json.clone(),
                        file_slot_map: file_slot_map.clone(),
                        ..Default::default()
                    });
                }
                ctrl.emit_transfers();
                let bg = ctrl.clone();
                let tr_id_c = tr_id.clone();
                let tgt_c = target_fmt.clone();
                let slots_c = slots_json.clone();
                let fmap_c = file_slot_map.clone();
                tokio::spawn(async move {
                    let res = async {
                        if let Some(mi) = mega_info {
                            let dest = dl_dir_c.join(&fname);
                            let part = dl_dir_c.join(format!("{fname}.part"));
                            if let Err(e) = rutracker::download_mega_stream_to_file(&client, &mi, &part).await {
                                let _ = std::fs::remove_file(&part);
                                return Err(e);
                            }
                            atomic_rename_temp_file(&part, &dest)?;
                            return Ok::<PathBuf, anyhow::Error>(dest);
                        }
                        let resp = client.get(&direct).send().await?.error_for_status()?;
                        let content_type = resp
                            .headers()
                            .get(reqwest::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                            .to_string();
                        let cd_name = resp
                            .headers()
                            .get(reqwest::header::CONTENT_DISPOSITION)
                            .and_then(|v| v.to_str().ok())
                            .and_then(rutracker::filename_from_content_disposition);
                        if rutracker::looks_like_html_error_page(&content_type, &[]) {
                            return Err(anyhow::anyhow!("Cloud host returned HTML page instead of binary file"));
                        }
                        let eff_fname = sanitize_download_filename(cd_name.as_deref().unwrap_or(&fname));
                        let dest = dl_dir_c.join(&eff_fname);
                        let part = dl_dir_c.join(format!("{eff_fname}.part"));
                        let total = resp.content_length().unwrap_or(0);
                        let mut file = std::fs::File::create(&part)?;
                        let mut got = 0u64;
                        let t0 = std::time::Instant::now();
                        use futures_util::StreamExt;
                        let mut stream = resp.bytes_stream();
                        let mut checked_first = false;
                        while let Some(chunk) = stream.next().await {
                            let bytes = match chunk {
                                Ok(b) => b,
                                Err(e) => {
                                    drop(file);
                                    let _ = std::fs::remove_file(&part);
                                    return Err(e.into());
                                }
                            };
                            if !checked_first && !bytes.is_empty() {
                                checked_first = true;
                                if rutracker::looks_like_html_error_page(&content_type, &bytes) {
                                    drop(file);
                                    let _ = std::fs::remove_file(&part);
                                    return Err(anyhow::anyhow!("Cloud host returned HTML error/challenge page"));
                                }
                            }
                            if let Err(e) = file.write_all(&bytes) {
                                drop(file);
                                let _ = std::fs::remove_file(&part);
                                return Err(e.into());
                            }
                            got += bytes.len() as u64;
                            let elapsed = t0.elapsed().as_secs_f64().max(0.2);
                            let spd = (got as f64 / elapsed) as u64;
                            if let Ok(mut g) = bg.inner.lock() {
                                if let Some(tr) = g.transfers.iter_mut().find(|x| x.id == tr_id_c) {
                                    tr.downloaded = got;
                                    tr.total = total;
                                    tr.down_bps = spd;
                                    tr.progress = if total > 0 { ((got as f64 / total as f64) * 100.0) as f32 } else { 0.0 };
                                }
                            }
                        }
                        file.flush()?;
                        drop(file);
                        atomic_rename_temp_file(&part, &dest)?;
                        Ok::<PathBuf, anyhow::Error>(dest)
                    }.await;
                    match res {
                        Ok(saved) => {
                            if let Ok(mut g) = bg.inner.lock() {
                                if let Some(tr) = g.transfers.iter_mut().find(|x| x.id == tr_id_c) {
                                    tr.stage = "completed".into();
                                    tr.progress = 100.0;
                                    tr.down_bps = 0;
                                }
                            }
                            bg.emit_transfers();
                            if auto_build {
                                let saved_s = saved.to_string_lossy().to_string();
                                bg.spawn_auto_build_job_ext(String::new(), tgt_c.clone(), del_src_override, vec![saved_s], Vec::new(), slots_c.clone(), fmap_c.clone()).await;
                            }
                            bg.toast("ok", &saved.to_string_lossy());
                        }
                        Err(e) => {
                            if let Ok(mut g) = bg.inner.lock() {
                                if let Some(tr) = g.transfers.iter_mut().find(|x| x.id == tr_id_c) {
                                    tr.stage = "failed".into();
                                    tr.error = e.to_string();
                                }
                            }
                            bg.emit_transfers();
                        }
                    }
                });
                return IpcResponse { ok: true, data: Some(json!({ "mode": "cloud", "id": tr_id, "target": dl_dir })), error: None };
            }

            #[cfg(target_os = "windows")]
            {
                let torrent_path = s("torrentPath");
                let sess = match get_or_init_rqbit(&ctrl, dl_dir.clone()).await {
                    Ok(s) => s,
                    Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                };
                let add_req = if !torrent_path.is_empty() && Path::new(&torrent_path).is_file() {
                    match librqbit::AddTorrent::from_local_filename(&torrent_path) {
                        Ok(req) => req,
                        Err(e) => {
                            return IpcResponse { ok: false, data: None, error: Some(format!("Failed to load .torrent: {e}")) };
                        }
                    }
                } else if !info_hash.is_empty() {
                    let magnet = build_rutracker_magnet(&info_hash, &title);
                    librqbit::AddTorrent::from_url(magnet)
                } else {
                    return IpcResponse { ok: false, data: None, error: Some("Missing infoHash or torrentPath".into()) };
                };
                let mut opts = librqbit::AddTorrentOptions::default();
                opts.output_folder = Some(topic_dir.to_string_lossy().to_string());
                opts.only_files = only_files;
                opts.paused = start_paused;
                match sess.add_torrent(add_req, Some(opts)).await {
                    Ok(resp) => {
                        if let Some(h) = resp.into_handle() {
                            let id = format!("tr_{}", h.id());
                            let name = h.name().unwrap_or_else(|| title.clone());
                            let ih = h.info_hash().as_string();
                            {
                                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                                g.rqbit_handles.insert(id.clone(), h);
                                g.transfers.push(RuTrackerTransfer {
                                    id: id.clone(),
                                    info_hash: ih.clone(),
                                    title: name.clone(),
                                    stage: if start_paused { "paused".into() } else { "metadata".into() },
                                    paused: start_paused,
                                    delete_source: del_src && !auto_seed,
                                    save_dir: topic_dir.to_string_lossy().to_string(),
                                    auto_build,
                                    target_format: target_fmt.clone(),
                                    cloud_paths: cloud_paths.clone(),
                                    local_paths: local_paths.clone(),
                                    slots_json: slots_json.clone(),
                                    file_slot_map: file_slot_map.clone(),
                                    ..Default::default()
                                });
                            }
                            if auto_seed {
                                let mut recs = rutracker::load_seeding_state(&seed_state_path);
                                if !recs.iter().any(|r| r.info_hash.eq_ignore_ascii_case(&ih)) {
                                    recs.push(crate::models::PersistedSeedingRecord {
                                        info_hash: ih,
                                        display_title: name.clone(),
                                        content_dir: topic_dir.to_string_lossy().to_string(),
                                        torrent_file_path: torrent_path,
                                        added_at: chrono::Utc::now().to_rfc3339(),
                                        is_paused: start_paused,
                                        ..Default::default()
                                    });
                                    let _ = rutracker::save_seeding_state(&seed_state_path, &recs);
                                }
                            }
                            ctrl.emit_transfers();
                            return IpcResponse { ok: true, data: Some(json!({ "mode": "torrent", "id": id, "name": name, "queued": start_paused })), error: None };
                        }
                        return IpcResponse { ok: true, data: Some(json!({ "mode": "torrent", "name": title })), error: None };
                    }
                    Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                // Android bridge dispatches torrent directly into Kotlin AndroidTorrentEngine (libtorrent4j)
                let torrent_path = s("torrentPath");
                let id = format!("atr_{}_{}", Utc::now().timestamp_millis(), rand::random::<u16>());
                let magnet = build_rutracker_magnet(&info_hash, &title);
                {
                    let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    g.transfers.push(RuTrackerTransfer {
                        id: id.clone(),
                        info_hash: info_hash.clone(),
                        title: title.clone(),
                        stage: if start_paused { "paused".into() } else { "metadata".into() },
                        paused: start_paused,
                        delete_source: del_src && !auto_seed,
                        save_dir: topic_dir.to_string_lossy().to_string(),
                        auto_build,
                        target_format: target_fmt.clone(),
                        cloud_paths,
                        local_paths,
                        slots_json,
                        file_slot_map,
                        ..Default::default()
                    });
                }
                ctrl.emit_transfers();
                ctrl.host.emit_event(UserEvent::EvalJs(json!({
                    "action": "torrentAdd",
                    "id": id,
                    "magnet": magnet,
                    "torrentPath": torrent_path,
                    "infoHash": info_hash,
                    "title": title,
                    "saveDir": topic_dir.to_string_lossy(),
                    "onlyFiles": only_files,
                    "startPaused": start_paused,
                    "autoSeed": auto_seed
                }).to_string()));
                return IpcResponse { ok: true, data: Some(json!({ "mode": "android_torrent", "id": id })), error: None };
            }
        }
        "rutracker_queue_action" => {
            let act = s("action");
            let id = s("id");
            #[cfg(target_os = "windows")]
            {
                let (sess_opt, handles): (Option<Arc<librqbit::Session>>, Vec<(String, Arc<librqbit::ManagedTorrent>)>) = {
                    let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    let hs = match act.as_str() {
                        "pause_all" | "resume_all" => g.rqbit_handles.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
                        _ => g.rqbit_handles.get(&id).map(|h| vec![(id.clone(), h.clone())]).unwrap_or_default(),
                    };
                    (g.rqbit_session.clone(), hs)
                };
                if let Some(sess) = sess_opt {
                    match act.as_str() {
                        "pause" | "pause_all" => {
                            for (_, h) in handles { let _ = sess.pause(&h).await; }
                        }
                        "resume" | "resume_all" => {
                            for (_, h) in handles { let _ = sess.unpause(&h).await; }
                        }
                        "reannounce" => {
                            // Real tracker + DHT reannounce cycle via librqbit
                            for (_, h) in handles {
                                if let Some(dht) = sess.get_dht() {
                                    let _ = dht.get_peers(h.info_hash(), sess.announce_port());
                                }
                                let was_paused = h.is_paused();
                                let _ = sess.pause(&h).await;
                                tokio::time::sleep(std::time::Duration::from_millis(120)).await;
                                if !was_paused {
                                    let _ = sess.unpause(&h).await;
                                }
                            }
                        }
                        "remove" => {
                            for (tid, h) in handles {
                                let ih = h.info_hash().as_string();
                                let _ = sess.delete(librqbit::api::TorrentIdOrHash::Id(h.id()), false).await;
                                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                                g.rqbit_handles.remove(&tid);
                                g.transfers.retain(|t| t.id != tid);
                                let sp = g.paths.local_dir.join("rutracker_seeding_state.json");
                                let mut recs = rutracker::load_seeding_state(&sp);
                                recs.retain(|r| !r.info_hash.eq_ignore_ascii_case(&ih));
                                let _ = rutracker::save_seeding_state(&sp, &recs);
                            }
                        }
                        _ => {}
                    }
                }
            }
            {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                match act.as_str() {
                    "clear_done" => g.transfers.retain(|t| t.stage != "completed" && t.stage != "failed"),
                    "remove" => {
                        #[cfg(not(target_os = "windows"))]
                        ctrl.host.emit_event(UserEvent::EvalJs(json!({ "action": "torrentAction", "cmd": "remove", "id": id }).to_string()));
                        g.transfers.retain(|t| t.id != id);
                    }
                    "toggle_del_src" => {
                        if let Some(t) = g.transfers.iter_mut().find(|x| x.id == id) {
                            t.delete_source = !t.delete_source;
                        }
                    }
                    "open_folder" => {
                        if let Some(dir) = g.transfers.iter().find(|x| x.id == id).map(|t| t.save_dir.clone()) {
                            ctrl.host.show_in_folder(dir);
                        }
                    }
                    "pause" | "pause_all" | "resume" | "resume_all" => {
                        #[cfg(not(target_os = "windows"))]
                        ctrl.host.emit_event(UserEvent::EvalJs(json!({ "action": "torrentAction", "cmd": act, "id": id }).to_string()));
                    }
                    "reannounce" => {
                        #[cfg(not(target_os = "windows"))]
                        ctrl.host.emit_event(UserEvent::EvalJs(json!({ "action": "torrentAction", "cmd": "reannounce", "id": id }).to_string()));
                        ctrl.toast("info", "Tracker reannounce completed");
                    }
                    _ => {}
                }
            }
            ctrl.emit_transfers();
            IpcResponse { ok: true, data: None, error: None }
        }
        "rt_move_queue" => {
            let id = s("id");
            let dir = {
                let d = s("direction");
                if d.is_empty() { s("dir") } else { d }
            };
            let delta: i32 = if let Some(n) = a.get("delta").and_then(|v| v.as_i64()) {
                n as i32
            } else if dir.eq_ignore_ascii_case("up") {
                -1
            } else if dir.eq_ignore_ascii_case("down") {
                1
            } else {
                return IpcResponse { ok: false, data: None, error: Some("Invalid direction (expected up or down)".into()) };
            };
            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            let Some(idx) = g.transfers.iter().position(|t| t.id == id) else {
                return IpcResponse { ok: false, data: None, error: Some("Transfer not found".into()) };
            };
            let target_idx = (idx as i32 + delta).clamp(0, g.transfers.len().saturating_sub(1) as i32) as usize;
            let moved = target_idx != idx;
            if moved {
                let item = g.transfers.remove(idx);
                g.transfers.insert(target_idx, item);
            }
            drop(g);
            ctrl.emit_transfers();
            IpcResponse { ok: true, data: Some(json!({ "id": id, "moved": moved, "index": target_idx })), error: None }
        }
        "rt_keep_all_seeding" => {
            let (count, ps_seed, st_seed, sp_seed, recs_seed) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.settings.ru_tracker_auto_seed = true;
                let ps_s = g.paths.clone();
                let st_s = g.settings.clone();
                let sp = g.paths.local_dir.join("rutracker_seeding_state.json");
                let mut recs = rutracker::load_seeding_state(&sp);
                let mut updated = 0usize;
                for t in &mut g.transfers {
                    t.delete_source = false;
                    updated += 1;
                    if !t.info_hash.is_empty() && !t.is_cloud && !recs.iter().any(|r| r.info_hash.eq_ignore_ascii_case(&t.info_hash)) {
                        recs.push(crate::models::PersistedSeedingRecord {
                            info_hash: t.info_hash.clone(),
                            display_title: t.title.clone(),
                            content_dir: t.save_dir.clone(),
                            added_at: chrono::Utc::now().to_rfc3339(),
                            total_size_bytes: t.total,
                            total_uploaded_bytes: t.uploaded,
                            is_paused: t.paused,
                            ..Default::default()
                        });
                    }
                }
                (updated, ps_s, st_s, sp, recs)
            };
            let _ = tokio::task::spawn_blocking(move || {
                let _ = storage::save_settings(&ps_seed, &st_seed);
                let _ = rutracker::save_seeding_state(&sp_seed, &recs_seed);
            }).await;
            ctrl.emit_transfers();
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!({ "count": count, "autoSeed": true })), error: None }
        }
        "rt_auto_split_slots" => {
            let topic_title = s("topicTitle");
            let files: Vec<crate::models::RuTrackerFile> = a.get("files")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            let slots = rutracker::auto_split_game_slots(&topic_title, &files);
            IpcResponse { ok: true, data: Some(json!({ "slots": slots })), error: None }
        }
        "resolve_cloud" => {
            let u = s("url");
            if let Err(e) = catalog::validate_safe_https_url(&u) {
                return IpcResponse { ok: false, data: None, error: Some(e.to_string()) };
            }
            let client = match catalog::build_safe_https_client(std::time::Duration::from_secs(15)) {
                Ok(c) => c,
                Err(e) => return IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            };
            match rutracker::resolve_cloud_direct_url(&client, &u).await {
                Ok(direct) => IpcResponse { ok: true, data: Some(json!({ "directUrl": direct })), error: None },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "inspect_romfs" | "inspect_container_virtual_files" => {
            let fp = PathBuf::from(s("path"));
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            match tokio::task::spawn_blocking(move || inspect_virtual_tree(&fp, &settings_snap)).await {
                Ok(Ok(v)) => IpcResponse { ok: true, data: Some(v), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "inspect_file_preview" => {
            let fp = PathBuf::from(s("path"));
            let entry = s("entry");
            let inner_path = s("innerPath");
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            match tokio::task::spawn_blocking(move || read_virtual_file_preview(&fp, &entry, &inner_path, &settings_snap)).await {
                Ok(Ok(v)) => IpcResponse { ok: true, data: Some(v), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "extract_virtual_file" => {
            let fp = PathBuf::from(s("path"));
            let entry = s("entry");
            let inner_path = s("innerPath");
            let dest_dir = PathBuf::from(s("destDir"));
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            match tokio::task::spawn_blocking(move || extract_virtual_entry(&fp, &entry, &inner_path, &dest_dir, &settings_snap)).await {
                Ok(Ok(saved)) => IpcResponse { ok: true, data: Some(json!({ "saved": saved })), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "extract_filtered_virtual_files" => {
            let fp = PathBuf::from(s("path"));
            let dest_dir = PathBuf::from(s("destDir"));
            let section_filter = s("section");
            let query_filter = s("query");
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            if dest_dir.as_os_str().is_empty() {
                return IpcResponse { ok: false, data: None, error: Some("Missing destDir".into()) };
            }
            match tokio::task::spawn_blocking(move || extract_filtered_virtual_entries(&fp, &dest_dir, &section_filter, &query_filter, &settings_snap)).await {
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
            let icon_p = s("iconPath");
            let badge_txt = s("badgeText");
            let badge_pos = {
                let p = s("badgePos");
                if p.trim().is_empty() { "bottom_right".to_string() } else { p.trim().to_string() }
            };
            let badges_csv = if let Some(arr) = a.get("badges").and_then(|v| v.as_array()) {
                arr.iter().filter_map(|v| v.as_str()).map(|x| x.trim()).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(",")
            } else {
                let b = s("badges");
                if b.is_empty() { s("badgePreset") } else { b }
            };
            let mod_name_romfs = {
                let v = s("modNameRomFs");
                if v.is_empty() { s("mod_name_romfs") } else { v }
            };
            let mod_name_exefs = {
                let v = s("modNameExeFs");
                if v.is_empty() { s("mod_name_exefs") } else { v }
            };
            let effective_badge_preset = if !badges_csv.trim().is_empty() {
                badges_csv.trim().to_string()
            } else if !badge_txt.trim().is_empty() {
                badge_pos.clone()
            } else {
                String::new()
            };
            let audio_p = s("bannerAudioPath");
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            let icons_dir_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.icons_dir.clone();
            let eff_bp_ret = effective_badge_preset.clone();
            let has_icon_change = !s("iconPath").is_empty() || !eff_bp_ret.trim().is_empty() || !s("badgeText").trim().is_empty();
            let m_romfs_ret = mod_name_romfs.clone();
            let m_exefs_ret = mod_name_exefs.clone();
            let in_p_s = in_p.to_string_lossy().to_string();
            let out_p_s = out_p.to_string_lossy().to_string();
            let en_ret = en.clone();
            let ru_ret = ru.clone();
            let pub_ret = pub_s.clone();
            let req = ControlPatchReq {
                in_p,
                out_p: out_p.clone(),
                en,
                ru,
                pub_s,
                icon_p,
                badge_txt,
                badge_pos,
                effective_badge_preset,
                mod_name_romfs,
                mod_name_exefs,
                audio_p,
            };
            match execute_control_patch(req, settings_snap.clone()).await {
                Ok(()) => {
                    let new_meta = std::fs::metadata(&out_p_s).ok();
                    let new_size = new_meta.as_ref().map(|m| m.len());
                    let new_mtime = new_meta
                        .as_ref()
                        .and_then(|m| m.modified().ok())
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs());
                    let refreshed_icon_url = if has_icon_change {
                        let out_pb = PathBuf::from(&out_p_s);
                        tokio::task::spawn_blocking(move || {
                            let ext = out_pb.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                            if matches!(ext.as_str(), "cxi" | "3ds" | "cci" | "cia" | "zcci" | "zcxi" | "zcia") {
                                inspect_3ds_file(&out_pb).ok().and_then(|i| i.icon_png).map(|b| catalog::save_icon_cached(&icons_dir_snap, &b, "png"))
                            } else {
                                let keys = task_svc::resolve_switch_keys(&settings_snap, false);
                                read_control_metadata_from_container(&out_pb, &keys).ok().and_then(|(_, _, ic)| ic).map(|b| catalog::save_icon_cached(&icons_dir_snap, &b, "jpg"))
                            }
                        }).await.ok().flatten()
                    } else {
                        None
                    };
                    let (st_save, cat_save) = {
                        let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        let mut changed_cat = false;
                        let mut matched_tid = String::new();
                        for item in &mut g.catalog {
                            if item.path.eq_ignore_ascii_case(&in_p_s) || item.path.eq_ignore_ascii_case(&out_p_s) {
                                if !en_ret.trim().is_empty() { item.title_en = en_ret.trim().to_string(); }
                                if !ru_ret.trim().is_empty() { item.title_ru = ru_ret.trim().to_string(); item.has_rus = true; }
                                if !pub_ret.trim().is_empty() { item.publisher = pub_ret.trim().to_string(); }
                                if let Some(sz) = new_size { item.size = sz; }
                                if let Some(mt) = new_mtime { item.mtime_secs = mt; }
                                if let Some(ref iu) = refreshed_icon_url { item.icon_url = iu.clone(); }
                                matched_tid = item.title_id.clone();
                                changed_cat = true;
                            }
                        }
                        let st_save = if !en_ret.trim().is_empty() || !ru_ret.trim().is_empty() {
                            let ov = CustomTitleOverride {
                                title_en: en_ret.trim().to_string(),
                                title_ru: ru_ret.trim().to_string(),
                            };
                            if !out_p_s.is_empty() { g.settings.custom_title_overrides.insert(out_p_s.clone(), ov.clone()); }
                            if !in_p_s.is_empty() { g.settings.custom_title_overrides.insert(in_p_s.clone(), ov.clone()); }
                            if !matched_tid.is_empty() { g.settings.custom_title_overrides.insert(matched_tid, ov); }
                            Some((g.paths.clone(), g.settings.clone()))
                        } else {
                            None
                        };
                        let cat_save = if changed_cat {
                            Some((g.paths.cache_dir.clone(), g.catalog.clone()))
                        } else {
                            None
                        };
                        (st_save, cat_save)
                    };
                    if st_save.is_some() || cat_save.is_some() {
                        let _ = tokio::task::spawn_blocking(move || {
                            if let Some((ps, st)) = st_save { let _ = storage::save_settings(&ps, &st); }
                            if let Some((cd, cat)) = cat_save { let _ = catalog::save_catalog_cache(&cd, &cat); }
                        }).await;
                    }
                    ctrl.push_state();
                    IpcResponse {
                        ok: true,
                        data: Some(json!({
                            "badges": eff_bp_ret,
                            "modNameRomFs": m_romfs_ret,
                            "modNameExeFs": m_exefs_ret
                        })),
                        error: None,
                    }
                }
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "audit_library" => {
            let custom_folder = s("folder").trim().to_string();
            let (folders, settings_snap) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.settings.catalog_folders.clone(), g.settings.clone())
            };
            let findings = tokio::task::spawn_blocking(move || {
                let keys_sw = task_svc::resolve_switch_keys(&settings_snap, false);
                let keys_3ds = task_svc::resolve_3ds_keys(&settings_snap);
                let sw_opt = keys_sw.is_valid().then_some(&keys_sw);
                let ds_opt = keys_3ds.is_valid().then_some(&keys_3ds);
                if !custom_folder.is_empty() {
                    auditor::audit_library_folder(Path::new(&custom_folder), sw_opt, ds_opt)
                } else {
                    auditor::audit_folders_with_keys(&folders, sw_opt, ds_opt)
                }
            }).await.unwrap_or_default();
            ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).audit_findings = findings.clone();
            ctrl.push_state();
            IpcResponse { ok: true, data: Some(json!(findings)), error: None }
        }
        "quick_trim_and_decrypt" => {
            let requested_paths: Vec<String> = a.get("paths").and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            let (findings_snap, settings_snap) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.audit_findings.clone(), g.settings.clone())
            };
            let res = tokio::task::spawn_blocking(move || {
                let ks = task_svc::resolve_3ds_keys(&settings_snap);
                let ks_opt = ks.is_valid().then_some(&ks);
                let filter: std::collections::HashSet<String> =
                    requested_paths.iter().map(|p| p.to_ascii_lowercase()).collect();
                let selected: Vec<AuditFinding> = if filter.is_empty() {
                    findings_snap
                } else {
                    findings_snap
                        .into_iter()
                        .filter(|f| filter.contains(&f.path.to_ascii_lowercase()))
                        .collect()
                };
                auditor::quick_trim_and_decrypt(&selected, ks_opt)
            }).await;
            match res {
                Ok(Ok(v)) => IpcResponse { ok: true, data: Some(v), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "enqueue_audit_fixes" => {
            let paths: Vec<String> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }).unwrap_or_default();
            let count = paths.len();
            let def_3ds = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.default_format3ds.clone();
            let (p_3ds, p_sw): (Vec<String>, Vec<String>) = paths.into_iter().partition(|p| is_3ds_ext(p));
            if !p_sw.is_empty() {
                ctrl.add_paths_as_tasks(p_sw, "convert", "nsz", Some("switch"));
            }
            if !p_3ds.is_empty() {
                ctrl.add_paths_as_tasks(p_3ds, "convert", &def_3ds, Some("3ds"));
            }
            IpcResponse { ok: true, data: Some(json!({ "added": count })), error: None }
        }
        "delete_superseded_patches" => {
            let paths: Vec<String> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }).unwrap_or_default();
            let (folders, settings_snap) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.settings.catalog_folders.clone(), g.settings.clone())
            };
            let folders_re = folders.clone();
            match tokio::task::spawn_blocking(move || {
                let res = auditor::delete_superseded_patches(&paths, &folders)?;
                let keys_sw = task_svc::resolve_switch_keys(&settings_snap, false);
                let keys_3ds = task_svc::resolve_3ds_keys(&settings_snap);
                let sw_opt = keys_sw.is_valid().then_some(&keys_sw);
                let ds_opt = keys_3ds.is_valid().then_some(&keys_3ds);
                let findings = auditor::audit_folders_with_keys(&folders_re, sw_opt, ds_opt);
                Ok::<_, anyhow::Error>((res, findings))
            }).await {
                Ok(Ok(((deleted, freed, errors), findings))) => {
                    ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).audit_findings = findings.clone();
                    ctrl.push_state();
                    IpcResponse { ok: true, data: Some(json!({ "deleted": deleted, "freedBytes": freed, "errors": errors, "findings": findings })), error: None }
                }
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }
        "export_audit_report" => {
            let out = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.downloads_dir.join("storm_audit_report.txt");
            let findings = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).audit_findings.clone();
            let mut txt = String::from("STORM SWITCH BOX - Audit Report\n\n");
            for f in &findings {
                txt.push_str(&format!("[{}] {} ({} B, est. save {} B) - {}\n", f.category, f.path, f.size, f.est_savings, f.detail));
            }
            let _ = std::fs::create_dir_all(out.parent().unwrap_or(Path::new(".")));
            if let Err(e) = storage::atomic_write_bytes(&out, txt.as_bytes()) {
                return IpcResponse { ok: false, data: None, error: Some(e.to_string()) };
            }
            IpcResponse { ok: true, data: Some(json!({ "path": out })), error: None }
        }

        "build_multicart" | "build_multi_cart" => {
            let inputs: Vec<PathBuf> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(PathBuf::from)).collect()
            }).unwrap_or_default();
            let out_p = PathBuf::from(s("outputPath"));
            let req_fmt = s("format").trim().to_ascii_lowercase();
            let wants_xcz = req_fmt == "xcz"
                || (req_fmt.is_empty() && out_p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("xcz")).unwrap_or(false));
            let settings_snap = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
            match tokio::task::spawn_blocking(move || {
                let final_out = if wants_xcz {
                    if out_p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("xcz")).unwrap_or(false) {
                        out_p.clone()
                    } else {
                        out_p.with_extension("xcz")
                    }
                } else {
                    out_p.clone()
                };
                let keys = task_svc::resolve_switch_keys(&settings_snap, false);
                let entry_count = inputs.len();
                let bytes = auditor::build_multi_game_container(
                    &inputs,
                    &final_out,
                    wants_xcz,
                    &keys,
                    settings_snap.compression_level,
                )?;
                let fmt = if wants_xcz { "xcz" } else { "xci" };
                Ok::<(usize, u64, &'static str, String), anyhow::Error>((entry_count, bytes, fmt, final_out.to_string_lossy().to_string()))
            }).await {
                Ok(Ok((cnt, bytes, fmt, saved))) => IpcResponse { ok: true, data: Some(json!({ "entries": cnt, "bytes": bytes, "format": fmt, "outputPath": saved })), error: None },
                Ok(Err(e)) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
                Err(e) => IpcResponse { ok: false, data: None, error: Some(e.to_string()) },
            }
        }

        "start_console_sender" => {
            let inputs: Vec<PathBuf> = a.get("paths").and_then(|v| v.as_array()).map(|arr| {
                arr.iter().filter_map(|x| x.as_str().map(PathBuf::from)).collect()
            }).unwrap_or_default();
            let port = a.get("port").and_then(|v| v.as_u64()).unwrap_or(8765) as u16;
            let local_ip = s("localIp");
            let ip_opt = (!local_ip.trim().is_empty()).then_some(local_ip.trim());
            match console_sender::start_http_sender_with_ip(ctrl.sender_state.clone(), inputs, port, ip_opt) {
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
        "scan_lan_consoles" => {
            let list = tokio::task::spawn_blocking(console_sender::scan_lan_consoles).await.unwrap_or_default();
            IpcResponse { ok: true, data: Some(json!(list)), error: None }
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
            let skipped = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.skipped_app_update_version.clone();
            ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).last_update = Some(info.clone());
            if info.has_update && info.latest_version != skipped {
                ctrl.host.emit_event(UserEvent::UpdateCheckDone(info.clone()));
            }
            IpcResponse { ok: true, data: Some(json!(info)), error: None }
        }
        "skip_app_update" => {
            let ver = s("version");
            let (ps, st) = {
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.settings.skipped_app_update_version = ver;
                (g.paths.clone(), g.settings.clone())
            };
            let _ = tokio::task::spawn_blocking(move || storage::save_settings(&ps, &st)).await;
            IpcResponse { ok: true, data: None, error: None }
        }
        "download_update" => {
            let req_url = s("url");
            let req_name = s("assetName");
            let (last_upd, updates_dir) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                (g.last_update.clone(), g.paths.updates_dir.clone())
            };
            let Some(upd) = last_upd else {
                return IpcResponse {
                    ok: false,
                    data: None,
                    error: Some("No update metadata available; run check_updates first".into()),
                };
            };
            let candidates = [
                (
                    upd.download_url.as_str(),
                    upd.asset_name.as_str(),
                    if upd.source == "github" { upd.github_sha256.as_str() } else { upd.sgw_sha256.as_str() },
                ),
                (upd.sgw_download_url.as_str(), upd.sgw_asset_name.as_str(), upd.sgw_sha256.as_str()),
                (upd.github_download_url.as_str(), upd.github_asset_name.as_str(), upd.github_sha256.as_str()),
            ];
            let matched = if req_url.trim().is_empty() {
                candidates.into_iter().find(|(u, _, _)| !u.trim().is_empty())
            } else {
                candidates.into_iter().find(|(u, _, _)| !u.trim().is_empty() && *u == req_url.trim())
            };
            let Some((trusted_url, trusted_name, mirror_sha)) = matched else {
                return IpcResponse {
                    ok: false,
                    data: None,
                    error: Some("Untrusted or unverified update URL".into()),
                };
            };
            if !updater::is_allowed_https(trusted_url) {
                return IpcResponse {
                    ok: false,
                    data: None,
                    error: Some("Blocked untrusted update download host".into()),
                };
            }
            let raw_name = if !trusted_name.trim().is_empty() {
                trusted_name.to_string()
            } else if !req_name.trim().is_empty() {
                req_name
            } else {
                "STORM_SWITCH_BOX_Setup.exe".to_string()
            };
            let safe_name = sanitize_download_filename(&raw_name);
            let dest = updates_dir.join(&safe_name);
            let trusted_url_s = trusted_url.to_string();
            let trusted_notes = upd.notes;
            let expected_sha = if !mirror_sha.trim().is_empty() {
                Some(mirror_sha.trim().to_ascii_uppercase())
            } else {
                updater::extract_sha256_for_asset(&trusted_notes, &safe_name)
            };
            let bg = ctrl.clone();
            tokio::spawn(async move {
                let res = updater::download_and_verify_asset_strict(
                    &trusted_url_s,
                    &dest,
                    &trusted_notes,
                    expected_sha.as_deref(),
                    |d, t, p| {
                        bg.host.emit_event(UserEvent::UpdateDownloadProgress { downloaded: d, total: t, percent: p, status: "downloading".into() });
                    },
                ).await;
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
        "telemetry" => {
            let is_port = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).paths.is_portable;
            let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
            let rss_mb = get_process_rss_mb();
            IpcResponse {
                ok: true,
                data: Some(json!({
                    "version": crate::models::APP_VERSION,
                    "platform": ctrl.host.platform(),
                    "isPortable": is_port,
                    "threads": threads,
                    "rssMb": rss_mb,
                    "os": std::env::consts::OS,
                    "arch": std::env::consts::ARCH,
                })),
                error: None,
            }
        }
        _ => IpcResponse { ok: false, data: None, error: Some(format!("Unknown command: {}", msg.cmd)) },
    }
}

fn get_process_rss_mb() -> f64 {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct ProcessMemoryCounters {
            cb: u32,
            page_fault_count: u32,
            peak_working_set_size: usize,
            working_set_size: usize,
            quota_peak_paged_pool_usage: usize,
            quota_paged_pool_usage: usize,
            quota_peak_non_paged_pool_usage: usize,
            quota_non_paged_pool_usage: usize,
            pagefile_usage: usize,
            peak_pagefile_usage: usize,
        }
        extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn K32GetProcessMemoryInfo(proc: *mut std::ffi::c_void, pmc: *mut ProcessMemoryCounters, cb: u32) -> i32;
        }
        unsafe {
            let mut pmc: ProcessMemoryCounters = std::mem::zeroed();
            pmc.cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
            if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
                return (pmc.working_set_size as f64) / (1024.0 * 1024.0);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(statm) = std::fs::read_to_string("/proc/self/statm") {
            if let Some(rss_pages) = statm.split_whitespace().nth(1).and_then(|s| s.parse::<f64>().ok()) {
                return (rss_pages * 4096.0) / (1024.0 * 1024.0);
            }
        }
    }
    0.0
}

fn inspect_virtual_tree(path: &Path, settings: &AppSettings) -> anyhow::Result<Value> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "nup" {
        let info = inspect_nup(path)?;
        let entries: Vec<Value> = info.files.iter().map(|f| {
            let low = f.rel_path.to_ascii_lowercase();
            let sec = if low.contains("control") || low.ends_with(".nacp") {
                "Control"
            } else if low.contains("exefs") {
                "ExeFS"
            } else if low.contains("romfs") {
                "RomFS"
            } else {
                "Container"
            };
            json!({
                "name": f.rel_path,
                "size": f.raw_size,
                "type": if f.codec == 1 { "Zstd" } else { "Raw" },
                "section": sec,
                "files": []
            })
        }).collect();
        return Ok(json!({ "container": "NUP 1.0", "tocValid": info.toc_hash_valid, "entries": entries }));
    }
    if matches!(ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "3dsx" | "zcci" | "zcxi" | "zcia" | "z3dsx") {
        let info = inspect_3ds_file(path)?;
        let mut entries = Vec::new();
        let ks = task_svc::resolve_3ds_keys(settings);
        let tmp_dir = std::env::temp_dir().join(format!("STORM_TMP_3DSV_{}", rand::random::<u32>()));
        if crate::n3ds::formats::extract_3ds_container(path, &tmp_dir, Some(&ks)).is_ok() {
            for sub in ["exefs", "romfs"] {
                let sdir = tmp_dir.join(sub);
                if sdir.is_dir() {
                    let mut files = Vec::new();
                    for e in walkdir::WalkDir::new(&sdir).into_iter().filter_map(|x| x.ok()).take(1200) {
                        if !e.file_type().is_file() { continue; }
                        if let Ok(rel) = e.path().strip_prefix(&sdir) {
                            let sz = e.metadata().map(|m| m.len()).unwrap_or(0);
                            let rel_s = rel.to_string_lossy().replace('\\', "/");
                            let sec = if sub == "exefs" {
                                if rel_s.eq_ignore_ascii_case("icon") || rel_s.to_ascii_lowercase().ends_with(".smdh") { "Control" } else { "ExeFS" }
                            } else {
                                "RomFS"
                            };
                            files.push(json!({"path": rel_s, "size": sz, "section": sec}));
                        }
                    }
                    let dir_sec = if sub == "exefs" { "ExeFS" } else { "RomFS" };
                    entries.push(json!({"name": sub, "size": 0, "type": "3DS", "section": dir_sec, "files": files}));
                }
            }
        }
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Ok(json!({
            "container": info.format,
            "titleId": format!("{:016X}", info.title_id),
            "titleEn": info.title_en,
            "titleRu": info.title_ru,
            "publisher": info.publisher,
            "encrypted": info.is_encrypted,
            "entries": entries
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
    let mut tree = Vec::new();
    for (name, est) in entries {
        let mut sub_files = Vec::new();
        let mut nca_type = String::new();
        // Handle .ncz entries inside NSZ/XCZ cleanly (decompress small Control/Meta NCAs <= 64 MiB)
        let low_n = name.to_ascii_lowercase();
        let nca_view: Option<Arc<dyn VirtualStorage>> = if low_n.ends_with(".nca") {
            Some(est.clone())
        } else if low_n.ends_with(".ncz") && est.size() <= 64 * 1024 * 1024 {
            match crate::hac::ncz::inspect_ncz_nca_header(est.as_ref(), &harvested_keys) {
                Some(ref ph)
                    if matches!(ph.content_type, NcaContentType::Control | NcaContentType::Meta)
                        && ph.content_size <= 64 * 1024 * 1024 =>
                {
                    let mut dec = Vec::new();
                    crate::hac::ncz::decompress_ncz_to_writer_capped(est.as_ref(), &mut dec, 64 * 1024 * 1024, None)
                        .ok()
                        .map(|_| Arc::new(crate::hac::storage::MemoryStorage::new(dec)) as Arc<dyn VirtualStorage>)
                }
                _ => None,
            }
        } else {
            None
        };
        if let Some(ns) = nca_view.filter(|_| harvested_keys.is_valid()) {
            if let Ok(nca) = OpenedNca::open(ns, &harvested_keys) {
                nca_type = format!("{:?}", nca.header.content_type);
                let is_control_nca = nca.header.content_type == NcaContentType::Control;
                for fh in &nca.header.fs_headers {
                    if fh.fs_type == 0 {
                        let sec = if is_control_nca { "Control" } else { "RomFS" };
                        if let Ok(rfs) = nca.open_romfs(fh.index, None) {
                            if let Ok(list) = rfs.list_files() {
                                for rf in list.into_iter().take(1200) {
                                    sub_files.push(json!({"path": rf.path, "size": rf.size, "section": sec}));
                                }
                            }
                        }
                    } else if fh.fs_type == 1 {
                        if let Ok((pfs, _)) = nca.open_pfs0(fh.index) {
                            for pe in pfs.entries.into_iter().take(300) {
                                sub_files.push(json!({"path": pe.name, "size": pe.size, "section": "ExeFS"}));
                            }
                        }
                    }
                }
            }
        }
        let entry_section = if nca_type == "Control" { "Control" } else { "Container" };
        tree.push(json!({ "name": name, "size": est.size(), "type": nca_type, "section": entry_section, "files": sub_files }));
    }
    Ok(json!({ "container": ext.to_ascii_uppercase(), "entries": tree }))
}

fn read_virtual_bytes(path: &Path, entry_name: &str, inner_path: &str, settings: &AppSettings, max_bytes: usize) -> anyhow::Result<Vec<u8>> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let keys = task_svc::resolve_switch_keys(settings, false);
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow::anyhow!("Missing secure partition"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let hk = crate::hac::ticket::harvest_tickets_into_keys(&entries, &keys);
    let (_, est) = entries.into_iter().find(|(n, _)| n == entry_name)
        .ok_or_else(|| anyhow::anyhow!("Entry not found: {entry_name}"))?;
    if inner_path.is_empty() {
        let len = (est.size() as usize).min(max_bytes);
        return est.read_vec(0, len);
    }
    struct TempFileGuard(Option<PathBuf>);
    impl Drop for TempFileGuard {
        fn drop(&mut self) {
            if let Some(ref p) = self.0 {
                let _ = std::fs::remove_file(p);
            }
        }
    }
    let mut tmp_guard = TempFileGuard(None);
    let nca_st: Arc<dyn VirtualStorage> = if entry_name.to_ascii_lowercase().ends_with(".ncz") {
        let tmp_p = std::env::temp_dir().join(format!("STORM_TMP_NCZ_{}.nca", rand::random::<u32>()));
        tmp_guard.0 = Some(tmp_p.clone());
        let mut f = std::fs::File::create(&tmp_p)?;
        crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut f, None)?;
        f.flush()?;
        drop(f);
        // Open decompressed .nca via streaming FileStorage instead of reading multi-GB file into RAM (P0-017)
        Arc::new(FileStorage::open(&tmp_p)?)
    } else {
        est
    };
    let nca = OpenedNca::open(nca_st, &hk)?;
    let read_res = (|| -> anyhow::Result<Vec<u8>> {
        for fh in &nca.header.fs_headers {
            if fh.fs_type == 0 {
                if let Ok(rfs) = nca.open_romfs(fh.index, None) {
                    if let Ok(files) = rfs.list_files() {
                        if let Some(f) = files.into_iter().find(|x| x.path == inner_path) {
                            let fst = rfs.open_file(&f);
                            return fst.read_vec(0, (f.size as usize).min(max_bytes));
                        }
                    }
                }
            } else if fh.fs_type == 1 {
                if let Ok((pfs, pst)) = nca.open_pfs0(fh.index) {
                    if let Some(pe) = pfs.entries.iter().find(|x| x.name == inner_path) {
                        let fst = pfs.open_entry(pst, pe);
                        return fst.read_vec(0, (pe.size as usize).min(max_bytes));
                    }
                }
            }
        }
        Err(anyhow::anyhow!("Inner file not found: {inner_path}"))
    })();
    drop(nca);
    drop(tmp_guard);
    read_res
}

fn read_virtual_file_preview(path: &Path, entry_name: &str, inner_path: &str, settings: &AppSettings) -> anyhow::Result<Value> {
    let target = if inner_path.is_empty() { entry_name } else { inner_path };
    let ext = Path::new(target).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let is_img = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "bmp" | "webp" | "gif");
    let max = if is_img { 2 * 1024 * 1024 } else { 4096 };
    let bytes = read_virtual_bytes(path, entry_name, inner_path, settings, max)?;
    if is_img {
        let mime = match ext.as_str() { "png" => "image/png", "webp" => "image/webp", "gif" => "image/gif", "bmp" => "image/bmp", _ => "image/jpeg" };
        return Ok(json!({ "kind": "image", "mime": mime, "dataUrl": format!("data:{mime};base64,{}", STANDARD.encode(&bytes)), "size": bytes.len() }));
    }
    let mut hex = String::new();
    for (row, chunk) in bytes.chunks(16).enumerate() {
        hex.push_str(&format!("{:08X}  ", row * 16));
        for i in 0..16 {
            if let Some(b) = chunk.get(i) { hex.push_str(&format!("{b:02X} ")); } else { hex.push_str("   "); }
            if i == 7 { hex.push(' '); }
        }
        hex.push(' ');
        for &b in chunk {
            let c = if (0x20..0x7F).contains(&b) { b as char } else { '.' };
            hex.push(c);
        }
        hex.push('\n');
    }
    Ok(json!({ "kind": "hex", "text": hex, "size": bytes.len() }))
}

fn extract_virtual_entry(path: &Path, entry_name: &str, inner_path: &str, dest_dir: &Path, settings: &AppSettings) -> anyhow::Result<String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let _ = std::fs::create_dir_all(dest_dir);
    if ext == "nup" {
        let _ = extract_nup(path, dest_dir)?;
        return Ok(dest_dir.to_string_lossy().to_string());
    }
    let fname = Path::new(if inner_path.is_empty() { entry_name } else { inner_path })
        .file_name().unwrap_or_default().to_string_lossy().to_string();
    if fname.is_empty() || fname.contains("..") {
        return Err(anyhow::anyhow!("Invalid filename"));
    }
    let out = dest_dir.join(&fname);
    let low_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if matches!(low_ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "zcci" | "zcxi" | "zcia") {
        let ks = task_svc::resolve_3ds_keys(settings);
        let _ = crate::n3ds::formats::extract_3ds_container(path, dest_dir, Some(&ks))?;
        return Ok(dest_dir.to_string_lossy().to_string());
    }
    let keys = task_svc::resolve_switch_keys(settings, false);
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if low_ext == "xci" || low_ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow::anyhow!("Missing secure partition"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let hk = crate::hac::ticket::harvest_tickets_into_keys(&entries, &keys);
    let (_, est) = entries.into_iter().find(|(n, _)| n == entry_name)
        .ok_or_else(|| anyhow::anyhow!("Entry not found: {entry_name}"))?;
    let stream_copy = |src: Arc<dyn VirtualStorage>, dst: &Path| -> anyhow::Result<()> {
        let mut w = std::fs::File::create(dst)?;
        let total = src.size();
        let mut off = 0u64;
        let chunk = 4 * 1024 * 1024usize;
        while off < total {
            let want = chunk.min((total - off) as usize);
            let buf = src.read_vec(off, want)?;
            if buf.is_empty() { break; }
            w.write_all(&buf)?;
            off += buf.len() as u64;
        }
        w.flush()?;
        Ok(())
    };
    if inner_path.is_empty() {
        stream_copy(est, &out)?;
        return Ok(out.to_string_lossy().to_string());
    }
    let tmp_ncz = entry_name.to_ascii_lowercase().ends_with(".ncz").then(|| {
        std::env::temp_dir().join(format!("STORM_TMP_NCZX_{}.nca", rand::random::<u32>()))
    });
    let nca_st: Arc<dyn VirtualStorage> = if let Some(ref tp) = tmp_ncz {
        let mut wf = std::fs::File::create(tp)?;
        crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut wf, None)?;
        drop(wf);
        Arc::new(FileStorage::open(tp)?)
    } else {
        est
    };
    let ex_res = (|| -> anyhow::Result<()> {
        let nca = OpenedNca::open(nca_st, &hk)?;
        for fh in &nca.header.fs_headers {
            if fh.fs_type == 0 {
                if let Ok(rfs) = nca.open_romfs(fh.index, None) {
                    if let Ok(files) = rfs.list_files() {
                        if let Some(f) = files.into_iter().find(|x| x.path == inner_path) {
                            return stream_copy(rfs.open_file(&f), &out);
                        }
                    }
                }
            } else if fh.fs_type == 1 {
                if let Ok((pfs, pst)) = nca.open_pfs0(fh.index) {
                    if let Some(pe) = pfs.entries.iter().find(|x| x.name == inner_path) {
                        return stream_copy(pfs.open_entry(pst, pe), &out);
                    }
                }
            }
        }
        Err(anyhow::anyhow!("Inner file not found: {inner_path}"))
    })();
    if let Some(tp) = tmp_ncz { let _ = std::fs::remove_file(tp); }
    ex_res?;
    Ok(out.to_string_lossy().to_string())
}

fn sanitize_rel_subpath(raw: &str) -> Option<PathBuf> {
    let norm = raw.replace('\\', "/");
    let mut out = PathBuf::new();
    for seg in norm.split('/') {
        let trimmed = seg.trim();
        if trimmed.is_empty() || trimmed == "." { continue; }
        if trimmed == ".." { return None; }
        let clean: String = trimmed
            .chars()
            .filter(|c| !matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' | '\r' | '\n'))
            .collect();
        if clean.is_empty() { continue; }
        out.push(clean);
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

fn matches_virtual_filter(section: &str, name: &str, section_filter: &str, query_filter: &str) -> bool {
    let sf = section_filter.trim().to_ascii_lowercase();
    let sec_ok = sf.is_empty() || sf == "all" || section.eq_ignore_ascii_case(&sf);
    let qf = query_filter.trim().to_ascii_lowercase();
    let q_ok = qf.is_empty() || name.to_ascii_lowercase().contains(&qf);
    sec_ok && q_ok
}

fn extract_filtered_virtual_entries(
    path: &Path,
    dest_dir: &Path,
    section_filter: &str,
    query_filter: &str,
    settings: &AppSettings,
) -> anyhow::Result<Value> {
    std::fs::create_dir_all(dest_dir)?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let mut saved_paths: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    let stream_copy = |src: Arc<dyn VirtualStorage>, dst: &Path| -> anyhow::Result<()> {
        if let Some(p) = dst.parent() { std::fs::create_dir_all(p)?; }
        let mut w = std::fs::File::create(dst)?;
        let total = src.size();
        let mut off = 0u64;
        let chunk = 4 * 1024 * 1024usize;
        while off < total {
            let want = chunk.min((total - off) as usize);
            let buf = src.read_vec(off, want)?;
            if buf.is_empty() { break; }
            w.write_all(&buf)?;
            off += buf.len() as u64;
        }
        w.flush()?;
        Ok(())
    };

    if ext == "nup" {
        let tmp = std::env::temp_dir().join(format!("STORM_TMP_NUPF_{}", rand::random::<u32>()));
        let _ = extract_nup(path, &tmp)?;
        for e in walkdir::WalkDir::new(&tmp).into_iter().filter_map(|x| x.ok()) {
            if !e.file_type().is_file() { continue; }
            if let Ok(rel) = e.path().strip_prefix(&tmp) {
                let rel_s = rel.to_string_lossy().replace('\\', "/");
                let low = rel_s.to_ascii_lowercase();
                let sec = if low.contains("control") || low.ends_with(".nacp") {
                    "Control"
                } else if low.contains("exefs") {
                    "ExeFS"
                } else if low.contains("romfs") {
                    "RomFS"
                } else {
                    "Container"
                };
                if matches_virtual_filter(sec, &rel_s, section_filter, query_filter) {
                    if let Some(safe) = sanitize_rel_subpath(&rel_s) {
                        let out = dest_dir.join(safe);
                        if let Some(p) = out.parent() { let _ = std::fs::create_dir_all(p); }
                        match std::fs::copy(e.path(), &out) {
                            Ok(_) => saved_paths.push(out.to_string_lossy().to_string()),
                            Err(err) => errors.push(format!("{rel_s}: {err}")),
                        }
                    }
                }
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
        return Ok(json!({
            "extractedCount": saved_paths.len(),
            "savedPaths": saved_paths,
            "destDir": dest_dir.to_string_lossy(),
            "errors": errors,
        }));
    }

    if matches!(ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "zcci" | "zcxi" | "zcia") {
        let ks = task_svc::resolve_3ds_keys(settings);
        let tmp = std::env::temp_dir().join(format!("STORM_TMP_3DSF_{}", rand::random::<u32>()));
        let _ = crate::n3ds::formats::extract_3ds_container(path, &tmp, Some(&ks))?;
        for e in walkdir::WalkDir::new(&tmp).into_iter().filter_map(|x| x.ok()) {
            if !e.file_type().is_file() { continue; }
            if let Ok(rel) = e.path().strip_prefix(&tmp) {
                let rel_s = rel.to_string_lossy().replace('\\', "/");
                let low = rel_s.to_ascii_lowercase();
                let sec = if low.starts_with("exefs/") {
                    if low.ends_with("/icon") || low.ends_with(".smdh") { "Control" } else { "ExeFS" }
                } else if low.starts_with("romfs/") {
                    "RomFS"
                } else {
                    "Container"
                };
                if matches_virtual_filter(sec, &rel_s, section_filter, query_filter) {
                    if let Some(safe) = sanitize_rel_subpath(&rel_s) {
                        let out = dest_dir.join(safe);
                        if let Some(p) = out.parent() { let _ = std::fs::create_dir_all(p); }
                        match std::fs::copy(e.path(), &out) {
                            Ok(_) => saved_paths.push(out.to_string_lossy().to_string()),
                            Err(err) => errors.push(format!("{rel_s}: {err}")),
                        }
                    }
                }
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
        return Ok(json!({
            "extractedCount": saved_paths.len(),
            "savedPaths": saved_paths,
            "destDir": dest_dir.to_string_lossy(),
            "errors": errors,
        }));
    }

    let keys = task_svc::resolve_switch_keys(settings, false);
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow::anyhow!("Missing secure partition"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let hk = crate::hac::ticket::harvest_tickets_into_keys(&entries, &keys);

    for (name, est) in entries {
        if matches_virtual_filter("Container", &name, section_filter, query_filter) {
            if let Some(safe) = sanitize_rel_subpath(&name) {
                let out = dest_dir.join("container").join(safe);
                match stream_copy(est.clone(), &out) {
                    Ok(()) => saved_paths.push(out.to_string_lossy().to_string()),
                    Err(e) => errors.push(format!("{name}: {e}")),
                }
            }
        }
        let sf = section_filter.trim().to_ascii_lowercase();
        if sf == "container" { continue; }
        let low_n = name.to_ascii_lowercase();
        if !low_n.ends_with(".nca") && !low_n.ends_with(".ncz") { continue; }
        if !hk.is_valid() { continue; }

        let tmp_ncz = low_n.ends_with(".ncz").then(|| {
            std::env::temp_dir().join(format!("STORM_TMP_NCZF_{}.nca", rand::random::<u32>()))
        });
        let nca_st: Option<Arc<dyn VirtualStorage>> = if let Some(ref tp) = tmp_ncz {
            let ok = std::fs::File::create(tp).ok().and_then(|mut wf| {
                crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut wf, None).ok()
            }).is_some();
            if ok { FileStorage::open(tp).ok().map(|fs| Arc::new(fs) as Arc<dyn VirtualStorage>) } else { None }
        } else {
            Some(est)
        };
        if let Some(ns) = nca_st {
            if let Ok(nca) = OpenedNca::open(ns, &hk) {
                let is_control_nca = nca.header.content_type == NcaContentType::Control;
                for fh in &nca.header.fs_headers {
                    if fh.fs_type == 0 {
                        let sec = if is_control_nca { "Control" } else { "RomFS" };
                        if let Ok(rfs) = nca.open_romfs(fh.index, None) {
                            if let Ok(list) = rfs.list_files() {
                                for rf in list {
                                    let combined = format!("{name}/{}", rf.path);
                                    if matches_virtual_filter(sec, &combined, section_filter, query_filter) {
                                        if let Some(safe) = sanitize_rel_subpath(&rf.path) {
                                            let out = dest_dir.join(sec.to_ascii_lowercase()).join(safe);
                                            match stream_copy(rfs.open_file(&rf), &out) {
                                                Ok(()) => saved_paths.push(out.to_string_lossy().to_string()),
                                                Err(e) => errors.push(format!("{}: {e}", rf.path)),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if fh.fs_type == 1 {
                        if let Ok((pfs, pst)) = nca.open_pfs0(fh.index) {
                            for pe in &pfs.entries {
                                let combined = format!("{name}/{}", pe.name);
                                if matches_virtual_filter("ExeFS", &combined, section_filter, query_filter) {
                                    if let Some(safe) = sanitize_rel_subpath(&pe.name) {
                                        let out = dest_dir.join("exefs").join(safe);
                                        match stream_copy(pfs.open_entry(pst.clone(), pe), &out) {
                                            Ok(()) => saved_paths.push(out.to_string_lossy().to_string()),
                                            Err(e) => errors.push(format!("{}: {e}", pe.name)),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(tp) = tmp_ncz { let _ = std::fs::remove_file(tp); }
    }

    Ok(json!({
        "extractedCount": saved_paths.len(),
        "savedPaths": saved_paths,
        "destDir": dest_dir.to_string_lossy(),
        "errors": errors,
    }))
}

pub(crate) fn filter_offline_topics_by_category(
    topics: &[crate::models::RuTrackerTopic],
    query: &str,
    category: &str,
    limit: usize,
) -> Vec<crate::models::RuTrackerTopic> {
    let cat = category.trim().to_ascii_lowercase();
    if cat.is_empty() || cat == "all" {
        return rutracker::search_topics(topics, query, limit);
    }
    let broad = rutracker::search_topics(topics, query, limit.saturating_mul(6).max(500));
    broad
        .into_iter()
        .filter(|t| {
            let low = t.title.to_lowercase();
            let is_mod = t.files.iter().any(|f| f.kind == "MOD")
                || low.contains("мод")
                || low.contains("русифик")
                || low.contains("romfs")
                || low.contains("exefs")
                || low.contains("[mod")
                || low.contains("60fps");
            match cat.as_str() {
                "mods" => is_mod,
                "games" => !low.contains("моды для "),
                "rus" => t.has_rus,
                _ => true,
            }
        })
        .take(limit)
        .collect()
}

pub(crate) fn is_3ds_ext(path: &str) -> bool {
    let ext = Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    matches!(ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "3dsx" | "zcci" | "zcxi" | "zcia" | "z3dsx" | "bcci" | "bcxi" | "bcia")
}

pub(crate) fn sanitize_folder_name(title: &str, hash: &str) -> String {
    let base = sanitize_download_filename(title);
    let short: String = base.chars().take(60).collect();
    let h8: String = hash.chars().filter(|c| c.is_ascii_hexdigit()).take(8).collect();
    if !h8.is_empty() {
        format!("{}_{}", short.trim_matches([' ', '.']), h8.to_ascii_lowercase())
    } else {
        short.trim_matches([' ', '.']).to_string()
    }
}

pub(crate) fn strip_matching_ext<'a>(name: &'a str, ext: &str) -> &'a str {
    let trimmed = name.trim();
    if ext.is_empty() {
        return trimmed;
    }
    let suffix = format!(".{ext}");
    if trimmed.len() > suffix.len()
        && trimmed[trimmed.len() - suffix.len()..].eq_ignore_ascii_case(&suffix)
    {
        &trimmed[..trimmed.len() - suffix.len()]
    } else {
        trimmed
    }
}

pub(crate) fn sanitize_download_filename(raw: &str) -> String {
    let normalized = raw.replace('\\', "/");
    let base = Path::new(&normalized).file_name().and_then(|x| x.to_str()).unwrap_or("");
    let cleaned: String = base
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' | '\r' | '\n'))
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() || trimmed == ".." {
        "download.bin".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyBridge;
    impl HostBridge for DummyBridge {
        fn platform(&self) -> &'static str { "test" }
        fn emit_event(&self, _event: UserEvent) {}
        fn pick_files(&self, _ctrl: AppController, _mode: String) {}
        fn pick_folder(&self, _ctrl: AppController, _target: String) {}
        fn open_external(&self, _url: String) {}
        fn open_turnstile_dialog(&self, _url: String) {}
        fn window_cmd(&self, _cmd: String) {}
        fn install_update_file(&self, _path: String) {}
        fn set_clipboard(&self, _text: String) {}
        fn show_in_folder(&self, _path: String) {}
    }

    #[test]
    fn strip_matching_ext_preserves_dots_in_version_tags() {
        assert_eq!(strip_matching_ext("Mario (1.9.589692)", "nsz"), "Mario (1.9.589692)");
        assert_eq!(strip_matching_ext("Mario (1.9.589692).nsz", "nsz"), "Mario (1.9.589692)");
        assert_eq!(strip_matching_ext("Mario (1.9.589692).NSZ", "nsz"), "Mario (1.9.589692)");
        assert_eq!(strip_matching_ext("Game.v1.2.3.nsp", "nsz"), "Game.v1.2.3.nsp");
    }

    #[test]
    fn sanitize_download_filename_blocks_traversal() {
        assert_eq!(sanitize_download_filename("../../evil.nsp"), "evil.nsp");
        assert_eq!(sanitize_download_filename("..\\..\\win.ini"), "win.ini");
        assert_eq!(sanitize_download_filename(".."), "download.bin");
        assert_eq!(sanitize_download_filename("bad:name?.nsz"), "badname.nsz");
        assert_eq!(sanitize_download_filename(""), "download.bin");
    }

    #[test]
    fn add_tasks_and_audit_enqueue_respect_platform_and_custom_titles() {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_test_{}", rand::random::<u32>()));
        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());
        let resp = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "add_tasks".into(),
            args: json!({
                "paths": ["C:/games/homebrew.nro"],
                "operation": "homebrew",
                "targetFormat": "nsp",
                "platform": "switch",
                "titleEn": "My App",
                "titleRu": "Мое приложение",
                "publisher": "STORM TEST"
            }),
        }));
        assert!(resp.ok);
        let resp2 = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "enqueue_audit_fixes".into(),
            args: json!({ "paths": ["C:/games/a.nsp", "C:/games/b.3ds"] }),
        }));
        assert!(resp2.ok);
        let g = ctrl.inner.lock().unwrap();
        assert_eq!(g.tasks.len(), 3);
        assert_eq!(g.tasks[0].title_en, "My App");
        assert_eq!(g.tasks[0].title_ru, "Мое приложение");
        assert_eq!(g.tasks[0].publisher, "STORM TEST");
        assert_eq!(g.tasks[1].target_format, "NSZ");
        assert_eq!(g.tasks[2].platform, "3ds");
        assert_eq!(g.tasks[2].target_format.to_ascii_lowercase(), g.settings.default_format3ds.to_ascii_lowercase());
        drop(g);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn per_task_controls_and_input_removal_work() {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_ctrl_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&tmp).unwrap();
        let f1 = tmp.join("a.nsp");
        let f2 = tmp.join("b.nsp");
        std::fs::write(&f1, vec![1u8; 128]).unwrap();
        std::fs::write(&f2, vec![2u8; 256]).unwrap();

        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());
        ctrl.add_paths_as_tasks(vec![f1.to_string_lossy().to_string()], "multi", "nsz", Some("switch"));
        let id = {
            let mut g = ctrl.inner.lock().unwrap();
            g.tasks[0].input_paths.push(f2.to_string_lossy().to_string());
            g.tasks[0].input_size = 384;
            g.tasks[0].id.clone()
        };

        let r_bm = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "set_task_build_mode".into(),
            args: json!({ "id": id, "buildMode": "HardPatch" }),
        }));
        assert!(r_bm.ok);
        assert_eq!(ctrl.inner.lock().unwrap().tasks[0].build_mode, "HardPatch");

        let r_rm = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "remove_task_input_file".into(),
            args: json!({ "id": id, "path": f2.to_string_lossy() }),
        }));
        assert!(r_rm.ok);
        assert_eq!(r_rm.data.unwrap()["remaining"], 1);
        assert_eq!(ctrl.inner.lock().unwrap().tasks[0].input_size, 128);

        let tc = Arc::new(task_svc::TaskControl::default());
        ctrl.inner.lock().unwrap().task_controls.insert(id.clone(), tc.clone());
        ctrl.inner.lock().unwrap().tasks[0].status = "running".into();

        assert!(rt.block_on(handle_ipc(ctrl.clone(), IpcMessage { cmd: "pause_task".into(), args: json!({ "id": id }) })).ok);
        assert!(tc.paused.load(Ordering::Relaxed));
        assert_eq!(ctrl.inner.lock().unwrap().tasks[0].status, "paused");

        assert!(rt.block_on(handle_ipc(ctrl.clone(), IpcMessage { cmd: "resume_task".into(), args: json!({ "id": id }) })).ok);
        assert!(!tc.paused.load(Ordering::Relaxed));
        assert_eq!(ctrl.inner.lock().unwrap().tasks[0].status, "running");

        assert!(rt.block_on(handle_ipc(ctrl.clone(), IpcMessage { cmd: "cancel_task".into(), args: json!({ "id": id }) })).ok);
        assert!(tc.cancelled.load(Ordering::Relaxed));
        assert_eq!(ctrl.inner.lock().unwrap().tasks[0].status, "cancelled");

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn zip_extraction_and_complex_folders_group_subfolders() {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_grp_{}", rand::random::<u32>()));
        let sub_a = tmp.join("GameAlpha");
        let sub_b = tmp.join("GameBeta");
        std::fs::create_dir_all(&sub_a).unwrap();
        std::fs::create_dir_all(&sub_b).unwrap();
        std::fs::write(sub_a.join("base.nsp"), b"1234").unwrap();
        std::fs::write(sub_a.join("update.nsp"), b"5678").unwrap();
        std::fs::write(sub_b.join("single.nsp"), b"9999").unwrap();

        let paths = StoragePaths::resolve(Some(&tmp.join("data")));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());
        ctrl.add_paths_as_tasks(vec![tmp.to_string_lossy().to_string()], "convert", "nsz", Some("switch"));
        {
            let g = ctrl.inner.lock().unwrap();
            assert_eq!(g.tasks.len(), 2);
            let alpha = g.tasks.iter().find(|t| t.name == "GameAlpha").expect("GameAlpha group");
            assert_eq!(alpha.input_paths.len(), 2);
            assert_eq!(alpha.operation, "multi");
            let beta = g.tasks.iter().find(|t| t.name == "single.nsp").expect("GameBeta single");
            assert_eq!(beta.input_paths.len(), 1);
        }

        // Verify .zip extraction for game container vs mod folder
        let zip_game = tmp.join("bundle.zip");
        {
            let f = std::fs::File::create(&zip_game).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            zw.start_file("inner.nsp", zip::write::SimpleFileOptions::default()).unwrap();
            zw.write_all(b"NSPDATA").unwrap();
            zw.finish().unwrap();
        }
        let ex_game = extract_archive_if_possible(&zip_game);
        assert_eq!(ex_game.len(), 1);
        assert!(ex_game[0].ends_with("inner.nsp"));

        let zip_mod = tmp.join("rusmod.zip");
        {
            let f = std::fs::File::create(&zip_mod).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            zw.start_file("romfs/msg.bin", zip::write::SimpleFileOptions::default()).unwrap();
            zw.write_all(b"RUS").unwrap();
            zw.finish().unwrap();
        }
        let ex_mod = extract_archive_if_possible(&zip_mod);
        assert_eq!(ex_mod.len(), 1);
        assert!(Path::new(&ex_mod[0]).is_dir());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn auto_headroom_and_rutracker_queue_helpers_work() {
        let mut s = AppSettings::default();
        s.ru_tracker_speed_limit_mode = "AutoHeadroom".into();
        s.ru_tracker_max_download_mbps = 0;
        s.ru_tracker_reserve_mbps = 4.0;
        assert_eq!(compute_effective_dl_bps(&s, 0), None);
        assert_eq!(compute_effective_dl_bps(&s, 20 * 125_000), Some(16 * 125_000));
        s.ru_tracker_max_download_mbps = 10;
        assert_eq!(compute_effective_dl_bps(&s, 0), Some(6 * 125_000));
        s.ru_tracker_speed_limit_mode = "Unlimited".into();
        assert_eq!(compute_effective_dl_bps(&s, 50 * 125_000), None);

        let tagged = rutracker::format_auto_tags("Zelda", true, true, 2, "v1.2.3");
        assert_eq!(tagged, "Zelda [1.2.3] [+2 DLC] [RUS] [MOD]");
        assert_eq!(rutracker::format_auto_tags(&tagged, true, true, 2, "1.2.3"), tagged);

        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_rt_{}", rand::random::<u32>()));
        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());
        {
            let mut g = ctrl.inner.lock().unwrap();
            g.transfers.push(RuTrackerTransfer { id: "t1".into(), info_hash: "aa".into(), delete_source: true, ..Default::default() });
            g.transfers.push(RuTrackerTransfer { id: "t2".into(), info_hash: "bb".into(), delete_source: true, ..Default::default() });
        }
        assert!(rt.block_on(handle_ipc(ctrl.clone(), IpcMessage { cmd: "rt_move_queue".into(), args: json!({ "id": "t2", "direction": "up" }) })).ok);
        assert_eq!(ctrl.inner.lock().unwrap().transfers[0].id, "t2");
        assert!(rt.block_on(handle_ipc(ctrl.clone(), IpcMessage { cmd: "rt_keep_all_seeding".into(), args: json!({}) })).ok);
        {
            let g = ctrl.inner.lock().unwrap();
            assert!(g.settings.ru_tracker_auto_seed);
            assert!(g.transfers.iter().all(|t| !t.delete_source));
        }
        let r_split = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "rt_auto_split_slots".into(),
            args: json!({ "topicTitle": "Game [0100ABCD12340000]", "files": [] }),
        }));
        assert!(r_split.ok);
        assert!(r_split.data.unwrap()["slots"].as_array().unwrap().len() >= 1);

        let r_ov = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "set_catalog_version_override".into(),
            args: json!({ "titleId": "0100ABCD12340000", "version": "v1.4.0" }),
        }));
        assert!(r_ov.ok);
        assert_eq!(ctrl.inner.lock().unwrap().settings.version_overrides.get("0100ABCD12340000").map(|s| s.as_str()), Some("1.4.0"));

        let r_ref = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage { cmd: "refresh_library_db".into(), args: json!({}) }));
        assert!(r_ref.ok);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn quick_trim_and_decrypt_reports_results_cleanly() {
        let dir = std::env::temp_dir().join(format!("storm_ipc_qtd_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let rom = dir.join("sample.3ds");
        let mut buf = vec![0x11u8; 0x5000];
        buf.extend(vec![0xFFu8; 0x10000]);
        std::fs::write(&rom, &buf).unwrap();

        let findings = vec![AuditFinding {
            path: rom.to_string_lossy().to_string(),
            category: "UntrimmedCartridge".into(),
            detail: "3DS 0xFF padding".into(),
            size: buf.len() as u64,
            est_savings: 0x10000,
        }];
        let res = auditor::quick_trim_and_decrypt(&findings, None).unwrap();
        assert_eq!(res["trimmed"], 1);
        assert_eq!(res["failed"], 0);
        assert!(std::fs::metadata(&rom).unwrap().len() < buf.len() as u64);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_paths_as_tasks_applies_last_out_paths_and_dbi_batch_validates() {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_lop_{}", rand::random::<u32>()));
        let custom_out = tmp.join("remembered_out");
        let src_dir = tmp.join("src");
        std::fs::create_dir_all(&custom_out).unwrap();
        std::fs::create_dir_all(&src_dir).unwrap();
        let game = src_dir.join("test.nsp");
        std::fs::write(&game, b"PFS0").unwrap();

        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());
        {
            let mut g = ctrl.inner.lock().unwrap();
            g.settings
                .last_out_paths
                .insert("convert".into(), custom_out.to_string_lossy().to_string());
        }
        ctrl.add_paths_as_tasks(vec![game.to_string_lossy().to_string()], "convert", "nsz", Some("switch"));
        {
            let g = ctrl.inner.lock().unwrap();
            assert_eq!(g.tasks.len(), 1);
            assert!(
                g.tasks[0].output_path.starts_with(&custom_out.to_string_lossy().to_string()),
                "expected remembered output dir {}, got {}",
                custom_out.display(),
                g.tasks[0].output_path
            );
        }

        // Batch DBI USB install with non-existent paths returns structured error cleanly
        let r_dbi = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "dbi_usb_install".into(),
            args: json!({ "paths": ["missing1.nsp", "missing2.nsz"], "target": "nand" }),
        }));
        assert!(!r_dbi.ok);
        assert!(r_dbi.error.unwrap_or_default().contains("No valid files"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn app_settings_defaults_for_rutracker_delete_and_modal_size() {
        let def = AppSettings::default();
        assert!(!def.ru_tracker_delete_source_on_success);
        assert_eq!(def.ru_tracker_modal_w, 1240);
        assert_eq!(def.ru_tracker_modal_h, 800);

        let parsed: AppSettings = serde_json::from_str("{}").unwrap();
        assert!(!parsed.ru_tracker_delete_source_on_success);
        assert_eq!(parsed.ru_tracker_modal_w, 1240);
        assert_eq!(parsed.ru_tracker_modal_h, 800);
    }

    #[test]
    fn switch2_0400_title_id_detected_in_add_paths_as_tasks() {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_sw2_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&tmp).unwrap();
        let sw2 = tmp.join("Mario Kart World [0400123456780000][v0].nsp");
        std::fs::write(&sw2, b"PFS0").unwrap();
        let paths = StoragePaths::resolve(Some(&tmp.join("data")));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());
        ctrl.add_paths_as_tasks(vec![sw2.to_string_lossy().to_string()], "convert", "", None);
        let g = ctrl.inner.lock().unwrap();
        assert_eq!(g.tasks.len(), 1);
        assert_eq!(g.tasks[0].platform, "switch2");
        assert_eq!(g.tasks[0].title_id, "0400123456780000");
        drop(g);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn snap_max_rect_and_theme_normalization_and_ipc_security() {
        let rect = SnapMaxRect { x: 100, y: 0, w: 46, h: 32, visible: true };
        assert!(rect.contains_client_point(100, 0));
        assert!(rect.contains_client_point(145, 31));
        assert!(!rect.contains_client_point(146, 31));
        assert!(!rect.contains_client_point(99, 10));
        let hidden = SnapMaxRect { visible: false, ..rect };
        assert!(!hidden.contains_client_point(120, 10));

        assert_eq!(crate::models::CANONICAL_THEMES.len(), 13);
        assert_eq!(crate::models::normalize_theme_id("dark"), "night");
        assert_eq!(crate::models::normalize_theme_id("cyberpunk"), "cyberpunk_2077");
        assert_eq!(crate::models::normalize_theme_id("warhammer"), "warhammer_40k");
        assert_eq!(crate::models::normalize_theme_id("elemental"), "elements");
        assert_eq!(crate::models::normalize_theme_id("storm"), "energy");
        assert_eq!(crate::models::normalize_theme_id("unknown_xyz"), "midnight");

        let def = AppSettings::default();
        assert_eq!(def.app_theme, "midnight");
        assert!(!def.enable_sound_notifications);
        assert_eq!(def.nav_structure, "s1");
        assert_eq!(def.icon_pack, "prism_crystal_3d");
        assert_eq!(def.layout_view, "flagship");
        assert!(!def.icon_only_nav);
        assert!(!def.reduced_motion);

        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_sec_{}", rand::random::<u32>()));
        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());

        let r_snap = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "set_max_btn_rect".into(),
            args: json!({ "x": 1200, "y": 4, "w": 44, "h": 30, "visible": true }),
        }));
        assert!(r_snap.ok);

        // resolve_cloud must reject private/loopback/non-https URLs
        let r_ssrf = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "resolve_cloud".into(),
            args: json!({ "url": "http://127.0.0.1:8080/pixeldrain.com/u/abc" }),
        }));
        assert!(!r_ssrf.ok);

        let r_ssrf2 = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "resolve_cloud".into(),
            args: json!({ "url": "https://evil.example/pixeldrain.com/u/abc" }),
        }));
        assert!(!r_ssrf2.ok);

        // download_extra_links must reject local file paths
        let local_f = tmp.join("secret.txt");
        std::fs::write(&local_f, b"secret").unwrap();
        let (saved, errs) = rt.block_on(download_extra_links(
            &[local_f.to_string_lossy().to_string()],
            &tmp.join("dl"),
            &def,
        ));
        assert!(saved.is_empty());
        assert_eq!(errs.len(), 1);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn switch2_delete_source_on_success_wired_for_switch2_tasks() {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_s2del_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&tmp).unwrap();
        let sw1_file = tmp.join("game1 [0100ABCD12340000].nsp");
        let sw2_file = tmp.join("game2 [0400ABCD12340000].nup");
        std::fs::write(&sw1_file, b"sw1").unwrap();
        std::fs::write(&sw2_file, b"sw2").unwrap();

        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt);
        {
            let mut g = ctrl.inner.lock().unwrap();
            g.settings.delete_source_on_success = false;
            g.settings.switch2_delete_source_on_success = true;
        }
        ctrl.add_paths_as_tasks(vec![sw1_file.to_string_lossy().to_string()], "convert", "nsz", Some("switch"));
        ctrl.add_paths_as_tasks(vec![sw2_file.to_string_lossy().to_string()], "convert", "nsz", Some("switch2"));
        {
            let g = ctrl.inner.lock().unwrap();
            let t_sw1 = g.tasks.iter().find(|t| t.platform == "switch").unwrap();
            let t_sw2 = g.tasks.iter().find(|t| t.platform == "switch2").unwrap();
            assert!(!t_sw1.delete_source, "Switch 1 task must stay false");
            assert!(t_sw2.delete_source, "Switch 2 task must inherit Switch2DeleteSourceOnSuccess");
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn manual_speed_limit_mb_per_sec_and_custom_alias() {
        let mut s = AppSettings::default();
        s.ru_tracker_speed_limit_mode = "Manual".into();
        s.ru_tracker_global_speed_limit_mb_per_sec = 12.5;
        s.ru_tracker_max_download_mbps = 40;
        assert_eq!(compute_effective_dl_bps(&s, 0), Some((12.5_f64 * 1_048_576.0).round() as u32));

        s.ru_tracker_speed_limit_mode = "Custom".into();
        s.ru_tracker_global_speed_limit_mb_per_sec = 2.0;
        assert_eq!(compute_effective_dl_bps(&s, 0), Some(2 * 1_048_576));

        // Fallback to ru_tracker_max_download_mbps when MB/s field is 0
        s.ru_tracker_global_speed_limit_mb_per_sec = 0.0;
        assert_eq!(compute_effective_dl_bps(&s, 0), Some(40 * 125_000));
    }

    #[test]
    fn mod_name_romfs_and_exefs_roundtrip_on_slot_and_task() {
        let slot: crate::models::RuTrackerSlotPlan = serde_json::from_value(json!({
            "index": 0,
            "enabled": true,
            "title": "Test Game",
            "CustomModTitle": "Russian Mod",
            "modNameExeFs": "60FPS Patch"
        })).unwrap();
        assert_eq!(slot.mod_name_romfs, "Russian Mod");
        assert_eq!(slot.mod_name_exefs, "60FPS Patch");

        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_modnames_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&tmp).unwrap();
        let sw_file = tmp.join("game [0100ABCD12340000].nsp");
        std::fs::write(&sw_file, b"nsp").unwrap();
        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());
        ctrl.add_paths_as_tasks(vec![sw_file.to_string_lossy().to_string()], "convert", "nsz", Some("switch"));
        let tid = ctrl.inner.lock().unwrap().tasks[0].id.clone();

        let upd = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "update_task".into(),
            args: json!({
                "id": tid,
                "modNameRomFs": "Russian Translation",
                "modNameExeFs": "60FPS Mod"
            }),
        }));
        assert!(upd.ok);
        let t = ctrl.inner.lock().unwrap().tasks[0].clone();
        assert_eq!(t.mod_name_romfs, "Russian Translation");
        assert_eq!(t.mod_name_exefs, "60FPS Mod");
        assert!(t.rename_control);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn build_rutracker_magnet_and_open_turnstile_validation() {
        let m = build_rutracker_magnet("0123456789ABCDEF0123456789ABCDEF01234567", "Test Game");
        assert!(m.starts_with("magnet:?xt=urn:btih:0123456789ABCDEF0123456789ABCDEF01234567&dn=Test+Game"));
        assert!(m.contains("bt.t-ru.org"));
        assert!(m.contains("bt2.t-ru.org"));
        assert!(m.contains("bt3.t-ru.org"));
        assert!(m.contains("bt4.t-ru.org"));

        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!("storm_ipc_turnstile_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&tmp).unwrap();
        let paths = StoragePaths::resolve(Some(&tmp));
        let ctrl = AppController::new(paths, Some("en"), Arc::new(DummyBridge), rt.clone());

        for bad in [
            "javascript:alert(1)",
            "file:///C:/Windows/win.ini",
            "http://127.0.0.1:8080/",
            "http://rutracker.org",
            "https://localhost/forum",
            "https://192.168.1.1/",
        ] {
            let resp = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
                cmd: "open_turnstile".into(),
                args: json!({ "url": bad }),
            }));
            assert!(!resp.ok, "open_turnstile must block unsafe URL: {bad}");
        }
        let ok_resp = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "open_turnstile".into(),
            args: json!({ "url": "https://rutracker.org/forum/index.php" }),
        }));
        assert!(ok_resp.ok, "open_turnstile must accept valid https mirror");
        let empty_resp = rt.block_on(handle_ipc(ctrl.clone(), IpcMessage {
            cmd: "open_turnstile".into(),
            args: json!({ "url": "" }),
        }));
        assert!(empty_resp.ok, "open_turnstile must fall back to valid default mirror");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
