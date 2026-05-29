use ninja::common::types::ArmoryMetadata;
use serde_json::json;
use std::{
    ffi::{CStr, CString},
    os::raw::{c_char, c_void},
    path::PathBuf,
};
use tokio::fs;

use crate::error::set_last_error;
use crate::helpers::{
    async_error, path_from_c, require_manager, require_manager_async, str_from_c, write_out_err,
};
use crate::runtime::RUNTIME;
use crate::types::NinjaManagerOpaque;

// ========================
// Forge / Install / Write options
// ========================

#[unsafe(no_mangle)]
/// Forge a shuriken from metadata JSON and source path and optionally output dir.
///
/// # Safety
/// `mgr` must be valid, `meta_json` and `src_path` must be valid C strings.
/// `out_err` can be null.
pub unsafe extern "C" fn ninja_forge_shuriken_sync(
    mgr: *mut NinjaManagerOpaque,
    meta_json: *const c_char,
    src_path: *const c_char,
    output_dir: *const c_char,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager was null") {
        Some(m) => m,
        None => return -1,
    };
    let meta_str = match str_from_c(meta_json) {
        Some(s) => s,
        None => {
            write_out_err(out_err, "Metadata JSON was null");
            return -1;
        }
    };
    let src = match path_from_c(src_path) {
        Some(p) => p,
        None => {
            write_out_err(out_err, "Source path was null");
            return -1;
        }
    };
    let meta: ArmoryMetadata = match serde_json::from_str(&meta_str) {
        Ok(m) => m,
        Err(e) => {
            let msg = format!("Invalid metadata JSON: {}", e);
            write_out_err(out_err, &msg);
            return -1;
        }
    };
    let output_dir_opt: Option<PathBuf> = if output_dir.is_null() {
        None
    } else {
        Some(PathBuf::from(unsafe {
            CStr::from_ptr(output_dir).to_string_lossy().to_string()
        }))
    };
    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.forge(meta, src, output_dir_opt).await
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!("Forge failed: {}", e);
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Install a shuriken from a path.
///
/// # Safety
/// `mgr` must be valid. `path_ptr` must be a valid C string. `out_err` can be null.
pub unsafe extern "C" fn ninja_install_shuriken_sync(
    mgr: *mut NinjaManagerOpaque,
    path_ptr: *const c_char,
    out_err: *mut *mut c_char,
) -> i32 {
    let path = match path_from_c(path_ptr) {
        Some(p) => p,
        None => {
            write_out_err(out_err, "Path was null");
            return -1;
        }
    };
    let manager = match require_manager(mgr, out_err, "Manager was null") {
        Some(m) => m,
        None => return -1,
    };
    let res = RUNTIME.block_on(async {
        let manager = manager.lock().await;
        manager.install(&path).await
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!("Install failed: {}", e);
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Write TOML options to a shuriken.
///
/// # Safety
/// `mgr` must be valid. `name` and `toml_str` must be valid C strings. `out_err` can be null.
pub unsafe extern "C" fn ninja_write_options_toml_sync(
    mgr: *mut NinjaManagerOpaque,
    name: *const c_char,
    toml_str: *const c_char,
    out_err: *mut *mut c_char,
) -> i32 {
    let manager = match require_manager(mgr, out_err, "Manager was null") {
        Some(m) => m,
        None => return -1,
    };
    let name = match str_from_c(name) {
        Some(s) => s,
        None => {
            write_out_err(out_err, "Name was null");
            return -1;
        }
    };
    let toml_str = match str_from_c(toml_str) {
        Some(s) => s,
        None => {
            write_out_err(out_err, "TOML string was null");
            return -1;
        }
    };
    let res = RUNTIME.block_on(async {
        let base_path = {
            let manager = manager.lock().await;
            manager.root_path.clone()
        };
        let path = base_path
            .join("shurikens")
            .join(&name)
            .join(".ninja")
            .join("options.toml");
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).await?;
        }
        fs::write(&path, toml_str).await?;
        Ok::<(), anyhow::Error>(())
    });
    match res {
        Ok(_) => 0,
        Err(e) => {
            let msg = format!("Write TOML failed: {}", e);
            write_out_err(out_err, &msg);
            -1
        }
    }
}

#[unsafe(no_mangle)]
/// Forge a shuriken from metadata JSON and source path and optionally output dir.
///
/// # Safety
/// `mgr` must be valid, `meta_json` and `src_path` must be valid C strings.
/// `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_forge_shuriken_async(
    mgr: *mut NinjaManagerOpaque,
    meta_json: *const c_char,
    src_path: *const c_char,
    output_dir: *const c_char,
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
) {
    let manager = match require_manager_async(mgr, cb, userdata, "Manager was null") {
        Some(m) => m,
        None => return,
    };
    let meta_str = match str_from_c(meta_json) {
        Some(s) => s,
        None => {
            async_error(cb, userdata, "Metadata JSON was null");
            return;
        }
    };
    let src = match path_from_c(src_path) {
        Some(p) => p,
        None => {
            async_error(cb, userdata, "Source path was null");
            return;
        }
    };
    let meta: ArmoryMetadata = match serde_json::from_str(&meta_str) {
        Ok(m) => m,
        Err(e) => {
            let msg = format!("Invalid metadata JSON: {}", e);
            async_error(cb, userdata, &msg);
            return;
        }
    };
    let output_dir_opt: Option<PathBuf> = if output_dir.is_null() {
        None
    } else {
        Some(PathBuf::from(unsafe {
            CStr::from_ptr(output_dir).to_string_lossy().to_string()
        }))
    };
    let userdata = userdata as usize;
    RUNTIME.spawn(async move {
        let res = {
            let manager = manager.lock().await;
            manager.forge(meta, src, output_dir_opt).await
        };
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!("Forge failed: {}", e);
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
/// Install a shuriken from a path.
///
/// # Safety
/// `mgr` must be valid. `path_ptr` must be a valid C string. `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_install_shuriken_async(
    mgr: *mut NinjaManagerOpaque,
    path_ptr: *const c_char,
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
) {
    let path = match path_from_c(path_ptr) {
        Some(p) => p,
        None => {
            async_error(cb, userdata, "Path was null");
            return;
        }
    };
    let manager = match require_manager_async(mgr, cb, userdata, "Manager was null") {
        Some(m) => m,
        None => return,
    };
    let userdata = userdata as usize;
    RUNTIME.spawn(async move {
        let res = {
            let manager = manager.lock().await;
            manager.install(&path).await
        };
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!("Install failed: {}", e);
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
/// Write TOML options to a shuriken.
///
/// # Safety
/// `mgr` must be valid. `name` and `toml_str` must be valid C strings. `cb` can be null.
/// `userdata` is passed to callback as-is.
pub unsafe extern "C" fn ninja_write_options_toml_async(
    mgr: *mut NinjaManagerOpaque,
    name: *const c_char,
    toml_str: *const c_char,
    cb: Option<extern "C" fn(*mut c_void, *const c_char)>,
    userdata: *mut c_void,
) {
    let manager = match require_manager_async(mgr, cb, userdata, "Manager was null") {
        Some(m) => m,
        None => return,
    };
    let name = match str_from_c(name) {
        Some(s) => s,
        None => {
            async_error(cb, userdata, "Name was null");
            return;
        }
    };
    let toml_str = match str_from_c(toml_str) {
        Some(s) => s,
        None => {
            async_error(cb, userdata, "TOML string was null");
            return;
        }
    };
    let userdata = userdata as usize;
    RUNTIME.spawn(async move {
        let res = (async {
            let base_path = {
                let manager = manager.lock().await;
                manager.root_path.clone()
            };
            let path = base_path
                .join("shurikens")
                .join(&name)
                .join(".ninja")
                .join("options.toml");
            if let Some(p) = path.parent() {
                fs::create_dir_all(p).await?;
            }
            fs::write(&path, toml_str).await?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        let json = match res {
            Ok(_) => json!({ "ok": true }).to_string(),
            Err(e) => {
                let msg = format!("Write TOML failed: {}", e);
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
