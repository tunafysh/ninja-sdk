use serde_json::json;
use std::{
    ffi::CString,
    os::raw::{c_char, c_void},
};

use crate::error::set_last_error;
use crate::helpers::{require_manager, require_manager_async, write_out_err};
use crate::runtime::RUNTIME;
use crate::types::NinjaManagerOpaque;

// ========================
// Engine operations
// ========================

#[unsafe(no_mangle)]
/// Synchronous FFI function.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `out_err` can be null or a valid pointer.
pub unsafe extern "C" fn ninja_reset_engine_sync(
    mgr: *mut NinjaManagerOpaque,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return -1,
    };
    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.reset_engine().await
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!("Reset engine failed: {}", e);
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Asynchronous FFI function.
///
/// # Safety
/// `mgr` must be valid.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_reset_engine_async(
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
            manager.reset_engine().await
        };
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed: {}",
                    stringify!(ninja_reset_engine_async),
                    e
                );
                set_last_error(msg.clone());
                json!({ "error": msg }).to_string()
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
