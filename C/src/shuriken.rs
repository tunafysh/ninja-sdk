use serde_json::json;
use std::{
    ffi::CString,
    os::raw::{c_char, c_void},
};

use crate::error::set_last_error;
use crate::helpers::{
    require_manager, require_manager_async, require_name, require_name_async, write_out_err,
};
use crate::runtime::RUNTIME;
use crate::types::NinjaManagerOpaque;

// ========================
// Sync Shuriken operations
// ========================

#[unsafe(no_mangle)]
/// Synchronous FFI function.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `name` must be valid C string.
/// `out_err` can be null or a valid pointer.
pub unsafe extern "C" fn ninja_start_shuriken_sync(
    mgr: *mut NinjaManagerOpaque,
    name: *const c_char,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return -1,
    };
    let name = match require_name(name, out_err, "Name pointer was null") {
        Some(s) => s,
        None => return -1,
    };

    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.start(&name).await
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!(
                "Operation '{}' failed for '{}': {}",
                stringify!(ninja_start_shuriken_sync),
                name,
                e
            );
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Synchronous FFI function.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `name` must be valid C string.
/// `out_err` can be null or a valid pointer.
pub unsafe extern "C" fn ninja_stop_shuriken_sync(
    mgr: *mut NinjaManagerOpaque,
    name: *const c_char,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return -1,
    };
    let name = match require_name(name, out_err, "Name pointer was null") {
        Some(s) => s,
        None => return -1,
    };

    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.stop(&name).await
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!(
                "Operation '{}' failed for '{}': {}",
                stringify!(ninja_stop_shuriken_sync),
                name,
                e
            );
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Synchronous FFI function.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `out_err` can be null or a valid pointer.
pub unsafe extern "C" fn ninja_refresh_shurikens_sync(
    mgr: *mut NinjaManagerOpaque,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return -1,
    };

    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.refresh().await
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!(
                "Operation '{}' failed: {}",
                stringify!(ninja_refresh_shurikens_sync),
                e
            );
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Synchronous FFI function.
///
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `name` must be valid C string.
/// `out_err` can be null or a valid pointer.
pub unsafe extern "C" fn ninja_remove_shuriken_sync(
    mgr: *mut NinjaManagerOpaque,
    name: *const c_char,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return -1,
    };
    let name = match require_name(name, out_err, "Name pointer was null") {
        Some(s) => s,
        None => return -1,
    };

    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.remove(&name).await
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!(
                "Operation '{}' failed for '{}': {}",
                stringify!(ninja_remove_shuriken_sync),
                name,
                e
            );
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Synchronous FFI function to get the list of shurikens.
/// Returns an array of names of the shurikens.
/// # Safety
/// `mgr` must be a valid pointer to a NinjaManagerOpaque.
/// `out` must be a valid pointer to a pointer to char.
/// `out_err` can be null or a valid pointer.
pub unsafe extern "C" fn ninja_list_shurikens_sync(
    mgr: *mut NinjaManagerOpaque,
    with_state: bool,
    out: *mut *mut c_char,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager pointer was null") {
        Some(m) => m,
        None => return -1,
    };

    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.list(with_state).await
    });

    match res {
        Ok(either::Either::Left(list)) => {
            let json = match serde_json::to_string(&list) {
                Ok(s) => s,
                Err(e) => {
                    let msg = format!("Failed to serialize shuriken list: {}", e);
                    write_out_err(out_err, &msg);
                    return -1;
                }
            };
            unsafe {
                if !out.is_null() {
                    *out = CString::new(json).unwrap().into_raw();
                }
            }
            0
        }
        Ok(either::Either::Right(errors)) => {
            let msg = format!(
                "Operation '{}' failed: {}",
                stringify!(ninja_list_shurikens_sync),
                errors.join("; ")
            );
            write_out_err(out_err, &msg);
            -1
        }
        Err(e) => {
            let msg = format!(
                "Operation '{}' failed: {}",
                stringify!(ninja_list_shurikens_sync),
                e
            );
            write_out_err(out_err, &msg);
            -1
        }
    }
}

// ========================
// Async Shuriken operations
// ========================

#[unsafe(no_mangle)]
/// Asynchronous FFI function.
///
/// # Safety
/// `mgr` must be valid.
/// `name` must be valid C string.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_start_shuriken_async(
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
            manager.start(&name).await
        };
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed for '{}': {}",
                    stringify!(ninja_start_shuriken_async),
                    name,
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

#[unsafe(no_mangle)]
/// Asynchronous FFI function.
///
/// # Safety
/// `mgr` must be valid.
/// `name` must be valid C string.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_stop_shuriken_async(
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
            manager.stop(&name).await
        };
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed for '{}': {}",
                    stringify!(ninja_stop_shuriken_async),
                    name,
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

#[unsafe(no_mangle)]
/// Asynchronous FFI function.
///
/// # Safety
/// `mgr` must be valid.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_refresh_shurikens_async(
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
            manager.refresh().await
        };
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed: {}",
                    stringify!(ninja_refresh_shurikens_async),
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

#[unsafe(no_mangle)]
/// Asynchronous FFI function.
///
/// # Safety
/// `mgr` must be valid.
/// `name` must be valid C string.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_remove_shuriken_async(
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
            manager.remove(&name).await
        };
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed for '{}': {}",
                    stringify!(ninja_remove_shuriken_async),
                    name,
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

#[unsafe(no_mangle)]
/// Asynchronous FFI function to get the list of shurikens.
///
/// # Safety
/// `mgr` must be valid.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_list_shurikens_async(
    mgr: *mut NinjaManagerOpaque,
    with_state: bool,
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
            manager.list(with_state).await
        };
        let json = match res {
            Ok(either::Either::Left(list)) => {
                match serde_json::to_string(&list) {
                    Ok(s) => s,
                    Err(e) => {
                        let msg = format!("Failed to serialize shuriken list: {}", e);
                        set_last_error(msg.clone());
                        json!({ "error": msg }).to_string()
                    }
                }
            }
            Ok(either::Either::Right(errors)) => {
                let msg = format!(
                    "Operation '{}' failed: {}",
                    stringify!(ninja_list_shurikens_async),
                    errors.join("; ")
                );
                set_last_error(msg.clone());
                json!({ "error": msg }).to_string()
            }
            Err(e) => {
                let msg = format!(
                    "Operation '{}' failed: {}",
                    stringify!(ninja_list_shurikens_async),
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
