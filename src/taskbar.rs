use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::ptr;

use windows_sys::core::{GUID, HRESULT, PCWSTR};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};

const CLSID_TASKBAR_LIST: GUID = GUID {
    data1: 0x56FDF344,
    data2: 0xFD6D,
    data3: 0x11d0,
    data4: [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90],
};
const IID_ITASKBAR_LIST3: GUID = GUID {
    data1: 0xEA1AFB91,
    data2: 0x9E28,
    data3: 0x4B86,
    data4: [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF],
};

#[repr(C)]
struct ComObject {
    vtbl: *const *const c_void,
}

pub struct TaskbarController {
    ptr: *mut ComObject,
    com_initialized: bool,
}

impl TaskbarController {
    pub fn new() -> Self {
        unsafe {
            let hr_co = CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32);
            let com_initialized = hr_co >= 0;
            let mut raw: *mut c_void = ptr::null_mut();
            let hr = CoCreateInstance(&CLSID_TASKBAR_LIST, ptr::null_mut(), CLSCTX_INPROC_SERVER, &IID_ITASKBAR_LIST3, &mut raw);
            if hr >= 0 && !raw.is_null() {
                let obj = raw as *mut ComObject;
                let hr_init: unsafe extern "system" fn(*mut c_void) -> HRESULT = std::mem::transmute(*(*obj).vtbl.add(3));
                if hr_init(raw) >= 0 {
                    return Self { ptr: obj, com_initialized };
                }
                let release: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*(*obj).vtbl.add(2));
                release(raw);
            }
            Self { ptr: ptr::null_mut(), com_initialized }
        }
    }

    pub fn set_progress(&self, hwnd: isize, done: u64, total: u64) {
        if self.ptr.is_null() || hwnd == 0 { return; }
        unsafe {
            let set_state: unsafe extern "system" fn(*mut c_void, HWND, i32) -> HRESULT = std::mem::transmute(*(*self.ptr).vtbl.add(10));
            let set_value: unsafe extern "system" fn(*mut c_void, HWND, u64, u64) -> HRESULT = std::mem::transmute(*(*self.ptr).vtbl.add(9));
            if total == 0 || done >= total {
                let _ = set_state(self.ptr as *mut c_void, hwnd as HWND, 0);
            } else {
                let _ = set_state(self.ptr as *mut c_void, hwnd as HWND, 2);
                let _ = set_value(self.ptr as *mut c_void, hwnd as HWND, done, total);
            }
        }
    }

    pub fn set_error(&self, hwnd: isize) {
        if self.ptr.is_null() || hwnd == 0 { return; }
        unsafe {
            let set_state: unsafe extern "system" fn(*mut c_void, HWND, i32) -> HRESULT = std::mem::transmute(*(*self.ptr).vtbl.add(10));
            let _ = set_state(self.ptr as *mut c_void, hwnd as HWND, 4); // TBPF_ERROR
        }
    }

    pub fn set_paused(&self, hwnd: isize) {
        if self.ptr.is_null() || hwnd == 0 { return; }
        unsafe {
            let set_state: unsafe extern "system" fn(*mut c_void, HWND, i32) -> HRESULT = std::mem::transmute(*(*self.ptr).vtbl.add(10));
            let _ = set_state(self.ptr as *mut c_void, hwnd as HWND, 8); // TBPF_PAUSED
        }
    }

    pub fn set_tooltip(&self, hwnd: isize, text: &str) {
        if self.ptr.is_null() || hwnd == 0 { return; }
        let wide: Vec<u16> = OsStr::new(text).encode_wide().chain(std::iter::once(0)).collect();
        unsafe {
            let set_tip: unsafe extern "system" fn(*mut c_void, HWND, PCWSTR) -> HRESULT = std::mem::transmute(*(*self.ptr).vtbl.add(19));
            let _ = set_tip(self.ptr as *mut c_void, hwnd as HWND, wide.as_ptr());
        }
    }
}

impl Drop for TaskbarController {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*(*self.ptr).vtbl.add(2));
                release(self.ptr as *mut c_void);
            }
            self.ptr = ptr::null_mut();
        }
        if self.com_initialized {
            unsafe { CoUninitialize(); }
            self.com_initialized = false;
        }
    }
}
