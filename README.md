# yolo-rs — Rust reconstruction of "通用模块.zip"

The archive is a Magisk/KernelSU module (`id=yolo`, author `ChatGPT`) that ships:

| original | purpose |
|---|---|
| `bin/yolod` (291 KB, stripped ARM64 ELF) | screen capture → TFLite YOLO → gyro aim via paradise driver |
| `bin/yolod_qnn` | same daemon + QNN HTP delegate for Snapdragon NPU |
| `bin/drvcheck` (7.9 KB) | driver connect + alive gate (now via `libparadise_api.a`) |
| `drv/5.10.ko … 6.18.ko` | old `paradise.ko` set — abandoned, `paradise-loader` embeds the six builds |
| `bin/dawan320.tflite` | YOLO model: input `[1,320,320,3]` f32 NHWC, output `[1,11,2100]` (4 box + 7 class), 2100 anchors |
| `run.sh`, `service.sh`, `cfg.sh`, `drvload.sh`, `post-fs-data.sh`, `webroot/index.html` | module glue + WebUI (in `module/`; `drvload.sh` now drives `bin/paradise-loader`) |

This workspace reimplements the three userspace binaries in Rust with no
third-party crates.

## crates

```
crates/paradise-sdk Rust FFI over libparadise_api.a (paradise_api.h class,
                    p_<hash> symbols, host stub for non-android targets)
crates/drvcheck     service.sh gate (exit 0 = driver usable)
crates/yolod        daemon: config/status/diag, /proc game scan, screencap,
                    TFLite ff, YOLO decode, aim pump, console control
crates/yolod-qnn    same daemon with the QNN delegate (Flavor::Qnn)
module/             shell scripts + WebUI + bin/paradise-loader
docs/paradise-sdk.md SDK surface, loader behavior, link contract
```

## recovered facts (from the stripped binaries)

* base dir = `dirname(dirname(readlink(/proc/self/exe)))`
  → `<base>/config.conf`, `<base>/status.txt`, `<base>/diag.log`
* default model `/data/local/tmp/yolod/dawan320.tflite`, argv or positional
* `--check <model>`: load model, 8 inference passes, exit 0 only if 8/8
  (exit codes: 77 no root, 1 capture, 2 engine, 5 check failed)
* `--daemon`: poll game process every 500 ms, run session while present
* game pkg match: `com.garena.game.df`, `com.tencent.tmgp.dfm`,
  `com.proxima.dfm` (or `$YOLOD_APP`) via `/proc/<pid>/cmdline`
* env: `YOLOD_BACKEND` (auto|gpu|cpu), `YOLOD_CPU_THREADS` (1..8, def 8),
  `YOLOD_APP`, `YOLOD_CAPTURE`, `YOLOD_QNN_DIR`, `YOLOD_QNN_PD`,
  `YOLOD_HTP_PROFILE` (default 1, balanced 2, burst 8)
* console commands: `start`, `stop`, `speed N` (1..300), `smooth N` (0..20),
  `ads 0|1`, `roi N` (100..1264), `stat`, `quit`, `help`
* config.conf: `speed=100 smooth=5 roi=400 ads=1 enable=1 boot=1` (same clamps
  as cfg.sh; `boot` is the WebUI "开机自动加载驱动" toggle, default 1)
* status.txt: `run=.. fps=.. hit=.. speed=.. smooth=.. roi=.. ads=.. rot=.. ori=..`
  plus the diag timing fields from the 0xc11d format string
* diag.log: `HH:MM:SS.mmm msg`
* aim pump: `focal = screen_w / tan(fov/2)`, clamp [100, 1126.4];
  gain `min(60, speed*0.36/(smooth+1))`; EMA `0.5*(cur-prev)+cur`;
  step clamp 3.0; gyro via `gyro_update(dx, dy, GYRO_MASK_ALL=3, enable)`

## driver SDK (see docs/paradise-sdk.md)

Everything goes through the vendor `libparadise_api.a` now; the old
reboot-syscall / ioctl-numbers crate is deleted. `paradise_driver`'s ctor
installs the driver fd, so callers just construct the object:

```rust
let drv = Driver::install();          // ctor + is_process_alive(self) probe
let pid = drv.find_process(name);     // p_f71738232233861b
drv.initialize(pid);                  // required before module_base/read/write
let base = drv.module_base("libUE4.so");
drv.set_gyro(true, 3, dx, dy);        // gyro_update(p_8b7bd86d6994f813)
```

The six kernel modules live inside `module/bin/paradise-loader` (sections
`.paradise_module.android12_5_10` … `android17_6_18`, `.modinfo` name
`paradise`); `module/drvload.sh` invokes it instead of the old `drv/*.ko` +
`ksud insmod` path. `drvcheck` builds a `Driver`, probes
`is_process_alive(self)` and exits 0 on success.

## boot auto-load

```
WebUI button      "开机自动加载驱动：开/关" -> cfg.sh set boot=0|1
post-fs-data.sh   chmod 755 drvload.sh bin/paradise-loader cfg.sh
                  boot=1 only: sh drvload.sh -f   (force: rmmod first if already loaded)
service.sh        chmod bin/* run.sh cfg.sh *.sh
                  boot=1 only: sh drvload.sh      (late_load retry; skips if /proc/modules has paradise)
  loop (3s)       drvcheck gate -> setsid sh run.sh daemon
                  boot != 0 and 'paradise' absent: drvload.sh every ~30s
```

`boot=0` only suppresses the automatic load/retry; a module already in
`/proc/modules` stays loaded, and `sh drvload.sh` can still be run by hand.

`drvload.sh` passes `--params "$PARADISE_PARAMS"` (or `--params STRING`, or a
bare argument) to the loader, logs every step to `<module>/drvload.log`, and
treats "rc=0 but no `paradise` in /proc/modules" as a warning line so the
service loop keeps retrying. Manual check after boot:

```
sh /data/adb/modules/yolo/drvload.sh -f
cat /data/adb/modules/yolo/drvload.log
/data/adb/modules/yolo/bin/drvcheck        # conn=1 alive=1
```

## build (device target: aarch64-linux-android)

```
rustup target add aarch64-linux-android
export ANDROID_NDK_HOME=/path/to/ndk
cargo ndk -t arm64-v8a build --release
# or with the NDK clang linker you already use:
#   CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android30-clang
#   cargo build --release --target aarch64-linux-android
```

`libparadise_api.a` is linked statically by `crates/paradise-sdk/build.rs`
(aarch64 + android only; every other target compiles `ffi_stub.rs`).
`cargo check --workspace --target aarch64-linux-android` is clean and compiles
the real FFI declarations; linking needs the NDK/bionic `__errno`.

Output: `target/aarch64-linux-android/release/{yolod,yolod_qnn,drvcheck}` →
`module/bin/`, next to the original `.so` set (`libtensorflowlite_jni.so`,
`libtensorflowlite_gpu_jni.so`, `libQnnTFLiteDelegate.so`, …) and
`bin/paradise-loader`. No `drv/*.ko` directory is needed: the loader carries
all six kernel modules itself (`drvload.sh [-f] [--params STRING]`).
The model stays in `module/bin/dawan320.tflite`.

Host smoke check (x86_64): `cargo check --workspace` passes;
`cargo build --release --bin drvcheck && ./target/release/drvcheck` prints the
"driver not available" path and exits 1.

## game memory (FOV)

`crates/yolod/src/ue4.rs` reproduces the attach routine at 0x1bd40..0x1c050:

```
find_process(env YOLOD_APP) else tencent.tmgp.dfm, garena.game.df, proxima.dfm
base    = module_base("libUE4.so")
GWorld  = read64(base + 0x20461f0)
chain   = +0x190 -> +0x38 -> +0 -> +0x30 -> +0x3f0 -> +0x1048
fov_ptr = read64(chain + 0x408)
fov     = f32 at fov_ptr + 0x18b0 + 28   (30 < fov < 150 才接受)
```

Reads go through `Driver::read_mem` (SDK `read`, p_668648ae6071fb0a) after
`initialize(pid)` — the wrapper the original used at 0x22210; the FOV is
refreshed every 501 ms (0x1f5) like the original.

## model output, verified

运行 `ai-edge-litert` 跑了一遍 `dawan320.tflite`（随机 320x320 输入）确认：

```
input  [1,320,320,3] float32
output [1,11,2100] float32
ch0..3  = cx,cy,w,h 单位是 320 像素（cx 4.3..315.6, w 8.6..160.2）
ch4..10 = 7 类 sigmoid 分数（随机输入下全饱和到 0）
```

所以 decode 是「像素框 → 除以 320 归一化 → clamp [0,1]」，与状态机/瞄准里
`(pos-0.5)*screen_w` 的归一化空间吻合；score 阈值 0.25；bytesize 0x168f0
（2100*11*4）与 0x1d960 的检查一致。

## status.txt 计时字段

每秒窗口统计（写完即清零）：
`fps` `hit`；`gap_max_us` 循环最大间隔；`age_max_us` 抓帧→推理的最大帧龄；
`over_budget` 超过 60fps 预算(16666us)的迭代数；`detect_calls`/`detect_max_us`
推理次数与最大耗时；`capture_avg_us` 抓帧均值；`reused`/`full_waits`/
`fence_avg_us`/`lock_avg_us`/`copy_avg_us` 属原版 native 抓帧队列，本移植
走 screencap 管道，恒 0。

`--check` 结束打印 0xbe00 的总结行：
`capture=<native|screencap> backend=<CPU|gpu|qnn> dims=320x320 decoded=<n>/8 elapsed_us=<t>`

## YOLOD_CAPTURE

0x181e0..0x18258 的语义：未设置/"auto"→先 native 再 fallback；
"native"→只 native（ctx+433=1 恒真，ctx+432=1）；其它值→只 screencap。
daemon 模式下游戏出现自动置 running=1（0x180d4..0x180e4），进程消失时清 0
（0x18be0..0x18bf8）——和 console 的 start/stop 是同一个标志。

## known approximations

* capture: the original also tries `SurfaceComposerClient` +
  `ScreenshotClient::captureDisplay` (bnScreenCaptureListener subclass in C++).
  The Rust daemon uses the raw `/system/bin/screencap` pipe for every
  `YOLOD_CAPTURE` value; same RGBA_8888 buffer, no C++ ABI shim.
* the kernel driver is not ported to Rust and the old `crates/paradise`
  ioctl crate is deleted: `module/bin/paradise-loader` (vendor) embeds the
  six 5.10–6.18 modules and `libparadise_api.a` is the only userspace entry.
  docs/paradise-sdk.md records the ABI and the link contract.
* device-side runtime: the archive was linked into a `-nostdlib` aarch64
  harness and run on this device (6.12.38-android16, module not loaded):
  ctor gives `pid=0 fd=-1`, `is_process_alive` false, `install_driver_fd`
  -1, `module_base` 0, `gyro_update`/`read` false, dtor clean — the exact
  failure path `Paradise::install()`/`drvcheck` expect. What still needs the
  operator: building the Rust binaries with an NDK toolchain (the
  `aarch64-linux-android` target check is clean here) and booting with the
  loader-loaded module so `Driver::install()` returns `Some`.

## source hashes (original archive)

```
yolod        334bb34068bfcf866b37e67b27f31d8b30faf53783802c4a65375796fd90ee9c
yolod_qnn    54cf241552fb567a3ad7b074448346d3fa6781b49dfb03d1215f228e2b5136af
drvcheck     2a2c917909330816dfc048dde4d2e4173aac0ab0781d9ff3a07fa5b882adc1e4
dawan320.tflite 7cb66fdf65a66af6426661ff29e50c29b7722289f2295c4c17672c4fde9722e6
```
