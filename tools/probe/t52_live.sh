#!/usr/bin/env bash
# t52_live.sh —— Drawer 页实机取证（T52）：默认/折叠/展开三态 × 亮暗。
#
# 用法：bash tools/probe/t52_live.sh [out_dir] [--dark]
# 输出：<out>/default.png / collapsed.png / expanded.png（窗口 1000×760）
# 说明：坐标来自 gallery 页固定布局（窗口内坐标）：
#   - switchline 开关中心 (953, 545)（卡片顶 526 + header 中部）
#   - arrow 标题 (600, 697)（卡片顶 682 + header 中部）
#   - 「展开」按钮 (266, 435)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GALLERY="$ROOT/target/debug/gallery"
OUT="${1:-$ROOT/.relay/work/T52/live}"
DARK=0
[ "${2:-}" = "--dark" ] && DARK=1
mkdir -p "$OUT"

pkill -x gallery 2>/dev/null || true
if [ "$DARK" = 1 ]; then
    setsid "$GALLERY" --page Drawer --dark >/tmp/t52-live.log 2>&1 &
else
    setsid "$GALLERY" --page Drawer >/tmp/t52-live.log 2>&1 &
fi
WIN=""
for _ in $(seq 1 40); do
    WIN=$(wmctrl -l | awk '/dtk-gpui gallery/{print $1; exit}')
    [ -n "$WIN" ] && break
    sleep 0.25
done
[ -n "$WIN" ] || { echo "找不到 gallery 窗口"; exit 1; }
timeout 5 xdotool windowactivate --sync "$WIN" || true
sleep 2

geom=$(xwininfo -id "$WIN" -stats | awk '
    /Absolute upper-left X/{x=$NF}
    /Absolute upper-left Y/{y=$NF}
    /Width:/{w=$NF}
    /Height:/{h=$NF}
    END{print x","y","w","h}')
OX=$(echo "$geom" | cut -d, -f1); OY=$(echo "$geom" | cut -d, -f2)

shot() {
    rm -f "$OUT/$1.png"
    scrot -a "$OX,$OY,1000,760" "$OUT/$1.png"
    echo "saved $OUT/$1.png"
}
click() {
    xdotool mousemove --sync $((OX + $1)) $((OY + $2)) click 1
    sleep 0.6
}
park() {
    # 指针移出窗口，避免 hover 态
    local g
    g=$(xdotool getdisplaygeometry)
    local sw sh
    sw=$(echo "$g" | awk '{print $1}')
    sh=$(echo "$g" | awk '{print $2}')
    xdotool mousemove --sync $((sw - 3)) $((sh - 3))
    sleep 0.4
}

park
shot default
# 折叠开关抽屉（点开关）→ 箭头抽屉上移 39px（顶 643），再点其标题
park
click 953 545
sleep 1.2   # 等 collapse 动画（400ms）结束、箭头抽屉回到 643
click 600 658
park
shot collapsed
# 展开自定义 header 抽屉（点「展开」按钮）
park
click 266 435
park
shot expanded
pkill -x gallery 2>/dev/null || true
