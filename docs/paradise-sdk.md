# paradise SDK — userspace driver interface

The old hand-rolled ioctl channel and the `crates/paradise` crate are gone.
Everything now goes through the vendor pieces:

| piece | path | notes |
|---|---|---|
| `paradise_api.h` | `crates/paradise-sdk/paradise_api.h` | 843 lines, `paradise_driver` class + all ABI structs with `static_assert` size checks |
| `libparadise_api.a` | `crates/paradise-sdk/lib/libparadise_api.a` | 70194 bytes, Android aarch64, single member `paradise_api.o`, no C++ runtime deps |
| `paradise-loader` | `module/bin/paradise-loader` | 11.5 MB PIE, embeds six kernel modules and loads the right one |

## object layout

```c
class paradise_driver {
    pid_t pid;                          // 0
    int fd;                             // 4
    uint32_t touch_x_proportion;        // 8
    uint32_t touch_y_proportion;        // 12
    paradise_msm_frame *msm_frame;      // 16 (8-byte pointer, object = 24 bytes)
};
```

Rust stores the object in a 64-byte, 16-byte-aligned `Box<Obj>` (over-allocated
on purpose) and calls the ctor/dtor by their asm labels. The ctor itself
installs the driver fd; `install_driver_fd()` / `ensure_connected()` are the
C++ private helpers (exposed in Rust too), and the dtor tears down MSM drawing,
UDP capture and IPI sampling.

## exported symbols

Every member is a global `p_<16 hex>` symbol (asm label from
`PARADISE_API_BINARY_NAME`). The archive exports 71 of them; `ffi_android.rs`
declares 71 and all 71 resolve in the archive (`nm --defined-only | T p_*`).
`ffi_stub.rs` is compiled on every non-`aarch64-android` target and returns
false/0 so host `cargo check` and smoke runs still work.

## contract points that matter for yolod

* `initialize(pid)` stores the target PID only — no liveness check. It must be
  called before `get_module_base`, `read`, `write`, clonebp and UDP capture.
  `read_mem`/`write_mem` in the Rust wrapper re-issue it on every call.
* `get_pid(name)` returns 0 when not found or on failure.
* `is_process_alive(pid, int *alive_out)` returns false on *query failure*;
  true means `alive_out` is valid (1 alive, 0 gone).
* `gyro_update(x, y, type_mask, enable)` uses `PARADISE_GYRO_MASK_*`; the
  header documents `0` as "select both data kinds", and
  `PARADISE_GYRO_MASK_ALL = GYRO_MASK_GYRO | GYRO_MASK_UNCAL = 3` — the old
  ioctl used `mode = 3`, so the value passes through unchanged.
* `list_processes` bitmap is at least 8192 bytes, PID range 0..65535.

## struct sizes (static_assert in the header, mirrored in Rust)

```
paradise_bp_record        848   paradise_bp_point_config  24
paradise_bp_config        408   paradise_ptebp_coord_sample 48
paradise_udp_packet      2088   paradise_udp_bind_req     48
paradise_udp_read_req      64   paradise_ipi_regs        280
paradise_ipi_fp_regs      824   paradise_ipi_sampler_stats 72
paradise_msm_status        96   paradise_msm_refresh_status 64
paradise_msm_glyph        528   paradise_msm_caps         64
```

## paradise-loader

`uname()` selects one of six embedded relocatable modules:

```
.paradise_module.android12_5_10   .paradise_module.android13_5_15
.paradise_module.android14_6_1    .paradise_module.android15_6_6
.paradise_module.android16_6_12   .paradise_module.android17_6_18
```

Load order: `/data/adb/ksud insmod` → internal `init_module` (with vermagic
retry) → `/system/bin/insmod`. If the Paradise interface is already ready it
prints "[+] Paradise interface is already ready." and exits 0.

```
Usage: paradise-loader
       paradise-loader [--params STRING]
       paradise-loader --help
```

If a loader returns success but the interface is still not reachable it says
so explicitly ("ksud/insmod returned success but the Paradise interface is
unavailable") and falls through to the next method.

`module/drvload.sh` calls `bin/paradise-loader` (forwarding `-f` as rmmod +
reload and `--params`), so the old `drv/*.ko` files are no longer shipped or
read.

## build/link

`crates/paradise-sdk/build.rs` emits `rustc-link-search`/`rustc-link-lib=static=paradise_api`
only when `CARGO_CFG_TARGET_ARCH=aarch64` and `CARGO_CFG_TARGET_OS=android`.

Verified so far:

* `cargo check --workspace` (host) — clean, uses `ffi_stub.rs`
* `cargo check --workspace --target aarch64-linux-android` — clean, compiles
  `ffi_android.rs` and all `extern` p_<hash> declarations
* aarch64 static link test of `libparadise_api.a` resolves every symbol; the
  only non-glibc import is `__errno`, which bionic provides on device
* on-device run (6.12.38-android16, no module loaded) of a `-nostdlib` harness
  linked against the archive: ctor returns an object with `pid=0 fd=-1` (it
  prints the SDK's own "install_driver_fd: fd not installed, ret=-1" /
  "Paradise: 无法连接驱动" messages), `is_process_alive(self)` → false,
  `install_driver_fd()` → -1, `module_base` → 0, `gyro_update`/`read` → false,
  dtor clean. That is exactly the failure path `Paradise::install()` and
  `drvcheck` expect; the loaded-driver path still needs a boot where the
  loader has run. (glibc `printf` cannot be used for this probe: bionic keeps
  the stack guard at `tpidr_el0+40`, glibc keeps another field there, so the
  SDK's stack-protector check trips under glibc.)
