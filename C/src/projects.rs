use std::{ffi::CString, os::raw::c_char, os::raw::c_void, ptr};

use crate::error::set_last_error;
use crate::helpers::{json_result_or_error, require_manager, require_manager_async};
use crate::runtime::RUNTIME;
use crate::types::NinjaManagerOpaque;

// ========================
// Sync project operations
// ========================

#[unsafe(no_mangle)]
/// List projects.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `out_err` can be null or a valid pointer.
///
/// Returns a JSON string (caller must free via `ninja_string_free`), or null on error.
pub unsafe extern "C" fn ninja_get_projects_sync(
    mgr: *mut NinjaManagerOpaque,
    out_err: *mut *mut c_char,
) -> *mut c_char {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return ptr::null_mut(),
    };
    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.get_projects().await
    });
    unsafe { json_result_or_error(res, out_err) }
}

// ========================
// Async project operations
// ========================

#[unsafe(no_mangle)]
/// List projects.
///
/// # Safety
/// `mgr` must be valid.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_get_projects_async(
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
            manager.get_projects().await
        };
        let json = match res {
            Ok(value) => match serde_json::to_string(&value) {
                Ok(s) => s,
                Err(e) => {
                    let msg = format!(
                        "Operation '{}' failed: {}",
                        stringify!(ninja_get_projects_async),
                        e
                    );
                    set_last_error(msg.clone());
                    serde_json::json!({ "error": msg }).to_string()
                }
            },
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed: {}",
                    stringify!(ninja_get_projects_async),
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
