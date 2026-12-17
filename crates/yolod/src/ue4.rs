//! UE4 game context: pid + libUE4.so base + camera pointer chain + FOV.
//!
//! Recovered from the attach routine at 0x1bd40..0x1c050 and the FOV read at
//! 0x19440..0x194a8 in the stripped yolod:
//!
//!   find_process(env YOLOD_APP) else tencent.tmgp.dfm, garena.game.df, proxima.dfm
//!   base   = module_base("libUE4.so")
//!   GWorld = read64(base + 0x20461f0)
//!   chain  = +0x190 -> +0x38 -> +0 -> +0x30 -> +0x3f0 -> +0x1048
//!   fov_ptr= read64(chain_result + 0x408)
//!   fov    = f32 at fov_ptr + 0x18b0 + 28   (accepted only when 30 < fov < 150)
//!
//! Every pointer step is validated like the original (>= 0x10000001 and
//! canonical) and any miss invalidates the whole context.

use paradise_sdk::Driver;

pub const OFF_GWORLD: u64 = 0x20461f0;
pub const CHAIN1: u64 = 0x190;
pub const CHAIN2: u64 = 0x38;
pub const CHAIN3: u64 = 0x0;
pub const CHAIN4: u64 = 0x30;
pub const CHAIN5: u64 = 0x3f0;
pub const CHAIN6: u64 = 0x1048;
pub const OFF_FOV_PTR: u64 = 0x408;
pub const OFF_FOV: u64 = 0x18b0;
pub const FOV_OFF_IN_BLOCK: usize = 28;
pub const FOV_BLOCK: usize = 32;

pub const FOV_MIN: f32 = 30.0;
pub const FOV_MAX: f32 = 150.0;
pub const DEFAULT_FOV: f32 = 70.0;

fn valid_ptr(p: u64) -> bool {
    p >= 0x1000_0001 && p < 0x0000_8000_0000_0000
}

#[derive(Default)]
pub struct GameCtx {
    pub pid: u32,
    pub base: u64,
    pub fov: f32,
    pub fov_ptr: u64,
    pub valid: bool,
}

impl GameCtx {
    pub fn new() -> Self {
        GameCtx {
            fov: DEFAULT_FOV,
            ..Default::default()
        }
    }

    pub fn has_pid(&self) -> bool {
        self.pid != 0
    }

    /// Attach to the game: env override first, then the three packages in
    /// the same order as the original (0x1bd94/0x1bda8/0x1bdc0).
    pub fn attach(&mut self, drv: Option<&Driver>) -> bool {
        let Some(d) = drv else {
            self.valid = false;
            return false;
        };
        let mut names: Vec<String> = Vec::new();
        if let Ok(v) = std::env::var("YOLOD_APP") {
            if !v.is_empty() {
                names.push(v);
            }
        }
        for n in [
            "com.tencent.tmgp.dfm",
            "com.garena.game.df",
            "com.proxima.dfm",
        ] {
            names.push(n.to_string());
        }
        for n in names {
            if let Some(pid) = d.find_process(&n) {
                if self.pid != pid {
                    self.pid = pid;
                    // SDK contract: get_module_base needs initialize(pid) first
                    d.initialize(pid);
                    self.base = d.module_base("libUE4.so").unwrap_or(0);
                }
                self.resolve_chain(d);
                return self.valid;
            }
        }
        self.pid = 0;
        self.base = 0;
        self.valid = false;
        false
    }

    fn resolve_chain(&mut self, d: &Driver) {
        self.valid = false;
        if self.pid == 0 || self.base == 0 {
            return;
        }
        let mut p = match d.read_u64(self.pid, self.base + OFF_GWORLD) {
            Some(v) if valid_ptr(v) => v,
            _ => return,
        };
        for off in [CHAIN1, CHAIN2, CHAIN3, CHAIN4, CHAIN5, CHAIN6] {
            let v = match d.read_u64(self.pid, p + off) {
                Some(v) if valid_ptr(v) => v,
                _ => return,
            };
            p = v;
        }
        let fov_ptr = match d.read_u64(self.pid, p + OFF_FOV_PTR) {
            Some(v) if valid_ptr(v) => v,
            _ => return,
        };
        self.fov_ptr = fov_ptr;
        self.valid = true;
        self.refresh_fov(d);
    }

    /// Read the FOV block and accept the float only inside (30, 150).
    pub fn refresh_fov(&mut self, d: &Driver) {
        if !self.valid || self.fov_ptr == 0 {
            return;
        }
        let mut buf = [0u8; FOV_BLOCK];
        if d.read_mem(self.pid, self.fov_ptr + OFF_FOV, &mut buf) {
            let v = f32::from_le_bytes([
                buf[FOV_OFF_IN_BLOCK],
                buf[FOV_OFF_IN_BLOCK + 1],
                buf[FOV_OFF_IN_BLOCK + 2],
                buf[FOV_OFF_IN_BLOCK + 3],
            ]);
            if v > FOV_MIN && v < FOV_MAX {
                self.fov = v;
            }
        }
    }
}