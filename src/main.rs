#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::json;
use storm_switch_core::ipc::{AppController, HostBridge};
use storm_switch_core::models::UserEvent;
use storm_switch_core::storage::{self, StoragePaths};
use storm_switch_core::{taskbar, tray, web};
use tao::dpi::{LogicalSize, Size};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, ResizeDirection, WindowBuilder};
use tokio::sync::broadcast;
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, POINT, STILL_ACTIVE};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONULL};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2;
use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, ChangeWindowMessageFilterEx, FindWindowW, MB_ICONERROR,
    MB_OK, MSGFLT_ALLOW, MessageBoxW, SetForegroundWindow, SetProcessDPIAware, ShowWindow,
    SW_RESTORE, SW_SHOW,
};
use wry::{DragDropEvent, WebContext, WebViewBuilder};

const ICON_PNG: &[u8] = include_bytes!("../Assets/icon.png");
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

pub fn parse_cli_args(args: &[String]) -> (String, String, Vec<String>) {
    let mut action = "convert".to_string();
    let mut format = String::new();
    let mut paths = Vec::new();
    let mut positional_only = false;
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];
        if positional_only {
            if !arg.trim().is_empty() {
                paths.push(arg.clone());
            }
            i += 1;
            continue;
        }
        if arg == "--" {
            positional_only = true;
            i += 1;
            continue;
        }
        if let Some(val) = arg.strip_prefix("--action=").or_else(|| arg.strip_prefix("--mode=")) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                action = trimmed.to_ascii_lowercase();
            }
            i += 1;
            continue;
        }
        if arg == "--action" || arg == "--mode" {
            if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                let trimmed = args[i + 1].trim();
                if !trimmed.is_empty() {
                    action = trimmed.to_ascii_lowercase();
                }
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(val) = arg.strip_prefix("--format=") {
            format = val.trim().to_ascii_lowercase();
            i += 1;
            continue;
        }
        if arg == "--format" {
            if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                format = args[i + 1].trim().to_ascii_lowercase();
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if arg.starts_with("--") {
            i += 1;
            continue;
        }
        if !arg.trim().is_empty() {
            paths.push(arg.clone());
        }
        i += 1;
    }

    (action, format, paths)
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn is_silent_bg() -> bool {
    std::env::var_os("STORM_QA_SILENT_BG")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false)
}

fn append_startup_log(msg: &str) {
    use std::io::Write;
    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    let line = format!("[{ts}] {msg}\n");
    let primary = std::env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("STORM SWITCH BOX").join("startup_error.log"));
    if let Some(p) = primary {
        if let Some(parent) = p.parent() {
            if std::fs::create_dir_all(parent).is_ok() {
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
                    if f.write_all(line.as_bytes()).is_ok() {
                        return;
                    }
                }
            }
        }
    }
    let fallback = std::env::temp_dir().join("storm_switch_box_startup_error.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&fallback) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn show_error_dialog(title: &str, message: &str) {
    if is_silent_bg() {
        return;
    }
    let title_w = wide(title);
    let msg_w = wide(message);
    unsafe {
        let _ = MessageBoxW(ptr::null_mut(), msg_w.as_ptr(), title_w.as_ptr(), MB_OK | MB_ICONERROR);
    }
}

fn is_pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut exit_code: u32 = 0;
        let ok = GetExitCodeProcess(handle, &mut exit_code);
        let _ = CloseHandle(handle);
        ok != 0 && exit_code == STILL_ACTIVE as u32
    }
}

fn build_main_webview(
    web_ctx: &mut WebContext,
    url: &str,
    ctrl: AppController,
    window: &tao::window::Window,
) -> wry::Result<wry::WebView> {
    WebViewBuilder::new_with_web_context(web_ctx)
        .with_url(url)
        .with_drag_drop_handler(move |ev| {
            if let DragDropEvent::Drop { paths, position } = ev {
                let strs: Vec<String> = paths.into_iter().map(|p| p.to_string_lossy().to_string()).collect();
                if !strs.is_empty() {
                    // Route drop with client pixel coordinates to JS so drops over #tpOutDir / #tpOutFile / RuTracker slots target those controls!
                    let payload = serde_json::json!({
                        "paths": strs,
                        "x": position.0,
                        "y": position.1,
                    });
                    ctrl.host.emit_event(UserEvent::Toast {
                        kind: "__DESKTOP_DROP__".into(),
                        text: payload.to_string(),
                    });
                }
            }
            true
        })
        .build(window)
}

fn load_window_icon() -> Option<Icon> {
    let img = image::load_from_memory(ICON_PNG).ok()?.resize(64, 64, image::imageops::FilterType::Lanczos3).to_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

struct WindowsHostBridge {
    proxy: EventLoopProxy<UserEvent>,
    events_tx: broadcast::Sender<String>,
    ctrl: Arc<OnceLock<AppController>>,
    tray_handle: Arc<OnceLock<Arc<tray::TrayHandle>>>,
    instance_file: PathBuf,
}

impl WindowsHostBridge {
    fn emit_sse(&self, kind: &str, payload: serde_json::Value) {
        let _ = self.events_tx.send(json!({ "event": kind, "payload": payload }).to_string());
    }
}

impl HostBridge for WindowsHostBridge {
    fn platform(&self) -> &'static str { "windows" }

    fn emit_event(&self, event: UserEvent) {
        match &event {
            UserEvent::PushState(v) => self.emit_sse("state", (**v).clone()),
            UserEvent::Toast { kind, text } => self.emit_sse("toast", json!({ "kind": kind, "text": text })),
            UserEvent::TaskProgress { id, progress, status, log_tail } => {
                self.emit_sse("task_progress", json!({ "id": id, "progress": progress, "status": status, "logTail": log_tail }));
            }
            UserEvent::UpdateCheckDone(info) => self.emit_sse("update_checked", json!(info)),
            UserEvent::UpdateDownloadProgress { downloaded, total, percent, status } => {
                self.emit_sse("update_download", json!({ "downloaded": downloaded, "total": total, "percent": percent, "status": status }));
            }
            _ => {}
        }
        let _ = self.proxy.send_event(event);
    }

    fn pick_files(&self, ctrl: AppController, mode: String) {
        let rt = Arc::clone(&ctrl.rt);
        rt.spawn(async move {
            let m = mode.clone();
            let picked = tokio::task::spawn_blocking(move || {
                let mut dlg = rfd::FileDialog::new();
                if m == "keys" || m == "keys_switch2" || m == "keys_s2_title" || m == "keys_3ds" {
                    dlg = dlg.add_filter("Keys", &["keys", "txt", "bin"]);
                } else if m == "icon" || m == "cover_replace" || m == "cat_cover_file" {
                    dlg = dlg.add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"]);
                } else if m == "audio" {
                    dlg = dlg.add_filter("Audio", &["wav", "bcwav"]);
                } else if m == "torrent" {
                    dlg = dlg.add_filter("Torrent", &["torrent"]);
                } else if m == "emu_exe" {
                    dlg = dlg.add_filter("Emulator Executable", &["exe"]);
                } else if m == "emu_bak" {
                    dlg = dlg.add_filter("Emulator or Backup", &["exe", "bak"]);
                } else {
                    dlg = dlg.add_filter("Nintendo Containers", &[
                        "nsp", "nsz", "xci", "xcz", "nup", "nro", "3ds", "cci", "cxi", "cia",
                        "3dsx", "zcci", "zcxi", "zcia", "z3dsx", "bcci", "bcxi", "bcia", "zip", "7z", "rar", "ips", "bps", "pchtxt",
                    ]);
                }
                dlg.pick_files()
            }).await.ok().flatten();
            if let Some(files) = picked {
                let strs: Vec<String> = files.into_iter().map(|p| p.to_string_lossy().to_string()).collect();
                match mode.as_str() {
                    "keys" | "keys_switch2" | "keys_s2_title" | "keys_3ds" => {
                        if let Some(k) = strs.first() {
                            let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                            match mode.as_str() {
                                "keys_switch2" => g.settings.switch2_keys_path = k.clone(),
                                "keys_s2_title" => g.settings.switch2_title_keys_path = k.clone(),
                                "keys_3ds" => g.settings.keys_path3ds = k.clone(),
                                _ => g.settings.keys_path = k.clone(),
                            }
                            let _ = storage::save_settings(&g.paths, &g.settings);
                            drop(g);
                            ctrl.push_state();
                        }
                    }
                    "icon" | "audio" | "torrent" | "inspector" | "control_in" | "sender" | "multicart" | "mod" | "cat_cover_file" | "attach_mod" | "rt_local" | "cover_replace" | "emu_exe" | "emu_bak" => {
                        ctrl.host.emit_event(UserEvent::Toast {
                            kind: "__PICKED__".into(),
                            text: json!({ "mode": mode, "paths": strs }).to_string(),
                        });
                    }
                    _ => {
                        let op = if mode.is_empty() { "convert" } else { &mode };
                        let (hint_plat, hint_fmt) = ctrl.take_pick_hint();
                        ctrl.add_paths_as_tasks(strs, op, &hint_fmt, hint_plat.as_deref());
                    }
                }
            }
        });
    }

    fn pick_folder(&self, ctrl: AppController, target: String) {
        let rt = Arc::clone(&ctrl.rt);
        rt.spawn(async move {
            let picked = tokio::task::spawn_blocking(|| rfd::FileDialog::new().pick_folder())
                .await.ok().flatten();
            if let Some(folder) = picked {
                let s = folder.to_string_lossy().to_string();
                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                match target.as_str() {
                    "output" => g.settings.output_folder = s,
                    "output_switch2" => g.settings.output_folder_switch2 = s,
                    "output_3ds" => g.settings.output_folder3ds = s,
                    "switch2_downloads" => g.settings.switch2_downloads_folder = s,
                    "switch2_mods" => g.settings.switch2_mods_folder = s,
                    "sdmc_archive" => g.settings.sdmc_archive_folder = s,
                    "watch_switch" => g.settings.watch_folder_switch = s,
                    "watch_3ds" => g.settings.watch_folder3ds = s,
                    "rutracker_dl" => g.settings.ru_tracker_download_folder = s,
                    "extract_dest" | "audit_folder" | "multicart_out" => {
                        drop(g);
                        ctrl.host.emit_event(UserEvent::Toast {
                            kind: "__PICKED__".into(),
                            text: json!({ "mode": target, "paths": [s] }).to_string(),
                        });
                        return;
                    }
                    "catalog" => {
                        if !g.settings.catalog_folders.contains(&s) {
                            g.settings.catalog_folders.push(s.clone());
                            g.settings.catalog_recursive_folders.push(s);
                        }
                    }
                    "add_dir_task" => {
                        drop(g);
                        ctrl.add_paths_as_tasks(vec![s], "pack", "nsp", None);
                        return;
                    }
                    _ => g.settings.output_folder = s,
                }
                let _ = storage::save_settings(&g.paths, &g.settings);
                drop(g);
                ctrl.push_state();
            }
        });
    }

    fn open_external(&self, url: String) {
        if url.starts_with("https://") || url.starts_with("http://") {
            let _ = open::that(&url);
        }
    }

    fn open_turnstile_dialog(&self, url: String) {
        if url.starts_with("https://") || url.starts_with("http://") {
            let _ = self.proxy.send_event(UserEvent::OpenTurnstile(url));
        }
    }

    fn window_cmd(&self, cmd: String) {
        if cmd == "focus" {
            let _ = self.proxy.send_event(UserEvent::TrayOpen);
        } else if cmd == "exit_now" {
            let _ = self.proxy.send_event(UserEvent::TrayExit);
        } else {
            let _ = self.proxy.send_event(UserEvent::EvalJs(format!("__WIN_CMD__:{cmd}")));
        }
    }

    fn on_settings_changed(&self, lang: &str, _theme: &str, _accent: &str) {
        let _ = self.proxy.send_event(UserEvent::EvalJs(format!("__TRAY_LANG__:{lang}")));
    }

    fn install_update_file(&self, path: String) {
        if let Err(e) = open::that(&path) {
            if let Some(c) = self.ctrl.get() {
                c.toast("err", &format!("Failed to launch update installer: {e}"));
            }
            return;
        }
        if let Some(c) = self.ctrl.get() {
            c.shutdown();
        }
        let _ = std::fs::remove_file(&self.instance_file);
        if let Some(th) = self.tray_handle.get() {
            th.shutdown();
        }
        let _ = self.proxy.send_event(UserEvent::TrayExit);
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(600));
            std::process::exit(0);
        });
    }

    fn set_clipboard(&self, text: String) {
        use windows_sys::Win32::Foundation::GlobalFree;
        use windows_sys::Win32::System::DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
        };
        use windows_sys::Win32::System::Memory::{
            GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE,
        };
        let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = utf16.len() * std::mem::size_of::<u16>();
        unsafe {
            let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if hmem.is_null() {
                return;
            }
            let locked = GlobalLock(hmem) as *mut u16;
            if locked.is_null() {
                let _ = GlobalFree(hmem);
                return;
            }
            ptr::copy_nonoverlapping(utf16.as_ptr(), locked, utf16.len());
            let _ = GlobalUnlock(hmem);
            if OpenClipboard(ptr::null_mut()) != 0 {
                let _ = EmptyClipboard();
                if SetClipboardData(13, hmem).is_null() {
                    let _ = GlobalFree(hmem);
                }
                let _ = CloseClipboard();
            } else {
                let _ = GlobalFree(hmem);
            }
        }
    }

    fn show_in_folder(&self, path: String) {
        let _ = std::process::Command::new("explorer")
            .arg(format!("/select,{path}"))
            .spawn();
    }
}

struct HeadlessHostBridge {
    events_tx: broadcast::Sender<String>,
}

impl HostBridge for HeadlessHostBridge {
    fn platform(&self) -> &'static str { "windows" }
    fn emit_event(&self, event: UserEvent) {
        let emit = |kind: &str, payload: serde_json::Value| {
            let _ = self.events_tx.send(json!({ "event": kind, "payload": payload }).to_string());
        };
        match &event {
            UserEvent::PushState(v) => emit("state", (**v).clone()),
            UserEvent::Toast { kind, text } => emit("toast", json!({ "kind": kind, "text": text })),
            UserEvent::TaskProgress { id, progress, status, log_tail } => {
                emit("task_progress", json!({ "id": id, "progress": progress, "status": status, "logTail": log_tail }));
            }
            UserEvent::UpdateCheckDone(info) => emit("update_checked", json!(info)),
            UserEvent::UpdateDownloadProgress { downloaded, total, percent, status } => {
                emit("update_download", json!({ "downloaded": downloaded, "total": total, "percent": percent, "status": status }));
            }
            _ => {}
        }
    }
    fn pick_files(&self, _ctrl: AppController, _mode: String) {}
    fn pick_folder(&self, _ctrl: AppController, _target: String) {}
    fn open_external(&self, _url: String) {}
    fn open_turnstile_dialog(&self, _url: String) {}
    fn window_cmd(&self, _cmd: String) {}
    fn install_update_file(&self, _path: String) {}
    fn set_clipboard(&self, _text: String) {}
    fn show_in_folder(&self, _path: String) {}
}

fn unblock_zone_identifier_async(exe_dir: std::path::PathBuf) {
    if storage::is_protected_program_files(&exe_dir) || !storage::is_dir_writable(&exe_dir) {
        return;
    }
    std::thread::spawn(move || {
        use windows_sys::Win32::Storage::FileSystem::DeleteFileW;
        let strip = |p: &std::path::Path| {
            let s = format!("{}:Zone.Identifier", p.to_string_lossy());
            let w = wide(&s);
            unsafe { let _ = DeleteFileW(w.as_ptr()); }
        };
        if let Ok(rd) = std::fs::read_dir(&exe_dir) {
            for e in rd.filter_map(|x| x.ok()) {
                let p = e.path();
                if p.is_file() {
                    let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
                    if matches!(ext.as_str(), "exe" | "dll" | "pri") {
                        strip(&p);
                    }
                }
            }
        }
        let tools_dir = exe_dir.join("tools");
        if tools_dir.is_dir() {
            for e in walkdir::WalkDir::new(&tools_dir).into_iter().filter_map(|x| x.ok()) {
                if e.file_type().is_file() {
                    let ext = e.path().extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
                    if matches!(ext.as_str(), "exe" | "dll") {
                        strip(e.path());
                    }
                }
            }
        }
    });
}

fn main() {
    // Headless self-test mode
    if std::env::args().any(|a| a == "--self-test") {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let (tx, _) = broadcast::channel(16);
        let (port, token, web_state) = web::start_server(rt.clone(), tx);
        let tmp = std::env::temp_dir().join(format!("storm_selftest_{}", rand::random::<u32>()));
        let paths = StoragePaths::resolve(Some(&tmp));
        let _ = (port, token, web_state, paths);
        println!("STORM_SWITCH_BOX_SELF_TEST_OK");
        let _ = std::fs::remove_dir_all(&tmp);
        return;
    }

    // Headless serve-only mode (for automated Playwright UI verification without opening a GUI window or EventLoop)
    if std::env::args().any(|a| a == "--serve-only") {
        let rt = Arc::new(tokio::runtime::Runtime::new().expect("tokio runtime"));
        let (events_tx, _) = broadcast::channel::<String>(256);
        let (port, token, web_state) = web::start_server(rt.clone(), events_tx.clone());
        let use_tmp = std::env::args().any(|a| a == "--temp-data");
        let custom_dir = use_tmp.then(|| std::env::temp_dir().join(format!("storm_ui_test_{}", rand::random::<u32>())));
        let paths = StoragePaths::resolve(custom_dir.as_deref());
        let host: Arc<dyn HostBridge> = Arc::new(HeadlessHostBridge { events_tx });
        let ctrl = AppController::new(paths, None, host, rt.clone());
        *web_state.ctrl.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctrl);
        println!("READY:{port}:{token}");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    std::panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic payload".to_string()
        };
        let loc = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let msg = format!("PANIC at {loc}: {payload}");
        append_startup_log(&msg);
        show_error_dialog(
            "STORM SWITCH BOX - Startup Error",
            &format!("{msg}\n\nDetails were logged to startup_error.log."),
        );
    }));

    unsafe {
        let h_user32 = GetModuleHandleW(wide("user32.dll").as_ptr());
        let mut dpi_ok = false;
        if !h_user32.is_null() {
            if let Some(func) = GetProcAddress(h_user32, b"SetProcessDpiAwarenessContext\0".as_ptr()) {
                let set_ctx: unsafe extern "system" fn(isize) -> i32 = std::mem::transmute(func);
                dpi_ok = set_ctx(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 as isize) != 0;
            }
        }
        if !dpi_ok {
            let _ = SetProcessDPIAware();
        }
        let _ = SetCurrentProcessExplicitAppUserModelID(wide("STORM.SWITCH.BOX.App").as_ptr());
        let _mutex = CreateMutexW(ptr::null(), 0, wide("Local\\STORM_SWITCH_BOX_SINGLE_INSTANCE_V1").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Forward CLI arg & focus existing instance via instance.json with retries
            let mut handoff_ok = false;
            let mut instance_pid: Option<u32> = None;
            let paths = StoragePaths::resolve(None);
            let inst_file = paths.local_dir.join("instance.json");
            if let Ok(txt) = std::fs::read_to_string(&inst_file) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                    let pid_opt = v.get("pid").and_then(|x| x.as_u64()).map(|x| x as u32);
                    instance_pid = pid_opt;
                    let _ = AllowSetForegroundWindow(pid_opt.unwrap_or(ASFW_ANY));
                    if let (Some(p), Some(t)) = (v.get("port").and_then(|x| x.as_u64()), v.get("token").and_then(|x| x.as_str())) {
                        let raw_args: Vec<String> = std::env::args().skip(1).collect();
                        let (cli_action, cli_format, cli_paths) = parse_cli_args(&raw_args);
                        let first = cli_paths.first().cloned().unwrap_or_default();
                        if let Ok(rt) = tokio::runtime::Runtime::new() {
                            let url = format!("http://127.0.0.1:{p}/api/open-arg");
                            let tok = t.to_string();
                            handoff_ok = rt.block_on(async move {
                                let Ok(c) = reqwest::Client::builder()
                                    .timeout(std::time::Duration::from_secs(2))
                                    .build()
                                else {
                                    return false;
                                };
                                for attempt in 0..4 {
                                    let res = c
                                        .post(&url)
                                        .header("x-storm-token", &tok)
                                        .json(&json!({
                                            "paths": cli_paths,
                                            "path": first,
                                            "action": cli_action,
                                            "format": cli_format,
                                        }))
                                        .send()
                                        .await;
                                    match res {
                                        Ok(resp) => {
                                            let status = resp.status();
                                            let body = resp.json::<serde_json::Value>().await.ok();
                                            if status.is_success() {
                                                let ok_flag = body
                                                    .as_ref()
                                                    .and_then(|b| b.get("ok"))
                                                    .and_then(|x| x.as_bool())
                                                    .unwrap_or(true);
                                                if ok_flag {
                                                    return true;
                                                }
                                            }
                                            let is_init_503 = status.as_u16() == 503
                                                && body
                                                    .as_ref()
                                                    .and_then(|b| b.get("error"))
                                                    .and_then(|x| x.as_str())
                                                    == Some("initializing");
                                            if is_init_503 && attempt + 1 < 4 {
                                                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                                                continue;
                                            }
                                            return false;
                                        }
                                        Err(_) => {
                                            if attempt + 1 < 4 {
                                                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                                                continue;
                                            }
                                            return false;
                                        }
                                    }
                                }
                                false
                            });
                        }
                    }
                }
            }
            if handoff_ok {
                return;
            }
            let existing_hwnd = FindWindowW(ptr::null(), wide("STORM SWITCH BOX").as_ptr());
            if !existing_hwnd.is_null() {
                let _ = ShowWindow(existing_hwnd, SW_SHOW);
                let _ = ShowWindow(existing_hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(existing_hwnd);
                return;
            }
            if instance_pid.map(is_pid_alive).unwrap_or(false) {
                return;
            }
            append_startup_log(&format!(
                "Single-instance mutex returned ERROR_ALREADY_EXISTS, but handoff failed, FindWindowW returned null, and pid {:?} is not alive; continuing startup.",
                instance_pid
            ));
        }
    }

    let rt = Arc::new(tokio::runtime::Runtime::new().expect("tokio runtime"));
    let (events_tx, _) = broadcast::channel::<String>(256);
    let (port, token, web_state) = web::start_server(rt.clone(), events_tx.clone());

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let paths = StoragePaths::resolve(None);
    let instance_file = paths.local_dir.join("instance.json");
    let bridge_ctrl: Arc<OnceLock<AppController>> = Arc::new(OnceLock::new());
    let bridge_tray: Arc<OnceLock<Arc<tray::TrayHandle>>> = Arc::new(OnceLock::new());
    let events_tx_win = events_tx.clone();
    let host: Arc<dyn HostBridge> = Arc::new(WindowsHostBridge {
        proxy: proxy.clone(),
        events_tx,
        ctrl: bridge_ctrl.clone(),
        tray_handle: bridge_tray.clone(),
        instance_file: instance_file.clone(),
    });
    let ctrl = AppController::new(paths.clone(), None, host, rt.clone());
    *web_state.ctrl.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctrl.clone());
    let _ = bridge_ctrl.set(ctrl.clone());
    let _ = std::fs::write(
        &instance_file,
        json!({"port": port, "token": token, "pid": std::process::id()}).to_string(),
    );

    let init_settings = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
    let win_w = init_settings.window_width.clamp(960, 3840) as f64;
    let win_h = init_settings.window_height.clamp(640, 2160) as f64;

    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            unblock_zone_identifier_async(d.to_path_buf());
        }
    }

    let mut wb = WindowBuilder::new()
        .with_title("STORM SWITCH BOX")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(win_w, win_h))
        .with_min_inner_size(Size::Logical(LogicalSize::new(960.0, 640.0)))
        .with_window_icon(load_window_icon());
    if let (Some(wx), Some(wy)) = (init_settings.window_x, init_settings.window_y) {
        let pt = POINT { x: wx.saturating_add(40), y: wy.saturating_add(40) };
        let on_monitor = unsafe { !MonitorFromPoint(pt, MONITOR_DEFAULTTONULL).is_null() };
        if on_monitor {
            wb = wb.with_position(tao::dpi::PhysicalPosition::new(wx, wy));
        }
    }
    if init_settings.window_maximized {
        wb = wb.with_maximized(true);
    }
    let window = wb.build(&event_loop).expect("Failed to create window");

    let hwnd = window.hwnd();
    unsafe {
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(hwnd as HWND, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as *const _, 4);
        // Bypass UIPI for Drag & Drop
        let _ = ChangeWindowMessageFilterEx(hwnd as HWND, 0x0233, MSGFLT_ALLOW, ptr::null_mut());
        let _ = ChangeWindowMessageFilterEx(hwnd as HWND, 0x0049, MSGFLT_ALLOW, ptr::null_mut());
        let _ = ChangeWindowMessageFilterEx(hwnd as HWND, 0x004A, MSGFLT_ALLOW, ptr::null_mut());
    }

    let tb = taskbar::TaskbarController::new();
    let tray_handle = Arc::new(tray::TrayHandle::spawn(proxy.clone(), init_settings.language.clone()));
    let _ = bridge_tray.set(tray_handle.clone());

    let wv2_dir = paths.webview_dir.clone();
    let _ = std::fs::create_dir_all(&wv2_dir);
    let mut web_ctx = WebContext::new(Some(wv2_dir));
    let url = format!("http://127.0.0.1:{port}/?token={token}");

    let _webview = match build_main_webview(&mut web_ctx, &url, ctrl.clone(), &window) {
        Ok(wv) => wv,
        Err(first_err) => {
            append_startup_log(&format!("Primary WebView2 build failed: {first_err}"));
            let fallback_dir = std::env::temp_dir().join(format!("STORM_SWITCH_BOX_WebView2_{}", std::process::id()));
            let _ = std::fs::create_dir_all(&fallback_dir);
            let mut fallback_ctx = WebContext::new(Some(fallback_dir));
            match build_main_webview(&mut fallback_ctx, &url, ctrl.clone(), &window) {
                Ok(wv) => wv,
                Err(second_err) => {
                    let msg = format!(
                        "Failed to initialize Microsoft Edge WebView2 Runtime.\n\nPrimary error: {first_err}\nFallback error: {second_err}\n\nPlease install or repair Microsoft Edge WebView2 Runtime and try again."
                    );
                    append_startup_log(&msg);
                    show_error_dialog("STORM SWITCH BOX - WebView2 Runtime Error", &msg);
                    tray_handle.shutdown();
                    ctrl.shutdown();
                    let _ = std::fs::remove_file(&instance_file);
                    std::process::exit(1);
                }
            }
        }
    };

    // Process CLI file arguments
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let (cli_action, cli_format, cli_paths) = parse_cli_args(&raw_args);
    let cli_files: Vec<String> = cli_paths.into_iter().filter(|a| std::path::Path::new(a).exists()).collect();
    if !cli_files.is_empty() {
        ctrl.add_paths_as_tasks(cli_files, &cli_action, &cli_format, None);
    }

    #[derive(Clone, Copy)]
    struct GeomSnap {
        is_max: bool,
        width: i32,
        height: i32,
        x: Option<i32>,
        y: Option<i32>,
    }

    let (geom_tx, geom_rx) = std::sync::mpsc::channel::<GeomSnap>();
    let geom_ctrl = ctrl.clone();
    std::thread::spawn(move || {
        let debounce = std::time::Duration::from_millis(600);
        while let Ok(mut latest) = geom_rx.recv() {
            loop {
                match geom_rx.recv_timeout(debounce) {
                    Ok(next) => latest = next,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => break,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            let mut g = geom_ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.settings.window_maximized = latest.is_max;
            if !latest.is_max {
                if latest.width >= 640 && latest.height >= 480 {
                    g.settings.window_width = latest.width;
                    g.settings.window_height = latest.height;
                }
                if let Some(x) = latest.x {
                    g.settings.window_x = Some(x);
                }
                if let Some(y) = latest.y {
                    g.settings.window_y = Some(y);
                }
            }
            let _ = storage::save_settings(&g.paths, &g.settings);
        }
    });

    let win_arc = Arc::new(Mutex::new(window));
    let mut auth_win: Option<(tao::window::WindowId, tao::window::Window, wry::WebView, String)> = None;
    let wv2_auth_dir = paths.webview_dir.clone();
    event_loop.run(move |event, el_target, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::Moved(_), .. } => {
                if let Ok(w) = win_arc.try_lock() {
                    if !w.is_minimized() {
                        let is_max = w.is_maximized();
                        let (width, height, x, y) = if !is_max {
                            let sf = w.scale_factor();
                            let sz = w.inner_size().to_logical::<f64>(sf);
                            let pos = w.outer_position().ok();
                            (
                                sz.width.round() as i32,
                                sz.height.round() as i32,
                                pos.map(|p| p.x),
                                pos.map(|p| p.y),
                            )
                        } else {
                            (0, 0, None, None)
                        };
                        let _ = geom_tx.send(GeomSnap { is_max, width, height, x, y });
                    }
                }
            }
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } => {
                if let Some((aid, _, ref awv, ref aurl)) = auth_win {
                    if aid == window_id {
                        if let Ok(cookies) = awv.cookies_for_url(aurl) {
                            let mut cf = String::new();
                            let mut bb = String::new();
                            for c in cookies {
                                if c.name() == "cf_clearance" { cf = format!("cf_clearance={}", c.value()); }
                                if c.name() == "bb_session" { bb = format!("bb_session={}", c.value()); }
                            }
                            if !cf.is_empty() || !bb.is_empty() {
                                let mut g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                                if !cf.is_empty() { g.settings.ru_tracker_cf_clearance = storage::protect_secret(&cf); }
                                if !bb.is_empty() { g.settings.ru_tracker_cookie = storage::protect_secret(&bb); }
                                let _ = storage::save_settings(&g.paths, &g.settings);
                                drop(g);
                                ctrl.push_state();
                                ctrl.toast("ok", "RuTracker cookies saved");
                            }
                        }
                        auth_win = None;
                        return;
                    }
                }
                let min_tray = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.minimize_to_tray_on_close;
                if min_tray {
                    if let Ok(w) = win_arc.lock() { w.set_visible(false); }
                } else {
                    let _ = events_tx_win.send(json!({ "event": "exit_confirm", "payload": {} }).to_string());
                }
            }
            Event::UserEvent(UserEvent::OpenTurnstile(target_url)) => {
                if auth_win.is_none() {
                    if let Ok(aw) = WindowBuilder::new()
                        .with_title("STORM SWITCH BOX - RuTracker / Cloudflare")
                        .with_inner_size(LogicalSize::new(980.0, 720.0))
                        .with_window_icon(load_window_icon())
                        .build(el_target)
                    {
                        let aid = aw.id();
                        let mut ctx = WebContext::new(Some(wv2_auth_dir.clone()));
                        if let Ok(awv) = WebViewBuilder::new_with_web_context(&mut ctx)
                            .with_url(&target_url)
                            .build(&aw)
                        {
                            auth_win = Some((aid, aw, awv, target_url));
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::TrayOpen) => {
                if let Ok(w) = win_arc.lock() {
                    w.set_visible(true);
                    w.set_minimized(false);
                    unsafe {
                        ShowWindow(hwnd as HWND, SW_SHOW);
                        ShowWindow(hwnd as HWND, SW_RESTORE);
                        SetForegroundWindow(hwnd as HWND);
                    }
                    w.set_focus();
                }
            }
            Event::UserEvent(UserEvent::TrayStartAll) => ctrl.start_all_tasks(),
            Event::UserEvent(UserEvent::TrayPauseAll) => ctrl.pause_all(),
            Event::UserEvent(UserEvent::TrayCheckUpdates) => {
                let bg = ctrl.clone();
                ctrl.rt.spawn(async move {
                    let info = storm_switch_core::services::updater::check_for_updates().await;
                    bg.inner.lock().unwrap_or_else(|e| e.into_inner()).last_update = Some(info.clone());
                    bg.host.emit_event(UserEvent::UpdateCheckDone(info));
                });
            }
            Event::UserEvent(UserEvent::TrayExit) => {
                tray_handle.shutdown();
                ctrl.shutdown();
                let _ = std::fs::remove_file(&instance_file);
                *flow = ControlFlow::Exit;
            }
            Event::LoopDestroyed => {
                tray_handle.shutdown();
                ctrl.shutdown();
                let _ = std::fs::remove_file(&instance_file);
            }
            Event::UserEvent(UserEvent::TaskProgress { progress, status, .. }) => {
                if status == "failed" {
                    tb.set_error(hwnd);
                } else if status == "paused" {
                    tb.set_paused(hwnd);
                } else {
                    tb.set_progress(hwnd, progress as u64, 100);
                }
            }
            Event::UserEvent(UserEvent::EvalJs(cmd)) => {
                if let Some(new_lang) = cmd.strip_prefix("__TRAY_LANG__:") {
                    tray_handle.set_language(new_lang);
                } else if let Some(action) = cmd.strip_prefix("__WIN_CMD__:") {
                    if let Ok(w) = win_arc.lock() {
                        match action {
                            "minimize" => w.set_minimized(true),
                            "maximize" => w.set_maximized(!w.is_maximized()),
                            "to_tray" => w.set_visible(false),
                            "drag" => { let _ = w.drag_window(); }
                            "resize_n" => { let _ = w.drag_resize_window(ResizeDirection::North); }
                            "resize_s" => { let _ = w.drag_resize_window(ResizeDirection::South); }
                            "resize_e" => { let _ = w.drag_resize_window(ResizeDirection::East); }
                            "resize_w" => { let _ = w.drag_resize_window(ResizeDirection::West); }
                            "resize_ne" => { let _ = w.drag_resize_window(ResizeDirection::NorthEast); }
                            "resize_nw" => { let _ = w.drag_resize_window(ResizeDirection::NorthWest); }
                            "resize_se" => { let _ = w.drag_resize_window(ResizeDirection::SouthEast); }
                            "resize_sw" => { let _ = w.drag_resize_window(ResizeDirection::SouthWest); }
                            "close" => {
                                let min_tray = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.minimize_to_tray_on_close;
                                if min_tray {
                                    w.set_visible(false);
                                } else {
                                    let _ = events_tx_win.send(json!({ "event": "exit_confirm", "payload": {} }).to_string());
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::parse_cli_args;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_cli_args_defaults_and_flags() {
        let (action, fmt, paths) = parse_cli_args(&args(&["game1.nsp", "game2.xci"]));
        assert_eq!(action, "convert");
        assert_eq!(fmt, "");
        assert_eq!(paths, vec!["game1.nsp", "game2.xci"]);

        let (action, fmt, paths) = parse_cli_args(&args(&[
            "--action", "multi",
            "--format", "NSZ",
            "base.nsp",
            "upd.nsp",
        ]));
        assert_eq!(action, "multi");
        assert_eq!(fmt, "nsz");
        assert_eq!(paths, vec!["base.nsp", "upd.nsp"]);

        let (action, fmt, paths) = parse_cli_args(&args(&[
            "--mode=unpack",
            "--format=cia",
            "--temp-data",
            "rom.3ds",
            "--",
            "--weird-name.nsp",
        ]));
        assert_eq!(action, "unpack");
        assert_eq!(fmt, "cia");
        assert_eq!(paths, vec!["rom.3ds", "--weird-name.nsp"]);

        let (action, fmt, paths) = parse_cli_args(&args(&["--action=Verify", "--action", "--format"]));
        assert_eq!(action, "verify");
        assert_eq!(fmt, "");
        assert!(paths.is_empty());
    }
}
