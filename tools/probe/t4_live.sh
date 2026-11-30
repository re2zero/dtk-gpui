#!/usr/bin/env bash
# t4_live.sh —— T4 DSearchEdit 实机取证：空闲 / 聚焦 / 输入 / 清除四态。
#
# 用法：bash tools/probe/t4_live.sh [outdir]
# 前提：无 gallery 在跑（GUI 独占）。坐标来自 gallery --page Edit 截图实测：
# 搜索框客户区 (217,270) 320×36；清除钮 26×22 @右距 3（点中心 303,17）。
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT="${1:-/tmp/probe/out65/live}"
mkdir -p "$OUT"; rm -f "$OUT"/edit-*.png
pkill -x gallery 2>/dev/null || true
sleep 0.3
RUST_BACKTRACE=1 "$ROOT/target/debug/gallery" --page Edit >/tmp/t4-gallery.log 2>&1 &
pid=$!
win=""
for _ in $(seq 1 40); do
    win=$(wmctrl -l | awk '/dtk-gpui gallery/ && $1 !~ /^0x0$/ {print $1; exit}')
    [ -n "$win" ] && break
    sleep 0.3
done
[ -n "$win" ] || { echo "window not found"; kill $pid; exit 1; }
xdotool windowactivate --sync "$win" >/dev/null 2>&1
sleep 0.6
eval "$(xdotool getwindowgeometry --shell "$win")"
echo "win=$win ${WIDTH}x${HEIGHT} at $X,$Y"
xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.3
scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/edit-idle.png"

# 聚焦（空文本）：动画终点 = action 图标 x=3 + 占位文本 x=30。
xdotool mousemove $((X + 217 + 160)) $((Y + 270 + 18)) click 1
sleep 0.06
scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/edit-focus-mid.png"
sleep 0.5
scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/edit-focus.png"

# 输入文本：清除钮出现（302..305 墨迹）。
xdotool type --delay 30 "abc"
sleep 0.4
scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/edit-text.png"

# 点击清除钮 = _q_clearFocus：清文本 + 退出编辑态 → 空闲居中。
xdotool mousemove $((X + 217 + 303)) $((Y + 270 + 17)) click 1
sleep 0.5
xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.2
scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/edit-cleared.png"

pkill -x gallery 2>/dev/null || true
wait $pid 2>/dev/null
echo "done -> $OUT"
