//! Screen capture + 320x320 letterbox preprocessing.
//!
//! The original tries SurfaceComposerClient/ScreenshotClient through
//! libgui.so (YOLOD_CAPTURE=auto/native) and falls back to the raw
//! `/system/bin/screencap` pipe (YOLOD_CAPTURE=screencap) when the native
//! path fails or is disabled. This port keeps the screencap pipe — it needs
//! no libbinder C++ ABI and produces the same RGBA_8888 buffer.
//!
//! screencap raw stream: [u32 width][u32 height][u32 format] + w*h*4 bytes
//! (format 1 = RGBA_8888, 2 = RGBX_8888).

use std::io::Read;
use std::process::{Command, Stdio};

pub const MODEL: usize = 320;

/// YOLOD_CAPTURE semantics from 0x181e0..0x18258:
///   unset / "auto"  -> native allowed (ctx+432=1), fallback allowed
///   "native"        -> native allowed, no screencap fallback flag
///   anything else   -> screencap only (ctx+432=0)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CaptureMode {
    Auto,
    Native,
    Screencap,
}

pub fn capture_mode() -> CaptureMode {
    match std::env::var("YOLOD_CAPTURE") {
        Ok(v) if !v.is_empty() => match v.as_str() {
            "auto" => CaptureMode::Auto,
            "native" => CaptureMode::Native,
            _ => CaptureMode::Screencap,
        },
        _ => CaptureMode::Auto,
    }
}

impl CaptureMode {
    /// true when the original would attempt the libgui native path first
    pub fn native_allowed(self) -> bool {
        self != CaptureMode::Screencap
    }
}

#[derive(Clone)]
pub struct Frame {
    pub w: u32,
    pub h: u32,
    /// RGBA_8888, row major, w*h*4 bytes.
    pub data: Vec<u8>,
}

pub fn screencap() -> Result<Frame, String> {
    let mut child = Command::new("/system/bin/screencap")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    let mut out = Vec::new();
    if let Some(mut so) = child.stdout.take() {
        so.read_to_end(&mut out).map_err(|e| format!("read: {e}"))?;
    }
    let st = child.wait().map_err(|e| format!("wait: {e}"))?;
    if !st.success() {
        return Err(format!("screencap exit {:?}", st.code()));
    }
    if out.len() < 12 {
        return Err("short header".into());
    }
    let w = u32::from_le_bytes([out[0], out[1], out[2], out[3]]);
    let h = u32::from_le_bytes([out[4], out[5], out[6], out[7]]);
    let fmt = u32::from_le_bytes([out[8], out[9], out[10], out[11]]);
    if w == 0 || h == 0 || w > 8192 || h > 8192 {
        return Err(format!("bad dims {w}x{h}"));
    }
    let need = 12usize
        .checked_add((w as usize).saturating_mul(h as usize).saturating_mul(4))
        .ok_or("size overflow")?;
    if out.len() < need {
        return Err(format!("short body {} < {need}", out.len()));
    }
    if fmt != 1 && fmt != 2 {
        return Err(format!("unsupported format {fmt}"));
    }
    let data = out[12..need].to_vec();
    Ok(Frame { w, h, data })
}

/// Display rotation from SurfaceFlinger state, as ROTATION_* index 0..3.
/// Queried once per session (the original reads it from DisplayState).
pub fn display_rotation() -> i32 {
    let out = Command::new("/system/bin/sh")
        .arg("-c")
        .arg("dumpsys window displays 2>/dev/null | grep -m1 -o 'mCurrentRotation=ROTATION_[0-9]*'")
        .output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout);
        for (pat, v) in [
            ("ROTATION_0", 0),
            ("ROTATION_90", 1),
            ("ROTATION_180", 2),
            ("ROTATION_270", 3),
        ] {
            if s.contains(pat) {
                return v;
            }
        }
    }
    0
}

/// Rotate the RGBA frame clockwise by 90° * ori.
pub fn rotate(frame: &Frame, ori: i32) -> Frame {
    let (w, h) = (frame.w as usize, frame.h as usize);
    let ori = ori.rem_euclid(4);
    if ori == 0 {
        return frame.clone();
    }
    let (nw, nh) = if ori == 2 { (w, h) } else { (h, w) };
    let mut dst = vec![0u8; nw * nh * 4];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = match ori {
                1 => (h - 1 - y, x),             // 90 cw
                2 => (w - 1 - x, h - 1 - y),     // 180
                _ => (y, w - 1 - x),             // 270 cw
            };
            let si = (y * w + x) * 4;
            let di = (dy * nw + dx) * 4;
            dst[di..di + 4].copy_from_slice(&frame.data[si..si + 4]);
        }
    }
    Frame {
        w: nw as u32,
        h: nh as u32,
        data: dst,
    }
}

/// Crop a centered `roi` square from the frame and bilinear-resize it to
/// 320x320 RGB (normalised to 0..1 like the TF-exported model expects).
/// Writes interleaved NHWC floats into `out` (320*320*3).
pub fn letterbox(frame: &Frame, roi: i32, ori: i32, out: &mut [f32]) -> bool {
    let rot = rotate(frame, ori);
    let w = rot.w as usize;
    let h = rot.h as usize;
    let size = (roi.max(100) as usize).min(w).min(h);
    if size < 32 || out.len() < MODEL * MODEL * 3 {
        return false;
    }
    let x0 = (w - size) / 2;
    let y0 = (h - size) / 2;
    let scale = size as f32 / MODEL as f32;

    for oy in 0..MODEL {
        let sy = y0 as f32 + (oy as f32 + 0.5) * scale - 0.5;
        let y0i = sy.floor().max(0.0) as usize;
        let y1i = (y0i + 1).min(h - 1);
        let fy = (sy - y0i as f32).clamp(0.0, 1.0);
        for ox in 0..MODEL {
            let sx = x0 as f32 + (ox as f32 + 0.5) * scale - 0.5;
            let x0i = sx.floor().max(0.0) as usize;
            let x1i = (x0i + 1).min(w - 1);
            let fx = (sx - x0i as f32).clamp(0.0, 1.0);
            for c in 0..3 {
                let p00 = rot.data[(y0i * w + x0i) * 4 + c] as f32;
                let p10 = rot.data[(y0i * w + x1i) * 4 + c] as f32;
                let p01 = rot.data[(y1i * w + x0i) * 4 + c] as f32;
                let p11 = rot.data[(y1i * w + x1i) * 4 + c] as f32;
                let v = (p00 * (1.0 - fx) + p10 * fx) * (1.0 - fy)
                    + (p01 * (1.0 - fx) + p11 * fx) * fy;
                out[(oy * MODEL + ox) * 3 + c] = v / 255.0;
            }
        }
    }
    true
}