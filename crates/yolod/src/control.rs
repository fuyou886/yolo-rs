//! Console command parser (stdin).
//!
//! Usage string matches the original: "start\nstop\nspeed N\nsmooth N\nads 0|1\nroi N\nstat\nquit\n".
//! In daemon mode stdin is /dev/null (service.sh setsid), so this is for
//! `run.sh manual` / adb shell sessions; the WebUI goes through cfg.sh.

use crate::config::Config;
use crate::status::Status;

pub enum Cmd {
    Start,
    Stop,
    Speed(f32),
    Smooth(f32),
    Ads(bool),
    Roi(i32),
    Stat,
    Quit,
    Help,
    Unknown,
}

pub const USAGE: &str = "start\nstop\nspeed N\nsmooth N\nads 0|1\nroi N\nstat\nquit\n";

pub fn parse(line: &str, cfg: &mut Config) -> Cmd {
    let line = line.trim();
    if line.is_empty() {
        return Cmd::Unknown;
    }
    let mut it = line.split_whitespace();
    let cmd = it.next().unwrap_or("");
    let arg = it.next();
    match cmd {
        "start" => Cmd::Start,
        "stop" => Cmd::Stop,
        // original: sscanf(line, "%63s %d", cmd, &val) → integer values only
        "speed" => {
            if let Some(v) = arg.and_then(|s| s.parse::<i32>().ok()) {
                cfg.speed = v.clamp(1, 300) as f32;
            }
            Cmd::Speed(cfg.speed)
        }
        "smooth" => {
            if let Some(v) = arg.and_then(|s| s.parse::<i32>().ok()) {
                cfg.smooth = v.clamp(0, 20) as f32;
            }
            Cmd::Smooth(cfg.smooth)
        }
        "ads" => {
            if let Some(v) = arg {
                cfg.ads = v != "0";
            }
            Cmd::Ads(cfg.ads)
        }
        "roi" => {
            if let Some(v) = arg.and_then(|s| s.parse::<i32>().ok()) {
                cfg.roi = v.clamp(100, 1264);
            }
            Cmd::Roi(cfg.roi)
        }
        "stat" => Cmd::Stat,
        "quit" => Cmd::Quit,
        "help" | "?" => Cmd::Help,
        _ => Cmd::Unknown,
    }
}

pub fn format_stat(st: &Status) -> String {
    format!(
        "run={} speed={:.0} smooth={:.0} ads={} roi={} fps={} hit={}\n",
        st.run, st.speed, st.smooth, st.ads, st.roi, st.fps, st.hit
    )
}