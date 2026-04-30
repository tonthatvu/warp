// Ported minimal native FFI pieces from IronCode native tool.

mod wildcard;
pub use wildcard::wildcard_match;

// Re-export a C ABI for basic wildcard match to be used by JS/TS FFI in other parts.
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[no_mangle]
pub unsafe extern "C" fn wildcard_match_ffi(s: *const c_char, pattern: *const c_char) -> i32 {
    if s.is_null() || pattern.is_null() {
        return 0;
    }
    let s = CStr::from_ptr(s).to_str().unwrap_or("");
    let pattern = CStr::from_ptr(pattern).to_str().unwrap_or("");
    if wildcard::wildcard_match(s, pattern) {
        1
    } else {
        0
    }
}
