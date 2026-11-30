#!/usr/bin/env bash
# t49_live.sh —— T49 ToolTip 实机取证：collections 悬停 2s 后 DToolTip 的平台最终视觉
# （窗口圆角/阴影/底色由 dxcb 平台合成，探针 grab 拿不到）。
#
# 用法：bash tools/probe/t49_live.sh [outdir]
# 前提：无 collections/gallery 在跑（GUI 独占）。
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP="$ROOT/.reference/dtk6widget-examples-extract/usr/lib/x86_64-linux-gnu/dtk6/DWidget/examples/collections"
OUT="${1:-/tmp/probe/out49/live}"
mkdir -p "$OUT"
rm -f "$OUT"/page-*.png "$OUT"/tip*.png

pkill -x collections 2>/dev/null || true
sleep 0.3
(cd "$(dirname "$APP")" && setsid --fork ./collections >/tmp/dtk-collections-t49.log 2>&1)

win=""
for _ in $(seq 1 60); do
    win=$(wmctrl -l | awk '/Collections/ && $1 !~ /^0x0$/ {print $1; exit}')
    [ -n "$win" ] && break
    sleep 0.3
done
if [ -z "$win" ]; then echo "window not found"; exit 1; fi
wmctrl -i -a "$win" >/dev/null 2>&1
sleep 1.2
eval "$(xdotool getwindowgeometry --shell "$win")"
echo "win=$win ${WIDTH}x${HEIGHT} at $X,$Y"
# 提到最上层 + 鼠标先停到角落避免误 hover
wmctrl -i -r "$win" -b add,above >/dev/null 2>&1
xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.3

scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/page-before.png"

# 先切回浅色模式（collections 会记住上次主题；金标准是 light）：切换条「浅色模式」
xdotool mousemove $((X + 1008)) $((Y + 23)) click 1
sleep 0.8
xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.3
# 侧边栏第 7 项 ToolTip：行高 40、首行中心 70（oracle.sh 标定）→ y = 70 + 6*40 = 310
xdotool mousemove $((X + 82)) $((Y + 310)) click 1
sleep 0.8
xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.4
scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/page-tooltip.png"

# 按钮位置（golden 06-ToolTip.png 实测：两个 DPushButton 中心 (1004,128)/(1565,128)）
for spec in "1 1004 128" "2 1565 128"; do
    set -- $spec
    i=$1; bx=$2; by=$3
    xdotool mousemove $((X + bx)) $((Y + by)); sleep 3.2
    scrot -a "$X,$Y,$WIDTH,$HEIGHT" "$OUT/tip$i-window.png"
    scrot -a "$((X + bx - 12)),$((Y + by - 6)),420,110" "$OUT/tip$i-region.png"
    xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.8
done

pkill -x collections 2>/dev/null || true
echo "done -> $OUT"
