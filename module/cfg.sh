#!/system/bin/sh
MODDIR=$(cd "$(dirname "$0")" && pwd)
C="$MODDIR/config.conf"

defval() {
  case "$1" in
    speed) echo 100 ;;
    smooth) echo 5 ;;
    roi) echo 400 ;;
    ads) echo 1 ;;
    enable) echo 1 ;;
    boot) echo 1 ;;
  esac
}

getval() {
  v=$(sed -n "s/^$1=//p" "$C" 2>/dev/null | tail -1)
  case "$v" in ''|*[!0-9]*) v=$(defval "$1") ;; esac
  printf '%s' "$v"
}
clamp() {
  v=$2
  case "$v" in ''|*[!0-9]*) v=$(defval "$1") ;; esac
  case "$1" in
    speed) [ "$v" -lt 1 ] && v=1; [ "$v" -gt 300 ] && v=300 ;;
    smooth) [ "$v" -gt 20 ] && v=20 ;;
    roi) [ "$v" -lt 100 ] && v=100; [ "$v" -gt 1264 ] && v=1264 ;;
    ads|enable|boot) [ "$v" = "0" ] || v=1 ;;
  esac
  printf '%s' "$v"
}
cmd=$1
[ -n "$cmd" ] && shift
case "$cmd" in
  get)
    if [ -n "$1" ]; then
      getval "$1"
      echo
    else
      printf 'speed=%s smooth=%s roi=%s ads=%s enable=%s boot=%s\n' \
        "$(getval speed)" "$(getval smooth)" "$(getval roi)" "$(getval ads)" "$(getval enable)" "$(getval boot)"
    fi
    ;;
  set)
    s=$(getval speed); m=$(getval smooth); r=$(getval roi); a=$(getval ads); e=$(getval enable); b=$(getval boot)
    for arg in "$@"; do
      k=${arg%%=*}
      v=${arg#*=}
      case "$k" in
        speed) s=$(clamp speed "$v") ;;
        smooth) m=$(clamp smooth "$v") ;;
        roi) r=$(clamp roi "$v") ;;
        ads) a=$(clamp ads "$v") ;;
        enable) e=$(clamp enable "$v") ;;
        boot) b=$(clamp boot "$v") ;;
      esac
    done
    printf 'speed=%s\nsmooth=%s\nroi=%s\nads=%s\nenable=%s\nboot=%s\n' "$s" "$m" "$r" "$a" "$e" "$b" > "$C.tmp" || exit 1
    mv -f "$C.tmp" "$C" || exit 1
    if [ "$e" = "0" ]; then
      pkill -f "$MODDIR/bin/yolod" 2>/dev/null
      pkill -f "$MODDIR/bin/yolod_qnn" 2>/dev/null
    fi
    echo ok
    ;;
  *)
    echo "usage: cfg.sh get [key] | cfg.sh set key=value ..."
    exit 2
    ;;
esac