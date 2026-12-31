//! Native Win32 system tray icon ("STORM SWITCH BOX") with theme-synced context menu.
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use tao::event_loop::EventLoopProxy;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, EndMenu, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, LoadImageW, PostMessageW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, SetWindowLongPtrW, TrackPopupMenu, TranslateMessage, GWLP_USERDATA,
    HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LR_DEFAULTSIZE, LR_LOADFROMFILE, MF_SEPARATOR, MF_STRING,
    MSG, TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CANCELMODE, WM_DESTROY, WM_LBUTTONDBLCLK,
    WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};

use crate::models::UserEvent;

const ICON_PNG: &[u8] = include_bytes!("../Assets/icon.png");

const WM_TRAY_ICON: u32 = WM_APP + 60;
const WM_EXIT_TRAY: u32 = WM_APP + 61;
const CMD_OPEN: usize = 1;
const CMD_START: usize = 2;
const CMD_PAUSE: usize = 3;
const CMD_UPDATE: usize = 4;
const CMD_EXIT: usize = 5;

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

unsafe fn load_tray_hicon(hinst: HINSTANCE) -> HICON {
    let icon_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("Assets").join("AppIcon.ico")))
        .unwrap_or_default();
    if icon_path.is_file() {
        let h = LoadImageW(
            ptr::null_mut(),
            wide(&icon_path.to_string_lossy()).as_ptr(),
            IMAGE_ICON,
            0,
            0,
            LR_LOADFROMFILE | LR_DEFAULTSIZE,
        ) as HICON;
        if !h.is_null() {
            return h;
        }
    }
    let res_h = LoadImageW(
        hinst,
        1usize as *const u16,
        IMAGE_ICON,
        0,
        0,
        LR_DEFAULTSIZE,
    ) as HICON;
    if !res_h.is_null() {
        return res_h;
    }
    if let Ok(img) = image::load_from_memory(ICON_PNG) {
        let resized = img.resize_exact(32, 32, image::imageops::FilterType::Lanczos3);
        let mut png_buf = Vec::new();
        if resized
            .write_to(&mut std::io::Cursor::new(&mut png_buf), image::ImageFormat::Png)
            .is_ok()
        {
            let h = CreateIconFromResourceEx(
                png_buf.as_ptr(),
                png_buf.len() as u32,
                1,
                0x0003_0000,
                32,
                32,
                LR_DEFAULTCOLOR,
            );
            if !h.is_null() {
                return h;
            }
        }
    }
    ptr::null_mut()
}

struct TrayCtx {
    proxy: EventLoopProxy<UserEvent>,
    lang: Arc<Mutex<String>>,
    nid: NOTIFYICONDATAW,
    last_open_emit: Mutex<Option<Instant>>,
}

pub struct TrayHandle {
    hwnd: AtomicIsize,
    lang: Arc<Mutex<String>>,
    done: Arc<(Mutex<bool>, Condvar)>,
    join_handle: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl TrayHandle {
    pub fn spawn(proxy: EventLoopProxy<UserEvent>, initial_lang: String) -> Self {
        let lang = Arc::new(Mutex::new(initial_lang));
        let lang_bg = lang.clone();
        let done = Arc::new((Mutex::new(false), Condvar::new()));
        let done_bg = done.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let jh = std::thread::spawn(move || unsafe {
            let class_name = wide("StormSwitchBoxTrayClass");
            let hinst = GetModuleHandleW(ptr::null());
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(tray_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: ptr::null_mut(),
                hCursor: ptr::null_mut(),
                hbrBackground: ptr::null_mut(),
                lpszMenuName: ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                wide("STORM SWITCH BOX").as_ptr(),
                0,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            let hicon = load_tray_hicon(hinst);
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY_ICON;
            nid.hIcon = hicon;
            let tip = wide("STORM SWITCH BOX");
            let n = tip.len().min(nid.szTip.len() - 1);
            nid.szTip[..n].copy_from_slice(&tip[..n]);
            Shell_NotifyIconW(NIM_ADD, &nid);

            let ctx = Box::into_raw(Box::new(TrayCtx {
                proxy,
                lang: lang_bg,
                nid,
                last_open_emit: Mutex::new(None),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx as isize);
            let _ = tx.send(hwnd as isize);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let ctx_box = Box::from_raw(ctx);
            Shell_NotifyIconW(NIM_DELETE, &ctx_box.nid);
            if !ctx_box.nid.hIcon.is_null() {
                DestroyIcon(ctx_box.nid.hIcon);
            }
            let (lock, cv) = &*done_bg;
            if let Ok(mut guard) = lock.lock() {
                *guard = true;
                cv.notify_all();
            }
        });
        let hwnd = rx.recv().unwrap_or(0);
        Self {
            hwnd: AtomicIsize::new(hwnd),
            lang,
            done,
            join_handle: Mutex::new(Some(jh)),
        }
    }

    pub fn set_language(&self, new_lang: &str) {
        if let Ok(mut g) = self.lang.lock() {
            *g = new_lang.to_string();
        }
    }

    pub fn shutdown(&self) {
        let hwnd_val = self.hwnd.swap(0, Ordering::SeqCst);
        if hwnd_val == 0 {
            return;
        }
        unsafe {
            let _ = PostMessageW(hwnd_val as HWND, WM_CANCELMODE, 0, 0);
            let _ = EndMenu();
            let _ = PostMessageW(hwnd_val as HWND, WM_EXIT_TRAY, 0, 0);
        }
        let (lock, cv) = &*self.done;
        let deadline = Instant::now() + Duration::from_millis(1500);
        let mut finished = false;
        if let Ok(mut guard) = lock.lock() {
            while !*guard {
                let rem = deadline.saturating_duration_since(Instant::now());
                if rem.is_zero() {
                    break;
                }
                let (ng, res) = cv.wait_timeout(guard, rem).unwrap_or_else(|e| e.into_inner());
                guard = ng;
                if res.timed_out() {
                    break;
                }
            }
            finished = *guard;
        }
        if finished {
            if let Ok(mut jg) = self.join_handle.lock() {
                if let Some(jh) = jg.take() {
                    let _ = jh.join();
                }
            }
        } else {
            unsafe {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd_val as HWND;
                nid.uID = 1;
                Shell_NotifyIconW(NIM_DELETE, &nid);
            }
        }
    }
}

impl Drop for TrayHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn labels(lang: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    match lang {
        "de" => ("STORM SWITCH BOX öffnen", "Alle starten", "Pause", "Nach Updates suchen", "Beenden"),
        "en" => ("Open STORM SWITCH BOX", "Start all", "Pause", "Check updates", "Exit"),
        "es" => ("Abrir STORM SWITCH BOX", "Iniciar todo", "Pausa", "Buscar actualizaciones", "Salir"),
        "fr" => ("Ouvrir STORM SWITCH BOX", "Tout démarrer", "Pause", "Vérifier les mises à jour", "Quitter"),
        "it" => ("Apri STORM SWITCH BOX", "Avvia tutto", "Pausa", "Controlla aggiornamenti", "Esci"),
        "pt-BR" => ("Abrir STORM SWITCH BOX", "Iniciar tudo", "Pausar", "Verificar atualizações", "Sair"),
        "vi" => ("Mở STORM SWITCH BOX", "Bắt đầu tất cả", "Tạm dừng", "Kiểm tra cập nhật", "Thoát"),
        "be" => ("Адкрыць STORM SWITCH BOX", "Запусціць усе", "Паўза", "Праверыць абнаўленні", "Выхад"),
        "ru" => ("Развернуть STORM SWITCH BOX", "Запустить все", "Пауза", "Проверить обновления", "Выход"),
        "uk" => ("Розгорнути STORM SWITCH BOX", "Запустити всі", "Пауза", "Перевірити оновлення", "Вихід"),
        "ur" => ("STORM SWITCH BOX کھولیں", "سب شروع کریں", "وقفہ", "اپڈیٹس چیک کریں", "باہر نکلیں"),
        "ar" => ("فتح STORM SWITCH BOX", "بدء الكل", "إيقاف مؤقت", "التحقق من التحديثات", "خروج"),
        "hi" => ("STORM SWITCH BOX खोलें", "सभी शुरू करें", "रोकें", "अपडेट जांचें", "बाहर निकलें"),
        "bn" => ("STORM SWITCH BOX খুলুন", "সব শুরু করুন", "বিরতি", "আপডেট পরীক্ষা করুন", "প্রস্থান"),
        "ja" => ("STORM SWITCH BOX を開く", "すべて開始", "一時停止", "アップデートを確認", "終了"),
        "zh" => ("打开 STORM SWITCH BOX", "全部开始", "暂停", "检查更新", "退出"),
        _ => ("Open STORM SWITCH BOX", "Start all", "Pause", "Check updates", "Exit"),
    }
}

unsafe extern "system" fn tray_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_EXIT_TRAY => {
            let _ = EndMenu();
            DestroyWindow(hwnd);
            PostQuitMessage(0);
            0
        }
        WM_TRAY_ICON => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayCtx;
            if ptr.is_null() { return 0; }
            let ctx = &*ptr;
            let event_code = lp as u32;
            if event_code == WM_LBUTTONDBLCLK || event_code == WM_LBUTTONUP {
                let mut should_emit = true;
                if let Ok(mut guard) = ctx.last_open_emit.lock() {
                    let now = Instant::now();
                    if let Some(prev) = *guard {
                        if now.duration_since(prev) < Duration::from_millis(350) {
                            should_emit = false;
                        }
                    }
                    if should_emit {
                        *guard = Some(now);
                    }
                }
                if should_emit {
                    let _ = ctx.proxy.send_event(UserEvent::TrayOpen);
                }
            } else if event_code == WM_RBUTTONUP {
                let mut pt: POINT = std::mem::zeroed();
                GetCursorPos(&mut pt);
                let menu = CreatePopupMenu();
                let lang_str = ctx.lang.lock().map(|s| s.clone()).unwrap_or_default();
                let (l_open, l_start, l_pause, l_upd, l_exit) = labels(&lang_str);
                AppendMenuW(menu, MF_STRING, CMD_OPEN, wide(l_open).as_ptr());
                AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
                AppendMenuW(menu, MF_STRING, CMD_START, wide(l_start).as_ptr());
                AppendMenuW(menu, MF_STRING, CMD_PAUSE, wide(l_pause).as_ptr());
                AppendMenuW(menu, MF_STRING, CMD_UPDATE, wide(l_upd).as_ptr());
                AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
                AppendMenuW(menu, MF_STRING, CMD_EXIT, wide(l_exit).as_ptr());
                SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_RETURNCMD, pt.x, pt.y, 0, hwnd, ptr::null()) as usize;
                let _ = PostMessageW(hwnd, WM_NULL, 0, 0);
                DestroyMenu(menu);
                match cmd {
                    CMD_OPEN => { let _ = ctx.proxy.send_event(UserEvent::TrayOpen); }
                    CMD_START => { let _ = ctx.proxy.send_event(UserEvent::TrayStartAll); }
                    CMD_PAUSE => { let _ = ctx.proxy.send_event(UserEvent::TrayPauseAll); }
                    CMD_UPDATE => { let _ = ctx.proxy.send_event(UserEvent::TrayCheckUpdates); }
                    CMD_EXIT => { let _ = ctx.proxy.send_event(UserEvent::TrayExit); }
                    _ => {}
                }
            }
            let _ = NIM_MODIFY;
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
