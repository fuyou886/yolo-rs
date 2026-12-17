//! paradise-sdk — Rust wrapper for the prebuilt `libparadise_api.a`
//! (paradise_api.h C++ class `paradise_driver`, methods exported as p_<hash>).
//!
//! The C++ object is 24 bytes (pid, fd, touch_x/y_proportion, msm_frame);
//! the constructor installs the driver fd itself, so the old reboot-magic
//! dance lives in the SDK now.
//!
//! On non-device targets (host builds/tests) every call is a stub that
//! reports failure so the workspace still compiles and the smoke paths work.

#![allow(non_snake_case)]

use std::ffi::{c_void, CString};

#[cfg(all(target_os = "android", target_arch = "aarch64"))]
#[path = "ffi_android.rs"]
mod ffi;
#[cfg(not(all(target_os = "android", target_arch = "aarch64")))]
#[path = "ffi_stub.rs"]
mod ffi;

// ---------------------------------------------------------------------------
// ABI structs (sizes/offsets from the static_asserts in paradise_api.h)
// ---------------------------------------------------------------------------

pub const BP_OP_NONE: u8 = 0;
pub const BP_OP_READ: u8 = 1;
pub const BP_OP_WRITE: u8 = 2;
pub const BP_MAX_POINTS: usize = 16;
pub const BP_MAX_RECORDS: usize = 256;

pub const BP_EMPTY: u32 = 0;
pub const BP_READ: u32 = 1;
pub const BP_WRITE: u32 = 2;
pub const BP_READ_WRITE: u32 = 3;
pub const BP_EXECUTE: u32 = 4;

pub const BP_MAIN_THREAD: u32 = 0;
pub const BP_OTHER_THREADS: u32 = 1;
pub const BP_ALL_THREADS: u32 = 2;

pub const REG_PC: usize = 0;
pub const REG_HIT_COUNT: usize = 1;
pub const REG_LR: usize = 2;
pub const REG_SP: usize = 3;
pub const REG_ORIG_X0: usize = 4;
pub const REG_SYSCALLNO: usize = 5;
pub const REG_PSTATE: usize = 6;
pub const REG_X0: usize = 7;
pub const REG_Q0: usize = 39;
pub const REG_COUNT: usize = 71;

pub const GYRO_MASK_GYRO: u32 = 1 << 0;
pub const GYRO_MASK_UNCAL: u32 = 1 << 1;
pub const GYRO_MASK_ALL: u32 = GYRO_MASK_GYRO | GYRO_MASK_UNCAL;

pub const PTEBP_MAX_COORD_SAMPLES: usize = 2048;
pub const MSM_BACKEND_MSM: u32 = 2;
pub const MSM_BACKEND_MEDIATEK: u32 = 3;
pub const MSM_PIXEL_ABI: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BpRecord {
    pub mask: [u8; 18],
    pub _pad: [u8; 6],
    pub hit_count: u64,
    pub pc: u64,
    pub lr: u64,
    pub sp: u64,
    pub orig_x0: u64,
    pub syscallno: i32,
    pub syscallno_padding: u32,
    pub pstate: u64,
    pub x: [u64; 30],
    pub fpsr: u32,
    pub fpcr: u32,
    pub _pad2: [u8; 8],
    pub q: [[u8; 16]; 32],
}

impl Default for BpRecord {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl BpRecord {
    pub fn set_mask(&mut self, reg: usize, op: u8) {
        let idx = reg >> 2;
        let off = (reg & 3) << 1;
        self.mask[idx] &= !(0x3 << off);
        self.mask[idx] |= (op & 0x3) << off;
    }
    pub fn get_mask(&self, reg: usize) -> u8 {
        (self.mask[reg >> 2] >> ((reg & 3) << 1)) & 0x3
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BpPointConfig {
    pub address: u64,
    pub r#type: u32,
    pub length: u32,
    pub scope: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BpConfig {
    pub tgid: i32,
    pub point_count: u32,
    pub num_brps: u64,
    pub num_wrps: u64,
    pub points: [BpPointConfig; BP_MAX_POINTS],
}

impl Default for BpConfig {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CoordSample {
    pub sequence: u64,
    pub hit_count: u64,
    pub pc: u64,
    pub component: u64,
    pub x_bits: u32,
    pub y_bits: u32,
    pub z_bits: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IpiRegs {
    pub x: [u64; 31],
    pub sp: u64,
    pub pc: u64,
    pub pstate: u64,
    pub valid: u32,
    pub is_user: u32,
}

impl Default for IpiRegs {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IpiFpRegs {
    pub gp: IpiRegs,
    pub q_pad: [u8; 8],
    pub q: [[u8; 16]; 32],
    pub fpsr: u32,
    pub fpcr: u32,
    pub timestamp_ns: u64,
    pub valid: u32,
    pub fp_source: u32,
}

impl Default for IpiFpRegs {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct IpiSamplerStats {
    pub attempts: u64,
    pub valid: u64,
    pub not_running: u64,
    pub invalid: u64,
    pub send_errors: u64,
    pub coalesced: u64,
    pub overwritten: u64,
    pub tid: u32,
    pub running: u32,
    pub capacity: u32,
    pub buffered: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UdpPacket {
    pub seq: u64,
    pub ts_ns: u64,
    pub src_ip: u32,
    pub dst_ip: u32,
    pub src_port: u16,
    pub dst_port: u16,
    pub payload_len: u16,
    pub flags: u16,
    pub sock_uid: u32,
    pub reserved: u32,
    pub payload: [u8; 2048],
}

impl Default for UdpPacket {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct UdpBindReq {
    pub version: u32,
    pub pid: i32,
    pub target_fd: i32,
    pub flags: u32,
    pub out_generation: u64,
    pub out_cutover_ns: u64,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct UdpReadReq {
    pub version: u32,
    pub reserved: u32,
    pub buf: u64,
    pub max_count: u32,
    pub out_count: u32,
    pub overflow: u64,
    pub captured: u64,
    pub generation: u64,
    pub cutover_ns: u64,
    pub out_flags: u32,
    pub reserved2: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MsmCaps {
    pub abi: u32,
    pub features: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub max_frame_bytes: u32,
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    pub attached: u32,
    pub reserved: [u32; 6],
}

impl Default for MsmCaps {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MsmStatus {
    pub abi: u32,
    pub width: u32,
    pub height: u32,
    pub backend: u32,
    pub attached: u32,
    pub enabled: u32,
    pub visible: u32,
    pub blocked: u32,
    pub last_error: i32,
    pub plane: u32,
    pub max_commands: u32,
    pub max_packet: u32,
    pub published: u64,
    pub accepted: u64,
    pub commits: u64,
    pub failures: u64,
    pub reserved: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MsmRefreshStatus {
    pub requested: u64,
    pub handled: u64,
    pub attempts: u64,
    pub commits: u64,
    pub retries: u64,
    pub noops: u64,
    pub target_hz: u32,
    pub running: u32,
    pub last_error: i32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MsmGlyph {
    pub codepoint: u32,
    pub width: u32,
    pub height: u32,
    pub advance: u32,
    pub bits: [u8; 512],
}

impl Default for MsmGlyph {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

// ---------------------------------------------------------------------------
// paradise_driver object (24 bytes used, padded to 64 like the C++ object)
// ---------------------------------------------------------------------------

#[repr(C, align(16))]
struct Obj([u64; 8]);

pub struct Paradise {
    obj: Box<Obj>,
}

// The C++ object is a handle to the kernel fd; the daemon uses it from a
// single thread, but the console/status threads only read shared state.
unsafe impl Send for Paradise {}
unsafe impl Sync for Paradise {}

impl Paradise {
    fn p(&self) -> *mut u8 {
        self.obj.0.as_ptr() as *mut u8
    }

    /// Construct the SDK object (ctor installs the driver fd).
    pub fn new() -> Paradise {
        let mut obj = Box::new(Obj([0u64; 8]));
        unsafe { ffi::ctor(obj.0.as_mut_ptr() as *mut u8) };
        Paradise { obj }
    }

    /// ctor + reachability probe: is_process_alive on our own pid.
    pub fn install() -> Option<Paradise> {
        let p = Paradise::new();
        let mut alive = 0i32;
        let ok = unsafe { ffi::is_process_alive(p.p(), std::process::id() as i32, &mut alive) };
        if ok {
            Some(p)
        } else {
            None
        }
    }

    /// Old API compat: the SDK hides the fd.
    pub fn raw_fd(&self) -> i32 {
        -1
    }

    pub fn initialize(&self, pid: u32) {
        unsafe { ffi::initialize(self.p(), pid as i32) }
    }
    /// Retry the driver connect (C++ private helper, 0 = success).
    pub fn install_driver_fd(&self) -> i32 {
        unsafe { ffi::install_driver_fd(self.p()) }
    }
    /// Reconnect when the handle is known to be down.
    pub fn ensure_connected(&self) {
        unsafe { ffi::ensure_connected(self.p()) }
    }

    // -- old Driver-compatible surface -------------------------------------

    pub fn find_process(&self, name: &str) -> Option<u32> {
        let c = CString::new(name).ok()?;
        let pid = unsafe { ffi::get_pid(self.p(), c.as_ptr()) };
        if pid > 0 {
            Some(pid as u32)
        } else {
            None
        }
    }

    /// Requires initialize(pid) first (same as the C++ contract).
    pub fn module_base(&self, name: &str) -> Option<u64> {
        let c = CString::new(name).ok()?;
        let b = unsafe { ffi::get_module_base(self.p(), c.as_ptr()) };
        if b != 0 {
            Some(b as u64)
        } else {
            None
        }
    }

    pub fn is_alive(&self, pid: u32) -> bool {
        let mut alive = 0i32;
        let ok = unsafe { ffi::is_process_alive(self.p(), pid as i32, &mut alive) };
        ok && alive != 0
    }

    /// old ioctl semantic: mode was always 3 (= GYRO_MASK_ALL) == header's
    /// "填 0 表示两种数据都选".
    pub fn set_gyro(&self, enable: bool, mode: u32, dx: f32, dy: f32) -> bool {
        unsafe { ffi::gyro_update(self.p(), dx, dy, mode, enable) }
    }

    pub fn read_mem(&self, pid: u32, addr: u64, buf: &mut [u8]) -> bool {
        self.initialize(pid);
        unsafe {
            ffi::read(
                self.p(),
                addr as usize,
                buf.as_mut_ptr() as *mut c_void,
                buf.len(),
            )
        }
    }

    pub fn write_mem(&self, pid: u32, addr: u64, buf: &[u8]) -> bool {
        self.initialize(pid);
        unsafe {
            ffi::write(
                self.p(),
                addr as usize,
                buf.as_ptr() as *mut c_void,
                buf.len(),
            )
        }
    }

    pub fn read_u64(&self, pid: u32, addr: u64) -> Option<u64> {
        let mut b = [0u8; 8];
        if self.read_mem(pid, addr, &mut b) {
            Some(u64::from_ne_bytes(b))
        } else {
            None
        }
    }

    pub fn list_processes(&self, bitmap: &mut [u8]) -> bool {
        let mut count = 0usize;
        unsafe { ffi::list_processes(self.p(), bitmap.as_mut_ptr(), bitmap.len(), &mut count) }
    }

    // -- direct SDK surface (new API names) --------------------------------

    pub fn get_pid(&self, name: &str) -> Option<u32> {
        self.find_process(name)
    }

    pub fn get_module_base(&self, name: &str) -> Option<u64> {
        self.module_base(name)
    }

    pub fn gyro_update(&self, x: f32, y: f32, mask: u32, enable: bool) -> bool {
        unsafe { ffi::gyro_update(self.p(), x, y, mask, enable) }
    }

    pub fn is_process_alive(&self, pid: u32) -> Option<bool> {
        let mut alive = 0i32;
        if unsafe { ffi::is_process_alive(self.p(), pid as i32, &mut alive) } {
            Some(alive != 0)
        } else {
            None
        }
    }

    pub fn read(&self, addr: u64, buf: &mut [u8]) -> bool {
        unsafe { ffi::read(self.p(), addr as usize, buf.as_mut_ptr() as *mut c_void, buf.len()) }
    }

    pub fn write(&self, addr: u64, buf: &[u8]) -> bool {
        unsafe { ffi::write(self.p(), addr as usize, buf.as_ptr() as *mut c_void, buf.len()) }
    }

    pub fn touch_init(&self, x: i32, y: i32) -> bool {
        unsafe { ffi::touch_init(self.p(), x, y) }
    }
    pub fn touch_down(&self, slot: i32, x: i32, y: i32) -> bool {
        unsafe { ffi::touch_down(self.p(), slot, x, y) }
    }
    pub fn touch_move(&self, slot: i32, x: i32, y: i32) -> bool {
        unsafe { ffi::touch_move(self.p(), slot, x, y) }
    }
    pub fn touch_up(&self, slot: i32) -> bool {
        unsafe { ffi::touch_up(self.p(), slot) }
    }
    pub fn touch_event(&self, cmd: u32, x: u32, y: u32, mask: u16) -> bool {
        unsafe { ffi::touch_event(self.p(), cmd, x, y, mask) }
    }

    pub fn msm_init(&self, w: u32, h: u32, hz: u32) -> bool {
        unsafe { ffi::msm_init(self.p(), w, h, hz) }
    }
    pub fn msm_get_caps(&self, caps: &mut MsmCaps) -> bool {
        unsafe { ffi::msm_get_caps(self.p(), caps) }
    }
    pub fn msm_submit_pixels(&self, px: &[u8], w: u32, h: u32, stride: u32, seq: Option<&mut u64>) -> bool {
        let sp = match seq {
            Some(s) => s as *mut u64,
            None => std::ptr::null_mut(),
        };
        unsafe {
            ffi::msm_submit_pixels(self.p(), px.as_ptr() as *const c_void, w, h, stride, px.len() as u64, sp)
        }
    }
    pub fn msm_set_refresh_rate(&self, hz: u32) -> bool {
        unsafe { ffi::msm_set_refresh_rate(self.p(), hz) }
    }
    pub fn msm_close(&self) {
        unsafe { ffi::msm_close(self.p()) }
    }
    pub fn msm_begin_frame(&self, preserve: bool) -> bool {
        unsafe { ffi::msm_begin_frame(self.p(), preserve) }
    }
    pub fn msm_cancel_frame(&self) -> bool {
        unsafe { ffi::msm_cancel_frame(self.p()) }
    }
    pub fn msm_draw_line(&self, x: i32, y: i32, ex: i32, ey: i32, th: u32, argb: u32) -> bool {
        unsafe { ffi::msm_draw_line(self.p(), x, y, ex, ey, th, argb) }
    }
    pub fn msm_draw_rectangle(&self, x: i32, y: i32, w: i32, h: i32, th: u32, argb: u32) -> bool {
        unsafe { ffi::msm_draw_rectangle(self.p(), x, y, w, h, th, argb) }
    }
    pub fn msm_draw_filled_rectangle(&self, x: i32, y: i32, w: i32, h: i32, argb: u32) -> bool {
        unsafe { ffi::msm_draw_filled_rectangle(self.p(), x, y, w, h, argb) }
    }
    pub fn msm_draw_text(&self, x: i32, y: i32, scale: u32, argb: u32, text: &str) -> bool {
        let Ok(c) = CString::new(text) else { return false };
        unsafe { ffi::msm_draw_text(self.p(), x, y, scale, argb, c.as_ptr()) }
    }
    pub fn msm_end_frame(&self, seq: Option<&mut u64>) -> bool {
        let sp = match seq {
            Some(s) => s as *mut u64,
            None => std::ptr::null_mut(),
        };
        unsafe { ffi::msm_end_frame(self.p(), sp) }
    }
    pub fn msm_hide(&self) -> bool {
        unsafe { ffi::msm_hide(self.p()) }
    }
    pub fn msm_upload_glyph(&self, g: &MsmGlyph) -> bool {
        unsafe { ffi::msm_upload_glyph(self.p(), g) }
    }
    pub fn msm_get_status(&self, st: &mut MsmStatus) -> bool {
        unsafe { ffi::msm_get_status(self.p(), st) }
    }
    pub fn msm_get_refresh_status(&self, st: &mut MsmRefreshStatus) -> bool {
        unsafe { ffi::msm_get_refresh_status(self.p(), st) }
    }

    pub fn hwbp_set(&self, pts: &[BpPointConfig]) -> bool {
        unsafe { ffi::hwbp_set(self.p(), pts.as_ptr(), pts.len()) }
    }
    pub fn hwbp_remove(&self) -> bool {
        unsafe { ffi::hwbp_remove(self.p()) }
    }
    pub fn hwbp_get_config(&self, cfg: &mut BpConfig) -> bool {
        unsafe { ffi::hwbp_get_config(self.p(), cfg) }
    }
    pub fn hwbp_get_records(&self, point: u32, start: u32, recs: &mut [BpRecord], count: &mut u32) -> bool {
        unsafe { ffi::hwbp_get_records(self.p(), point, start, recs.as_mut_ptr(), recs.len() as u32, count) }
    }
    pub fn hwbp_set_record(&self, point: u32, idx: u32, r: &BpRecord) -> bool {
        unsafe { ffi::hwbp_set_record(self.p(), point, idx, r) }
    }
    pub fn hwbp_clear_records(&self, point: i32) -> bool {
        unsafe { ffi::hwbp_clear_records(self.p(), point) }
    }

    pub fn ptebp_set(&self, pts: &[BpPointConfig]) -> bool {
        unsafe { ffi::ptebp_set(self.p(), pts.as_ptr(), pts.len()) }
    }
    pub fn ptebp_remove(&self) -> bool {
        unsafe { ffi::ptebp_remove(self.p()) }
    }
    pub fn ptebp_get_config(&self, cfg: &mut BpConfig) -> bool {
        unsafe { ffi::ptebp_get_config(self.p(), cfg) }
    }
    pub fn ptebp_get_records(&self, point: u32, start: u32, recs: &mut [BpRecord], count: &mut u32) -> bool {
        unsafe { ffi::ptebp_get_records(self.p(), point, start, recs.as_mut_ptr(), recs.len() as u32, count) }
    }
    pub fn ptebp_set_record(&self, point: u32, idx: u32, r: &BpRecord) -> bool {
        unsafe { ffi::ptebp_set_record(self.p(), point, idx, r) }
    }
    pub fn ptebp_clear_records(&self, point: i32) -> bool {
        unsafe { ffi::ptebp_clear_records(self.p(), point) }
    }
    pub fn ptebp_get_coord_samples(
        &self,
        after: u64,
        samples: &mut [CoordSample],
        count: &mut u32,
        newest: &mut u64,
    ) -> bool {
        unsafe {
            ffi::ptebp_get_coord_samples(self.p(), after, samples.as_mut_ptr(), samples.len() as u32, count, newest)
        }
    }

    pub fn clonebp_set(&self, pts: &[BpPointConfig]) -> bool {
        unsafe { ffi::clonebp_set(self.p(), pts.as_ptr(), pts.len()) }
    }
    pub fn clonebp_remove(&self) -> bool {
        unsafe { ffi::clonebp_remove(self.p()) }
    }
    pub fn clonebp_get_config(&self, cfg: &mut BpConfig) -> bool {
        unsafe { ffi::clonebp_get_config(self.p(), cfg) }
    }
    pub fn clonebp_get_records(&self, point: u32, start: u32, recs: &mut [BpRecord], count: &mut u32) -> bool {
        unsafe { ffi::clonebp_get_records(self.p(), point, start, recs.as_mut_ptr(), recs.len() as u32, count) }
    }
    pub fn clonebp_set_record(&self, point: u32, idx: u32, r: &BpRecord) -> bool {
        unsafe { ffi::clonebp_set_record(self.p(), point, idx, r) }
    }
    pub fn clonebp_clear_records(&self, point: i32) -> bool {
        unsafe { ffi::clonebp_clear_records(self.p(), point) }
    }

    pub fn ipi_read_regs(&self, tid: i32, out: &mut IpiRegs) -> bool {
        unsafe { ffi::ipi_read_regs(self.p(), tid, out) }
    }
    pub fn ipi_read_fp_regs(&self, tid: i32, out: &mut IpiFpRegs) -> bool {
        unsafe { ffi::ipi_read_fp_regs(self.p(), tid, out) }
    }
    pub fn ipi_write_reg(&self, tid: i32, idx: u32, val: u64) -> bool {
        unsafe { ffi::ipi_write_reg(self.p(), tid, idx, val) }
    }
    pub fn ipi_write_qreg(&self, tid: i32, idx: u32, val: &[u8; 16]) -> bool {
        unsafe { ffi::ipi_write_qreg(self.p(), tid, idx, val.as_ptr()) }
    }
    pub fn ipi_write_pc(&self, tid: i32, pc: u64) -> bool {
        unsafe { ffi::ipi_write_pc(self.p(), tid, pc) }
    }
    pub fn ipi_sample_start(&self, tid: i32, interval_us: u32, jitter: u32, max: u32) -> bool {
        unsafe { ffi::ipi_sample_start(self.p(), tid, interval_us, jitter, max) }
    }
    pub fn ipi_sample_stop(&self) -> bool {
        unsafe { ffi::ipi_sample_stop(self.p()) }
    }
    pub fn ipi_sample_fetch(&self, out: &mut [IpiRegs], dropped: Option<&mut u32>) -> u32 {
        let dp = match dropped {
            Some(d) => d as *mut u32,
            None => std::ptr::null_mut(),
        };
        unsafe { ffi::ipi_sample_fetch(self.p(), out.as_mut_ptr(), out.len() as u32, dp) }
    }
    pub fn ipi_sample_fetch_checked(
        &self,
        out: &mut [IpiRegs],
        fetched: &mut u32,
        dropped: Option<&mut u32>,
    ) -> bool {
        let dp = match dropped {
            Some(d) => d as *mut u32,
            None => std::ptr::null_mut(),
        };
        unsafe { ffi::ipi_sample_fetch_checked(self.p(), out.as_mut_ptr(), out.len() as u32, fetched, dp) }
    }
    pub fn ipi_sample_stats(&self, out: &mut IpiSamplerStats) -> bool {
        unsafe { ffi::ipi_sample_stats(self.p(), out) }
    }

    pub fn udp_capture_init(&self, min: u16, max: u16) -> bool {
        unsafe { ffi::udp_capture_init(self.p(), min, max) }
    }
    pub fn udp_capture_bind_fd(&self, fd: i32, out: Option<&mut UdpBindReq>) -> bool {
        let op = match out {
            Some(o) => o as *mut UdpBindReq,
            None => std::ptr::null_mut(),
        };
        unsafe { ffi::udp_capture_bind_fd(self.p(), fd, op) }
    }
    pub fn udp_capture_read(&self, pkts: &mut [UdpPacket], out: &mut UdpReadReq) -> bool {
        unsafe { ffi::udp_capture_read(self.p(), pkts.as_mut_ptr(), pkts.len() as u32, out) }
    }
    pub fn udp_capture_stop(&self) -> bool {
        unsafe { ffi::udp_capture_stop(self.p()) }
    }
}

impl Default for Paradise {
    fn default() -> Self {
        Paradise::new()
    }
}

impl Drop for Paradise {
    fn drop(&mut self) {
        unsafe { ffi::dtor(self.p()) };
    }
}

// old name used across the daemon
pub type Driver = Paradise;