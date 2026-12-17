#!/system/bin/sh
# Boot step 1: post-fs-data (blocking, before zygote).
# Auto-load is controlled by config.conf boot= (WebUI toggle, default 1).
# If insmod is refused this early, service.sh retries in late_load.
MODDIR=${0%/*}
chmod 755 "$MODDIR"/drvload.sh "$MODDIR"/bin/paradise-loader "$MODDIR"/cfg.sh 2>/dev/null
BOOT=$(sh "$MODDIR/cfg.sh" get boot 2>/dev/null)
[ -z "$BOOT" ] && BOOT=1
if [ "$BOOT" = "1" ]; then
  sh "$MODDIR/drvload.sh" -f
else
  printf '%s boot=0, skip autoload\n' "$(date '+%m-%d %H:%M:%S')" >> "$MODDIR/drvload.log"
fi