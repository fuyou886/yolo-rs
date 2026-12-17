//! Game process discovery.
//!
//! The original walks /proc/<pid>/cmdline looking for the three Delta Force
//! packages (or YOLOD_APP override) and checks the module list for libUE4.so.

use std::fs;
use std::path::Path;

pub const DEFAULT_APPS: [&str; 3] = [
    "com.garena.game.df",
    "com.tencent.tmgp.dfm",
    "com.proxima.dfm",
];

pub fn app_names() -> Vec<String> {
    match std::env::var("YOLOD_APP") {
        Ok(v) if !v.is_empty() => vec![v],
        _ => DEFAULT_APPS.iter().map(|s| s.to_string()).collect(),
    }
}

/// First PID whose cmdline[0] matches one of the game packages.
pub fn find_game() -> Option<u32> {
    let apps = app_names();
    let rd = fs::read_dir("/proc").ok()?;
    for ent in rd.flatten() {
        let name = ent.file_name();
        let Some(pid) = name.to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        let Ok(bytes) = fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        if bytes.is_empty() {
            continue;
        }
        let cmd = bytes.split(|b| *b == 0).next().unwrap_or(&[]);
        let Ok(cmd) = std::str::from_utf8(cmd) else {
            continue;
        };
        if apps.iter().any(|a| cmd == a) {
            return Some(pid);
        }
    }
    None
}

/// Base address of a module in the target process, straight from maps.
pub fn module_base(pid: u32, module: &str) -> Option<u64> {
    let maps = fs::read_to_string(format!("/proc/{pid}/maps")).ok()?;
    for line in maps.lines() {
        if let Some(rest) = line.split_whitespace().nth(5) {
            let path = Path::new(rest);
            if path.file_name().and_then(|s| s.to_str()) == Some(module) {
                let start = line.split('-').next()?;
                return u64::from_str_radix(start, 16).ok();
            }
        }
    }
    None
}
