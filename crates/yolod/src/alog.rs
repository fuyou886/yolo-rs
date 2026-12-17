//! logcat sink. The original logs through __android_log_print with the tag
//! "Aimbot" (0xb966) — every LiteRT/engine/capture message goes there.

#[cfg(target_os = "android")]
pub fn log(msg: &str) {
    use std::ffi::{c_char, c_int, CString};
    extern "C" {
        fn __android_log_print(prio: c_int, tag: *const c_char, fmt: *const c_char, ...) -> c_int;
    }
    const TAG: &[u8] = b"Aimbot\0";
    let Ok(c) = CString::new(msg) else { return };
    const FMT: &[u8] = b"%s\0";
    unsafe {
        __android_log_print(
            4, // ANDROID_LOG_INFO
            TAG.as_ptr() as *const c_char,
            FMT.as_ptr() as *const c_char,
            c.as_ptr(),
        );
    }
}

#[cfg(not(target_os = "android"))]
pub fn log(msg: &str) {
    eprintln!("{msg}");
}