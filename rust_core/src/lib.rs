use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};

#[repr(C)]
pub struct JNIEnv {
    _private: [u8; 0],
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_novatuner_NativeBridge_normalizeCommandNative(
    _env: *mut JNIEnv,
    _class: *mut c_void,
    input: *const c_char,
) -> *mut c_char {
    if input.is_null() {
        return CString::new("").unwrap().into_raw();
    }
    let raw = CStr::from_ptr(input).to_string_lossy();
    let normalized = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    CString::new(normalized)
        .unwrap_or_else(|_| CString::new("").unwrap())
        .into_raw()
}
