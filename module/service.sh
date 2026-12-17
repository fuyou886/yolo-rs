#!/system/bin/sh
# Boot step 2: late_start service.
# chmod first (post-fs-data may have been skipped or failed), retry drvload,
# then keep the daemon alive while cfg enable=1 and drvcheck passes.
MODDIR=${0%/*}
chmod 755 "$MODDIR"/bin/paradise-loader "$MODDIR"/bin/drvcheck "$MODDIR"/bin/yolod "$MODDIR"/bin/yolod_qnn "$MODDIR"/run.sh "$MODDIR"/cfg.sh "$MODDIR"/drvload.sh "$MODDIR"/service.sh 2>/dev/null
[ -f "$MODDIR/config.conf" ] || printf 'speed=100\nsmooth=5\nroi=400\nads=1\nenable=1\nboot=1\n' > "$MODDIR/config.conf"
# post-fs-data.sh already ran drvload.sh -f; this is the late_load attempt.
# boot=0 in config.conf (WebUI toggle) disables auto-load.
BOOT=$(sh "$MODDIR/cfg.sh" get boot 2>/dev/null)
[ -z "$BOOT" ] && BOOT=1
[ "$BOOT" = "1" ] && sh "$MODDIR/drvload.sh" >>"$MODDIR/drvload.log" 2>&1
(
child=
i=0
while true; do
  EN=$(sh "$MODDIR/cfg.sh" get enable 2>/dev/null)
  [ -z "$EN" ] && EN=1
  if [ "$EN" != "1" ]; then
    if [ -n "$child" ]; then
      kill -TERM -- "-$child" 2>/dev/null || kill "$child" 2>/dev/null
      child=
    fi
    /system/bin/pkill -f "$MODDIR/bin/yolod" >/dev/null 2>&1
    /system/bin/sleep 3
    continue
  fi
  if [ -x "$MODDIR/bin/drvcheck" ] && "$MODDIR/bin/drvcheck" >/dev/null 2>&1; then
    if [ -z "$child" ] || ! kill -0 "$child" 2>/dev/null; then
      /system/bin/setsid /system/bin/sh "$MODDIR/run.sh" daemon >>"$MODDIR/yolod.log" 2>&1 &
      child=$!
    fi
  else
    if [ -n "$child" ]; then
      kill -TERM -- "-$child" 2>/dev/null || kill "$child" 2>/dev/null
      child=
    fi
    # insmod can be refused in post-fs-data on some setups; while the module
    # is absent retry drvload every ~30s until the driver shows up.
    # boot=0 (WebUI toggle) suppresses the retry as well.
    i=$((i + 1))
    HB=$(sh "$MODDIR/cfg.sh" get boot 2>/dev/null)
    if [ "$HB" != "0" ] && [ $((i % 10)) = 1 ] && ! grep -q '^paradise ' /proc/modules 2>/dev/null; then
      sh "$MODDIR/drvload.sh" >>"$MODDIR/drvload.log" 2>&1
    fi
  fi
  sleep 3
done
) &