//! config.conf reader — same keys, defaults and clamps as cfg.sh.
//!
//! cfg.sh is what the WebUI writes through; yolod polls the file so a slider
//! change lands without a restart.

use std::path::Path;

pub const SPEED_DEF: f32 = 100.0;
pub const SMOOTH_DEF: f32 = 5.0;
pub const ROI_DEF: i32 = 400;
pub const ADS_DEF: bool = true;
pub const ENABLE_DEF: bool = true;
pub const BOOT_DEF: bool = true;
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub speed: f32,
    pub smooth: f32,
    pub roi: i32,
    pub ads: bool,
    pub enable: bool,
    /// WebUI "开机自动加载驱动" toggle; consumed by post-fs-data.sh/service.sh,
    /// parsed here only so the Rust side mirrors cfg.sh's key set.
    pub boot: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            speed: SPEED_DEF,
            smooth: SMOOTH_DEF,
            roi: ROI_DEF,
            ads: ADS_DEF,
            enable: ENABLE_DEF,
            boot: BOOT_DEF,
        }
    }
}

impl Config {
    pub fn clamp(&mut self) {
        self.speed = self.speed.clamp(1.0, 300.0);
        self.smooth = self.smooth.clamp(0.0, 20.0);
        self.roi = self.roi.clamp(100, 1264);
    }

    pub fn load(path: &Path) -> Config {
        let mut cfg = Config::default();
        cfg.reload(path);
        cfg
    }

    pub fn reload(&mut self, path: &Path) {
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                let k = k.trim();
                let v = v.trim();
                // fscanf format in the original watcher: sscanf(line, "%31[^=]=%d", key, &val)
                let int = |s: &str| -> Option<i32> {
                    s.trim().parse::<i32>().ok()
                };
                match k {
                    "speed" => {
                        if let Some(n) = int(v) {
                            self.speed = n.clamp(1, 300) as f32;
                        }
                    }
                    "smooth" => {
                        if let Some(n) = int(v) {
                            self.smooth = n.clamp(0, 20) as f32;
                        }
                    }
                    "roi" => {
                        if let Some(n) = int(v) {
                            self.roi = n.clamp(100, 1264);
                        }
                    }
                    "ads" => {
                        if let Some(n) = int(v) {
                            self.ads = n != 0;
                        }
                    }
                    "enable" => {
                        if let Some(n) = int(v) {
                            self.enable = n != 0;
                        }
                    }
                    "boot" => {
                        if let Some(n) = int(v) {
                            self.boot = n != 0;
                        }
                    }
                    _ => {}
                }
            }
            self.clamp();
        }
    }
}