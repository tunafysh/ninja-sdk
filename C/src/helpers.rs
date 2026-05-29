use anyhow::Result;
use ninja::manager::ShurikenManager;
use serde::Serialize;
use serde_json::json;
use std::{
    ffi::{CStr, CString},
    os::raw::{c_char, c_void},
    path::PathBuf,
    ptr,
    sync::Arc,
};
use tokio::sync::Mutex as AsyncMutex;

use crate::error::set_last_error;
use crate::types::{ManagerBox, NinjaManagerOpaque};

pub(crate) fn str_from_c(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(ptr).to_str().ok().map(|s| s.to_string()) }
}

pub(crate) fn mgr_from_ptr(
    mgr: *mut NinjaManagerOpaque,
) -> Option<Arc<AsyncMutex<ShurikenManager>>> {
    if mgr.is_null() {
        return None;
    }
    let b = unsafe { &*(mgr as *mut ManagerBox) };
    Some(Arc::clone(&b.0))
}

pub(crate) fn path_from_c(ptr: *const c_char) -> Option<PathBuf> {
    str_from_c(ptr).map(PathBuf::from)
}

pub(crate) fn write_out_err(out_err: *mut *mut c_char, msg: &str) {
    set_last_error(msg.to_string());
    if !out_err.is_null() {
        unsafe { *out_err = CString::new(msg).unwrap().into_raw() };
    }
}

pub(crate) fn async_error(
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
    msg: &str,
) {
    set_last_error(msg.to_string());
    if let Some(cb_fn) = cb {
        let json = json!({ "error": msg }).to_string();
        cb_fn(userdata, CString::new(json).unwrap().into_raw());
    }
}

pub(crate) fn require_manager(
    mgr: *mut NinjaManagerOpaque,
    out_err: *mut *mut c_char,
    msg: &str,
) -> Option<Arc<AsyncMutex<ShurikenManager>>> {
    match mgr_from_ptr(mgr) {
        Some(m) => Some(m),
        None => {
            write_out_err(out_err, msg);
            None
        }
    }
}

pub(crate) fn require_name(
    name: *const c_char,
    out_err: *mut *mut c_char,
    msg: &str,
) -> Option<String> {
    match str_from_c(name) {
        Some(s) => Some(s),
        None => {
            write_out_err(out_err, msg);
            None
        }
    }
}

pub(crate) fn require_manager_async(
    mgr: *mut NinjaManagerOpaque,
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
    msg: &str,
) -> Option<Arc<AsyncMutex<ShurikenManager>>> {
    match mgr_from_ptr(mgr) {
        Some(m) => Some(m),
        None => {
            async_error(cb, userdata, msg);
            None
        }
    }
}

pub(crate) fn require_name_async(
    name: *const c_char,
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
    msg: &str,
) -> Option<String> {
    match str_from_c(name) {
        Some(s) => Some(s),
        None => {
            async_error(cb, userdata, msg);
            None
        }
    }
}

pub(crate) unsafe fn json_result_or_error<T: Serialize>(
    res: Result<T>,
    out_err: *mut *mut c_char,
) -> *mut c_char {
    match res {
        Ok(v) => match serde_json::to_string(&v) {
            Ok(s) => CString::new(s).unwrap().into_raw(),
            Err(e) => {
                let msg = format!("serde_json error: {}", e);
                set_last_error(msg.clone());
                if !out_err.is_null() {
                    unsafe { *out_err = CString::new(msg).unwrap().into_raw() };
                }
                ptr::null_mut()
            }
        },
        Err(e) => {
            let msg = format!("{}", e);
            set_last_error(msg.clone());
            if !out_err.is_null() {
                unsafe { *out_err = CString::new(msg).unwrap().into_raw() };
            }
            ptr::null_mut()
        }
    }
}
