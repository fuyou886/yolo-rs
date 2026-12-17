//! status.txt + diag.log writers.
//!
//! The WebUI parses status.txt with `parseKV` (key=value whitespace separated)
//! and polls it every 2 s. Key set/format is the one the original daemon
//! prints at 0xc11d ("run=%d fps=%d hit=%d speed=%.0f ...").

use std::io::Write;
use std::os::raw::{c_char, c_int, c_long};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Default, Debug)]
pub struct Status {
    pub run: i32,
    pub fps: i32,
    pub hit: i32,
    pub speed: f32,
    pub smooth: f32,
    pub roi: i32,
    pub ads: i32,
    pub rot: i32,
    pub ori: i32,
    pub gap_max_us: i32,
    pub full_waits: i32,
    pub age_max_us: i32,
    pub over_budget: i32,
    pub reused: i32,
    pub detect_calls: i32,
    pub detect_max_us: i32,
    pub capture_avg_us: i32,
    pub fence_avg_us: i32,
    pub lock_avg_us: i32,
    pub copy_avg_us: i32,
    pub dims_w: i32,
    pub dims_h: i32,
}

impl Status {
    pub fn format_line(&self) -> String {
        format!(
            "run={} fps={} hit={} speed={:.0} smooth={:.0} roi={} ads={} rot={} ori={} \
gap_max_us={} full_waits={} age_max_us={} over_budget={} reused={} detect_calls={} \
detect_max_us={} capture_avg_us={} fence_avg_us={} lock_avg_us={} copy_avg_us={}\n",
            self.run,
            self.fps,
            self.hit,
            self.speed,
            self.smooth,
            self.roi,
            self.ads,
            self.rot,
            self.ori,
            self.gap_max_us,
            self.full_waits,
            self.age_max_us,
            self.over_budget,
            self.reused,
            self.detect_calls,
            self.detect_max_us,
            self.capture_avg_us,
            self.fence_avg_us,
            self.lock_avg_us,
            self.copy_avg_us
        )
    }
}

pub fn write_status(path: &Path, st: &Status) {
    let _ = std::fs::write(path, st.format_line());
}

#[repr(C)]
struct CTm {
    tm_sec: c_int,
    tm_min: c_int,
    tm_hour: c_int,
    tm_mday: c_int,
    tm_mon: c_int,
    tm_year: c_int,
    tm_wday: c_int,
    tm_yday: c_int,
    tm_isdst: c_int,
    tm_gmtoff: c_long,
    tm_zone: *const c_char,
}

extern "C" {
    fn localtime_r(t: *const i64, out: *mut CTm) -> *mut CTm;
}

/// diag.log line: "%02d:%02d:%02d.%03ld <msg>\n" (original 0xbbd5 format).
pub fn diag(path: &Path, msg: &str) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64;
    let ms = now.subsec_millis();
    let mut tm = CTm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };
    let ok = unsafe { !localtime_r(&secs, &mut tm).is_null() };
    let (h, m, s) = if ok {
        (tm.tm_hour, tm.tm_min, tm.tm_sec)
    } else {
        (0, 0, 0)
    };
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{:02}:{:02}:{:02}.{:03} {}", h, m, s, ms, msg);
    }
}