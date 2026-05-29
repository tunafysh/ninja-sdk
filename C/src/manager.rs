use ninja::manager::ShurikenManager;
use std::{os::raw::c_char, ptr, sync::Arc};
use tokio::sync::Mutex as AsyncMutex;

use crate::helpers::write_out_err;
use crate::runtime::RUNTIME;
use crate::types::{ManagerBox, NinjaManagerOpaque};

// ========================
// Manager lifecycle
// ========================

/// Creates a new Ninja manager.
///
/// Returns a pointer to the manager, or null on failure.
/// `out_err` receives descriptive error message on failure.
///
/// # Safety
/// Caller must free the manager with `ninja_manager_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ninja_manager_new(out_err: *mut *mut c_char) -> *mut NinjaManagerOpaque {
    let res = RUNTIME.block_on(async { ShurikenManager::new().await });
    match res {
        Ok(manager) => Box::into_raw(Box::new(ManagerBox(Arc::new(AsyncMutex::new(manager)))))
            as *mut NinjaManagerOpaque,
        Err(e) => {
            let msg = format!("Failed to create manager: {}", e);
            write_out_err(out_err, &msg);
            ptr::null_mut()
        }
    }
}

/// Frees a Ninja manager pointer.
///
/// # Safety
/// `mgr` must be a valid pointer returned by `ninja_manager_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ninja_manager_free(mgr: *mut NinjaManagerOpaque) {
    if !mgr.is_null() {
        let _ = unsafe { Box::from_raw(mgr as *mut ManagerBox) };
    }
}
