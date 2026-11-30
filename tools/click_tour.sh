#!/usr/bin/env bash
# click_tour.sh —— gallery 交互点击巡检（T36）：逐页点击全部可交互控件，捕获 panic。
#
# 用法：
#   bash tools/click_tour.sh --all          # 全 25 页巡检（GUI 独占，~10 分钟）
#   bash tools/click_tour.sh --page Button  # 单页
#
# 机制：每页启动 gallery（RUST_BACKTRACE=1），激活窗口后在客户区内按网格
# 点击（含双击/右键/滚轮），巡检中进程死亡或日志出现 panic/信号即判崩溃；
# 无 panic 的提前退出（如点击演示关闭钮）记 close-early 警告不算崩溃。
# 日志：/tmp/click_tour/<Page>.log（含 RUST_BACKTRACE 完整栈）。
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GALLERY="$ROOT/target/debug/gallery"
LOGDIR=/tmp/click_tour
PAGES=(Button Edit Slider Menu ListView Window ToolTip Spinner Dialog ProgressBar
       Layout ScrollBar RubberBand Widget LCDNumber ImageViewer
       Icons Tree TabBar Message Drawer Effects Edits FileDialog SizeMode)

MODE=all
PAGE=""
case "${1:-}" in
    --all) ;;
    --page) PAGE="${2:?用法: click_tour.sh --page <Page>}"; MODE=page ;;
    *) echo "用法: $0 --all | --page <Page>" >&2; exit 2 ;;
esac

mkdir -p "$LOGDIR"
rm -f "$LOGDIR"/*.log "$LOGDIR"/summary.txt 2>/dev/null || true

gallery_win() {
    wmctrl -l | awk '/dtk-gpui gallery/ && $1 !~ /^0x0$/ {print $1; exit}'
}

# 网格巡检一页：返回 "ok | panic | close-early"
tour_page() {
    local page="$1"
    local log="$LOGDIR/${page}.log"
    : >"$log"
    RUST_BACKTRACE=full "$GALLERY" --page "$page" >"$log" 2>&1 &
    local pid=$!
    local win=""
    for _ in $(seq 1 20); do
        win=$(gallery_win)
        [ -n "$win" ] && break
        sleep 0.5
    done
    if [ -z "$win" ]; then
        echo "panic: 窗口未出现（启动即崩）" >>"$log"
        wait "$pid" 2>/dev/null
        echo "panic"
        return
    fi
    wmctrl -i -a "$win" >/dev/null 2>&1
    sleep 0.5
    local win_dec=$((win))  # wmctrl 给 0x.. 十六进制，xdotool 给十进制

    # 激活窗口必须是 gallery，否则本页点击全部丢弃（避免点进其他应用）
    local active
    active=$(xdotool getactivewindow 2>/dev/null || echo 0)
    if [ "$active" != "$win_dec" ]; then
        xdotool windowactivate --sync "$win" >/dev/null 2>&1
        sleep 0.5
        active=$(xdotool getactivewindow 2>/dev/null || echo 0)
        if [ "$active" != "$win_dec" ]; then
            echo "skip: 无法前置 gallery（活动窗口 0x$(printf %x "$active")），本页跳过" >>"$log"
            kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
            echo "skip"
            return
        fi
    fi

    # 客户区几何（xdotool 给的是客户端窗口）
    eval "$(xdotool getwindowgeometry --shell "$win")"
    local x0=$((X + 12)) y0=$((Y + 12)) x1=$((X + WIDTH - 12)) y1=$((Y + HEIGHT - 12))

    # 网格点击：步长 80×60，覆盖侧边栏 + 内容区
    local x y
    for ((y = y0; y <= y1; y += 60)); do
        for ((x = x0; x <= x1; x += 80)); do
            kill -0 "$pid" 2>/dev/null || break 2
            xdotool mousemove "$x" "$y" click 1
            sleep 0.10
        done
    done
    # 双击（列表项/标签/日历选中）+ 右键（菜单）+ 滚轮
    if kill -0 "$pid" 2>/dev/null; then
        local cx=$(((x0 + x1) / 2)) cy=$(((y0 + y1) / 2))
        xdotool mousemove "$cx" "$cy" click --repeat 2 1; sleep 0.2
        xdotool mousemove "$cx" "$cy" click 3; sleep 0.2
        xdotool key Escape 2>/dev/null
        for _ in 1 2 3 4 5; do xdotool click 5; sleep 0.08; done   # 下滚
        for _ in 1 2 3 4 5; do xdotool click 4; sleep 0.08; done   # 上滚
    fi
    # 拖拽手势（Slider 柄/TabBar 标签/ScrollBar 手柄/RubberBand 框选/ImageViewer）：
    # 横向 + 纵向各一段，10 步渐进移动（模拟真实拖动，非瞬移）
    if kill -0 "$pid" 2>/dev/null; then
        local cx=$(((x0 + x1) / 2)) cy=$(((y0 + y1) / 2))
        xdotool mousemove "$((x0 + 40))" "$cy" mousedown 1
        local i
        for i in 1 2 3 4 5 6 7 8 9 10; do
            xdotool mousemove "$((x0 + 40 + i * 25))" "$((cy + i * 3))"; sleep 0.05
        done
        xdotool mouseup 1; sleep 0.2
        xdotool mousemove "$cx" "$((y0 + 40))" mousedown 1
        for i in 1 2 3 4 5 6 7 8 9 10; do
            xdotool mousemove "$((cx + i * 3))" "$((y0 + 40 + i * 20))"; sleep 0.05
        done
        xdotool mouseup 1; sleep 0.2
    fi
    # 键盘输入（LineEdit/SpinBox/CrumbEdit/KeySequenceEdit 的按键处理路径）
    if kill -0 "$pid" 2>/dev/null; then
        local cx=$(((x0 + x1) / 2)) cy=$(((y0 + y1) / 2))
        xdotool mousemove "$cx" "$cy" click 1; sleep 0.2
        xdotool type --delay 40 "ab1"; sleep 0.2
        xdotool key Return; sleep 0.15
        xdotool key Escape; sleep 0.15
        xdotool key ctrl+a; xdotool key Delete
    fi
    sleep 0.6

    local result
    if ! kill -0 "$pid" 2>/dev/null; then
        wait "$pid" 2>/dev/null; local rc=$?
        if grep -qE "panicked at|thread '.+' panicked|SIGSEGV|SIGABRT|SIGILL" "$log"; then
            result="panic"
        else
            echo "close-early: 进程在巡检中退出（rc=$rc，日志无 panic）" >>"$log"
            result="close-early"
        fi
    elif grep -qE "panicked at|thread '.+' panicked" "$log"; then
        kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
        result="panic"
    else
        kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
        result="ok"
    fi
    echo "$result"
}

# ---- 主流程 ----
if [ "$MODE" = page ]; then
    PAGES=("$PAGE")
fi

fails=0
warns=0
skips=0
: >"$LOGDIR/summary.txt"
for p in "${PAGES[@]}"; do
    r=$(tour_page "$p")
    echo "$p: $r" | tee -a "$LOGDIR/summary.txt"
    case "$r" in
        panic)
            fails=$((fails + 1))
            echo "--- $p panic 摘录 ---" >>"$LOGDIR/summary.txt"
            grep -E "panicked at|thread '.+' panicked" -A 3 "$LOGDIR/$p.log" | head -12 >>"$LOGDIR/summary.txt"
            ;;
        close-early) warns=$((warns + 1)) ;;
        skip) skips=$((skips + 1)) ;;
    esac
done
pkill -x gallery 2>/dev/null

echo "=== click_tour 汇总：崩溃 $fails / 提前退出 $warns / 跳过 $skips / 共 ${#PAGES[@]} 页 ==="
grep -qE "panicked at|thread '.+' panicked|SIGSEGV|SIGABRT" "$LOGDIR"/*.log && fails=$((fails + 1))
if [ "$fails" -gt 0 ]; then
    echo "发现崩溃，详见 $LOGDIR/summary.txt" >&2
    exit 1
fi
echo "PASS（无 panic）"
