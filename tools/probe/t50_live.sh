#!/usr/bin/env bash
# t50_live.sh —— T50 Dialog 页实机取证：运行 gallery（非截图模式），滚动到不同位置
# 抓取完整卡片（About/License 在页面下方，--screenshot 只截首屏）。
#
# 用法：bash tools/probe/t50_live.sh [outdir] [--dark]
# 输出：page-0.png / page-1.png / page-2.png（整窗 1000×760）
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GAL="$ROOT/target/debug/gallery"
OUT="${1:-/tmp/probe/out50/live}"
DARK=0
for a in "$@"; do [ "$a" = "--dark" ] && DARK=1; done
mkdir -p "$OUT"
rm -f "$OUT"/page-*.png

pkill -x gallery 2>/dev/null || true
sleep 0.4
extra=()
[ "$DARK" = 1 ] && extra=(--dark)
setsid --fork "$GAL" --page Dialog "${extra[@]}" >/tmp/dtk-gallery-t50.log 2>&1

win=""
for _ in $(seq 1 80); do
    win=$(wmctrl -l | awk '/dtk-gpui gallery/ && $1 !~ /^0x0$/ {print $1; exit}')
    [ -n "$win" ] && break
    sleep 0.3
done
if [ -z "$win" ]; then echo "window not found"; exit 1; fi
wmctrl -i -a "$win" >/dev/null 2>&1
sleep 1.2
eval "$(xdotool getwindowgeometry --shell "$win")"
echo "win=$win ${WIDTH}x${HEIGHT} at $X,$Y"
wmctrl -i -r "$win" -b add,above >/dev/null 2>&1
xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.3

shot() { scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/page-$1.png"; }
shot 0

# 内容区滚动（指针放在内容区中央；5 = wheel down）
scroll() {
    xdotool mousemove --sync $((X + 210)) $((Y + 600)); sleep 0.2
    for _ in $(seq 1 "$1"); do xdotool click 5; sleep 0.05; done
    sleep 0.6
    xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.3
}
scroll 8
shot 1
scroll 8
shot 2
scroll 8
shot 3

pkill -x gallery 2>/dev/null || true
echo "done -> $OUT"
