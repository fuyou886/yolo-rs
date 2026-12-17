#!/system/bin/sh
set -eu
[ "$(id -u)" = 0 ] || { echo 'Root required'; exit 77; }
D=$(cd "$(dirname "$0")" && pwd)
cd "$D/bin"
export LD_LIBRARY_PATH="$D/bin"
Q="$D/bin"
if [ -r /data/adb/modules/yolo/bin/libQnnTFLiteDelegate.so ]; then Q=/data/adb/modules/yolo/bin; fi
model="$D/bin/dawan320.tflite"
mode=${1:-check}
case "$mode" in
  check) set -- --check "$model" ;;
  manual) set -- "$model" ;;
  daemon) set -- "$model" --daemon ;;
  *) echo 'usage: run.sh check|manual|daemon'; exit 2 ;;
esac
if [ "${YOLOD_BACKEND:-auto}" != cpu ] && [ -x "$D/bin/yolod_qnn" ] && [ -r "$Q/libQnnTFLiteDelegate.so" ] && [ -r "$Q/libQnnHtp.so" ]; then
  case "$(getprop ro.board.platform) $(getprop ro.soc.model) $(getprop ro.hardware)" in
    *SM[0-9]*|*qcom*) if YOLOD_QNN_DIR="$Q" LD_LIBRARY_PATH="$Q:$D/bin" "$D/bin/yolod_qnn" "$@"; then exit 0; fi; echo 'QNN failed; switching to CPU' >&2 ;;
  esac
fi
if "$D/bin/yolod" "$@"; then exit 0; else rc=$?; fi
case "$rc" in 31|3|139|134) export YOLOD_CAPTURE=screencap; exec "$D/bin/yolod" "$@" ;; *) exit "$rc" ;; esac
