#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::json;
use storm_switch_core::ipc::{AppController, HostBridge};
use storm_switch_core::models::{SnapMaxRect, UserEvent};
use storm_switch_core::storage::{self, StoragePaths};
use storm_switch_core::{taskbar, tray, web};
use tao::dpi::{LogicalSize, Size};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Fullscreen, Icon, WindowBuilder};
use tokio::sync::broadcast;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT,
    STILL_ACTIVE, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetMonitorInfoW, GetStockObject, MonitorFromPoint, MonitorFromRect,
    ScreenToClient, HBRUSH, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL,
    MONITOR_DEFAULTTOPRIMARY, NULL_BRUSH, PAINTSTRUCT,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
    REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, GetExitCodeProcess, OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForSystem, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, CallWindowProcW, ChangeWindowMessageFilterEx,
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumChildWindows, EnumWindows, GetClassNameW,
    GetClientRect, GetCursorPos, GetWindowLongPtrW, GetWindowLongW, GetWindowTextW, IsIconic,
    IsWindow, LoadCursorW, MB_ICONERROR, MB_OK, MSGFLT_ALLOW, MessageBoxW, RegisterClassExW,
    SendMessageW, SetCursor, SetForegroundWindow, SetProcessDPIAware, SetWindowLongPtrW,
    SetWindowLongW, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, GWL_EXSTYLE, GWL_STYLE,
    GWLP_WNDPROC, HTMAXBUTTON, HWND_TOP, IDC_HAND, SW_HIDE, SW_RESTORE, SW_SHOW, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, WM_COPYDATA,
    WM_DROPFILES, WM_ERASEBKGND, WM_NCDESTROY, WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
    WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_NCPAINT, WM_PAINT, WM_SETCURSOR, WM_SIZE,
    WM_WINDOWPOSCHANGED, WNDCLASSEXW, WS_CHILD, WS_CLIPSIBLINGS, WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX,
    WS_MINIMIZEBOX, WS_THICKFRAME, WS_VISIBLE,
};
use wry::{DragDropEvent, WebContext, WebViewBuilder};

const ICON_PNG: &[u8] = include_bytes!("../Assets/icon.png");
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const WM_COPYGLOBALDATA: u32 = 0x0049;
const SNAP_OVERLAY_CLASS_NAME: &str = "STORM_SNAP_MAX_OVERLAY";

#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hwnd: HWND, f_accept: i32);
    fn DragQueryFileW(hdrop: *mut std::ffi::c_void, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    fn DragFinish(hdrop: *mut std::ffi::c_void);
}

#[link(name = "ole32")]
extern "system" {
    fn RevokeDragDrop(hwnd: HWND) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(
        process_handle: *mut std::ffi::c_void,
        desired_access: u32,
        token_handle: *mut *mut std::ffi::c_void,
    ) -> i32;
    fn GetTokenInformation(
        token_handle: *mut std::ffi::c_void,
        token_information_class: u32,
        token_information: *mut std::ffi::c_void,
        token_information_length: u32,
        return_length: *mut u32,
    ) -> i32;
}

fn is_process_elevated() -> bool {
    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_ELEVATION_CLASS: u32 = 20;
    unsafe {
        let mut token: *mut std::ffi::c_void = ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 || token.is_null() {
            return false;
        }
        let mut elevated: u32 = 0;
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION_CLASS,
            &mut elevated as *mut u32 as *mut std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
            &mut ret_len,
        );
        let _ = CloseHandle(token);
        ok != 0 && elevated != 0
    }
}

#[inline]
fn decode_lparam_screen_pt(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam as u32 & 0xFFFF) as i16 as i32,
        y: ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32,
    }
}

struct SubclassState {
    orig_wndproc: isize,
    proxy: EventLoopProxy<UserEvent>,
    snap_rect: Mutex<SnapMaxRect>,
    snap_overlay_hwnd: AtomicIsize,
    snap_hovered: AtomicBool,
    snap_pressed: AtomicBool,
}

static SUBCLASS_STATE: OnceLock<SubclassState> = OnceLock::new();
static SNAP_OVERLAY_CLASS_INIT: OnceLock<()> = OnceLock::new();

fn emit_snap_visual_state(sc: &SubclassState, state: &str) {
    let _ = sc.proxy.send_event(UserEvent::EvalJs(format!(
        "__EVAL_JS__:window.__stormSnapMaxState && window.__stormSnapMaxState('{state}');"
    )));
}

fn reset_snap_interaction(sc: &SubclassState) {
    let was_h = sc.snap_hovered.swap(false, Ordering::Relaxed);
    let was_p = sc.snap_pressed.swap(false, Ordering::Relaxed);
    if was_h || was_p {
        emit_snap_visual_state(sc, "idle");
    }
}

unsafe fn is_screen_point_in_max_btn(root_hwnd: HWND, lparam: LPARAM) -> bool {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return false;
    };
    let rect = sc.snap_rect.lock().map(|g| *g).unwrap_or_default();
    if !rect.visible || rect.w <= 0 || rect.h <= 0 {
        return false;
    }
    let mut pt = decode_lparam_screen_pt(lparam);
    if ScreenToClient(root_hwnd, &mut pt) == 0 {
        return false;
    }
    rect.contains_client_point(pt.x, pt.y)
}

unsafe extern "system" fn snap_overlay_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let _ = BeginPaint(hwnd, &mut ps);
            let _ = EndPaint(hwnd, &ps);
            return 0;
        }
        WM_NCPAINT => return 0,
        WM_NCHITTEST => return HTMAXBUTTON as LRESULT,
        WM_SETCURSOR => {
            let cur = LoadCursorW(ptr::null_mut(), IDC_HAND);
            if !cur.is_null() {
                SetCursor(cur);
                return 1;
            }
        }
        WM_NCMOUSEMOVE => {
            if let Some(sc) = SUBCLASS_STATE.get() {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_NONCLIENT | TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                if !sc.snap_hovered.swap(true, Ordering::Relaxed) {
                    emit_snap_visual_state(sc, "hover");
                }
            }
        }
        WM_NCMOUSELEAVE => {
            if let Some(sc) = SUBCLASS_STATE.get() {
                reset_snap_interaction(sc);
            }
            return 0;
        }
        WM_NCLBUTTONDOWN => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SUBCLASS_STATE.get() {
                    sc.snap_pressed.store(true, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "active");
                }
                return 0;
            }
        }
        WM_NCLBUTTONUP => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SUBCLASS_STATE.get() {
                    let was_pressed = sc.snap_pressed.swap(false, Ordering::Relaxed);
                    if was_pressed {
                        sc.snap_hovered.store(false, Ordering::Relaxed);
                        emit_snap_visual_state(sc, "idle");
                        let _ = sc.proxy.send_event(UserEvent::EvalJs("__WIN_CMD__:maximize".to_string()));
                    } else {
                        emit_snap_visual_state(sc, "hover");
                    }
                }
                return 0;
            }
        }
        WM_NCLBUTTONDBLCLK => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SUBCLASS_STATE.get() {
                    reset_snap_interaction(sc);
                    let _ = sc.proxy.send_event(UserEvent::EvalJs("__WIN_CMD__:maximize".to_string()));
                }
                return 0;
            }
        }
        WM_NCDESTROY => {
            if let Some(sc) = SUBCLASS_STATE.get() {
                let _ = sc.snap_overlay_hwnd.compare_exchange(
                    hwnd as isize,
                    0,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                );
            }
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn ensure_snap_overlay_class() {
    SNAP_OVERLAY_CLASS_INIT.get_or_init(|| unsafe {
        let class_w = wide(SNAP_OVERLAY_CLASS_NAME);
        let hinst = GetModuleHandleW(ptr::null());
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(snap_overlay_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_HAND),
            hbrBackground: GetStockObject(NULL_BRUSH) as HBRUSH,
            lpszMenuName: ptr::null(),
            lpszClassName: class_w.as_ptr(),
            hIconSm: ptr::null_mut(),
        };
        let _ = RegisterClassExW(&wc);
    });
}

fn sync_snap_overlay_hwnd(root_hwnd: isize, rect: SnapMaxRect) {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return;
    };
    let prev_rect = if let Ok(mut guard) = sc.snap_rect.lock() {
        let prev = *guard;
        *guard = rect;
        prev
    } else {
        SnapMaxRect::default()
    };

    let parent = root_hwnd as HWND;
    if parent.is_null() {
        return;
    }

    unsafe {
        let mut overlay = sc.snap_overlay_hwnd.load(Ordering::Relaxed) as HWND;
        if !overlay.is_null() && IsWindow(overlay) == 0 {
            sc.snap_overlay_hwnd.store(0, Ordering::Relaxed);
            overlay = ptr::null_mut();
        }

        if !rect.visible || rect.w <= 0 || rect.h <= 0 {
            if !overlay.is_null() {
                ShowWindow(overlay, SW_HIDE);
            }
            reset_snap_interaction(sc);
            return;
        }

        if overlay.is_null() {
            ensure_snap_overlay_class();
            let class_w = wide(SNAP_OVERLAY_CLASS_NAME);
            let hinst = GetModuleHandleW(ptr::null());
            overlay = CreateWindowExW(
                0,
                class_w.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                parent,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            if overlay.is_null() {
                return;
            }
            sc.snap_overlay_hwnd.store(overlay as isize, Ordering::Relaxed);
        }

        if (prev_rect.x - rect.x).abs() > 4 || (prev_rect.y - rect.y).abs() > 4 {
            reset_snap_interaction(sc);
        }

        SetWindowPos(
            overlay,
            HWND_TOP,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

fn raise_snap_overlay_top() {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return;
    };
    let visible = sc
        .snap_rect
        .lock()
        .map(|g| g.visible && g.w > 0 && g.h > 0)
        .unwrap_or(false);
    if !visible {
        return;
    }
    let overlay = sc.snap_overlay_hwnd.load(Ordering::Relaxed) as HWND;
    if overlay.is_null() {
        return;
    }
    unsafe {
        if IsWindow(overlay) != 0 {
            SetWindowPos(
                overlay,
                HWND_TOP,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

fn destroy_snap_overlay() {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return;
    };
    let overlay = sc.snap_overlay_hwnd.swap(0, Ordering::Relaxed) as HWND;
    if !overlay.is_null() {
        unsafe {
            if IsWindow(overlay) != 0 {
                let _ = DestroyWindow(overlay);
            }
        }
    }
}

unsafe extern "system" fn main_window_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(sc) = SUBCLASS_STATE.get() {
        match msg {
            WM_NCHITTEST => {
                if is_screen_point_in_max_btn(hwnd, lparam) {
                    return HTMAXBUTTON as LRESULT;
                }
            }
            WM_NCMOUSEMOVE => {
                if wparam == HTMAXBUTTON as usize {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_NONCLIENT | TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    if !sc.snap_hovered.swap(true, Ordering::Relaxed) {
                        emit_snap_visual_state(sc, "hover");
                    }
                } else if sc.snap_hovered.swap(false, Ordering::Relaxed) {
                    sc.snap_pressed.store(false, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "idle");
                }
            }
            WM_NCMOUSELEAVE => {
                reset_snap_interaction(sc);
            }
            WM_NCLBUTTONDOWN => {
                if wparam == HTMAXBUTTON as usize {
                    sc.snap_pressed.store(true, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "active");
                    return 0;
                }
            }
            WM_NCLBUTTONUP => {
                if wparam == HTMAXBUTTON as usize {
                    let was_pressed = sc.snap_pressed.swap(false, Ordering::Relaxed);
                    if was_pressed {
                        sc.snap_hovered.store(false, Ordering::Relaxed);
                        emit_snap_visual_state(sc, "idle");
                        let _ = sc.proxy.send_event(UserEvent::EvalJs("__WIN_CMD__:maximize".to_string()));
                    } else {
                        emit_snap_visual_state(sc, "hover");
                    }
                    return 0;
                }
            }
            WM_SIZE | WM_WINDOWPOSCHANGED => {
                let orig: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
                    std::mem::transmute(sc.orig_wndproc);
                let res = CallWindowProcW(Some(orig), hwnd, msg, wparam, lparam);
                raise_snap_overlay_top();
                return res;
            }
            WM_NCDESTROY => {
                destroy_snap_overlay();
            }
            0x0100 /* WM_KEYDOWN */ => {
                if wparam == 0x7A /* VK_F11 */ {
                    let _ = sc.proxy.send_event(UserEvent::EvalJs("__WIN_CMD__:fullscreen".to_string()));
                    return 0;
                }
            }
            0x0210 /* WM_PARENTNOTIFY */ => {
                if (wparam & 0xFFFF) == 0x0001 /* WM_CREATE */ && is_process_elevated() {
                    revoke_elevated_webview_drag_drop(hwnd as isize);
                }
            }
            WM_DROPFILES => {
                let hdrop = wparam as *mut std::ffi::c_void;
                if !hdrop.is_null() {
                    let count = DragQueryFileW(hdrop, u32::MAX, ptr::null_mut(), 0).min(256);
                    let mut paths = Vec::with_capacity(count as usize);
                    for i in 0..count {
                        let len = DragQueryFileW(hdrop, i, ptr::null_mut(), 0);
                        if len > 0 && len < 4096 {
                            let mut buf = vec![0u16; (len + 1) as usize];
                            let copied = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1);
                            if copied > 0 {
                                let p = String::from_utf16_lossy(&buf[..copied as usize]);
                                if !p.trim().is_empty() {
                                    paths.push(p);
                                }
                            }
                        }
                    }
                    DragFinish(hdrop);
                    if !paths.is_empty() {
                        let _ = sc.proxy.send_event(UserEvent::FilesDropped(paths));
                    }
                    return 0;
                }
            }
            _ => {}
        }
        let orig: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
            std::mem::transmute(sc.orig_wndproc);
        return CallWindowProcW(Some(orig), hwnd, msg, wparam, lparam);
    }
    0
}

fn revoke_elevated_webview_drag_drop(win_hwnd: isize) {
    let hwnd = win_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = ChangeWindowMessageFilterEx(hwnd, WM_DROPFILES, MSGFLT_ALLOW, ptr::null_mut());
        let _ = ChangeWindowMessageFilterEx(hwnd, WM_COPYGLOBALDATA, MSGFLT_ALLOW, ptr::null_mut());
        let _ = ChangeWindowMessageFilterEx(hwnd, WM_COPYDATA, MSGFLT_ALLOW, ptr::null_mut());
        if !is_process_elevated() {
            return;
        }
        unsafe extern "system" fn revoke_child_cb(child: HWND, _: LPARAM) -> BOOL {
            let _ = RevokeDragDrop(child);
            1
        }
        let _ = RevokeDragDrop(hwnd);
        EnumChildWindows(hwnd, Some(revoke_child_cb), 0);
        DragAcceptFiles(hwnd, 1);
    }
}

fn install_main_window_subclass(win_hwnd: isize, proxy: EventLoopProxy<UserEvent>) {
    let hwnd = win_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        revoke_elevated_webview_drag_drop(win_hwnd);
        let prev = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        if prev != 0 {
            let _ = SUBCLASS_STATE.set(SubclassState {
                orig_wndproc: prev,
                proxy,
                snap_rect: Mutex::new(SnapMaxRect::default()),
                snap_overlay_hwnd: AtomicIsize::new(0),
                snap_hovered: AtomicBool::new(false),
                snap_pressed: AtomicBool::new(false),
            });
            SetWindowLongPtrW(
                hwnd,
                GWLP_WNDPROC,
                main_window_subclass_proc as *const () as isize,
            );
        }
    }
}

fn find_existing_main_window() -> HWND {
    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & WS_EX_TOOLWINDOW) != 0 {
            return 1;
        }
        let mut cls_buf = [0u16; 128];
        let cls_len = GetClassNameW(hwnd, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
        if cls_len > 0 {
            let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
            if cls == "StormSwitchBoxTrayClass"
                || cls == SNAP_OVERLAY_CLASS_NAME
                || cls.starts_with("WindowsForms10.")
            {
                return 1;
            }
        }
        let mut title_buf = [0u16; 128];
        let title_len = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        if title_len > 0 {
            let title = String::from_utf16_lossy(&title_buf[..title_len as usize]);
            if title == "STORM SWITCH BOX" {
                let out = lparam as *mut HWND;
                if !out.is_null() {
                    *out = hwnd;
                }
                return 0;
            }
        }
        1
    }

    let mut found: HWND = ptr::null_mut();
    unsafe {
        let _ = EnumWindows(Some(enum_proc), &mut found as *mut HWND as LPARAM);
    }
    found
}

fn clamp_rect_to_work_area(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    rc_work: RECT,
) -> (i32, i32, i32, i32) {
    let work_w = (rc_work.right - rc_work.left).max(1);
    let work_h = (rc_work.bottom - rc_work.top).max(1);
    let cw = w.max(1).min(work_w);
    let ch = h.max(1).min(work_h);
    let max_x = (rc_work.right - cw).max(rc_work.left);
    let max_y = (rc_work.bottom - ch).max(rc_work.top);
    let cx = x.clamp(rc_work.left, max_x);
    let cy = y.clamp(rc_work.top, max_y);
    (cx, cy, cw, ch)
}

fn should_persist_normal_bounds(
    elapsed_ms: u64,
    is_maximized: bool,
    is_minimized: bool,
    is_fullscreen: bool,
    width: i32,
    height: i32,
) -> bool {
    elapsed_ms >= 600 && !is_maximized && !is_minimized && !is_fullscreen && width >= 420 && height >= 500
}

fn enforce_snap_window_styles(win_hwnd: isize) {
    let hwnd = win_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let required = WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX;
        if (style & required) != required {
            SetWindowLongW(hwnd, GWL_STYLE, (style | required) as i32);
        }
        let _ = SetWindowPos(
            hwnd,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

fn resize_wry_webview_child_only(win_hwnd: isize) {
    let hwnd = win_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        if IsWindow(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return;
        }
        let mut rc: RECT = std::mem::zeroed();
        if GetClientRect(hwnd, &mut rc) == 0 {
            return;
        }
        let w = (rc.right - rc.left).max(0);
        let h = (rc.bottom - rc.top).max(0);
        if w == 0 || h == 0 {
            return;
        }
        struct ChildRectTarget {
            w: i32,
            h: i32,
        }
        unsafe extern "system" fn enum_child_resize_only(child: HWND, lparam: LPARAM) -> BOOL {
            let mut cls_buf = [0u16; 64];
            let len = GetClassNameW(child, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
            if len > 0 {
                let cls = String::from_utf16_lossy(&cls_buf[..len as usize]);
                if cls == "WRY_WEBVIEW" {
                    let target = &*(lparam as *const ChildRectTarget);
                    let _ = SetWindowPos(
                        child,
                        ptr::null_mut(),
                        0,
                        0,
                        target.w,
                        target.h,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    return 0;
                }
            }
            1
        }
        let target = ChildRectTarget { w, h };
        let _ = EnumChildWindows(
            hwnd,
            Some(enum_child_resize_only),
            &target as *const ChildRectTarget as LPARAM,
        );
        raise_snap_overlay_top();
    }
}

fn sync_webview_to_client_rect(win_hwnd: isize) {
    static REENTRY_GUARD: AtomicBool = AtomicBool::new(false);
    if REENTRY_GUARD.swap(true, Ordering::AcqRel) {
        return;
    }
    let hwnd = win_hwnd as HWND;
    if !hwnd.is_null() {
        unsafe {
            if IsWindow(hwnd) != 0 && IsIconic(hwnd) == 0 {
                let mut rc: RECT = std::mem::zeroed();
                if GetClientRect(hwnd, &mut rc) != 0 {
                    let w = (rc.right - rc.left).max(0);
                    let h = (rc.bottom - rc.top).max(0);
                    if w > 0 && h > 0 {
                        struct SyncTarget {
                            w: i32,
                            h: i32,
                        }
                        unsafe extern "system" fn enum_child_sync(child: HWND, lparam: LPARAM) -> BOOL {
                            let mut cls_buf = [0u16; 64];
                            let len = GetClassNameW(child, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
                            if len > 0 {
                                let cls = String::from_utf16_lossy(&cls_buf[..len as usize]);
                                if cls == "WRY_WEBVIEW" {
                                    let target = &*(lparam as *const SyncTarget);
                                    let _ = SetWindowPos(
                                        child,
                                        ptr::null_mut(),
                                        0,
                                        0,
                                        target.w,
                                        target.h,
                                        SWP_NOZORDER | SWP_NOACTIVATE,
                                    );
                                    let lp = ((target.w as u32 & 0xFFFF)
                                        | (((target.h as u32) & 0xFFFF) << 16))
                                        as LPARAM;
                                    let _ = SendMessageW(child, WM_SIZE, 0, lp);
                                    return 0;
                                }
                            }
                            1
                        }
                        let target = SyncTarget { w, h };
                        let _ = EnumChildWindows(
                            hwnd,
                            Some(enum_child_sync),
                            &target as *const SyncTarget as LPARAM,
                        );
                        raise_snap_overlay_top();
                    }
                }
            }
        }
    }
    REENTRY_GUARD.store(false, Ordering::Release);
}

fn clamp_size_and_pos_to_work_area(
    req_w_logical: f64,
    req_h_logical: f64,
    saved_pos: Option<(i32, i32)>,
    rc_work: RECT,
    scale: f64,
) -> (f64, f64, Option<(i32, i32)>) {
    let eff_scale = if scale.is_finite() && scale > 0.25 { scale } else { 1.0 };
    let work_w_phys = (rc_work.right - rc_work.left).max(420);
    let work_h_phys = (rc_work.bottom - rc_work.top).max(500);
    let max_w_logical = ((work_w_phys as f64) / eff_scale).floor().max(420.0);
    let max_h_logical = ((work_h_phys as f64) / eff_scale).floor().max(500.0);

    let clamped_w = req_w_logical.clamp(420.0, max_w_logical);
    let clamped_h = req_h_logical.clamp(500.0, max_h_logical);

    let phys_w = (clamped_w * eff_scale).round() as i32;
    let phys_h = (clamped_h * eff_scale).round() as i32;

    let clamped_pos = saved_pos.map(|(wx, wy)| {
        let (cx, cy, _, _) = clamp_rect_to_work_area(wx, wy, phys_w, phys_h, rc_work);
        (cx, cy)
    });

    (clamped_w, clamped_h, clamped_pos)
}

fn resolve_clamped_window_geometry(
    req_w_logical: f64,
    req_h_logical: f64,
    saved_pos: Option<(i32, i32)>,
) -> (f64, f64, Option<(i32, i32)>) {
    unsafe {
        let mut hmon = ptr::null_mut();
        let mut valid_pos = None;
        if let Some((wx, wy)) = saved_pos {
            let probe = RECT {
                left: wx,
                top: wy,
                right: wx.saturating_add(req_w_logical.round().clamp(420.0, 1920.0) as i32),
                bottom: wy.saturating_add(req_h_logical.round().clamp(500.0, 1200.0) as i32),
            };
            let pt = POINT {
                x: wx.saturating_add(40),
                y: wy.saturating_add(40),
            };
            let cand = MonitorFromPoint(pt, MONITOR_DEFAULTTONULL);
            if !cand.is_null() {
                hmon = cand;
                valid_pos = Some((wx, wy));
            } else {
                hmon = MonitorFromRect(&probe, MONITOR_DEFAULTTONEAREST);
                if !hmon.is_null() {
                    valid_pos = Some((wx, wy));
                }
            }
        }
        if hmon.is_null() {
            hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        }
        if !hmon.is_null() {
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                let dpi = GetDpiForSystem();
                let scale = if dpi >= 96 { (dpi as f64) / 96.0 } else { 1.0 };
                return clamp_size_and_pos_to_work_area(
                    req_w_logical,
                    req_h_logical,
                    valid_pos,
                    mi.rcWork,
                    scale,
                );
            }
        }
    }
    (req_w_logical.clamp(420.0, 1320.0), req_h_logical.clamp(500.0, 840.0), None)
}

fn apply_dwm_dark_mode(hwnd: isize, theme: &str) {
    let norm = storm_switch_core::models::normalize_theme_id(theme);
    let dark: i32 = if matches!(norm, "day" | "dream" | "elements" | "city") {
        0
    } else {
        1
    };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd as HWND,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            4,
        );
    }
}

fn register_storm_ecosystem_app(paths: &StoragePaths) {
    if storage::is_isolated_storage(paths) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let install_dir = exe
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let exe_str = exe.to_string_lossy().to_string();
    let subkey = wide("Software\\STORM\\Apps\\STORM_SWITCH_BOX");
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        );
        if status == 0 && !hkey.is_null() {
            let set_sz = |name: &str, val: &str| {
                let nw = wide(name);
                let vw = wide(val);
                let byte_len = (vw.len() * std::mem::size_of::<u16>()) as u32;
                let _ = RegSetValueExW(
                    hkey,
                    nw.as_ptr(),
                    0,
                    REG_SZ,
                    vw.as_ptr() as *const u8,
                    byte_len,
                );
            };
            set_sz("DisplayName", "STORM SWITCH BOX");
            set_sz("Version", storm_switch_core::models::APP_VERSION);
            set_sz("InstallLocation", &install_dir);
            set_sz("ExePath", &exe_str);
            let _ = RegCloseKey(hkey);
        }
    }
}

fn read_current_ecosystem_rev() -> u64 {
    let Some(ep) = storage::ecosystem_profile_path() else {
        return 0;
    };
    let Ok(txt) = std::fs::read_to_string(&ep) else {
        return 0;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(txt.trim_start_matches('\u{feff}')) else {
        return 0;
    };
    val.get("appearance_rev").and_then(|v| v.as_u64()).unwrap_or(0)
}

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

fn resolve_startup_log_path() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            if storage::resolve_portable_mode(exe_dir) {
                return Some(exe_dir.join("data").join("startup_error.log"));
            }
        }
    }
    std::env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("STORM SWITCH BOX").join("startup_error.log"))
}

fn append_startup_log(msg: &str) {
    use std::io::Write;
    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    let line = format!("[{ts}] {msg}\n");
    if let Some(p) = resolve_startup_log_path() {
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

fn drag_overlay_js(show: bool) -> String {
    let flag = if show { "true" } else { "false" };
    let cls_op = if show { "remove" } else { "add" };
    format!(
        "__EVAL_JS__:if(window.__stormDragOverlay){{window.__stormDragOverlay({flag});}}else{{const _o=document.getElementById('dragOverlay');if(_o)_o.classList.{cls_op}('hidden');}}"
    )
}

fn theme_initial_bg_rgba(theme: &str) -> (u8, u8, u8, u8) {
    match storm_switch_core::models::normalize_theme_id(theme) {
        "day" => (248, 250, 253, 255),
        "night" => (6, 7, 10, 255),
        "dream" => (228, 210, 252, 255),
        "elements" => (239, 237, 228, 255),
        "gothic" => (16, 11, 20, 255),
        "energy" => (9, 18, 30, 255),
        "blade" => (15, 18, 22, 255),
        "electro" => (6, 21, 34, 255),
        "fantasy" => (19, 14, 36, 255),
        "cyberpunk_2077" => (8, 7, 12, 255),
        "warhammer_40k" => (11, 9, 8, 255),
        "city" => (185, 195, 209, 255),
        _ => (10, 9, 28, 255), // STORM MIDNIGHT default (DEF-038)
    }
}

fn build_main_webview(
    web_ctx: &mut WebContext,
    url: &str,
    ctrl: AppController,
    window: &tao::window::Window,
    init_theme: &str,
) -> wry::Result<wry::WebView> {
    WebViewBuilder::new_with_web_context(web_ctx)
        .with_background_color(theme_initial_bg_rgba(init_theme))
        .with_url(url)
        .with_drag_drop_handler(move |ev| {
            match ev {
                DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => {
                    ctrl.host.emit_event(UserEvent::EvalJs(drag_overlay_js(true)));
                }
                DragDropEvent::Leave => {
                    ctrl.host.emit_event(UserEvent::EvalJs(drag_overlay_js(false)));
                }
                DragDropEvent::Drop { paths, position } => {
                    ctrl.host.emit_event(UserEvent::EvalJs(drag_overlay_js(false)));
                    let strs: Vec<String> = paths
                        .into_iter()
                        .map(|p| p.to_string_lossy().to_string())
                        .collect();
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
                _ => {}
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
                } else if m == "icon" || m == "rt_slot_icon" || m == "cover_replace" || m == "cat_cover_file" {
                    dlg = dlg.add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"]);
                } else if m == "audio" || m == "rt_slot_audio" {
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
                    "icon" | "rt_slot_icon" | "audio" | "rt_slot_audio" | "torrent" | "inspector" | "control_in" | "sender" | "multicart" | "mod" | "cat_cover_file" | "attach_mod" | "rt_local" | "cover_replace" | "emu_exe" | "emu_bak" => {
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
                let added_catalog = false;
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
                        drop(g);
                        ctrl.host.emit_event(UserEvent::Toast {
                            kind: "__PICKED__".into(),
                            text: json!({ "mode": "catalog_folder", "paths": [s] }).to_string(),
                        });
                        return;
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
                if added_catalog {
                    ctrl.trigger_catalog_scan();
                }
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

    fn on_settings_changed(&self, lang: &str, theme: &str, _accent: &str) {
        let _ = self.proxy.send_event(UserEvent::EvalJs(format!("__TRAY_LANG__:{lang}")));
        let _ = self.proxy.send_event(UserEvent::EvalJs(format!("__DWM_THEME__:{theme}")));
    }

    fn on_snap_max_rect(&self, rect: SnapMaxRect) {
        let vis = if rect.visible { 1 } else { 0 };
        let _ = self.proxy.send_event(UserEvent::EvalJs(format!(
            "__SNAP_RECT__:{},{},{},{},{}",
            rect.x, rect.y, rect.w, rect.h, vis
        )));
    }

    fn install_update_file(&self, path: String) {
        let lower = path.to_ascii_lowercase();
        let is_exe = lower.ends_with(".exe");
        if is_exe {
            if let Err(e) = storm_switch_core::services::updater::verify_windows_authenticode(Path::new(&path)) {
                append_startup_log(&format!("Blocked unverified update installer '{path}': {e}"));
                if let Some(c) = self.ctrl.get() {
                    c.toast("err", &format!("Authenticode verification failed: {e}"));
                }
                return;
            }
        }
        let launch_res = if is_exe && lower.contains("setup") {
            std::process::Command::new(&path)
                .args(["/S", "--auto"])
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string())
        } else {
            open::that(&path).map_err(|e| e.to_string())
        };
        if let Err(e) = launch_res {
            if let Some(c) = self.ctrl.get() {
                c.toast("err", &format!("Failed to launch update installer: {e}"));
            }
            return;
        }
        let _ = self.proxy.send_event(UserEvent::TrayExit);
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
        let (port, token, web_state) = web::start_server(rt.clone(), tx.clone());
        assert!(port > 0 && !token.is_empty(), "web server failed to start");

        let tmp = std::env::temp_dir().join(format!("storm_selftest_{}", rand::random::<u32>()));
        let mut paths = StoragePaths::resolve(Some(&tmp));
        paths.is_portable = true;
        assert!(storage::is_isolated_storage(&paths), "portable/temp paths must be isolated");

        let host: Arc<dyn HostBridge> = Arc::new(HeadlessHostBridge { events_tx: tx });
        let ctrl = AppController::new(paths.clone(), Some("en"), host, rt.clone());
        *web_state.ctrl.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctrl.clone());
        let snap = ctrl.state_snapshot();
        assert!(snap.is_object(), "AppController state_snapshot must return JSON object");

        // Verify portable save never writes host ecosystem_profile.json
        let eco_before = storage::ecosystem_profile_path()
            .and_then(|p| std::fs::metadata(&p).ok().and_then(|m| m.modified().ok()));
        {
            let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
            storage::save_settings_and_sync_ecosystem(&g.paths, &g.settings)
                .expect("save_settings_and_sync_ecosystem failed");
        }
        let eco_after = storage::ecosystem_profile_path()
            .and_then(|p| std::fs::metadata(&p).ok().and_then(|m| m.modified().ok()));
        assert_eq!(eco_before, eco_after, "isolated portable storage must not modify ecosystem_profile.json");

        // Verify all 13 canonical STORM MONOLITH theme normalizations
        for (raw, expected) in [
            ("STORM DAY", "day"),
            ("STORM NIGHT", "night"),
            ("STORM MIDNIGHT", "midnight"),
            ("STORM DREAM", "dream"),
            ("STORM ELEMENTS", "elements"),
            ("STORM GOTHIC", "gothic"),
            ("STORM ENERGY", "energy"),
            ("STORM BLADE", "blade"),
            ("STORM ELECTRO", "electro"),
            ("STORM FANTASY", "fantasy"),
            ("STORM CYBERPUNK 2077", "cyberpunk_2077"),
            ("STORM WARHAMMER 40K", "warhammer_40k"),
            ("STORM CITY", "city"),
        ] {
            assert_eq!(storm_switch_core::models::normalize_theme_id(raw), expected);
        }

        ctrl.shutdown();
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
            let existing_hwnd = find_existing_main_window();
            if !existing_hwnd.is_null() {
                if IsIconic(existing_hwnd) != 0 {
                    let _ = ShowWindow(existing_hwnd, SW_RESTORE);
                } else {
                    let _ = ShowWindow(existing_hwnd, SW_SHOW);
                }
                let _ = SetForegroundWindow(existing_hwnd);
                return;
            }
            if instance_pid.map(is_pid_alive).unwrap_or(false) {
                return;
            }
            append_startup_log(&format!(
                "Single-instance mutex returned ERROR_ALREADY_EXISTS, but handoff failed, EnumWindows found no main window, and pid {:?} is not alive; continuing startup.",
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
    let events_tx_win = events_tx.clone();
    let host: Arc<dyn HostBridge> = Arc::new(WindowsHostBridge {
        proxy: proxy.clone(),
        events_tx,
        ctrl: bridge_ctrl.clone(),
    });
    let ctrl = AppController::new(paths.clone(), None, host, rt.clone());
    *web_state.ctrl.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctrl.clone());
    let _ = bridge_ctrl.set(ctrl.clone());
    let _ = std::fs::write(
        &instance_file,
        json!({"port": port, "token": token, "pid": std::process::id()}).to_string(),
    );

    let init_settings = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner()).settings.clone();
    let saved_pos = match (init_settings.window_x, init_settings.window_y) {
        (Some(wx), Some(wy)) => Some((wx, wy)),
        _ => None,
    };
    let (win_w, win_h, clamped_pos) = resolve_clamped_window_geometry(
        init_settings.window_width as f64,
        init_settings.window_height as f64,
        saved_pos,
    );

    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            unblock_zone_identifier_async(d.to_path_buf());
        }
    }

    {
        let reg_paths = paths.clone();
        std::thread::spawn(move || register_storm_ecosystem_app(&reg_paths));
    }

    let mut wb = WindowBuilder::new()
        .with_title("STORM SWITCH BOX")
        .with_decorations(false)
        .with_resizable(true)
        .with_visible(false)
        .with_inner_size(LogicalSize::new(win_w, win_h))
        .with_min_inner_size(Size::Logical(LogicalSize::new(420.0, 500.0)))
        .with_window_icon(load_window_icon());
    if let Some((wx, wy)) = clamped_pos {
        wb = wb.with_position(tao::dpi::PhysicalPosition::new(wx, wy));
    }
    let window = wb.build(&event_loop).expect("Failed to create window");

    let hwnd = window.hwnd();
    enforce_snap_window_styles(hwnd);
    apply_dwm_dark_mode(hwnd, &init_settings.app_theme);
    install_main_window_subclass(hwnd, proxy.clone());

    let tb = taskbar::TaskbarController::new();
    let tray_handle = Arc::new(tray::TrayHandle::spawn(proxy.clone(), init_settings.language.clone()));

    let wv2_dir = paths.webview_dir.clone();
    let _ = std::fs::create_dir_all(&wv2_dir);
    let mut web_ctx = WebContext::new(Some(wv2_dir));
    let url = format!("http://127.0.0.1:{port}/?token={token}");

    let webview = match build_main_webview(&mut web_ctx, &url, ctrl.clone(), &window, &init_settings.app_theme) {
        Ok(wv) => wv,
        Err(first_err) => {
            append_startup_log(&format!("Primary WebView2 build failed: {first_err}"));
            let fallback_dir = std::env::temp_dir().join(format!("STORM_SWITCH_BOX_WebView2_{}", std::process::id()));
            let _ = std::fs::create_dir_all(&fallback_dir);
            let mut fallback_ctx = WebContext::new(Some(fallback_dir));
            match build_main_webview(&mut fallback_ctx, &url, ctrl.clone(), &window, &init_settings.app_theme) {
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

    // DEF-016: Reveal window cleanly after WebViewBuilder::build, apply deferred maximize, and sync WRY_WEBVIEW client rect
    window.set_visible(true);
    if init_settings.window_maximized {
        window.set_maximized(true);
    }
    sync_webview_to_client_rect(hwnd);
    let startup_instant = std::time::Instant::now();

    // Re-apply Law 71 elevated UIPI RevokeDragDrop AFTER WebView2 creates WRY_WEBVIEW child HWNDs
    revoke_elevated_webview_drag_drop(hwnd);

    // Lightweight 2s watcher for sibling STORM app changes in ecosystem_profile.json (DEF-013)
    if !storage::is_isolated_storage(&paths) {
        let eco_ctrl = ctrl.clone();
        let eco_proxy = proxy.clone();
        std::thread::spawn(move || {
            let mut last_rev = read_current_ecosystem_rev();
            let mut last_stat: Option<(Option<std::time::SystemTime>, u64)> = None;
            let ep_opt = storage::ecosystem_profile_path();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(2));
                let sync_on = eco_ctrl
                    .inner
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .settings
                    .sync_ecosystem_profile;
                if !sync_on {
                    continue;
                }
                let Some(ref ep) = ep_opt else {
                    continue;
                };
                let cur_stat = std::fs::metadata(ep).ok().map(|m| (m.modified().ok(), m.len()));
                if cur_stat == last_stat {
                    continue;
                }
                last_stat = cur_stat;
                if let Some(val) =
                    storage::read_ecosystem_profile_from_path_if_user_changed(ep, &mut last_rev, "STORM SWITCH BOX")
                {
                    let updated = {
                        let mut g = eco_ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                        if storage::apply_ecosystem_profile_value(&mut g.settings, &val) {
                            let _ = storage::save_settings_local_only(&g.paths, &g.settings);
                            Some((g.settings.language.clone(), g.settings.app_theme.clone()))
                        } else {
                            None
                        }
                    };
                    if let Some((lang, theme)) = updated {
                        let _ = eco_proxy.send_event(UserEvent::EvalJs(format!("__TRAY_LANG__:{lang}")));
                        let _ = eco_proxy.send_event(UserEvent::EvalJs(format!("__DWM_THEME__:{theme}")));
                        eco_ctrl.push_state();
                    }
                }
            }
        });
    }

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
                if latest.width >= 420 && latest.height >= 500 {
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
            let _ = storage::save_settings_local_only(&g.paths, &g.settings);
        }
    });

    let win_arc = Arc::new(Mutex::new(window));
    let mut last_is_max: Option<bool> = None;
    let mut is_fullscreen = false;
    let mut pre_fs_was_maximized = false;
    let mut auth_win: Option<(tao::window::WindowId, tao::window::Window, wry::WebView, String)> = None;
    let wv2_auth_dir = paths.webview_dir.clone();
    event_loop.run(move |event, el_target, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                sync_webview_to_client_rect(hwnd);
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::Moved(_),
                ..
            } => {
                if matches!(event, Event::WindowEvent { event: WindowEvent::Resized(_), .. }) {
                    resize_wry_webview_child_only(hwnd);
                }
                if let Ok(w) = win_arc.try_lock() {
                    let is_min = w.is_minimized();
                    if !is_min {
                        let is_max = w.is_maximized();
                        if last_is_max != Some(is_max) {
                            last_is_max = Some(is_max);
                            let _ = webview.evaluate_script(&format!(
                                "window.__stormWindowState && window.__stormWindowState({is_max});"
                            ));
                        }
                        let elapsed_ms = startup_instant.elapsed().as_millis() as u64;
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
                        if !is_fullscreen && is_max && elapsed_ms >= 600 {
                            let _ = geom_tx.send(GeomSnap { is_max: true, width: 0, height: 0, x: None, y: None });
                        } else if should_persist_normal_bounds(elapsed_ms, is_max, is_min, is_fullscreen, width, height) {
                            let _ = geom_tx.send(GeomSnap { is_max: false, width, height, x, y });
                        }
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
                                let mut encrypt_err: Option<String> = None;
                                if !cf.is_empty() {
                                    match storage::try_protect_secret(&cf) {
                                        Ok(enc) => g.settings.ru_tracker_cf_clearance = enc,
                                        Err(e) => encrypt_err = Some(format!("DPAPI cf_clearance failed: {e}")),
                                    }
                                }
                                if !bb.is_empty() {
                                    match storage::try_protect_secret(&bb) {
                                        Ok(enc) => g.settings.ru_tracker_cookie = enc,
                                        Err(e) => encrypt_err = Some(format!("DPAPI bb_session failed: {e}")),
                                    }
                                }
                                if let Some(err_msg) = encrypt_err {
                                    drop(g);
                                    append_startup_log(&err_msg);
                                    ctrl.toast("err", &err_msg);
                                } else {
                                    let _ = storage::save_settings_local_only(&g.paths, &g.settings);
                                    drop(g);
                                    ctrl.push_state();
                                    ctrl.toast("ok", "RuTracker cookies saved");
                                }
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
            Event::UserEvent(UserEvent::FilesDropped(paths)) => {
                let _ = webview.evaluate_script(
                    "if(window.__stormDragOverlay){window.__stormDragOverlay(false);}else{const _o=document.getElementById('dragOverlay');if(_o)_o.classList.add('hidden');}",
                );
                if !paths.is_empty() {
                    let (cx, cy) = unsafe {
                        let mut pt: POINT = std::mem::zeroed();
                        if GetCursorPos(&mut pt) != 0 && ScreenToClient(hwnd as HWND, &mut pt) != 0 {
                            (pt.x.max(0), pt.y.max(0))
                        } else {
                            (0, 0)
                        }
                    };
                    let payload = json!({
                        "paths": paths,
                        "x": cx,
                        "y": cy,
                    });
                    ctrl.host.emit_event(UserEvent::Toast {
                        kind: "__DESKTOP_DROP__".into(),
                        text: payload.to_string(),
                    });
                }
            }
            Event::UserEvent(UserEvent::TrayOpen) => {
                if let Ok(w) = win_arc.lock() {
                    w.set_visible(true);
                    unsafe {
                        if IsIconic(hwnd as HWND) != 0 {
                            ShowWindow(hwnd as HWND, SW_RESTORE);
                        } else {
                            ShowWindow(hwnd as HWND, SW_SHOW);
                        }
                        SetForegroundWindow(hwnd as HWND);
                    }
                    w.set_focus();
                    sync_webview_to_client_rect(hwnd);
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
                destroy_snap_overlay();
                tray_handle.shutdown();
                ctrl.shutdown();
                let _ = std::fs::remove_file(&instance_file);
                *flow = ControlFlow::Exit;
            }
            Event::LoopDestroyed => {
                destroy_snap_overlay();
                tray_handle.shutdown();
                ctrl.shutdown();
                let _ = std::fs::remove_file(&instance_file);
            }
            Event::UserEvent(UserEvent::TaskProgress { progress, status, .. }) => {
                if status == "failed" {
                    tb.set_error(hwnd);
                } else if status == "paused" {
                    tb.set_paused(hwnd);
                } else if status == "idle" || status == "cancelled" || status == "completed" {
                    tb.set_progress(hwnd, 0, 0);
                } else {
                    tb.set_progress(hwnd, progress as u64, 100);
                }
            }
            Event::UserEvent(UserEvent::EvalJs(cmd)) => {
                if let Some(new_lang) = cmd.strip_prefix("__TRAY_LANG__:") {
                    tray_handle.set_language(new_lang);
                } else if let Some(new_theme) = cmd.strip_prefix("__DWM_THEME__:") {
                    apply_dwm_dark_mode(hwnd, new_theme);
                } else if let Some(raw_rect) = cmd.strip_prefix("__SNAP_RECT__:") {
                    static FIRST_UI_READY_SYNCED: AtomicBool = AtomicBool::new(false);
                    if !FIRST_UI_READY_SYNCED.swap(true, Ordering::Relaxed) {
                        sync_webview_to_client_rect(hwnd);
                        if is_process_elevated() {
                            revoke_elevated_webview_drag_drop(hwnd);
                        }
                    }
                    let parts: Vec<&str> = raw_rect.split(',').collect();
                    if parts.len() == 5 {
                        if let (Ok(x), Ok(y), Ok(w), Ok(h)) = (
                            parts[0].parse::<i32>(),
                            parts[1].parse::<i32>(),
                            parts[2].parse::<i32>(),
                            parts[3].parse::<i32>(),
                        ) {
                            let visible = parts[4] == "1";
                            sync_snap_overlay_hwnd(hwnd, SnapMaxRect { x, y, w, h, visible });
                        }
                    }
                } else if let Some(script) = cmd.strip_prefix("__EVAL_JS__:") {
                    let _ = webview.evaluate_script(script);
                } else if let Some(action) = cmd.strip_prefix("__WIN_CMD__:") {
                    let nc_hit = match action {
                        "drag" => Some(2usize),       // HTCAPTION
                        "resize_w" => Some(10usize),  // HTLEFT
                        "resize_e" => Some(11usize),  // HTRIGHT
                        "resize_n" => Some(12usize),  // HTTOP
                        "resize_nw" => Some(13usize), // HTTOPLEFT
                        "resize_ne" => Some(14usize), // HTTOPRIGHT
                        "resize_s" => Some(15usize),  // HTBOTTOM
                        "resize_sw" => Some(16usize), // HTBOTTOMLEFT
                        "resize_se" => Some(17usize), // HTBOTTOMRIGHT
                        _ => None,
                    };
                    if let Some(ht) = nc_hit {
                        unsafe {
                            use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
                            use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_NCLBUTTONDOWN};
                            let _ = ReleaseCapture();
                            let _ = PostMessageW(hwnd as _, WM_NCLBUTTONDOWN, ht, 0);
                        }
                    } else if let Ok(w) = win_arc.lock() {
                        match action {
                            "minimize" => w.set_minimized(true),
                            "maximize" => {
                                if is_fullscreen {
                                    w.set_fullscreen(None);
                                    enforce_snap_window_styles(hwnd);
                                    is_fullscreen = false;
                                    let _ = webview.evaluate_script(
                                        "window.__stormFullscreenState && window.__stormFullscreenState(false);",
                                    );
                                }
                                let next_max = !w.is_maximized();
                                w.set_maximized(next_max);
                                last_is_max = Some(next_max);
                                sync_webview_to_client_rect(hwnd);
                                let _ = webview.evaluate_script(&format!(
                                    "window.__stormWindowState && window.__stormWindowState({next_max});"
                                ));
                            }
                            "fullscreen" => {
                                if is_fullscreen {
                                    w.set_fullscreen(None);
                                    enforce_snap_window_styles(hwnd);
                                    w.set_maximized(pre_fs_was_maximized);
                                    is_fullscreen = false;
                                    last_is_max = Some(pre_fs_was_maximized);
                                    sync_webview_to_client_rect(hwnd);
                                    let _ = webview.evaluate_script(&format!(
                                        "window.__stormFullscreenState && window.__stormFullscreenState(false); window.__stormWindowState && window.__stormWindowState({pre_fs_was_maximized});"
                                    ));
                                } else {
                                    pre_fs_was_maximized = w.is_maximized();
                                    w.set_fullscreen(Some(Fullscreen::Borderless(None)));
                                    is_fullscreen = true;
                                    sync_webview_to_client_rect(hwnd);
                                    let _ = webview.evaluate_script(
                                        "window.__stormFullscreenState && window.__stormFullscreenState(true);",
                                    );
                                }
                            }
                            "exit_fullscreen" => {
                                if is_fullscreen {
                                    w.set_fullscreen(None);
                                    enforce_snap_window_styles(hwnd);
                                    w.set_maximized(pre_fs_was_maximized);
                                    is_fullscreen = false;
                                    last_is_max = Some(pre_fs_was_maximized);
                                    sync_webview_to_client_rect(hwnd);
                                    let _ = webview.evaluate_script(&format!(
                                        "window.__stormFullscreenState && window.__stormFullscreenState(false); window.__stormWindowState && window.__stormWindowState({pre_fs_was_maximized});"
                                    ));
                                }
                            }
                            "to_tray" => w.set_visible(false),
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
    use super::*;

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

    #[test]
    fn snap_max_rect_and_signed_multimonitor_coords_work() {
        let rect = SnapMaxRect {
            visible: true,
            x: 1200,
            y: 6,
            w: 34,
            h: 28,
        };
        assert!(rect.contains_client_point(1200, 6));
        assert!(rect.contains_client_point(1233, 33));
        assert!(!rect.contains_client_point(1234, 6));
        assert!(!rect.contains_client_point(1200, 34));

        let neg_x: i16 = -540;
        let neg_y: i16 = -120;
        let packed = ((neg_x as u16 as u32) | ((neg_y as u16 as u32) << 16)) as isize;
        let pt = decode_lparam_screen_pt(packed);
        assert_eq!(pt.x, -540);
        assert_eq!(pt.y, -120);
    }

    #[test]
    fn snap_overlay_child_hwnd_returns_htmaxbutton_without_ex_transparent() {
        ensure_snap_overlay_class();
        let class_w = wide(SNAP_OVERLAY_CLASS_NAME);
        let static_w = wide("STATIC");
        unsafe {
            let hinst = GetModuleHandleW(ptr::null());
            let parent = CreateWindowExW(
                0,
                static_w.as_ptr(),
                ptr::null(),
                0,
                -32000,
                -32000,
                300,
                100,
                ptr::null_mut(),
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            assert!(!parent.is_null());

            let overlay = CreateWindowExW(
                0,
                class_w.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                220,
                6,
                34,
                28,
                parent,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            assert!(!overlay.is_null());

            let ex = GetWindowLongPtrW(overlay, GWL_EXSTYLE) as u32;
            assert_eq!(ex & 0x20, 0, "overlay must not set WS_EX_TRANSPARENT");
            assert_eq!(SendMessageW(overlay, WM_NCHITTEST, 0, 0), HTMAXBUTTON as LRESULT);
            assert_eq!(SendMessageW(overlay, WM_ERASEBKGND, 0, 0), 1);
            assert_eq!(SendMessageW(overlay, WM_NCPAINT, 0, 0), 0);
            assert_eq!(SendMessageW(overlay, WM_NCLBUTTONDOWN, HTMAXBUTTON as WPARAM, 0), 0);
            assert_eq!(SendMessageW(overlay, WM_NCLBUTTONUP, HTMAXBUTTON as WPARAM, 0), 0);

            let _ = DestroyWindow(overlay);
            let _ = DestroyWindow(parent);
        }
    }

    #[test]
    fn work_area_clamp_keeps_oversized_and_offscreen_window_inside_rcwork() {
        let rc_work = RECT {
            left: 0,
            top: 0,
            right: 1366,
            bottom: 728,
        };
        let (w, h, pos) = clamp_size_and_pos_to_work_area(2560.0, 1440.0, Some((1300, 700)), rc_work, 1.0);
        assert_eq!(w, 1366.0);
        assert_eq!(h, 728.0);
        assert_eq!(pos, Some((0, 0)));

        let (w2, h2, pos2) = clamp_size_and_pos_to_work_area(800.0, 600.0, Some((-100, -50)), rc_work, 1.0);
        assert_eq!(w2, 800.0);
        assert_eq!(h2, 600.0);
        assert_eq!(pos2, Some((0, 0)));

        assert_eq!(
            clamp_rect_to_work_area(-180, -40, 1480, 960, rc_work),
            (0, 0, 1366, 728)
        );
        assert!(!should_persist_normal_bounds(200, false, false, false, 1280, 800));
        assert!(!should_persist_normal_bounds(800, true, false, false, 1280, 800));
        assert!(!should_persist_normal_bounds(800, false, true, false, 1280, 800));
        assert!(!should_persist_normal_bounds(800, false, false, true, 1280, 800));
        assert!(!should_persist_normal_bounds(800, false, false, false, 300, 800));
        assert!(should_persist_normal_bounds(600, false, false, false, 1280, 800));
    }
}
