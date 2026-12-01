#!/usr/bin/env bash
set -euo pipefail
secs=${1:-5}
read -r _ u n s i w x y z _ < /proc/stat; a=$((u+n+s+x+y+z)); b=$((i+w))
sleep "$secs"
read -r _ u n s i w x y z _ < /proc/stat; c=$((u+n+s+x+y+z)); d=$((i+w))
busy=$(awk -v a=$((c-a)) -v b=$((d-b)) 'BEGIN{printf "%.0f", 100*a/(a+b)}')
echo "loadavg=$(cut -d' ' -f1-3 /proc/loadavg | tr ' ' ,) cpu_busy_pct=$busy swap_used_mib=$(awk '/SwapTotal/{t=$2}/SwapFree/{f=$2}END{print int((t-f)/1024)}' /proc/meminfo) cargo_running=$(pgrep -c -x rustc || true)"
