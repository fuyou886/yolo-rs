//! QNN HTP delegate (yolod_qnn flavour).
//!
//! What the qnn binary adds over yolod (from its string delta):
//!   * refuses to run on non-Qualcomm SoCs ("Non-Qualcomm CPU detected, skipping QNN HTP")
//!   * preloads libadsprpc.so / libcdsprpc.so with RTLD_GLOBAL so the HTP
//!     transport can resolve before libQnnTFLiteDelegate.so is opened
//!   * dlopen libQnnTFLiteDelegate.so and creates a TfLiteQnnDelegate
//!     (TfLiteQnnDelegateOptionsDefault -> Create -> AddDelegate)
//!   * env knobs: YOLOD_QNN_DIR, YOLOD_QNN_PD, YOLOD_HTP_PROFILE
//!
//! The options struct is opaque (only shipped as a shared library); the
//! fields we overwrite below are the exact offsets the stripped binary
//! stores into before calling TfLiteQnnDelegateCreate.

use std::ffi::{c_char, c_int, c_void, CString};

extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

const RTLD_NOW: c_int = 2;
const RTLD_GLOBAL: c_int = 0x100;

#[repr(C)]
pub struct QnnOptions {
    pub raw: [u8; 256],
}

impl QnnOptions {
    fn put_u32(&mut self, off: usize, v: u32) {
        if off + 4 <= self.raw.len() {
            self.raw[off..off + 4].copy_from_slice(&v.to_ne_bytes());
        }
    }
    fn put_ptr(&mut self, off: usize, p: *const c_char) {
        let b = (p as u64).to_ne_bytes();
        if off + 8 <= self.raw.len() {
            self.raw[off..off + 8].copy_from_slice(&b);
        }
    }
}

type FnDefault = unsafe extern "C" fn() -> QnnOptions;
type FnCreate = unsafe extern "C" fn(*const QnnOptions) -> *mut c_void;
type FnDelete = unsafe extern "C" fn(*mut c_void);

pub struct QnnDelegate {
    pub ptr: *mut c_void,
    delete: FnDelete,
}

impl Drop for QnnDelegate {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { (self.delete)(self.ptr) }
        }
    }
}

pub fn is_qualcomm() -> bool {
    let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") else {
        return false;
    };
    let l = info.to_ascii_lowercase();
    l.contains("qualcomm") || l.contains("snapdragon")
}

fn qnn_dir() -> String {
    if let Ok(v) = std::env::var("YOLOD_QNN_DIR") {
        if !v.is_empty() {
            return v;
        }
    }
    if let Ok(exe) = std::fs::read_link("/proc/self/exe") {
        if let Some(dir) = exe.parent() {
            return dir.to_string_lossy().into_owned();
        }
    }
    "/data/adb/modules/yolo/bin".to_string()
}

fn dlopen_path(path: &str, global: bool) -> *mut c_void {
    let Ok(c) = CString::new(path) else {
        return std::ptr::null_mut();
    };
    unsafe { dlopen(c.as_ptr(), RTLD_NOW | if global { RTLD_GLOBAL } else { 0 }) }
}

/// Preload the QMI/DSP transports the HTP backend sits on.
pub fn preload_transports() {
    let dir = qnn_dir();
    for name in ["libadsprpc.so", "libcdsprpc.so"] {
        let p = format!("{dir}/{name}");
        let h = dlopen_path(&p, true);
        if h.is_null() {
            let h2 = dlopen_path(name, true);
            if h2.is_null() {
                eprintln!("{name} not available: dlopen failed");
            } else {
                eprintln!("{name} preloaded");
            }
        } else {
            eprintln!("{name} preloaded");
        }
    }
}

/// Returns the delegate to hand to TfLiteInterpreterOptionsAddDelegate.
/// `None` means: fall back to the normal yolod backend selection.
pub fn create_delegate() -> Option<QnnDelegate> {
    if !is_qualcomm() {
        eprintln!("Non-Qualcomm CPU detected, skipping QNN HTP");
        return None;
    }
    preload_transports();

    let dir = qnn_dir();
    let mut h = dlopen_path(&format!("{dir}/libQnnTFLiteDelegate.so"), false);
    if h.is_null() {
        h = dlopen_path("libQnnTFLiteDelegate.so", false);
    }
    if h.is_null() {
        eprintln!("QNN HTP delegate creation failed: dlopen libQnnTFLiteDelegate.so");
        return None;
    }

    let sym = |n: &str| -> *mut c_void {
        let Ok(c) = CString::new(n) else {
            return std::ptr::null_mut();
        };
        unsafe { dlsym(h, c.as_ptr()) }
    };
    let p_def = sym("TfLiteQnnDelegateOptionsDefault");
    let p_create = sym("TfLiteQnnDelegateCreate");
    let p_delete = sym("TfLiteQnnDelegateDelete");
    if p_def.is_null() || p_create.is_null() || p_delete.is_null() {
        eprintln!("QNN HTP delegate creation failed: missing symbols");
        return None;
    }
    let def: FnDefault = unsafe { std::mem::transmute(p_def) };
    let create: FnCreate = unsafe { std::mem::transmute(p_create) };
    let delete: FnDelete = unsafe { std::mem::transmute(p_delete) };

    // TfLiteQnnDelegateOptionsDefault() (returned via sret)
    let mut opts: QnnOptions = unsafe { def() };

    // [sp+8] = 2 -> version field at struct offset 0
    opts.put_u32(0, 2);

    // backend/cache path pointer at offset 16: YOLOD_QNN_DIR else the module bin dir
    let dir_c = CString::new(dir.clone()).unwrap_or_default();
    opts.put_ptr(16, dir_c.as_ptr());

    // YOLOD_QNN_PD: pd_session id, logged only in the original unless set
    let pd = std::env::var("YOLOD_QNN_PD")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    eprintln!("QNN HTP pd_session: {pd}");

    // YOLOD_HTP_PROFILE: default 1, "balanced" -> 2, "burst" -> 8
    let profile: i32 = match std::env::var("YOLOD_HTP_PROFILE").ok().as_deref() {
        Some("balanced") => 2,
        Some("burst") => 8,
        _ => 1,
    };
    eprintln!("QNN HTP requested performance mode: {profile}");
    opts.put_u32(40, profile as u32); // [sp+48]
    opts.put_u32(48, 1); // [sp+56]  (bool, always 1 in the original)
    let signed = matches!(
        std::env::var("YOLOD_HTP_PROFILE").ok().as_deref(),
        Some("signed")
    );
    opts.put_u32(52, signed as u32); // [sp+60]
    opts.put_u32(56, 2); // [sp+64]

    let ptr = unsafe { create(&opts) };
    if ptr.is_null() {
        eprintln!("QNN HTP delegate creation failed");
        return None;
    }
    eprintln!("QNN HTP delegate created");
    Some(QnnDelegate { ptr, delete })
}