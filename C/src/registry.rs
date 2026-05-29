use std::{ffi::CString, os::raw::c_char, os::raw::c_void, ptr};

use crate::error::set_last_error;
use crate::helpers::{
    json_result_or_error, require_manager, require_manager_async, require_name, require_name_async,
};
use crate::runtime::RUNTIME;
use crate::types::NinjaManagerOpaque;

// ========================
// Sync registry operations
// ========================

#[unsafe(no_mangle)]
/// Fetch all shurikens from configured registries.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `out_err` can be null or a valid pointer.
///
/// Returns a JSON string (caller must free via `ninja_string_free`), or null on error.
pub unsafe extern "C" fn ninja_registry_get_all_shurikens_sync(
    mgr: *mut NinjaManagerOpaque,
    out_err: *mut *mut c_char,
) -> *mut c_char {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return ptr::null_mut(),
    };
    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        Ok(manager.registry_get_all_shurikens().await)
    });
    unsafe { json_result_or_error(res, out_err) }
}

#[unsafe(no_mangle)]
/// Fetch a shuriken by name from configured registries.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `name` must be valid C string.
/// `out_err` can be null or a valid pointer.
///
/// Returns a JSON string (caller must free via `ninja_string_free`), or null on error.
pub unsafe extern "C" fn ninja_registry_get_shuriken_sync(
    mgr: *mut NinjaManagerOpaque,
    name: *const c_char,
    out_err: *mut *mut c_char,
) -> *mut c_char {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return ptr::null_mut(),
    };
    let name = match require_name(name, out_err, "Name pointer was null") {
        Some(s) => s,
        None => return ptr::null_mut(),
    };
    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        Ok(manager.registry_get_shuriken(name).await)
    });
    unsafe { json_result_or_error(res, out_err) }
}

// ========================
// Async registry operations
// ========================

#[unsafe(no_mangle)]
/// Fetch all shurikens from configured registries.
///
/// # Safety
/// `mgr` must be valid.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_registry_get_all_shurikens_async(
    mgr: *mut NinjaManagerOpaque,
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
) {
    let manager = match require_manager_async(mgr, cb, userdata, "Manager pointer was null") {
        Some(m) => m,
        None => return,
    };
    let userdata = userdata as usize;
    RUNTIME.spawn(async move {
        let res = {
            let manager = manager.lock().await;
            Ok::<_, anyhow::Error>(manager.registry_get_all_shurikens().await)
        };
        let json = match res {
            Ok(value) => match serde_json::to_string(&value) {
                Ok(s) => s,
                Err(e) => {
                    let msg = format!(
                        "Operation '{}' failed: {}",
                        stringify!(ninja_registry_get_all_shurikens_async),
                        e
                    );
                    set_last_error(msg.clone());
                    serde_json::json!({ "error": msg }).to_string()
                }
            },
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed: {}",
                    stringify!(ninja_registry_get_all_shurikens_async),
                    e
                );
                set_last_error(msg.clone());
                serde_json::json!({ "error": msg }).to_string()
            }
        };
        if let Some(cb_fn) = cb {
            cb_fn(
                userdata as *mut c_void,
                CString::new(json).unwrap().into_raw(),
            );
        }
    });
}

#[unsafe(no_mangle)]
/// Fetch a shuriken by name from configured registries.
///
/// # Safety
/// `mgr` must be valid.
/// `name` must be valid C string.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_registry_get_shuriken_async(
    mgr: *mut NinjaManagerOpaque,
    name: *const c_char,
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
) {
    let manager = match require_manager_async(mgr, cb, userdata, "Manager pointer was null") {
        Some(m) => m,
        None => return,
    };
    let name = match require_name_async(name, cb, userdata, "Name pointer was null") {
        Some(s) => s,
        None => return,
    };
    let userdata = userdata as usize;
    RUNTIME.spawn(async move {
        let res = {
            let manager = manager.lock().await;
            Ok::<_, anyhow::Error>(manager.registry_get_shuriken(name).await)
        };
        let json = match res {
            Ok(value) => match serde_json::to_string(&value) {
                Ok(s) => s,
                Err(e) => {
                    let msg = format!(
                        "Operation '{}' failed: {}",
                        stringify!(ninja_registry_get_shuriken_async),
                        e
                    );
                    set_last_error(msg.clone());
                    serde_json::json!({ "error": msg }).to_string()
                }
            },
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed: {}",
                    stringify!(ninja_registry_get_shuriken_async),
                    e
                );
                set_last_error(msg.clone());
                serde_json::json!({ "error": msg }).to_string()
            }
        };
        if let Some(cb_fn) = cb {
            cb_fn(
                userdata as *mut c_void,
                CString::new(json).unwrap().into_raw(),
            );
        }
    });
}
