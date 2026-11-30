#!/usr/bin/env bash
# t47_live.sh —— T47 ImageViewer 交互态取证（GUI 独占）：滚轮 1.2^ 锚点、
# 旋转后 fit、裁剪流程。与 tools/probe/t47_imageviewer 的 grab 逐像素对照。
#
# 用法：bash tools/probe/t47_live.sh [outdir]
# 前提：无其他 gallery/collections 在跑（GUI 独占）。输出 PNG 到 outdir（默认
# /tmp/probe/out47/live）。
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GALLERY="$ROOT/target/debug/gallery"
OUT="${1:-/tmp/probe/out47/live}"
mkdir -p "$OUT"
LOG="$OUT/gallery.log"

"$GALLERY" --page ImageViewer >"$LOG" 2>&1 &
pid=$!
win=""
for _ in $(seq 1 40); do
    win=$(wmctrl -l | awk '/dtk-gpui gallery/ && $1 !~ /^0x0$/ {print $1; exit}')
    [ -n "$win" ] && break
    sleep 0.25
done
if [ -z "$win" ]; then
    echo "window not found"; kill "$pid" 2>/dev/null; exit 1
fi
wmctrl -i -a "$win" >/dev/null 2>&1
sleep 0.8
eval "$(xdotool getwindowgeometry --shell "$win")"
echo "win=$win client=${WIDTH}x${HEIGHT} at $X,$Y"
# 客户区 (0,0) = 页面左上；ImageViewer 视口在页面 (345,136)（T47 截图实测）
VX=$((X + 345)); VY=$((Y + 136))

park() { xdotool mousemove $((X + 700)) $((Y + 650)); sleep 0.2; }

# 0) 基线：鼠标离开内容区，整窗 scrot（应与 --screenshot 同帧）
park
sleep 0.3
scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/live-base.png"

# 1) 滚轮：锚点 viewport(400,120)，两格（240 角度）→ 1.2^1
xdotool mousemove $((VX + 400)) $((VY + 120))
sleep 0.15
xdotool click --repeat 2 --delay 150 4
sleep 0.6
scrot -a "$VX,$VY,550,350" "$OUT/live-wheel240.png"

# 2) 旋转 90°：先「适应窗口」复位（按钮 1），再「顺时针旋转」（按钮 3）
xdotool mousemove $((X + 270)) $((Y + 154)) click 1
sleep 0.4
xdotool mousemove $((X + 270)) $((Y + 258)) click 1
sleep 0.6
scrot -a "$VX,$VY,550,350" "$OUT/live-rot90.png"
# 再转一次 → 180°
xdotool mousemove $((X + 270)) $((Y + 258)) click 1
sleep 0.6
scrot -a "$VX,$VY,550,350" "$OUT/live-rot180.png"

# 3) 裁剪流程：复位 → 开始裁剪（按钮 5）→ 在视口内拖框 → 结束裁剪（按钮 6）
xdotool mousemove $((X + 270)) $((Y + 154)) click 1
sleep 0.3
xdotool mousemove $((X + 270)) $((Y + 362)) click 1
sleep 0.3
xdotool mousemove $((VX + 420)) $((VY + 90)) mousedown 1
for i in 1 2 3 4 5; do
    xdotool mousemove $((VX + 420 - i * 20)) $((VY + 90 + i * 20)); sleep 0.06
done
xdotool mouseup 1
sleep 0.3
scrot -a "$VX,$VY,550,350" "$OUT/live-crop-drag.png"
xdotool mousemove $((X + 270)) $((Y + 414)) click 1
sleep 0.6
scrot -a "$VX,$VY,550,350" "$OUT/live-crop-applied.png"

# 4) 复位
xdotool mousemove $((X + 270)) $((Y + 466)) click 1
sleep 0.5
scrot -a "$VX,$VY,550,350" "$OUT/live-reset.png"

park
kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null
if grep -qE "panicked at|thread '.+' panicked" "$LOG"; then
    echo "PANIC in log"; exit 1
fi
echo "ok -> $OUT"
