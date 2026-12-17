//! Raw bindings for libparadise_api.a (Android aarch64).
//! Every C++ member function is exported under its opaque asm label
//! (p_<hash>); the Itanium member ABI passes `this` in x0.
#![allow(dead_code)]

use crate::{BpConfig, BpPointConfig, BpRecord, CoordSample, IpiFpRegs, IpiRegs, IpiSamplerStats,
            MsmCaps, MsmGlyph, MsmRefreshStatus, MsmStatus, UdpBindReq, UdpPacket, UdpReadReq};
use std::ffi::{c_char, c_int, c_void};

extern "C" {
    fn p_0bb7a995a7fab87d(this: *mut u8);
    fn p_25da1fd05b260ffa(this: *mut u8);
    fn p_02c4b0d20c5c5cee(this: *mut u8, pid: c_int);
    fn p_f71738232233861b(this: *mut u8, name: *const c_char) -> c_int;
    fn p_ccf66831679d5ba0(this: *mut u8, name: *const c_char) -> usize;
    fn p_8b7bd86d6994f813(this: *mut u8, x: f32, y: f32, mask: u32, enable: bool) -> bool;
    fn p_448af80cb939db97(this: *mut u8, pid: c_int, alive: *mut c_int) -> bool;
    fn p_52fe5ca87b63ba68(this: *mut u8, bmp: *mut u8, size: usize, count: *mut usize) -> bool;
    fn p_c707678af87d2a1c(this: *mut u8, pid: c_int) -> usize;
    fn p_a4a7096734a1a796(this: *mut u8, tid: c_int) -> usize;
    fn p_f5e89508bbe4c125(this: *mut u8, tid: c_int, lo: *mut u64, hi: *mut u64, algo: *mut u32) -> bool;
    fn p_f034ee5989a70928(this: *mut u8, tid: c_int, lo: *mut u64, hi: *mut u64, algo: *mut u32) -> bool;
    fn p_038a79f09709a350(this: *mut u8, tid: c_int, target: c_int) -> bool;
    fn p_668648ae6071fb0a(this: *mut u8, addr: usize, buf: *mut c_void, size: usize) -> bool;
    fn p_53cce3880e2ac65b(this: *mut u8, addr: usize, buf: *mut c_void, size: usize) -> bool;
    fn p_b1f3384c6f6878d2(this: *mut u8, x: c_int, y: c_int) -> bool;
    fn p_d6f2709a2216c992(this: *mut u8, slot: c_int, x: c_int, y: c_int) -> bool;
    fn p_1e41118ea37f1bb5(this: *mut u8, slot: c_int, x: c_int, y: c_int) -> bool;
    fn p_3ffdaf808ba67e87(this: *mut u8, slot: c_int) -> bool;
    fn p_3d3dc0ed474110d9(this: *mut u8, cmd: u32, x: u32, y: u32, mask: u16) -> bool;
    fn p_625f45ab11c63802(this: *mut u8, w: u32, h: u32, hz: u32) -> bool;
    fn p_8b9f73d7f3c6a101(this: *mut u8, caps: *mut MsmCaps) -> bool;
    fn p_8b9f73d7f3c6a102(this: *mut u8, px: *const c_void, w: u32, h: u32, stride: u32, bytes: u64, seq: *mut u64) -> bool;
    fn p_8b9f73d7f3c6a103(this: *mut u8, hz: u32) -> bool;
    fn p_d507f58c387c3cab(this: *mut u8);
    fn p_95c5016b7af87030(this: *mut u8, preserve: bool) -> bool;
    fn p_977c50b8fc76336a(this: *mut u8) -> bool;
    fn p_c714901e77282e39(this: *mut u8, x: c_int, y: c_int, ex: c_int, ey: c_int, th: u32, argb: u32) -> bool;
    fn p_1d56eb95264c8e41(this: *mut u8, x: c_int, y: c_int, w: c_int, h: c_int, th: u32, argb: u32) -> bool;
    fn p_3c271a8c2750689c(this: *mut u8, x: c_int, y: c_int, w: c_int, h: c_int, argb: u32) -> bool;
    fn p_1d156df5181ae967(this: *mut u8, x: c_int, y: c_int, scale: u32, argb: u32, text: *const c_char) -> bool;
    fn p_f762a117c4b393c4(this: *mut u8, seq: *mut u64) -> bool;
    fn p_c946779be6f49742(this: *mut u8) -> bool;
    fn p_4b4e26d46c16d3dc(this: *mut u8, glyph: *const MsmGlyph) -> bool;
    fn p_5fb6eb5603d4d018(this: *mut u8, st: *mut MsmStatus) -> bool;
    fn p_0fe06f66afcfc447(this: *mut u8, st: *mut MsmRefreshStatus) -> bool;
    fn p_7c34596de783111a(this: *mut u8, pts: *const BpPointConfig, n: usize) -> bool;
    fn p_4a288cc36e5aae6e(this: *mut u8) -> bool;
    fn p_c58599795c857381(this: *mut u8, cfg: *mut BpConfig) -> bool;
    fn p_b81c434d45b91242(this: *mut u8, point: u32, start: u32, recs: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool;
    fn p_36d69b7ad841f608(this: *mut u8, point: u32, rec: u32, r: *const BpRecord) -> bool;
    fn p_e38de88cedf09b45(this: *mut u8, point: c_int) -> bool;
    fn p_2c5eb42a308f8d47(this: *mut u8, pts: *const BpPointConfig, n: usize) -> bool;
    fn p_d9c0aecb3e8c1144(this: *mut u8) -> bool;
    fn p_38c015a49bf6d0d3(this: *mut u8, cfg: *mut BpConfig) -> bool;
    fn p_ad5d834e2b0c8768(this: *mut u8, point: u32, start: u32, recs: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool;
    fn p_6c8663ed8676dbe0(this: *mut u8, point: u32, rec: u32, r: *const BpRecord) -> bool;
    fn p_129c73108eb0edc2(this: *mut u8, point: c_int) -> bool;
    fn p_9612a176e4f4dc42(this: *mut u8, after: u64, s: *mut CoordSample, cap: u32, cnt: *mut u32, newest: *mut u64) -> bool;
    fn p_033422eedb588a05(this: *mut u8, pts: *const BpPointConfig, n: usize) -> bool;
    fn p_c4a54a36b4d3265d(this: *mut u8) -> bool;
    fn p_d1438ddaec436aaa(this: *mut u8, cfg: *mut BpConfig) -> bool;
    fn p_ebdffe3e85919097(this: *mut u8, point: u32, start: u32, recs: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool;
    fn p_45f3f694fd7758ff(this: *mut u8, point: u32, rec: u32, r: *const BpRecord) -> bool;
    fn p_cb0d915d88ed87ae(this: *mut u8, point: c_int) -> bool;
    fn p_9ad5bb98afdb8229(this: *mut u8, tid: c_int, out: *mut IpiRegs) -> bool;
    fn p_c656a4977d1aa13f(this: *mut u8, tid: c_int, out: *mut IpiFpRegs) -> bool;
    fn p_f009e3e59f0ed42b(this: *mut u8, tid: c_int, idx: u32, val: u64) -> bool;
    fn p_8e9c4b7a12d603f5(this: *mut u8, tid: c_int, idx: u32, val: *const u8) -> bool;
    fn p_9425a5b818f08c66(this: *mut u8, tid: c_int, pc: u64) -> bool;
    fn p_6e4e4b7c2c9221fa(this: *mut u8, tid: c_int, interval: u32, jitter: u32, max: u32) -> bool;
    fn p_e06b8bd295b49792(this: *mut u8) -> bool;
    fn p_2c8358fff698533b(this: *mut u8, out: *mut IpiRegs, cap: u32, dropped: *mut u32) -> u32;
    fn p_82bf26bdc3122e7e(this: *mut u8, out: *mut IpiRegs, cap: u32, fetched: *mut u32, dropped: *mut u32) -> bool;
    fn p_e06d5e57100fbbe9(this: *mut u8, out: *mut IpiSamplerStats) -> bool;
    fn p_4d2b0327acf8619e(this: *mut u8, min: u16, max: u16) -> bool;
    fn p_56d3cae1b2908f74(this: *mut u8, fd: c_int, out: *mut UdpBindReq) -> bool;
    fn p_b6472f0d13a9e85c(this: *mut u8, pkts: *mut UdpPacket, cap: u32, out: *mut UdpReadReq) -> bool;
    fn p_741ed8a9026cf3b5(this: *mut u8) -> bool;
    fn p_d9e1fc6b24fab117(this: *mut u8) -> c_int;
    fn p_10c704d4211304c5(this: *mut u8);
}

pub unsafe fn ctor(this: *mut u8) { p_0bb7a995a7fab87d(this) }
pub unsafe fn dtor(this: *mut u8) { p_25da1fd05b260ffa(this) }
pub unsafe fn install_driver_fd(this: *mut u8) -> c_int { p_d9e1fc6b24fab117(this) }
pub unsafe fn ensure_connected(this: *mut u8) { p_10c704d4211304c5(this) }
pub unsafe fn initialize(this: *mut u8, pid: c_int) { p_02c4b0d20c5c5cee(this, pid) }
pub unsafe fn get_pid(this: *mut u8, name: *const c_char) -> c_int { p_f71738232233861b(this, name) }
pub unsafe fn get_module_base(this: *mut u8, name: *const c_char) -> usize { p_ccf66831679d5ba0(this, name) }
pub unsafe fn gyro_update(this: *mut u8, x: f32, y: f32, mask: u32, en: bool) -> bool { p_8b7bd86d6994f813(this, x, y, mask, en) }
pub unsafe fn is_process_alive(this: *mut u8, pid: c_int, alive: *mut c_int) -> bool { p_448af80cb939db97(this, pid, alive) }
pub unsafe fn list_processes(this: *mut u8, bmp: *mut u8, size: usize, cnt: *mut usize) -> bool { p_52fe5ca87b63ba68(this, bmp, size, cnt) }
pub unsafe fn get_main_thread_elf0(this: *mut u8, pid: c_int) -> usize { p_c707678af87d2a1c(this, pid) }
pub unsafe fn get_thread_tpidr_el0(this: *mut u8, tid: c_int) -> usize { p_a4a7096734a1a796(this, tid) }
pub unsafe fn get_thread_pacga_key(this: *mut u8, tid: c_int, lo: *mut u64, hi: *mut u64, a: *mut u32) -> bool { p_f5e89508bbe4c125(this, tid, lo, hi, a) }
pub unsafe fn get_thread_pacia_key(this: *mut u8, tid: c_int, lo: *mut u64, hi: *mut u64, a: *mut u32) -> bool { p_f034ee5989a70928(this, tid, lo, hi, a) }
pub unsafe fn bind_thread_pacga_key(this: *mut u8, tid: c_int, t: c_int) -> bool { p_038a79f09709a350(this, tid, t) }
pub unsafe fn read(this: *mut u8, addr: usize, buf: *mut c_void, size: usize) -> bool { p_668648ae6071fb0a(this, addr, buf, size) }
pub unsafe fn write(this: *mut u8, addr: usize, buf: *mut c_void, size: usize) -> bool { p_53cce3880e2ac65b(this, addr, buf, size) }
pub unsafe fn touch_init(this: *mut u8, x: c_int, y: c_int) -> bool { p_b1f3384c6f6878d2(this, x, y) }
pub unsafe fn touch_down(this: *mut u8, slot: c_int, x: c_int, y: c_int) -> bool { p_d6f2709a2216c992(this, slot, x, y) }
pub unsafe fn touch_move(this: *mut u8, slot: c_int, x: c_int, y: c_int) -> bool { p_1e41118ea37f1bb5(this, slot, x, y) }
pub unsafe fn touch_up(this: *mut u8, slot: c_int) -> bool { p_3ffdaf808ba67e87(this, slot) }
pub unsafe fn touch_event(this: *mut u8, cmd: u32, x: u32, y: u32, mask: u16) -> bool { p_3d3dc0ed474110d9(this, cmd, x, y, mask) }
pub unsafe fn msm_init(this: *mut u8, w: u32, h: u32, hz: u32) -> bool { p_625f45ab11c63802(this, w, h, hz) }
pub unsafe fn msm_get_caps(this: *mut u8, c: *mut MsmCaps) -> bool { p_8b9f73d7f3c6a101(this, c) }
pub unsafe fn msm_submit_pixels(this: *mut u8, px: *const c_void, w: u32, h: u32, st: u32, n: u64, seq: *mut u64) -> bool { p_8b9f73d7f3c6a102(this, px, w, h, st, n, seq) }
pub unsafe fn msm_set_refresh_rate(this: *mut u8, hz: u32) -> bool { p_8b9f73d7f3c6a103(this, hz) }
pub unsafe fn msm_close(this: *mut u8) { p_d507f58c387c3cab(this) }
pub unsafe fn msm_begin_frame(this: *mut u8, p: bool) -> bool { p_95c5016b7af87030(this, p) }
pub unsafe fn msm_cancel_frame(this: *mut u8) -> bool { p_977c50b8fc76336a(this) }
pub unsafe fn msm_draw_line(this: *mut u8, x: c_int, y: c_int, ex: c_int, ey: c_int, th: u32, argb: u32) -> bool { p_c714901e77282e39(this, x, y, ex, ey, th, argb) }
pub unsafe fn msm_draw_rectangle(this: *mut u8, x: c_int, y: c_int, w: c_int, h: c_int, th: u32, argb: u32) -> bool { p_1d56eb95264c8e41(this, x, y, w, h, th, argb) }
pub unsafe fn msm_draw_filled_rectangle(this: *mut u8, x: c_int, y: c_int, w: c_int, h: c_int, argb: u32) -> bool { p_3c271a8c2750689c(this, x, y, w, h, argb) }
pub unsafe fn msm_draw_text(this: *mut u8, x: c_int, y: c_int, sc: u32, argb: u32, t: *const c_char) -> bool { p_1d156df5181ae967(this, x, y, sc, argb, t) }
pub unsafe fn msm_end_frame(this: *mut u8, seq: *mut u64) -> bool { p_f762a117c4b393c4(this, seq) }
pub unsafe fn msm_hide(this: *mut u8) -> bool { p_c946779be6f49742(this) }
pub unsafe fn msm_upload_glyph(this: *mut u8, g: *const MsmGlyph) -> bool { p_4b4e26d46c16d3dc(this, g) }
pub unsafe fn msm_get_status(this: *mut u8, st: *mut MsmStatus) -> bool { p_5fb6eb5603d4d018(this, st) }
pub unsafe fn msm_get_refresh_status(this: *mut u8, st: *mut MsmRefreshStatus) -> bool { p_0fe06f66afcfc447(this, st) }
pub unsafe fn hwbp_set(this: *mut u8, p: *const BpPointConfig, n: usize) -> bool { p_7c34596de783111a(this, p, n) }
pub unsafe fn hwbp_remove(this: *mut u8) -> bool { p_4a288cc36e5aae6e(this) }
pub unsafe fn hwbp_get_config(this: *mut u8, c: *mut BpConfig) -> bool { p_c58599795c857381(this, c) }
pub unsafe fn hwbp_get_records(this: *mut u8, pt: u32, st: u32, r: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool { p_b81c434d45b91242(this, pt, st, r, cap, cnt) }
pub unsafe fn hwbp_set_record(this: *mut u8, pt: u32, idx: u32, r: *const BpRecord) -> bool { p_36d69b7ad841f608(this, pt, idx, r) }
pub unsafe fn hwbp_clear_records(this: *mut u8, pt: c_int) -> bool { p_e38de88cedf09b45(this, pt) }
pub unsafe fn ptebp_set(this: *mut u8, p: *const BpPointConfig, n: usize) -> bool { p_2c5eb42a308f8d47(this, p, n) }
pub unsafe fn ptebp_remove(this: *mut u8) -> bool { p_d9c0aecb3e8c1144(this) }
pub unsafe fn ptebp_get_config(this: *mut u8, c: *mut BpConfig) -> bool { p_38c015a49bf6d0d3(this, c) }
pub unsafe fn ptebp_get_records(this: *mut u8, pt: u32, st: u32, r: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool { p_ad5d834e2b0c8768(this, pt, st, r, cap, cnt) }
pub unsafe fn ptebp_set_record(this: *mut u8, pt: u32, idx: u32, r: *const BpRecord) -> bool { p_6c8663ed8676dbe0(this, pt, idx, r) }
pub unsafe fn ptebp_clear_records(this: *mut u8, pt: c_int) -> bool { p_129c73108eb0edc2(this, pt) }
pub unsafe fn ptebp_get_coord_samples(this: *mut u8, after: u64, s: *mut CoordSample, cap: u32, cnt: *mut u32, newest: *mut u64) -> bool { p_9612a176e4f4dc42(this, after, s, cap, cnt, newest) }
pub unsafe fn clonebp_set(this: *mut u8, p: *const BpPointConfig, n: usize) -> bool { p_033422eedb588a05(this, p, n) }
pub unsafe fn clonebp_remove(this: *mut u8) -> bool { p_c4a54a36b4d3265d(this) }
pub unsafe fn clonebp_get_config(this: *mut u8, c: *mut BpConfig) -> bool { p_d1438ddaec436aaa(this, c) }
pub unsafe fn clonebp_get_records(this: *mut u8, pt: u32, st: u32, r: *mut BpRecord, cap: u32, cnt: *mut u32) -> bool { p_ebdffe3e85919097(this, pt, st, r, cap, cnt) }
pub unsafe fn clonebp_set_record(this: *mut u8, pt: u32, idx: u32, r: *const BpRecord) -> bool { p_45f3f694fd7758ff(this, pt, idx, r) }
pub unsafe fn clonebp_clear_records(this: *mut u8, pt: c_int) -> bool { p_cb0d915d88ed87ae(this, pt) }
pub unsafe fn ipi_read_regs(this: *mut u8, tid: c_int, out: *mut IpiRegs) -> bool { p_9ad5bb98afdb8229(this, tid, out) }
pub unsafe fn ipi_read_fp_regs(this: *mut u8, tid: c_int, out: *mut IpiFpRegs) -> bool { p_c656a4977d1aa13f(this, tid, out) }
pub unsafe fn ipi_write_reg(this: *mut u8, tid: c_int, idx: u32, val: u64) -> bool { p_f009e3e59f0ed42b(this, tid, idx, val) }
pub unsafe fn ipi_write_qreg(this: *mut u8, tid: c_int, idx: u32, val: *const u8) -> bool { p_8e9c4b7a12d603f5(this, tid, idx, val) }
pub unsafe fn ipi_write_pc(this: *mut u8, tid: c_int, pc: u64) -> bool { p_9425a5b818f08c66(this, tid, pc) }
pub unsafe fn ipi_sample_start(this: *mut u8, tid: c_int, iv: u32, j: u32, m: u32) -> bool { p_6e4e4b7c2c9221fa(this, tid, iv, j, m) }
pub unsafe fn ipi_sample_stop(this: *mut u8) -> bool { p_e06b8bd295b49792(this) }
pub unsafe fn ipi_sample_fetch(this: *mut u8, out: *mut IpiRegs, cap: u32, d: *mut u32) -> u32 { p_2c8358fff698533b(this, out, cap, d) }
pub unsafe fn ipi_sample_fetch_checked(this: *mut u8, out: *mut IpiRegs, cap: u32, f: *mut u32, d: *mut u32) -> bool { p_82bf26bdc3122e7e(this, out, cap, f, d) }
pub unsafe fn ipi_sample_stats(this: *mut u8, out: *mut IpiSamplerStats) -> bool { p_e06d5e57100fbbe9(this, out) }
pub unsafe fn udp_capture_init(this: *mut u8, min: u16, max: u16) -> bool { p_4d2b0327acf8619e(this, min, max) }
pub unsafe fn udp_capture_bind_fd(this: *mut u8, fd: c_int, out: *mut UdpBindReq) -> bool { p_56d3cae1b2908f74(this, fd, out) }
pub unsafe fn udp_capture_read(this: *mut u8, p: *mut UdpPacket, cap: u32, out: *mut UdpReadReq) -> bool { p_b6472f0d13a9e85c(this, p, cap, out) }
pub unsafe fn udp_capture_stop(this: *mut u8) -> bool { p_741ed8a9026cf3b5(this) }