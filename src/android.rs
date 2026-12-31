//! Android JNI bridge exposing `storm_switch_core` + local axum server to thin Kotlin shell.
use std::path::{Path, PathBuf};

use anyhow::Result;
#[cfg(target_os = "android")]
use anyhow::anyhow;
#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
#[cfg(target_os = "android")]
use std::sync::{Arc, OnceLock};
#[cfg(target_os = "android")]
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "android")]
use jni::objects::{GlobalRef, JClass, JObject, JString};
#[cfg(target_os = "android")]
use jni::sys::{jboolean, jint, jstring};
#[cfg(target_os = "android")]
use jni::{JNIEnv, JavaVM};
#[cfg(target_os = "android")]
use serde_json::json;
#[cfg(target_os = "android")]
use tokio::sync::broadcast;

#[cfg(target_os = "android")]
use crate::ipc::{AppController, HostBridge};
#[cfg(target_os = "android")]
use crate::models::UserEvent;
#[cfg(target_os = "android")]
use crate::storage::StoragePaths;
#[cfg(target_os = "android")]
use crate::web;

#[cfg(target_os = "android")]
struct AndroidHandle {
    endpoint: String,
    ctrl: AppController,
}

#[cfg(target_os = "android")]
static SERVER: OnceLock<AndroidHandle> = OnceLock::new();
#[cfg(target_os = "android")]
static JAVA_VM: OnceLock<JavaVM> = OnceLock::new();
#[cfg(target_os = "android")]
static MAIN_ACTIVITY_CLASS: OnceLock<GlobalRef> = OnceLock::new();
#[cfg(target_os = "android")]
static SECRET_STORE_CLASS: OnceLock<GlobalRef> = OnceLock::new();
#[cfg(target_os = "android")]
static SECRETS_DIR: OnceLock<PathBuf> = OnceLock::new();
#[cfg(target_os = "android")]
static ANDROID_LOW_RAM: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "android")]
struct AndroidHostBridge {
    events_tx: broadcast::Sender<String>,
    last_bg_signal_ms: AtomicU64,
}

#[cfg(target_os = "android")]
impl AndroidHostBridge {
    fn emit(&self, kind: &str, payload: serde_json::Value) {
        let msg = json!({ "event": kind, "payload": payload }).to_string();
        let _ = self.events_tx.send(msg);
    }

    fn maybe_emit_bg_service(&self) {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let prev = self.last_bg_signal_ms.load(Ordering::Relaxed);
        if now_ms.saturating_sub(prev) >= 2000 {
            self.last_bg_signal_ms.store(now_ms, Ordering::Relaxed);
            self.emit("action", json!({ "action": "ensureBackgroundService" }));
        }
    }
}

#[cfg(target_os = "android")]
impl HostBridge for AndroidHostBridge {
    fn platform(&self) -> &'static str { "android" }

    fn emit_event(&self, event: UserEvent) {
        match event {
            UserEvent::PushState(v) => {
                let has_active_tasks = v.get("activeCount").and_then(|x| x.as_u64()).unwrap_or(0) > 0
                    || v.get("sender").and_then(|s| s.get("running")).and_then(|x| x.as_bool()).unwrap_or(false)
                    || v.get("tasks")
                        .and_then(|t| t.as_array())
                        .map(|arr| {
                            arr.iter().any(|x| {
                                matches!(x.get("status").and_then(|s| s.as_str()), Some("running" | "pending"))
                            })
                        })
                        .unwrap_or(false);
                self.emit("state", *v);
                if has_active_tasks {
                    self.maybe_emit_bg_service();
                }
            }
            UserEvent::Toast { kind, text } => self.emit("toast", json!({ "kind": kind, "text": text })),
            UserEvent::TaskProgress { id, progress, status, log_tail } => {
                let is_active = status == "running" || status == "pending";
                self.emit("task_progress", json!({ "id": id, "progress": progress, "status": status, "logTail": log_tail }));
                if is_active {
                    self.maybe_emit_bg_service();
                }
            }
            UserEvent::UpdateCheckDone(info) => self.emit("update_checked", json!(info)),
            UserEvent::UpdateDownloadProgress { downloaded, total, percent, status } => {
                self.emit("update_download", json!({ "downloaded": downloaded, "total": total, "percent": percent, "status": status }))
            }
            UserEvent::SetFullscreen(on) => self.emit("action", json!({ "action": "fullscreen", "on": on })),
            UserEvent::EvalJs(payload) => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&payload) {
                    self.emit("action", v);
                }
            }
            _ => {}
        }
    }

    fn pick_files(&self, _ctrl: AppController, mode: String) {
        self.emit("action", json!({ "action": "pickFiles", "mode": mode }));
    }
    fn pick_folder(&self, _ctrl: AppController, target: String) {
        self.emit("action", json!({ "action": "pickFolder", "target": target }));
    }
    fn open_external(&self, url: String) {
        self.emit("action", json!({ "action": "openExternal", "url": url }));
    }
    fn open_turnstile_dialog(&self, url: String) {
        self.emit("action", json!({ "action": "turnstile", "url": url }));
    }
    fn window_cmd(&self, _cmd: String) {}
    fn install_update_file(&self, path: String) {
        self.emit("action", json!({ "action": "installApk", "path": path }));
    }
    fn set_clipboard(&self, text: String) {
        self.emit("action", json!({ "action": "copyText", "text": text }));
    }
    fn show_in_folder(&self, path: String) {
        self.emit("action", json!({ "action": "sharePath", "path": path }));
    }
}

#[cfg(target_os = "android")]
fn jstr(env: &mut JNIEnv, s: JString) -> String {
    env.get_string(&s).map(|v| v.into()).unwrap_or_default()
}

#[cfg(target_os = "android")]
fn cache_secret_store_class(env: &mut JNIEnv) {
    if SECRET_STORE_CLASS.get().is_some() {
        return;
    }
    if let Ok(cls) = env.find_class("com/storm/switchbox/AndroidSecretStore") {
        if let Ok(gref) = env.new_global_ref(&cls) {
            let _ = SECRET_STORE_CLASS.set(gref);
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_setLowRamMode(
    _env: JNIEnv,
    _class: JClass,
    low_ram: jboolean,
) {
    let enabled = low_ram != 0;
    ANDROID_LOW_RAM.store(enabled, Ordering::Relaxed);
    if enabled {
        std::env::set_var("STORM_LOW_RAM", "1");
    } else {
        std::env::remove_var("STORM_LOW_RAM");
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_isServerRunning(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    if SERVER.get().is_some() { 1 } else { 0 }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_trimMemoryCaches(
    _env: JNIEnv,
    _class: JClass,
) {
    crate::services::catalog::invalidate_library_cache();
}

/// Returns true when the Android shell reported a Low-RAM or 32-bit device.
#[cfg(target_os = "android")]
pub fn is_android_low_ram() -> bool {
    ANDROID_LOW_RAM.load(Ordering::Relaxed)
        || std::env::var("STORM_LOW_RAM").ok().as_deref() == Some("1")
}

#[cfg(not(target_os = "android"))]
pub fn is_android_low_ram() -> bool {
    std::env::var("STORM_LOW_RAM").ok().as_deref() == Some("1")
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_setSecretsDir(
    mut env: JNIEnv,
    _class: JClass,
    secrets_dir: JString,
) {
    if let Ok(vm) = env.get_java_vm() {
        let _ = JAVA_VM.set(vm);
    }
    cache_secret_store_class(&mut env);
    let dir = jstr(&mut env, secrets_dir);
    if !dir.is_empty() {
        let _ = SECRETS_DIR.set(PathBuf::from(dir));
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_startServer(
    mut env: JNIEnv,
    _class: JClass,
    data_dir: JString,
    os_lang: JString,
) -> jstring {
    if let Ok(vm) = env.get_java_vm() {
        let _ = JAVA_VM.set(vm);
    }
    cache_secret_store_class(&mut env);
    let ddir = jstr(&mut env, data_dir);
    let lang = jstr(&mut env, os_lang);

    let handle = SERVER.get_or_init(|| {
        let rt = Arc::new(tokio::runtime::Runtime::new().expect("tokio runtime"));
        let (events_tx, _) = broadcast::channel::<String>(256);
        let (port, token, web_state) = web::start_server(rt.clone(), events_tx.clone());
        let paths = StoragePaths::resolve(Some(&PathBuf::from(&ddir)));
        let host: Arc<dyn HostBridge> = Arc::new(AndroidHostBridge {
            events_tx,
            last_bg_signal_ms: AtomicU64::new(0),
        });
        let ctrl = AppController::new(paths, Some(&lang), host, rt);
        *web_state.ctrl.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctrl.clone());
        AndroidHandle {
            endpoint: format!("{port}:{token}"),
            ctrl,
        }
    });

    env.new_string(&handle.endpoint)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

/// Returns the app-private Android secrets directory inside `context.filesDir` when available.
#[cfg(target_os = "android")]
pub fn android_secrets_dir() -> Option<PathBuf> {
    SECRETS_DIR.get().cloned()
}

#[cfg(not(target_os = "android"))]
pub fn android_secrets_dir() -> Option<PathBuf> {
    None
}

#[cfg(target_os = "android")]
fn call_secret_store_method(method: &str, input: &str) -> Option<String> {
    let vm = JAVA_VM.get()?;
    let cls_ref = SECRET_STORE_CLASS.get()?;
    let mut env = vm.attach_current_thread().ok()?;
    let res = env.with_local_frame(16, |env| -> jni::errors::Result<String> {
        let j_in = env.new_string(input)?;
        let cls = JClass::from(env.new_local_ref(cls_ref.as_obj())?);
        let call_res = env.call_static_method(
            cls,
            method,
            "(Ljava/lang/String;)Ljava/lang/String;",
            &[(&j_in).into()],
        );
        let val = match call_res {
            Ok(v) => v,
            Err(e) => {
                if env.exception_check().unwrap_or(false) {
                    let _ = env.exception_clear();
                }
                return Err(e);
            }
        };
        let obj = val.l()?;
        if obj.is_null() {
            return Ok(String::new());
        }
        let j_out = JString::from(obj);
        let s: String = env.get_string(&j_out)?.into();
        Ok(s)
    });
    match res {
        Ok(s) => Some(s),
        Err(_) => {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            None
        }
    }
}

/// Encrypts a secret via AndroidKeyStore AES-GCM (or API 21-22 private fallback) over JNI.
#[cfg(target_os = "android")]
pub fn android_protect_secret(plain: &str) -> Option<String> {
    if plain.is_empty() {
        return Some(String::new());
    }
    call_secret_store_method("protectSecret", plain)
}

#[cfg(not(target_os = "android"))]
pub fn android_protect_secret(_plain: &str) -> Option<String> {
    None
}

/// Decrypts an AndroidKeyStore ("aks:") / legacy ("lks:"/"lkc:") secret or passes through plaintext.
#[cfg(target_os = "android")]
pub fn android_unprotect_secret(stored: &str) -> Option<String> {
    if stored.is_empty() {
        return Some(String::new());
    }
    call_secret_store_method("unprotectSecret", stored)
}

#[cfg(not(target_os = "android"))]
pub fn android_unprotect_secret(_stored: &str) -> Option<String> {
    None
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_updateDataDir(
    mut env: JNIEnv,
    _class: JClass,
    new_dir: JString,
) {
    let dir_s = jstr(&mut env, new_dir);
    if dir_s.is_empty() {
        return;
    }
    let Some(h) = SERVER.get() else { return; };
    let new_paths = StoragePaths::resolve(Some(&PathBuf::from(&dir_s)));
    {
        let mut g = h.ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.paths.local_dir == new_paths.local_dir {
            return;
        }
        let old_paths = g.paths.clone();
        crate::storage::migrate_legacy_local_dir(&old_paths.local_dir, &new_paths.local_dir);
        let old_tasks = old_paths.tasks_file.clone();
        let new_tasks = new_paths.tasks_file.clone();
        if old_tasks.is_file() && !new_tasks.exists() {
            let _ = std::fs::copy(&old_tasks, &new_tasks);
        }
        let old_dl = old_paths.downloads_dir.to_string_lossy().to_string();
        if new_paths.settings_file.exists() {
            let loaded = crate::storage::load_settings(&new_paths, None);
            g.settings = loaded;
        } else {
            let _ = crate::storage::save_settings(&new_paths, &g.settings);
        }
        if g.history.is_empty() && new_paths.history_file.is_file() {
            g.history = crate::storage::load_history(&new_paths);
        } else if !g.history.is_empty() && !new_paths.history_file.exists() {
            let _ = crate::storage::save_history(&new_paths, &g.history);
        }
        if g.tasks.is_empty() && new_paths.tasks_file.is_file() {
            g.tasks = crate::storage::load_tasks(&new_paths);
        } else if !g.tasks.is_empty() && !new_paths.tasks_file.exists() {
            let _ = crate::storage::save_tasks(&new_paths, &g.tasks);
        }
        if g.settings.ru_tracker_download_folder.is_empty()
            || g.settings.ru_tracker_download_folder == old_dl
        {
            g.settings.ru_tracker_download_folder = new_paths.downloads_dir.to_string_lossy().to_string();
            let _ = crate::storage::save_settings(&new_paths, &g.settings);
        }
        g.paths = new_paths.clone();
    }
    crate::services::catalog::register_online_titledb_dir(&new_paths.cache_dir);
    h.ctrl.push_state();
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_MainActivity_nativeRegisterExtractor(
    env: JNIEnv,
    this: JObject,
) {
    if let Ok(vm) = env.get_java_vm() {
        let _ = JAVA_VM.set(vm);
    }
    if let Ok(cls) = env.get_object_class(&this) {
        if let Ok(gref) = env.new_global_ref(&cls) {
            let _ = MAIN_ACTIVITY_CLASS.set(gref);
        }
    }
}

/// Calls MainActivity.extractArchiveNative via JNI on Android so Rust can unpack .7z/.rar/.zip
/// archives through 7-Zip-JBinding. Returns None when unavailable or on non-Android platforms.
#[cfg(target_os = "android")]
pub fn android_extract_archive(archive: &Path, dest: &Path) -> Option<Result<Vec<PathBuf>>> {
    let vm = JAVA_VM.get()?;
    let cls_ref = MAIN_ACTIVITY_CLASS.get()?;
    let archive_s = archive.to_string_lossy().to_string();
    let dest_s = dest.to_string_lossy().to_string();

    let res: Result<Vec<PathBuf>> = (|| {
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| anyhow!("JNI attach failed: {e}"))?;
        let out_json: String = env
            .with_local_frame(16, |env| -> jni::errors::Result<String> {
                let j_archive = env.new_string(&archive_s)?;
                let j_dest = env.new_string(&dest_s)?;
                let cls = JClass::from(env.new_local_ref(cls_ref.as_obj())?);
                let call_res = env.call_static_method(
                    cls,
                    "extractArchiveNative",
                    "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                    &[(&j_archive).into(), (&j_dest).into()],
                );
                let val = match call_res {
                    Ok(v) => v,
                    Err(e) => {
                        if env.exception_check().unwrap_or(false) {
                            let _ = env.exception_describe();
                            let _ = env.exception_clear();
                        }
                        return Err(e);
                    }
                };
                let obj = val.l()?;
                if obj.is_null() {
                    return Ok("ERR:extractArchiveNative returned null".to_string());
                }
                let jstr_out = JString::from(obj);
                let s: String = env.get_string(&jstr_out)?.into();
                Ok(s)
            })
            .map_err(|e| {
                if env.exception_check().unwrap_or(false) {
                    let _ = env.exception_clear();
                }
                anyhow!("JNI extractArchiveNative failed: {e}")
            })?;

        if let Some(msg) = out_json.strip_prefix("ERR:") {
            return Err(anyhow!("Android archive extraction error: {msg}"));
        }
        let list: Vec<String> = serde_json::from_str(&out_json)
            .map_err(|e| anyhow!("Invalid JSON from extractArchiveNative: {e}"))?;
        Ok(list.into_iter().map(PathBuf::from).collect())
    })();
    Some(res)
}

#[cfg(not(target_os = "android"))]
pub fn android_extract_archive(_archive: &Path, _dest: &Path) -> Option<Result<Vec<PathBuf>>> {
    None
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_onFilesPicked(
    mut env: JNIEnv,
    _class: JClass,
    paths_json: JString,
    mode: JString,
) {
    let Some(h) = SERVER.get() else { return; };
    let json_s = jstr(&mut env, paths_json);
    let m = jstr(&mut env, mode);
    if let Ok(paths) = serde_json::from_str::<Vec<String>>(&json_s) {
        match m.as_str() {
            "keys" | "keys_switch2" | "keys_s2_title" | "keys_3ds" => {
                if let Some(first) = paths.first() {
                    let mut g = h.ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                    match m.as_str() {
                        "keys_switch2" => g.settings.switch2_keys_path = first.clone(),
                        "keys_s2_title" => g.settings.switch2_title_keys_path = first.clone(),
                        "keys_3ds" => g.settings.keys_path3ds = first.clone(),
                        _ => g.settings.keys_path = first.clone(),
                    }
                    let _ = crate::storage::save_settings(&g.paths, &g.settings);
                    drop(g);
                    h.ctrl.push_state();
                }
            }
            "icon" | "rt_slot_icon" | "audio" | "rt_slot_audio" | "torrent" | "inspector" | "control_in" | "sender" | "multicart" | "mod" | "extract_dest" | "cat_cover_file" | "attach_mod" | "rt_local" | "cover_replace" => {
                h.ctrl.host.emit_event(UserEvent::Toast {
                    kind: "__PICKED__".into(),
                    text: json!({ "mode": m, "paths": paths }).to_string(),
                });
            }
            _ => {
                let op = if m.is_empty() { "convert" } else { &m };
                let (hint_plat, hint_fmt) = h.ctrl.take_pick_hint();
                h.ctrl.add_paths_as_tasks(paths, op, &hint_fmt, hint_plat.as_deref());
            }
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_onFolderPicked(
    mut env: JNIEnv,
    _class: JClass,
    path: JString,
    target: JString,
) {
    let Some(h) = SERVER.get() else { return; };
    let p = jstr(&mut env, path);
    let t = jstr(&mut env, target);
    if p.is_empty() { return; }
    match t.as_str() {
        "extract_dest" => {
            h.ctrl.host.emit_event(UserEvent::Toast {
                kind: "__PICKED__".into(),
                text: json!({ "mode": "extract_dest", "paths": [p] }).to_string(),
            });
            return;
        }
        "add_dir_task" => {
            let (hint_plat, hint_fmt) = h.ctrl.take_pick_hint();
            let fmt = if hint_fmt.is_empty() { "nsp".to_string() } else { hint_fmt };
            h.ctrl.add_paths_as_tasks(vec![p], "pack", &fmt, hint_plat.as_deref());
            return;
        }
        _ => {}
    }
    let mut g = h.ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
    let mut added_catalog = false;
    match t.as_str() {
        "output" => g.settings.output_folder = p,
        "output_switch2" => g.settings.output_folder_switch2 = p,
        "output_3ds" => g.settings.output_folder3ds = p,
        "switch2_downloads" => g.settings.switch2_downloads_folder = p,
        "switch2_mods" => g.settings.switch2_mods_folder = p,
        "sdmc_archive" => g.settings.sdmc_archive_folder = p,
        "watch_switch" => g.settings.watch_folder_switch = p,
        "watch_3ds" => g.settings.watch_folder3ds = p,
        "rutracker_dl" => g.settings.ru_tracker_download_folder = p,
        "catalog" => {
            if !g.settings.catalog_folders.contains(&p) {
                g.settings.catalog_folders.push(p.clone());
                g.settings.catalog_recursive_folders.push(p);
            }
            added_catalog = true;
        }
        _ => g.settings.output_folder = p,
    }
    let _ = crate::storage::save_settings(&g.paths, &g.settings);
    drop(g);
    h.ctrl.push_state();
    if added_catalog {
        h.ctrl.trigger_catalog_scan();
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_onTurnstileCookies(
    mut env: JNIEnv,
    _class: JClass,
    cf_cookie: JString,
    user_agent: JString,
) {
    let Some(h) = SERVER.get() else { return; };
    let ck = jstr(&mut env, cf_cookie);
    let ua = jstr(&mut env, user_agent);
    let mut g = h.ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
    if !ck.is_empty() { g.settings.ru_tracker_cf_clearance = crate::storage::protect_secret(&ck); }
    if !ua.is_empty() { g.settings.ru_tracker_user_agent = ua; }
    let _ = crate::storage::save_settings(&g.paths, &g.settings);
    drop(g);
    h.ctrl.push_state();
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_getActiveTaskCount(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    let Some(h) = SERVER.get() else { return 0; };
    let task_count = h.ctrl.active_summary().0;
    let sender_count = h
        .ctrl
        .sender_state
        .lock()
        .map(|s| if s.running { 1usize } else { 0usize })
        .unwrap_or(0);
    let transfer_count = h
        .ctrl
        .inner
        .lock()
        .map(|g| {
            g.transfers
                .iter()
                .filter(|t| {
                    !t.paused
                        && matches!(
                            t.stage.as_str(),
                            "downloading" | "metadata" | "queued" | "seeding"
                        )
                })
                .count()
        })
        .unwrap_or(0);
    (task_count + sender_count + transfer_count) as jint
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_getActiveTaskLabel(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let label = SERVER
        .get()
        .map(|h| {
            let (t_count, t_label) = h.ctrl.active_summary();
            if t_count > 0 && !t_label.is_empty() {
                return t_label;
            }
            if let Ok(g) = h.ctrl.inner.lock() {
                if let Some(tr) = g.transfers.iter().find(|t| {
                    !t.paused
                        && matches!(
                            t.stage.as_str(),
                            "downloading" | "metadata" | "queued" | "seeding"
                        )
                }) {
                    return if tr.title.is_empty() {
                        tr.stage.clone()
                    } else {
                        tr.title.clone()
                    };
                }
            }
            if h.ctrl
                .sender_state
                .lock()
                .map(|s| s.running)
                .unwrap_or(false)
            {
                return "DBI HTTP Server".to_string();
            }
            String::new()
        })
        .unwrap_or_default();
    env.new_string(&label).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_startAllTasks(_env: JNIEnv, _class: JClass) {
    if let Some(h) = SERVER.get() { h.ctrl.start_all_tasks(); }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_pauseAllTasks(_env: JNIEnv, _class: JClass) {
    if let Some(h) = SERVER.get() { h.ctrl.pause_all(); }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_cancelAllTasks(_env: JNIEnv, _class: JClass) {
    if let Some(h) = SERVER.get() { h.ctrl.cancel_all(); }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_stopServers(_env: JNIEnv, _class: JClass) {
    if let Some(h) = SERVER.get() { h.ctrl.stop_console_sender(); }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_onAndroidTorrentUpdate(
    mut env: JNIEnv,
    _class: JClass,
    updates_json: JString,
) {
    let Some(h) = SERVER.get() else { return; };
    let raw = jstr(&mut env, updates_json);
    let Ok(list) = serde_json::from_str::<Vec<serde_json::Value>>(&raw) else { return; };
    let mut to_auto_build = Vec::new();
    {
        let mut g = h.ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
        for item in list {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if id.is_empty() { continue; }
            if let Some(tr) = g.transfers.iter_mut().find(|t| t.id == id) {
                if let Some(p) = item.get("progress").and_then(|v| v.as_f64()) { tr.progress = p as f32; }
                if let Some(d) = item.get("downloaded").and_then(|v| v.as_u64()) { tr.downloaded = d; }
                if let Some(t) = item.get("total").and_then(|v| v.as_u64()) { tr.total = t; }
                if let Some(u) = item.get("uploaded").and_then(|v| v.as_u64()) { tr.uploaded = u; }
                if let Some(db) = item.get("downBps").and_then(|v| v.as_u64()) { tr.down_bps = db; }
                if let Some(ub) = item.get("upBps").and_then(|v| v.as_u64()) { tr.up_bps = ub; }
                if let Some(pr) = item.get("peers").and_then(|v| v.as_u64()) { tr.peers = pr as u32; }
                if let Some(st) = item.get("stage").and_then(|v| v.as_str()) {
                    tr.stage = st.to_string();
                    tr.seeding = st == "seeding";
                    tr.paused = st == "paused";
                    if (st == "seeding" || st == "completed") && tr.auto_build && !tr.auto_built {
                        tr.auto_built = true;
                        to_auto_build.push((
                            tr.save_dir.clone(),
                            tr.target_format.clone(),
                            tr.delete_source,
                            tr.cloud_paths.clone(),
                            tr.local_paths.clone(),
                            tr.slots_json.clone(),
                            tr.file_slot_map.clone(),
                        ));
                    }
                }
            }
        }
    }
    h.ctrl.emit_transfers();
    for (dir, fmt, del_src, cloud_paths, local_paths, slots_json, file_slot_map) in to_auto_build {
        let ctrl_c = h.ctrl.clone();
        h.ctrl.rt.spawn(async move {
            ctrl_c.spawn_auto_build_job(dir, fmt, del_src, cloud_paths, local_paths, slots_json, file_slot_map).await;
        });
    }
}

/// Syncs restored Android seeding entries into `AppInner::transfers` and emits `__TRANSFERS__`.
#[cfg(target_os = "android")]
pub fn android_sync_restored_seeds(seeds_json: &str) {
    let Some(h) = SERVER.get() else { return; };
    let Ok(list) = serde_json::from_str::<Vec<serde_json::Value>>(seeds_json) else { return; };
    let mut any_active = false;
    {
        let mut g = h.ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
        for item in list {
            let ih = item.get("infoHash").and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase();
            let raw_id = item.get("id").and_then(|v| v.as_str()).unwrap_or("").trim();
            let id = if !raw_id.is_empty() {
                raw_id.to_string()
            } else if !ih.is_empty() {
                format!("seed_{}", &ih[..ih.len().min(12)])
            } else {
                continue;
            };
            let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let save_dir = item.get("saveDir").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let total = item.get("total").and_then(|v| v.as_u64()).unwrap_or(0);
            let downloaded = item.get("downloaded").and_then(|v| v.as_u64()).unwrap_or(total);
            let uploaded = item.get("uploaded").and_then(|v| v.as_u64()).unwrap_or(0);
            let progress = item.get("progress").and_then(|v| v.as_f64()).unwrap_or(100.0) as f32;
            let paused = item.get("paused").and_then(|v| v.as_bool()).unwrap_or(false);
            let seeding = item.get("seeding").and_then(|v| v.as_bool()).unwrap_or(!paused);
            let stage = item
                .get("stage")
                .and_then(|v| v.as_str())
                .unwrap_or(if paused { "paused" } else { "seeding" })
                .to_string();
            if !paused && seeding {
                any_active = true;
            }
            if let Some(existing) = g.transfers.iter_mut().find(|t| {
                t.id == id || (!ih.is_empty() && t.info_hash.eq_ignore_ascii_case(&ih))
            }) {
                existing.id = id;
                if !title.is_empty() { existing.title = title; }
                if !save_dir.is_empty() { existing.save_dir = save_dir; }
                existing.stage = stage;
                existing.paused = paused;
                existing.seeding = seeding;
                if total > 0 { existing.total = total; }
                if downloaded > 0 { existing.downloaded = downloaded; }
                if uploaded > existing.uploaded { existing.uploaded = uploaded; }
                existing.progress = progress;
            } else {
                g.transfers.push(crate::models::RuTrackerTransfer {
                    id,
                    info_hash: ih,
                    title,
                    stage,
                    progress,
                    downloaded,
                    total,
                    uploaded,
                    paused,
                    seeding,
                    save_dir,
                    ..Default::default()
                });
            }
        }
    }
    h.ctrl.emit_transfers();
    if any_active {
        h.ctrl.host.emit_event(UserEvent::EvalJs(
            json!({ "action": "ensureBackgroundService" }).to_string(),
        ));
    }
}

#[cfg(not(target_os = "android"))]
pub fn android_sync_restored_seeds(_seeds_json: &str) {}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_storm_switchbox_RustCore_syncRestoredSeeds(
    mut env: JNIEnv,
    _class: JClass,
    seeds_json: JString,
) {
    let raw = jstr(&mut env, seeds_json);
    android_sync_restored_seeds(&raw);
}
