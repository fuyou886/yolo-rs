//! yolod — YOLO screen-capture aim daemon.
//!
//! Reconstructed from the stripped ARM64 ELF (functions 0x17450..0x22800) and
//! the module shell scripts:
//!
//!   argc modes : --check <model> (8-pass self-test), --daemon, [model]
//!   config     : <base>/config.conf  (speed/smooth/roi/ads/enable via cfg.sh)
//!   status     : <base>/status.txt   (run/fps/hit/speed/smooth/roi/ads/rot/ori...)
//!   diag       : <base>/diag.log     ("HH:MM:SS.mmm msg")
//!   base       : dirname(dirname(readlink(/proc/self/exe)))
//!   model      : argv or /data/local/tmp/yolod/dawan320.tflite
//!   game       : /proc/<pid>/cmdline in {com.garena.game.df, com.tencent.tmgp.dfm,
//!                com.proxima.dfm} or $YOLOD_APP
//!   env        : YOLOD_BACKEND(auto|gpu|cpu) YOLOD_CPU_THREADS YOLOD_APP
//!                YOLOD_CAPTURE YOLOD_QNN_DIR YOLOD_QNN_PD YOLOD_HTP_PROFILE

pub mod aim;
pub mod alog;
pub mod capture;
pub mod config;
pub mod control;
pub mod game;
pub mod qnn;
pub mod status;
pub mod tflite;
pub mod ue4;
pub mod yolo;

#[cfg(target_os = "android")]
use std::ffi::{c_char, c_int};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use config::Config;
use paradise_sdk::Driver;
use status::Status;
use tflite::Engine;

pub const DEFAULT_MODEL: &str = "/data/local/tmp/yolod/dawan320.tflite";
pub const MODEL_DIR: &str = "/data/local/tmp/yolod";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flavor {
    Standard,
    Qnn,
}

pub struct Paths {
    pub base: PathBuf,
    pub config: PathBuf,
    pub status: PathBuf,
    pub diag: PathBuf,
}

static CFG: OnceLock<Mutex<Config>> = OnceLock::new();
static STAT: OnceLock<Mutex<Status>> = OnceLock::new();
static RUNNING: AtomicBool = AtomicBool::new(true);
static QUIT: AtomicBool = AtomicBool::new(false);

extern "C" {
    fn geteuid() -> u32;
}

#[cfg(target_os = "android")]
fn sysprop(name: &str) -> String {
    extern "C" {
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    }
    let Ok(c) = std::ffi::CString::new(name) else {
        return String::new();
    };
    let mut buf = [0 as c_char; 128];
    let n = unsafe { __system_property_get(c.as_ptr(), buf.as_mut_ptr()) };
    if n <= 0 {
        return String::new();
    }
    let bytes: Vec<u8> = buf[..n as usize].iter().map(|b| *b as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(not(target_os = "android"))]
fn sysprop(_name: &str) -> String {
    String::new()
}

fn diag(paths: &Paths, msg: &str) {
    status::diag(&paths.diag, msg);
    alog::log(msg);
}

fn make_paths() -> Paths {
    let base = std::fs::read_link("/proc/self/exe")
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .and_then(|bin| bin.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("/data/adb/modules/yolo"));
    Paths {
        config: base.join("config.conf"),
        status: base.join("status.txt"),
        diag: base.join("diag.log"),
        base,
    }
}

fn backend_request() -> String {
    match std::env::var("YOLOD_BACKEND") {
        Ok(v) if !v.is_empty() => v,
        _ => "auto".to_string(),
    }
}

pub fn run(flavor: Flavor) -> ! {
    if unsafe { geteuid() } != 0 {
        eprintln!("Root required");
        std::process::exit(77);
    }

    let paths = make_paths();
    let args: Vec<String> = std::env::args().collect();

    // --check <model>: 8 inference passes, exit 0 only if all succeed.
    if args.len() == 3 && args[1] == "--check" {
        check_mode(&paths, &args[2], flavor);
    }

    let mut daemon = false;
    let mut model = DEFAULT_MODEL.to_string();
    for a in args.iter().skip(1) {
        if a == "--daemon" {
            daemon = true;
        } else {
            model = a.clone();
        }
    }

    // dev telemetry (original prints via __android_log_print / diag)
    let dev = format!(
        "dev model={} android={} sdk={} hw={} soc={}",
        sysprop("ro.product.model"),
        sysprop("ro.build.version.release"),
        sysprop("ro.build.version.sdk"),
        sysprop("ro.hardware"),
        sysprop("ro.soc.model"),
    );
    diag(&paths, &dev);

    // paradise-driver object via libparadise_api.a (ctor installs the fd).
    let driver = Driver::install();
    if driver.is_some() {
        diag(&paths, "paradise sdk connected");
    } else {
        diag(&paths, "paradise driver not available");
    }

    let cfg = Config::load(&paths.config);
    let _ = CFG.set(Mutex::new(cfg));
    let _ = STAT.set(Mutex::new(Status {
        run: 1,
        speed: cfg.speed,
        smooth: cfg.smooth,
        roi: cfg.roi,
        ads: cfg.ads as i32,
        ..Default::default()
    }));

    // stdin control thread ("start/stop/speed N/...").
    let ctl_paths = make_paths();
    std::thread::spawn(move || control_loop(&ctl_paths));

    println!(
        "start model={} backend={}",
        model,
        if flavor == Flavor::Qnn { "qnn" } else { "auto" }
    );

    let _ = std::fs::create_dir_all(MODEL_DIR);

    if daemon {
        let mut was_present = false;
        loop {
            if QUIT.load(Ordering::Relaxed) {
                break;
            }
            let present = game::find_game().is_some();
            if present != was_present {
                diag(
                    &paths,
                    if present {
                        "game start"
                    } else {
                        "game stop"
                    },
                );
                was_present = present;
            }
            if present {
                // daemon auto-arms on game start (0x180d4..0x180e4 sets the
                // same running flag the console "start" uses) and drops it
                // again when the process is gone (0x18be0..0x18bf8).
                RUNNING.store(true, Ordering::Relaxed);
                session(&paths, &model, flavor, driver.as_ref(), true);
                RUNNING.store(false, Ordering::Relaxed);
                // reset gyro on game exit
                if let Some(d) = driver.as_ref() {
                    let _ = d.set_gyro(false, aim::GYRO_MODE, 0.0, 0.0);
                }
            } else {
                std::thread::sleep(Duration::from_millis(500));
            }
            // stop flag from cfg enable=0 is handled by service.sh pkill; a
            // console "quit" ends the process.
        }
    } else {
        session(&paths, &model, flavor, driver.as_ref(), false);
    }

    if let Some(st) = STAT.get() {
        if let Ok(mut s) = st.lock() {
            s.run = 0;
            status::write_status(&paths.status, &s);
        }
    }
    std::process::exit(0);
}

fn control_loop(paths: &Paths) {
    use std::io::BufRead;
    let stdin = std::io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let mut cfg = CFG.get().map(|m| *m.lock().unwrap()).unwrap_or_default();
        match control::parse(&line, &mut cfg) {
            control::Cmd::Start => {
                RUNNING.store(true, Ordering::Relaxed);
                println!("start");
                diag(paths, "console start");
            }
            control::Cmd::Stop => {
                RUNNING.store(false, Ordering::Relaxed);
                println!("stop");
                diag(paths, "console stop");
            }
            control::Cmd::Quit => {
                QUIT.store(true, Ordering::Relaxed);
                println!("quit");
                std::process::exit(0);
            }
            control::Cmd::Help => print!("{}", control::USAGE),
            control::Cmd::Stat => {
                let st = STAT
                    .get()
                    .and_then(|m| m.lock().ok().map(|v| *v))
                    .unwrap_or_default();
                print!("{}", control::format_stat(&st));
            }
            control::Cmd::Speed(_)
            | control::Cmd::Smooth(_)
            | control::Cmd::Ads(_)
            | control::Cmd::Roi(_) => {
                if let Some(m) = CFG.get() {
                    if let Ok(mut c) = m.lock() {
                        *c = cfg;
                        c.clamp();
                    }
                }
            }
            control::Cmd::Unknown => {}
        }
        if QUIT.load(Ordering::Relaxed) {
            break;
        }
    }
}

fn build_engine(paths: &Paths, model: &str, flavor: Flavor) -> Option<Engine> {
    let want = backend_request();
    let mut qnn_ptr: Option<*mut std::ffi::c_void> = None;

    if flavor == Flavor::Qnn {
        // Keep the delegate alive for the whole engine lifetime: Engine
        // doesn't own the QNN deleter (only the GPU one).
        if let Some(d) = qnn::create_delegate() {
            let p = d.ptr;
            std::mem::forget(d);
            qnn_ptr = Some(p);
        }
    }

    match Engine::new(model, &want, qnn_ptr) {
        Ok(engine) => {
            let msg = format!("LiteRT initialized, backend: {}", engine.backend);
            diag(paths, &msg);
            Some(engine)
        }
        Err(e) => {
            diag(paths, &format!("engine init fail: {e}"));
            None
        }
    }
}

fn check_mode(paths: &Paths, model: &str, flavor: Flavor) -> ! {
    let mut engine = match build_engine(paths, model, flavor) {
        Some(e) => e,
        None => {
            eprintln!("engine init fail");
            std::process::exit(2);
        }
    };

    let mut rgb = vec![0f32; 320 * 320 * 3];
    // Try a real frame first; if capture is unavailable the check still runs
    // on a zero image (the original 8-pass loop tolerates empty captures).
    if let Ok(f) = capture::screencap() {
        let ori = capture::display_rotation();
        capture::letterbox(&f, 400, ori, &mut rgb);
    }

    let t0 = Instant::now();
    let mut ok = 0i32;
    let mut dets = Vec::new();
    for _ in 0..8 {
        engine.fill_input(&rgb);
        if !engine.invoke() {
            continue;
        }
        if let Some(ov) = engine.output() {
            let (Some(ty), true) = (engine.out_elem_type(), ov.byte_size > 0) else {
                continue;
            };
            let slice = unsafe { std::slice::from_raw_parts(ov.data, ov.byte_size) };
            let n = yolo::decode(
                slice,
                ty,
                (ov.quant.scale, ov.quant.zero_point),
                &ov.dims,
                engine.num_classes,
                &mut dets,
            );
            let _ = n;
            ok += 1;
        }
    }

    // check summary line (0xbe00): capture=<kind> backend=<name> dims=WxH
    // decoded=<n>/8 elapsed_us=<t>
    let kind = if capture::capture_mode().native_allowed() {
        "native"
    } else {
        "screencap"
    };
    println!(
        "capture={} backend={} dims={}x{} decoded={}/8 elapsed_us={}",
        kind,
        engine.backend,
        engine.in_w,
        engine.in_h,
        ok,
        t0.elapsed().as_micros()
    );
    println!(
        "stat run={} fps={} hit={} dims={}x{} ori={} backend={}",
        1,
        ok,
        ok,
        engine.in_w,
        engine.in_h,
        0,
        engine.backend
    );
    std::process::exit(if ok == 8 { 0 } else { 5 });
}

fn session(paths: &Paths, model: &str, flavor: Flavor, driver: Option<&Driver>, daemon: bool) {
    // YOLOD_CAPTURE selects the backend like 0x181e0..0x18258; the native
    // libgui path is not rebuilt, every mode lands on the screencap pipe.
    let cap_mode = capture::capture_mode();
    if cap_mode.native_allowed() {
        diag(paths, "native capture not rebuilt; falling back to screencap");
    }

    // capture init with retry (original: "cap init fail retry")
    let mut first: Option<capture::Frame> = None;
    for _ in 0..3 {
        match capture::screencap() {
            Ok(f) => {
                first = Some(f);
                break;
            }
            Err(_) => {
                diag(paths, "cap init fail retry");
                std::thread::sleep(Duration::from_millis(500));
            }
        }
    }
    let Some(frame) = first else {
        diag(paths, "cap init fail");
        return;
    };

    let ori = capture::display_rotation();
    let rot = capture::rotate(&frame, ori);
    let (sw, sh) = (rot.w as f32, rot.h as f32);
    diag(
        paths,
        &format!(
            "cap ok display={}x{} ori={}",
            frame.w, frame.h, ori
        ),
    );

    // engine init with retry (original retries every 5 s)
    let mut engine = loop {
        if QUIT.load(Ordering::Relaxed) {
            return;
        }
        if daemon && game::find_game().is_none() {
            return;
        }
        if let Some(e) = build_engine(paths, model, flavor) {
            break e;
        }
        diag(paths, &format!("engine init fail retry model={model}"));
        std::thread::sleep(Duration::from_millis(5000));
    };

    let mut rgb = vec![0f32; 320 * 320 * 3];
    let mut dets: Vec<yolo::Detection> = Vec::new();
    let mut aim_state = aim::AimState::default();
    let mut game_ctx = ue4::GameCtx::new();
    let start = Instant::now();

    let mut stat = Status {
        run: 1,
        dims_w: 320,
        dims_h: 320,
        ori,
        rot: ori,
        ..Default::default()
    };

    let mut last_status = Instant::now();
    let mut last_cfg = Instant::now();
    let mut last_game = Instant::now();
    let mut last_fov = Instant::now();
    let mut last_tick = Instant::now();
    let mut frames = 0i32;
    let mut hits = 0i32;

    loop {
        if QUIT.load(Ordering::Relaxed) {
            break;
        }
        if !RUNNING.load(Ordering::Relaxed) {
            aim_state.reset(driver);
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        if daemon && last_game.elapsed() >= Duration::from_millis(500) {
            last_game = Instant::now();
            if game::find_game().is_none() {
                break;
            }
        }
        if last_cfg.elapsed() >= Duration::from_millis(250) {
            last_cfg = Instant::now();
            if let Some(m) = CFG.get() {
                if let Ok(mut c) = m.lock() {
                    c.reload(&paths.config);
                }
            }
        }
        let cfg = CFG.get().map(|m| *m.lock().unwrap()).unwrap_or_default();

        // note: the original config watcher only parses speed/smooth/roi/ads;
        // "enable" is enforced by service.sh (cfg.sh get enable -> pkill).

        // gap_max_us: largest gap between loop iterations in this window
        let tick_now = Instant::now();
        let gap = tick_now.duration_since(last_tick).as_micros() as i32;
        if gap > stat.gap_max_us {
            stat.gap_max_us = gap;
        }
        last_tick = tick_now;

        let t_cap = Instant::now();
        let frame = match capture::screencap() {
            Ok(f) => f,
            Err(_) => {
                diag(paths, "grab fail");
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
        };
        let cap_us = t_cap.elapsed().as_micros() as i32;
        stat.capture_avg_us = if stat.capture_avg_us == 0 {
            cap_us
        } else {
            (stat.capture_avg_us * 7 + cap_us) / 8
        };

        if !capture::letterbox(&frame, cfg.roi, ori, &mut rgb) {
            continue;
        }
        engine.fill_input(&rgb);
        // age_max_us: frame age from grab to inference start
        let age = t_cap.elapsed().as_micros() as i32;
        if age > stat.age_max_us {
            stat.age_max_us = age;
        }

        let t_inf = Instant::now();
        if !engine.invoke() {
            diag(paths, "Inference failed");
            continue;
        }
        let inf_us = t_inf.elapsed().as_micros() as i32;
        stat.detect_calls += 1;
        if inf_us > stat.detect_max_us {
            stat.detect_max_us = inf_us;
        }

        let Some(ov) = engine.output() else { continue };
        let Some(ty) = engine.out_elem_type() else {
            continue;
        };
        let slice = unsafe { std::slice::from_raw_parts(ov.data, ov.byte_size) };
        let n = yolo::decode(
            slice,
            ty,
            (ov.quant.scale, ov.quant.zero_point),
            &ov.dims,
            engine.num_classes,
            &mut dets,
        );

        // game context: pid + libUE4 chain + FOV (refresh every 501 ms, 0x1f5)
        if !game_ctx.has_pid() || last_fov.elapsed() >= Duration::from_millis(aim::FOV_REFRESH_MS) {
            last_fov = Instant::now();
            if game_ctx.has_pid() && game_ctx.valid {
                if let Some(d) = driver {
                    game_ctx.refresh_fov(d);
                }
            } else {
                game_ctx.attach(driver);
            }
        }

        // pick_target: L1 distance to centre, fov gate = roi / screen size
        let fov_x = (cfg.roi as f32 * 0.5) / sw.max(1.0);
        let fov_y = (cfg.roi as f32 * 0.5) / sh.max(1.0);
        let tgt = yolo::pick_target(&dets[..n], fov_x, fov_y);

        let focal = aim::focal_from_fov(sw, game_ctx.fov);
        let now_ms = start.elapsed().as_millis() as u64;
        let aimed = aim_state.step(tgt, &cfg, sw, sh, ori, focal, now_ms, driver);
        if aimed {
            hits += 1;
        }
        frames += 1;
        // over_budget: iterations that blew the 60 fps frame budget (16666 us)
        if tick_now.elapsed().as_micros() > 16_666 {
            stat.over_budget += 1;
        }

        if last_status.elapsed() >= Duration::from_secs(1) {
            last_status = Instant::now();
            stat.fps = frames;
            stat.hit = hits;
            stat.speed = cfg.speed;
            stat.smooth = cfg.smooth;
            stat.roi = cfg.roi;
            stat.ads = cfg.ads as i32;
            stat.run = 1;
            frames = 0;
            hits = 0;
            status::write_status(&paths.status, &stat);
            if let Some(m) = STAT.get() {
                if let Ok(mut s) = m.lock() {
                    *s = stat;
                }
            }
            // window counters restart for the next second
            stat.gap_max_us = 0;
            stat.age_max_us = 0;
            stat.over_budget = 0;
            stat.detect_max_us = 0;
        }
    }

    aim_state.reset(driver);
    stat.run = 0;
    stat.fps = 0;
    status::write_status(&paths.status, &stat);
}