//! Aim pump: normalised target centre -> angle -> smoothed gyro delta.
//!
//! Recovered from the atan/atanf block at 0x193d0..0x19770:
//!
//!   dx = (pos.x - 0.5) * screen_w * sign(rot)      sign: -1 for rot 0/3
//!   ax = atan(dx / focal), ay = atan(dy / focal)
//!   near gate: |ax| < 3/focal && |ay| < 3/focal  -> gyro off (0,0)
//!   else gain = min(60, speed * 0.36 / (smooth + 1))
//!        mx   = 0.5 * (ax - last_ax) + ax
//!        my   = 0.5 * (ay - last_ay) + ay
//!        step = (-mx * gain, +my * gain), magnitude clamped to 3.0
//!        gyro_update(step.x, step.y, GYRO_MASK_ALL=3, enable=true)
//!
//! focal = screen_w / tan(fov * 0.5 * deg2rad), clamp [100, 1126.4], where
//! fov comes from the game (ue4.rs) and is refreshed every 501 ms (0x1f5).
//! Target loss: 6 consecutive misses (counter > 5 at 0x19384) reset the state.

use crate::config::Config;
use crate::yolo::Target;
use paradise_sdk::Driver;

pub const DEG2RAD: f32 = std::f32::consts::PI / 180.0;
pub const SPEED_GAIN: f32 = 0.36;
pub const MAX_STEP: f32 = 3.0;
pub const FOCAL_MIN: f32 = 100.0;
pub const FOCAL_MAX: f32 = 1126.4;
pub const NEAR_GAIN: f32 = 3.0;
/// ioctl "mode" the original always passes (3).
pub const GYRO_MODE: u32 = 3;
/// Lost-target counter threshold (0x19384: compare w10, 5; reset when >=).
pub const LOST_RESET: u32 = 6;
/// FOV refresh period in ms (0x19400: cmp x8, 0x1f5).
pub const FOV_REFRESH_MS: u64 = 501;

pub fn focal_from_fov(screen_w: f32, fov_deg: f32) -> f32 {
    let f = screen_w / (fov_deg * 0.5 * DEG2RAD).tan();
    f.clamp(FOCAL_MIN, FOCAL_MAX)
}

pub struct AimState {
    pub active: bool,
    pub pos: (f32, f32),
    pub last_ms: u64,
    last_ang: (f32, f32),
    primed: bool,
    lost: u32,
}

impl Default for AimState {
    fn default() -> Self {
        AimState {
            active: false,
            pos: (0.0, 0.0),
            last_ms: 0,
            last_ang: (0.0, 0.0),
            primed: false,
            lost: 0,
        }
    }
}

impl AimState {
    pub fn reset(&mut self, driver: Option<&Driver>) {
        *self = AimState::default();
        if let Some(d) = driver {
            d.set_gyro(false, GYRO_MODE, 0.0, 0.0);
        }
    }

    /// One tick. `now_ms` is CLOCK_MONOTONIC milliseconds.
    /// Returns true when a gyro delta was emitted.
    pub fn step(
        &mut self,
        target: Option<Target>,
        cfg: &Config,
        screen_w: f32,
        screen_h: f32,
        rot: i32,
        focal: f32,
        now_ms: u64,
        driver: Option<&Driver>,
    ) -> bool {
        let Some(drv) = driver else { return false };
        if !cfg.ads {
            self.reset(Some(drv));
            return false;
        }

        let Some(t) = target else {
            // no target: count misses, reset after 6 in a row
            self.lost = self.lost.saturating_add(1);
            if self.lost >= LOST_RESET {
                self.reset(Some(drv));
            } else {
                drv.set_gyro(false, GYRO_MODE, 0.0, 0.0);
            }
            return false;
        };

        self.lost = 0;
        self.active = true;
        self.pos = (t.cx, t.cy);
        self.last_ms = now_ms;

        // sign = -1 when rotation is 0 or 3, +1 for 90/270 (0x19564 ccmp)
        let sign = if rot == 0 || rot == 3 { -1.0f32 } else { 1.0f32 };
        let dx = (t.cx - 0.5) * screen_w * sign;
        let dy = (t.cy - 0.5) * screen_h * sign;
        let ax = (dx / focal).atan();
        let ay = (dy / focal).atan();

        // near gate: |angle| < 3/focal on both axes -> kill output
        let near = NEAR_GAIN / focal;
        if ax.abs() < near && ay.abs() < near {
            self.last_ang = (ax, ay);
            self.primed = true;
            drv.set_gyro(false, GYRO_MODE, 0.0, 0.0);
            return false;
        }

        if !self.primed {
            self.primed = true;
            self.last_ang = (ax, ay);
            return false;
        }

        // gain = min(60, speed * 0.36 / (smooth + 1))
        let gain = (cfg.speed * SPEED_GAIN / (cfg.smooth + 1.0)).min(60.0);

        // EMA of the angle delta (fmadd 0x19670/0x19674)
        let mx = (ax - self.last_ang.0) * 0.5 + ax;
        let my = (ay - self.last_ang.1) * 0.5 + ay;
        self.last_ang = (ax, ay);

        // step = (-mx * gain, +my * gain)  (fnmul at 0x19684)
        let mut sx = -mx * gain;
        let mut sy = my * gain;
        let mag = (sx * sx + sy * sy).sqrt();
        if mag > MAX_STEP {
            let k = MAX_STEP / mag;
            sx *= k;
            sy *= k;
        }
        if !sx.is_finite() || !sy.is_finite() {
            drv.set_gyro(false, GYRO_MODE, 0.0, 0.0);
            return false;
        }
        drv.set_gyro(true, GYRO_MODE, sx, sy)
    }
}