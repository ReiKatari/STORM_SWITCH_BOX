//! Native Win32 system tray icon ("STORM SWITCH BOX") with theme-synced context menu.
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::{Arc, Mutex};

use tao::event_loop::EventLoopProxy;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, GetWindowLongPtrW, LoadImageW, PostMessageW, PostQuitMessage,
    RegisterClassW, SetForegroundWindow, SetWindowLongPtrW, TrackPopupMenu, TranslateMessage,
    GWLP_USERDATA, HICON, IMAGE_ICON, LR_DEFAULTSIZE, LR_LOADFROMFILE, MF_SEPARATOR, MF_STRING,
    MSG, TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_DESTROY, WM_LBUTTONDBLCLK,
    WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW,
};

use crate::models::UserEvent;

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

struct TrayCtx {
    proxy: EventLoopProxy<UserEvent>,
    lang: Arc<Mutex<String>>,
    nid: NOTIFYICONDATAW,
}

pub struct TrayHandle {
    hwnd: isize,
    lang: Arc<Mutex<String>>,
}

impl TrayHandle {
    pub fn spawn(proxy: EventLoopProxy<UserEvent>, initial_lang: String) -> Self {
        let lang = Arc::new(Mutex::new(initial_lang));
        let lang_bg = lang.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || unsafe {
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
                0, 0, 0, 0,
                ptr::null_mut(),
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            let icon_path = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("Assets").join("AppIcon.ico")))
                .unwrap_or_default();
            let hicon = if icon_path.is_file() {
                LoadImageW(ptr::null_mut(), wide(&icon_path.to_string_lossy()).as_ptr(), IMAGE_ICON, 0, 0, LR_LOADFROMFILE | LR_DEFAULTSIZE) as HICON
            } else {
                ptr::null_mut()
            };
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

            let ctx = Box::into_raw(Box::new(TrayCtx { proxy, lang: lang_bg, nid }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx as isize);
            let _ = tx.send(hwnd as isize);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let ctx_box = Box::from_raw(ctx);
            Shell_NotifyIconW(NIM_DELETE, &ctx_box.nid);
        });
        let hwnd = rx.recv().unwrap_or(0);
        Self { hwnd, lang }
    }

    pub fn set_language(&self, new_lang: &str) {
        if let Ok(mut g) = self.lang.lock() {
            *g = new_lang.to_string();
        }
    }

    pub fn shutdown(&self) {
        if self.hwnd != 0 {
            unsafe { PostMessageW(self.hwnd as HWND, WM_EXIT_TRAY, 0, 0); }
        }
    }
}

fn labels(lang: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    match lang {
        "de" => ("STORM SWITCH BOX öffnen", "Alle starten", "Pause", "Nach Updates suchen", "Beenden"),
        "en" => ("Open STORM SWITCH BOX", "Start All", "Pause", "Check Updates", "Exit"),
        "es" => ("Abrir STORM SWITCH BOX", "Iniciar todo", "Pausa", "Buscar actualizaciones", "Salir"),
        "fr" => ("Ouvrir STORM SWITCH BOX", "Tout démarrer", "Pause", "Vérifier les mises à jour", "Quitter"),
        "it" => ("Apri STORM SWITCH BOX", "Avvia tutto", "Pausa", "Controlla aggiornamenti", "Esci"),
        "pt-BR" => ("Abrir STORM SWITCH BOX", "Iniciar tudo", "Pausar", "Verificar atualizações", "Sair"),
        "vi" => ("Mở STORM SWITCH BOX", "Bắt đầu tất cả", "Tạm dừng", "Kiểm tra cập nhật", "Thoát"),
        "be" => ("Адкрыць STORM SWITCH BOX", "Запусціць усе", "Паўза", "Праверыць абнаўленні", "Выхад"),
        "ru" => ("Развернуть STORM SWITCH BOX", "Запустить все задачи", "Пауза", "Проверить обновления", "Выход"),
        "uk" => ("Розгорнути STORM SWITCH BOX", "Запустити всі", "Пауза", "Перевірити оновлення", "Вихід"),
        "ur" => ("STORM SWITCH BOX کھولیں", "سب شروع کریں", "وقفہ", "اپڈیٹس چیک کریں", "باہر نکلیں"),
        "ar" => ("فتح STORM SWITCH BOX", "بدء الكل", "إيقاف مؤقت", "التحقق من التحديثات", "خروج"),
        "hi" => ("STORM SWITCH BOX खोलें", "सभी शुरू करें", "रोकें", "अपडेट जांचें", "बाहर निकलें"),
        "bn" => ("STORM SWITCH BOX খুলুন", "সব শুরু করুন", "বিরতি", "আপডেট পরীক্ষা করুন", "প্রস্থান"),
        "ja" => ("STORM SWITCH BOX を開く", "すべて開始", "一時停止", "アップデートを確認", "終了"),
        "zh" => ("打开 STORM SWITCH BOX", "全部开始", "暂停", "检查更新", "退出"),
        _ => ("Open STORM SWITCH BOX", "Start All", "Pause", "Check Updates", "Exit"),
    }
}

unsafe extern "system" fn tray_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_EXIT_TRAY => {
            PostQuitMessage(0);
            0
        }
        WM_TRAY_ICON => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayCtx;
            if ptr.is_null() { return 0; }
            let ctx = &*ptr;
            let event_code = lp as u32;
            if event_code == WM_LBUTTONDBLCLK || event_code == WM_LBUTTONUP {
                let _ = ctx.proxy.send_event(UserEvent::TrayOpen);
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
