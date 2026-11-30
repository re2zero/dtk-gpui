#!/usr/bin/env bash
# oracle.sh —— Qt collections 示例截图管线（1:1 复刻的视觉基准）。
#
# 用法：
#   tools/oracle.sh --check        # 启动→截首页→关闭，验证整条链路（产出 golden/01-Button.png）
#   tools/oracle.sh --all          # 遍历 16 页逐页截图 golden/<NN>-<Page>.png
#   tools/oracle.sh --page Button  # 截单页
#   tools/oracle.sh --list         # 列出页面
#
# 依赖：wmctrl xdotool scrot（本机已验证可用）。
# 侧边栏行坐标标定：来自 2026-11-28 对 collections 窗口的实测截图
# （.reference/dtk-collections.png）：行高约 38.7px，首行中心 (82, 69)。
# 若 DTK 版本更新导致偏移，调整 SIDEBAR_X / FIRST_ROW_Y / ROW_H。

set -euo pipefail

APP_BIN="$HOME/deeprs/dtk-gpui/.reference/dtk6widget-examples-extract/usr/lib/x86_64-linux-gnu/dtk6/DWidget/examples/collections"
GOLDEN="$HOME/deeprs/dtk-gpui/tools/golden"
WIN_TITLE="Collections"

PAGES=(Button Edit Slider Menu ListView Window ToolTip Spinner Dialog ProgressBar Layout ScrollBar RubberBand Widget LCDNumber ImageViewer)

SIDEBAR_X=82      # 侧边栏条目中心相对窗口左上的 X
FIRST_ROW_Y=69    # 首行中心 Y
ROW_H=38.7        # 行距

log() { echo "[oracle] $*"; }

win_id() {
    wmctrl -l | awk -v t="$WIN_TITLE" 'index($0, t) && $1 !~ /^0x0$/ {print $1; exit}'
}

app_start() {
    if [ -z "$(win_id)" ]; then
        log "启动 collections…"
        (cd "$(dirname "$APP_BIN")" && nohup ./collections >/tmp/dtk-collections.log 2>&1 &)
        for _ in $(seq 1 40); do
            [ -n "$(win_id)" ] && break
            sleep 0.5
        done
    fi
    W=$(win_id)
    [ -n "$W" ] || { log "错误：找不到 $WIN_TITLE 窗口"; exit 1; }
    xdotool windowactivate --sync "$W" || true
    sleep 0.8
}

app_close() {
    local W
    W=$(win_id) || true
    if [ -n "${W:-}" ]; then
        wmctrl -c "$W" || true
        sleep 1
    fi
    pkill -f "examples/collections" 2>/dev/null || true
}

win_geom() {
    # 输出 "X,Y,W,H"（xwininfo 绝对坐标，与 scrot -a 配对；已验证）
    local W=$1
    xwininfo -id "$W" -stats | awk '
        /Absolute upper-left X/ {x=$4}
        /Absolute upper-left Y/ {y=$4}
        /^  Width:/             {w=$2}
        /^  Height:/            {h=$2}
        END {printf "%d,%d,%d,%d", x, y, w, h}'
}

capture() {
    local name=$1
    local W geom
    W=$(win_id)
    geom=$(win_geom "$W")
    # 鼠标移出窗口，避免 hover 态与系统浮层污染基准图
    local gx gy
    gx=${geom%%,*}; rest=${geom#*,}; gy=${rest%%,*}
    xdotool mousemove --sync $((gx - 60)) $((gy - 60)) || true
    sleep 0.3
    mkdir -p "$GOLDEN"
    rm -f "$GOLDEN/$name.png" "$GOLDEN/$name"_000.png
    scrot -a "$geom" "$GOLDEN/$name.png"
    [ -s "$GOLDEN/$name.png" ] || { log "错误：截图为空 $name"; exit 1; }
    log "已截：golden/$name.png"
}

goto_page() {
    local idx=$1 W geom x y
    W=$(win_id)
    geom=$(win_geom "$W")
    x=${geom%%,*}; rest=${geom#*,}; y=${rest%%,*}
    local target
    target=$(awk -v fy="$FIRST_ROW_Y" -v rh="$ROW_H" -v i="$idx" 'BEGIN{printf "%d", fy + i * rh}')
    xdotool mousemove --sync $((x + SIDEBAR_X)) $((y + target)) click 1
    sleep 0.7
}

case "${1:---check}" in
    --list)
        printf '%2d %s\n' $(seq 0 $((${#PAGES[@]} - 1))) "$(true)" >/dev/null
        for i in "${!PAGES[@]}"; do printf '%2d %s\n' "$i" "${PAGES[$i]}"; done
        ;;
    --check)
        app_start
        capture "00-check"
        app_close
        log "管线自检通过（golden/00-check.png 即 Qt collections 首页基准）"
        ;;
    --page)
        page=${2:?用法：--page <Button|Edit|...>}
        found=-1
        for i in "${!PAGES[@]}"; do [ "${PAGES[$i]}" = "$page" ] && found=$i; done
        [ "$found" -ge 0 ] || { log "错误：未知页面 $page（--list 查看）"; exit 1; }
        app_start
        goto_page "$found"
        capture "$(printf '%02d-%s' "$found" "$page")"
        app_close
        ;;
    --all)
        app_start
        for i in "${!PAGES[@]}"; do
            goto_page "$i"
            capture "$(printf '%02d-%s' "$i" "${PAGES[$i]}")"
        done
        app_close
        log "全量基准完成：$GOLDEN/（${#PAGES[@]} 页）"
        ;;
    *)
        sed -n '2,12p' "$0"
        exit 1
        ;;
esac
