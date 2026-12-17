//! No-op fallback for non-device targets (host check/build/smoke tests).
//! Same signatures as ffi_android.rs, every call reports failure.
#![allow(dead_code)]

#![allow(unused_variables, dead_code)]
use crate::{BpConfig, BpPointConfig, BpRecord, CoordSample, IpiFpRegs, IpiRegs, IpiSamplerStats,
            MsmCaps, MsmGlyph, MsmRefreshStatus, MsmStatus, UdpBindReq, UdpPacket, UdpReadReq};
use std::ffi::{c_char, c_int, c_void};

pub unsafe fn ctor(this: *mut u8) {}
pub unsafe fn dtor(this: *mut u8) {}
pub unsafe fn install_driver_fd(this: *mut u8) -> c_int { 0 }
pub unsafe fn ensure_connected(this: *mut u8) {}
pub unsafe fn initialize(this: *mut u8, pid: c_int) {}
pub unsafe fn get_pid(this: *mut u8, name: *const c_char) -> c_int { 0 }
pub unsafe fn get_module_base(this: *mut u8, name: *const c_char) -> usize { 0 }
pub unsafe fn gyro_update(this: *mut u8, x: f32, y: f32, mask: u32, en: bool) -> bool { false }
pub unsafe fn is_process_alive(this: *mut u8, pid: c_int, alive: *mut c_int) -> bool { false }
pub unsafe fn list_processes(this: *mut u8, bmp: *mut u8, size: usize, cnt: *mut usize) -> bool { false }
pub unsafe fn get_main_thread_elf0(this: *mut u8, pid: c_int) -> usize { 0 }
pub unsafe fn get_thread_tpidr_el0(this: *mut u8, tid: c_int) -> usize { 0 }
pub unsafe fn get_thread_pacga_key(this: *mut u8, tid: c_int, lo: *mut u64, hi: *mut u64, a: *mut u32) -> bool { false }
pub unsafe fn get_thread_pacia_key(this: *mut u8, tid: c_int, lo: *mut u64, hi: *mut u64, a: *mut u32) -> bool { false }
pub unsafe fn bind_thread_pacga_key(this: *mut u8, tid: c_int, t: c_int) -> bool { false }
pub unsafe fn read(this: *mut u8, addr: usize, buf: *mut c_void, size: usize) -> bool { false }
pub unsafe fn write(this: *mut u8, addr: usize, buf: *mut c_void, size: usize) -> bool { false }
pub unsafe fn touch_init(this: *mut u8, x: c_int, y: c_int) -> bool { false }
pub unsafe fn touch_down(this: *mut u8, slot: c_int, x: c_int, y: c_int) -> bool { false }
pub unsafe fn touch_move(this: *mut u8, slot: c_int, x: c_int, y: c_int) -> bool { false }
pub unsafe fn touch_up(this: *mut u8, slot: c_int) -> bool { false }
pub unsafe fn touch_event(this: *mut u8, cmd: u32, x: u32, y: u32, mask: u16) -> bool { false }
pub unsafe fn msm_init(this: *mut u8, w: u32, h: u32, hz: u32) -> bool { false }
pub unsafe fn msm_get_caps(this: *mut u8, c: *mut MsmCaps) -> bool { false }
pub unsafe fn msm_submit_pixels(this: *mut u8, px: *const c_void, w: u32, h: u32, st: u32, n: u64, seq: *mut u64) -> bool { false }
pub unsafe fn msm_set_refresh_rate(this: *mut u8, hz: u32) -> bool { false }
pub unsafe fn msm_close(this: *mut u8) {}
pub unsafe fn msm_begin_frame(this: *mut u8, p: bool) -> bool { false }
pub unsafe fn msm_cancel_frame(this: *mut u8) -> bool { false }
pub unsafe fn msm_draw_line(this: *mut u8, x: c_int, y: c_int, ex: c_int, ey: c_int, th: u32, argb: u32) -> bool { false }
pub unsafe fn msm_draw_rectangle(this: *mut u8, x: c_int, y: c_int, w: c_int, h: c_int, th: u32, argb: u32) -> bool { false }
pub unsafe fn msm_draw_filled_rectangle(this: *mut u8, x: c_int, y: c_int, w: c_int, h: c_int, argb: u32) -> bool { false }
pub unsafe fn msm_draw_text(this: *mut u8, x: c_int, y: c_int, sc: u32, argb: u32, t: *const c_char) -> bool { false }
pub unsafe fn msm_end_frame(this: *mut u8, seq: *mut u64) -> bool { false }
pub unsafe fn msm_hide(this: *mut u8) -> bool { false }
pub unsafe fn msm_upload_glyph(this: *mut u8, g: *const MsmGlyph) -> bool { false }
pub unsafe fn msm_get_status(this: *mut u8, st: *mut MsmStatus) -> bool { false }
pub unsafe fn msm_get_refresh_status(this: *mut u8, st: *mut MsmRefreshStatus) -> bool { false }
pub unsafe fn hwbp_set(this: *mut u8, p: *const BpPointConfig, n: usize) -> bool { false }
pub unsafe fn hwbp_remove(this: *mut u8) -> bool { false }
pub unsafe fn hwbp_get_config(this: *mut u8, c: *mut BpConfig) -> bool { false }
pub unsafe fn hwbp_get_records(this: *mut u8, pt: u32, st: u32, r: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool { false }
pub unsafe fn hwbp_set_record(this: *mut u8, pt: u32, idx: u32, r: *const BpRecord) -> bool { false }
pub unsafe fn hwbp_clear_records(this: *mut u8, pt: c_int) -> bool { false }
pub unsafe fn ptebp_set(this: *mut u8, p: *const BpPointConfig, n: usize) -> bool { false }
pub unsafe fn ptebp_remove(this: *mut u8) -> bool { false }
pub unsafe fn ptebp_get_config(this: *mut u8, c: *mut BpConfig) -> bool { false }
pub unsafe fn ptebp_get_records(this: *mut u8, pt: u32, st: u32, r: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool { false }
pub unsafe fn ptebp_set_record(this: *mut u8, pt: u32, idx: u32, r: *const BpRecord) -> bool { false }
pub unsafe fn ptebp_clear_records(this: *mut u8, pt: c_int) -> bool { false }
pub unsafe fn ptebp_get_coord_samples(this: *mut u8, after: u64, s: *mut CoordSample, cap: u32, cnt: *mut u32, newest: *mut u64) -> bool { false }
pub unsafe fn clonebp_set(this: *mut u8, p: *const BpPointConfig, n: usize) -> bool { false }
pub unsafe fn clonebp_remove(this: *mut u8) -> bool { false }
pub unsafe fn clonebp_get_config(this: *mut u8, c: *mut BpConfig) -> bool { false }
pub unsafe fn clonebp_get_records(this: *mut u8, pt: u32, st: u32, r: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool { false }
pub unsafe fn clonebp_set_record(this: *mut u8, pt: u32, idx: u32, r: *const BpRecord) -> bool { false }
pub unsafe fn clonebp_clear_records(this: *mut u8, pt: c_int) -> bool { false }
pub unsafe fn ipi_read_regs(this: *mut u8, tid: c_int, out: *mut IpiRegs) -> bool { false }
pub unsafe fn ipi_read_fp_regs(this: *mut u8, tid: c_int, out: *mut IpiFpRegs) -> bool { false }
pub unsafe fn ipi_write_reg(this: *mut u8, tid: c_int, idx: u32, val: u64) -> bool { false }
pub unsafe fn ipi_write_qreg(this: *mut u8, tid: c_int, idx: u32, val: *const u8) -> bool { false }
pub unsafe fn ipi_write_pc(this: *mut u8, tid: c_int, pc: u64) -> bool { false }
pub unsafe fn ipi_sample_start(this: *mut u8, tid: c_int, iv: u32, j: u32, m: u32) -> bool { false }
pub unsafe fn ipi_sample_stop(this: *mut u8) -> bool { false }
pub unsafe fn ipi_sample_fetch(this: *mut u8, out: *mut IpiRegs, cap: u32, d: *mut u32) -> u32 { 0 }
pub unsafe fn ipi_sample_fetch_checked(this: *mut u8, out: *mut IpiRegs, cap: u32, f: *mut u32, d: *mut u32) -> bool { false }
pub unsafe fn ipi_sample_stats(this: *mut u8, out: *mut IpiSamplerStats) -> bool { false }
pub unsafe fn udp_capture_init(this: *mut u8, min: u16, max: u16) -> bool { false }
pub unsafe fn udp_capture_bind_fd(this: *mut u8, fd: c_int, out: *mut UdpBindReq) -> bool { false }
pub unsafe fn udp_capture_read(this: *mut u8, p: *mut UdpPacket, cap: u32, out: *mut UdpReadReq) -> bool { false }
pub unsafe fn udp_capture_stop(this: *mut u8) -> bool { false }