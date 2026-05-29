use once_cell::sync::Lazy;
use std::{
    ffi::CString,
    os::raw::{c_char, c_int},
    ptr,
    sync::Mutex,
};

// ========================
// Last error tracking
// ========================
static LAST_ERROR: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

pub(crate) fn set_last_error(msg: String) {
    let mut lock = LAST_ERROR.lock().unwrap();
    *lock = Some(msg);
}

// ========================
// Error helpers
// ========================

/// Clears the last error message.
///
/// # Safety
/// Safe to call at any time. Does not dereference any pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ninja_clear_last_error() {
    let mut lock = LAST_ERROR.lock().unwrap();
    *lock = None;
}

/// Returns 1 if there is an error, 0 otherwise.
///
/// # Safety
/// Safe to call at any time. Does not dereference any pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ninja_has_error() -> c_int {
    if LAST_ERROR.lock().unwrap().is_some() {
        1
    } else {
        0
    }
}

/// Writes the last error into a buffer.
///
/// Returns:
/// - Number of bytes written (excluding null terminator)
/// - -1 if buffer is null or too small
/// - 0 if no error
///
/// # Safety
/// `buffer` must be valid for `buffer_size` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ninja_get_last_error_buf(
    buffer: *mut c_char,
    buffer_size: usize,
) -> c_int {
    if buffer.is_null() || buffer_size == 0 {
        return -1;
    }
    match &*LAST_ERROR.lock().unwrap() {
        Some(s) => {
            let bytes = s.as_bytes();
            if bytes.len() + 1 > buffer_size {
                return -1;
            }
            unsafe {
                ptr::copy_nonoverlapping(bytes.as_ptr(), buffer as *mut u8, bytes.len());
                *buffer.add(bytes.len()) = 0;
            }
            bytes.len() as c_int
        }
        None => 0,
    }
}

/// Returns the last error string (caller must free via `ninja_string_free`).
///
/// # Safety
/// The returned string must be freed with `ninja_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ninja_last_error() -> *mut c_char {
    match &*LAST_ERROR.lock().unwrap() {
        Some(s) => CString::new(s.as_str())
            .ok()
            .map_or(ptr::null_mut(), |c| c.into_raw()),
        None => ptr::null_mut(),
    }
}

/// Frees a string returned by the library.
///
/// # Safety
/// `s` must be a pointer returned by this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ninja_string_free(s: *mut c_char) {
    if !s.is_null() {
        let _ = unsafe { CString::from_raw(s) };
    }
}
