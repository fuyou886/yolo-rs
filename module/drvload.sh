#!/system/bin/sh
# Loads the Paradise driver through bin/paradise-loader, which embeds the six
# kernel builds (android12/5.10, 13/5.15, 14/6.1, 15/6.6, 16/6.12, 17/6.18)
# and selects one via uname(). No drv/*.ko files are needed any more.
#
# Boot calls it twice: post-fs-data.sh with -f, then service.sh retries when
# the module is still missing (insmod can be refused that early in boot).
D=$(cd "$(dirname "$0")" 2>/dev/null && pwd)
[ -z "$D" ] && D=${0%/*}
LOG="$D/drvload.log"
FORCE=0
PARAMS=${PARADISE_PARAMS:-}
while [ $# -gt 0 ]; do
  case "$1" in
    -f) FORCE=1 ;;
    --params) shift; PARAMS=${1:-} ;;
    *) [ -z "$PARAMS" ] && PARAMS=$1 ;;
  esac
  shift
done
REL=$(uname -r)
LD="$D/bin/paradise-loader"
log() { printf '%s %s\n' "$(date '+%m-%d %H:%M:%S')" "$*" >> "$LOG"; }
[ -x "$LD" ] || chmod 755 "$LD" 2>/dev/null
[ -x "$LD" ] || { log "no paradise-loader in $D/bin ($REL)"; exit 1; }
if grep -q '^paradise ' /proc/modules 2>/dev/null; then
  if [ "$FORCE" = 0 ]; then log "$REL already loaded"; exit 0; fi
  rmmod paradise >>"$LOG" 2>&1
  sleep 1
fi
log "loading $REL${PARAMS:+ params=$PARAMS}"
if [ -n "$PARAMS" ]; then
  "$LD" --params "$PARAMS" >>"$LOG" 2>&1
else
  "$LD" >>"$LOG" 2>&1
fi
rc=$?
if [ "$rc" != 0 ]; then
  log "FAILED via paradise-loader rc=$rc ($REL)"
  exit 1
fi
if grep -q '^paradise ' /proc/modules 2>/dev/null; then
  log "loaded via paradise-loader ($REL)"
else
  log "loader rc=0 but no 'paradise' in /proc/modules ($REL)"
fi
exit 0
