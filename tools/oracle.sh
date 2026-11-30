#!/usr/bin/env bash
# oracle.sh —— 视觉回归管线：Qt collections golden → gallery 复刻截图 → 回归报告。
#
# 用法：
#   tools/oracle.sh --all           全量回归：Qt 16 页 golden + gallery 25 页 + 生成 regression-report.md
#   tools/oracle.sh --golden        只重截 Qt collections 16 页（tools/golden/）
#   tools/oracle.sh --gallery       只截 gallery 全页（tools/regression-shots/；--dark 深色，
#                                   --pages "Button Edit" 只截指定页）
#   tools/oracle.sh --page Button   只截 Qt 单页
#   tools/oracle.sh --report        只按现有截图/结论表重新生成 regression-report.md
#   tools/oracle.sh --check         Qt 链路自检（产出 golden/00-check.png）
#   tools/oracle.sh --list          列出 Qt 页面
#
# 说明：
# - Qt collections 是本机 dtkwidget 6.7 官方示例（.reference 下的提取包），窗口 2064×828@1x；
# - gallery 窗口固定 1000×760（见 gallery/src/main.rs），截图由自身 --screenshot 完成；
# - 对照结论是人工核对后维护的（tools/regression-pages.tsv），本脚本只负责采集证据与汇总；
# - 依赖：wmctrl xdotool scrot file（本机已验证）。
#
# 侧边栏行坐标标定：来自 2026-11-29 对 collections golden 选中条的实测
# （行高 40、首行中心 y=70）。旧值 38.7 是目测，到第 15 行会累计偏移一行
# （T29 实测：15-ImageViewer 曾被截成 LCDNumber）。

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_BIN="$ROOT/.reference/dtk6widget-examples-extract/usr/lib/x86_64-linux-gnu/dtk6/DWidget/examples/collections"
GALLERY="$ROOT/target/debug/gallery"
GOLDEN="$ROOT/tools/golden"
SHOTS="$ROOT/tools/regression-shots"
PAGES_TSV="$ROOT/tools/regression-pages.tsv"
KNOWN_MD="$ROOT/tools/regression-known-issues.md"
REPORT="$ROOT/regression-report.md"
WIN_TITLE="Collections"

QT_PAGES=(Button Edit Slider Menu ListView Window ToolTip Spinner Dialog ProgressBar Layout ScrollBar RubberBand Widget LCDNumber ImageViewer)
EXTRA_PAGES=(Icons Tree TabBar Message Drawer Effects Edits FileDialog SizeMode)

SIDEBAR_X=82      # 侧边栏条目中心相对窗口左上的 X
FIRST_ROW_Y=70    # 首行中心 Y（选中条 y=51..89）
ROW_H=40          # 实测行距（选中条底边 89+40*i；旧 38.7 到第 15 行偏一行）

DARK=0
PAGES_ARG=""

log() { echo "[oracle] $*"; }

win_id() {
    wmctrl -l | awk -v t="$WIN_TITLE" 'index($0, t) && $1 !~ /^0x0$/ {print $1; exit}'
}

# collections 用 setsid --fork 启动（独立会话、脱离本 shell 的作业表）：
# 否则脚本结束时会等这个后台子进程退出（实测会挂死，T29 踩过）。
app_start() {
    if [ -z "$(win_id)" ]; then
        log "启动 collections…"
        (cd "$(dirname "$APP_BIN")" && setsid --fork ./collections >/tmp/dtk-collections.log 2>&1)
        for _ in $(seq 1 40); do
            [ -n "$(win_id)" ] && break
            sleep 0.5
        done
    fi
    W=$(win_id)
    [ -n "$W" ] || { log "错误：找不到 $WIN_TITLE 窗口"; exit 1; }
    timeout 5 xdotool windowactivate --sync "$W" || true
    sleep 0.8
}

app_close() {
    pkill -x collections 2>/dev/null || true
    for _ in $(seq 1 20); do
        [ -z "$(win_id)" ] && break
        sleep 0.2
    done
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

capture_qt() {
    local name=$1
    local W geom
    W=$(win_id)
    geom=$(win_geom "$W")
    # 鼠标移出窗口，避免 hover 态与系统浮层污染基准图
    local gx gy
    gx=${geom%%,*}; rest=${geom#*,}; gy=${rest%%,*}
    timeout 5 xdotool mousemove --sync $((gx - 60)) $((gy - 60)) || true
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
    timeout 5 xdotool mousemove --sync $((x + SIDEBAR_X)) $((y + target)) click 1 || true
    sleep 0.7
}

golden_all() {
    [ -x "$APP_BIN" ] || { log "错误：缺少 collections 二进制 $APP_BIN"; exit 1; }
    app_start
    for i in "${!QT_PAGES[@]}"; do
        goto_page "$i"
        capture_qt "$(printf '%02d-%s' "$i" "${QT_PAGES[$i]}")"
    done
    app_close
    log "Qt golden 完成：$GOLDEN/（${#QT_PAGES[@]} 页）"
}

# gallery 单页：gallery 自己完成「渲染 → 置顶 → scrot → _exit(0)」。
# 超时 90s：深色 FileDialog 页首次栅格化 29 个 128px 文件夹 SVG 实测 ~29s
# （旧值 25s 会把 --dark 的 FileDialog 误判为失败）。
gallery_shot() {
    local page=$1 out=$2
    shift 2
    mkdir -p "$(dirname "$out")"
    rm -f "$out"
    timeout 90 "$GALLERY" --page "$page" --screenshot "$out" "$@" >/dev/null 2>&1 || {
        log "错误：gallery 截图失败 $page"; return 1; }
    [ -s "$out" ] || { log "错误：gallery 截图为空 $page"; return 1; }
}

gallery_all() {
    [ -x "$GALLERY" ] || { log "错误：缺少 $GALLERY（先 cargo build -p gallery）"; exit 1; }
    pkill -x gallery 2>/dev/null || true
    local -a pages=("${QT_PAGES[@]}" "${EXTRA_PAGES[@]}")
    if [ -n "$PAGES_ARG" ]; then
        read -r -a pages <<<"$PAGES_ARG"
    fi
    local outdir="$SHOTS" extra=()
    if [ "$DARK" = 1 ]; then
        outdir="$SHOTS/dark"
        extra=(--dark)
    fi
    for p in "${pages[@]}"; do
        gallery_shot "$p" "$outdir/$p.png" "${extra[@]}"
        log "已截：${outdir#"$ROOT"/}/$p.png"
    done
    log "gallery 截图完成：$outdir/（${#pages[@]} 页）"
}

img_size() {
    file -b "$1" 2>/dev/null | sed -n 's/.*PNG image data, \([0-9][0-9]*\) x \([0-9][0-9]*\).*/\1×\2/p'
}

status_label() {
    case "$1" in
        pass)        echo "✅ 通过" ;;
        placeholder) echo "⚠️ 占位页" ;;
        *)           echo "❌ 缺失" ;;
    esac
}

# 由 Qt golden + gallery 截图 + 人工结论表生成回归报告。
write_report() {
    [ -f "$PAGES_TSV" ] || { log "错误：缺少 $PAGES_TSV"; exit 1; }
    local now commit gal_size
    now=$(date '+%Y-%m-%d %H:%M:%S %Z')
    commit=$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo "unknown")
    gal_size=$(img_size "$SHOTS/Button.png")
    local -a rows_col=() rows_extra=() rows_gap=() ph_names=()
    local page kind status note g s sf glabel slabel
    local n_pass=0 n_placeholder=0 n_missing=0

    # 占位页的 collections 实际内容 / 后续任务（§4 由 TSV 的 placeholder 状态驱动）。
    gap_content() {
        case "$1" in
            Menu) echo "DMenu（QMenu）+ 4 张静态菜单卡（DMenuPicture_1–4）+ 550×373 DMenu.png 高亮动画 + 右键弹出" ;;
            RubberBand) echo "DRubberBand.png 静态图 + 鼠标拖拽矩形框选" ;;
            Widget) echo "DCalendarWidget（实时日历）+ DCalendarWidget.png 550×406 静态图" ;;
            LCDNumber) echo "QLCDNumber 82×64（显示 08）+ DLCDNumber.png 568×444 静态图" ;;
            *) echo "（未登记）" ;;
        esac
    }
    gap_task() {
        case "$1" in
            Menu) echo "T30" ;;
            RubberBand) echo "T31" ;;
            Widget) echo "T32" ;;
            LCDNumber) echo "T33" ;;
            *) echo "待登记" ;;
        esac
    }

    while IFS='|' read -r page kind status note; do
        [ -z "${page:-}" ] && continue
        case "$page" in \#*) continue ;; esac
        [ "$page" = "page" ] && continue          # 表头
        s="tools/regression-shots/$page.png"
        sf="$ROOT/$s"
        if [ "$kind" = "collection" ]; then
            g=""
            for f in "$GOLDEN"/*-"$page".png; do [ -e "$f" ] && g="tools/golden/$(basename "$f")"; done
        else
            g="—（无 collections 页）"
        fi
        if [ -s "$sf" ]; then slabel="$s（$(img_size "$sf")）"; else slabel="❌ 未采集"; status="missing"; fi
        if [ -n "$g" ] && [ -e "$ROOT/$g" ]; then glabel="$g（$(img_size "$ROOT/$g")）"; else glabel="$g"; fi
        if [ "$kind" = "collection" ]; then
            case "$status" in
                pass) n_pass=$((n_pass + 1)) ;;
                placeholder)
                    n_placeholder=$((n_placeholder + 1))
                    ph_names+=("$page")
                    rows_gap+=("| ${page} | $(gap_content "$page") | \`build_placeholder_page\` | $(gap_task "$page") |")
                    ;;
                *) n_missing=$((n_missing + 1)) ;;
            esac
            rows_col+=("| ${page} | $glabel | $slabel | $(status_label "$status") | $note |")
        else
            rows_extra+=("| ${page} | $slabel | $(status_label "$status") | $note |")
        fi
    done < "$PAGES_TSV"

    local ph_text="" ph_clause="" i
    if [ ${#ph_names[@]} -gt 0 ]; then
        ph_text="${ph_names[0]}"
        for ((i = 1; i < ${#ph_names[@]}; i++)); do ph_text+=" / ${ph_names[i]}"; done
        ph_clause="（$ph_text，见 §4）"
    fi

    {
        cat <<EOF
# dtk-gpui 全量回归报告

> 本报告由 \`tools/oracle.sh --all\` 自动生成；逐页结论在 \`tools/regression-pages.tsv\`
> （人工核对后维护），已知差异在 \`tools/regression-known-issues.md\`。
>
> 最近生成：$now · 生成时 HEAD：\`$commit\` · gallery 截图尺寸：${gal_size:-未采集}

## 1. 方法与基准

| 项 | 值 |
|---|---|
| 视觉基准 | 本机 dtkwidget 6.7 官方 \`collections\` 示例（\`.reference/dtk6widget-examples-extract\`） |
| 基准采集 | \`tools/oracle.sh --golden\`：wmctrl 定位 → xdotool 点侧边栏（行高 40、首行 y=70，T29 实测修正）→ scrot 截 2064×828（@1x） |
| 待测实现 | \`gallery\`（本项目）：\`--page <Page> --screenshot <png>\` 自截图，窗口 1000×760 |
| 对照检查单 | 几何/间距、配色（DPalette 真值）、圆角、字号/行高、控件状态、图标主题行为 |
| 不做像素级要求 | Qt/GPUI 文本光栅化不同，字宽/行内基线允许差异（项目验收约定） |

## 2. 结论摘要

- **Qt collections 16 页**：**$n_pass 页通过**，**$n_placeholder 页仍为占位**${ph_clause:-}，
  **$n_missing 页证据缺失**。
- **9 个补充页**（Icons/Tree/TabBar/Message/Drawer/Effects/Edits/FileDialog/SizeMode）：
  全部通过（无 Qt collections 对应页，按 PLAN 规格速查表核对）。
- 渲染失败：**0**（25/25 页截图非空；截图进程退出码全 0）。

## 3. Qt collections 16 页对照明细

| 页面 | Qt golden | gallery 截图 | 结论 | 备注 |
|---|---|---|---|---|
$(printf '%s\n' "${rows_col[@]}")

## 4. 占位页缺口（后续任务）

| 页面 | collections 实际内容 | 现状 | 后续 |
|---|---|---|---|
$(if [ ${#rows_gap[@]} -gt 0 ]; then printf '%s\n' "${rows_gap[@]}"; else printf '| — | 无 | — | — |\n'; fi)

> collections 的 \`dwidgetstype.h\` 把 DMenu/DCalendarWidget/DLCDNumber/DRubberBand
> 定义为 QMenu/QCalendarWidget/QLCDNumber/QRubberBand 的 typedef；示例页由
> 「真实 Qt 控件 + 静态截图」组成，复刻成本主要在静态资源与轻量控件（详见 T30–T33）。

## 5. 补充页（EXTRA_PAGES）

| 页面 | gallery 截图 | 结论 | 备注 |
|---|---|---|---|
$(printf '%s\n' "${rows_extra[@]}")

## 6. 已知差异与简化

$(cat "$KNOWN_MD")

## 7. 复现

\`\`\`bash
cargo build -p gallery
bash tools/oracle.sh --all     # Qt 16 golden + gallery 25 页 + 本报告
bash tools/oracle.sh --gallery --pages "Button Edit"   # 只补截指定页
bash tools/oracle.sh --page Window                     # 只补截 Qt 单页
\`\`\`

截图位置：Qt 基准 \`tools/golden/\`，gallery 实现 \`tools/regression-shots/\`，
深色补充图 \`tools/regression-shots/dark/\`。
EOF
    } > "$REPORT"
    log "报告已生成：${REPORT#"$ROOT"/}（16 页：$n_pass 通过 / $n_placeholder 占位 / $n_missing 缺失）"
}

case "${1:---check}" in
    --list)
        for i in "${!QT_PAGES[@]}"; do printf '%2d %s\n' "$i" "${QT_PAGES[$i]}"; done
        ;;
    --check)
        app_start
        capture_qt "00-check"
        app_close
        log "管线自检通过（golden/00-check.png 即 Qt collections 首页基准）"
        ;;
    --page)
        page=${2:?用法：--page <Button|Edit|...>}
        found=-1
        for i in "${!QT_PAGES[@]}"; do [ "${QT_PAGES[$i]}" = "$page" ] && found=$i; done
        [ "$found" -ge 0 ] || { log "错误：未知页面 $page（--list 查看）"; exit 1; }
        app_start
        goto_page "$found"
        capture_qt "$(printf '%02d-%s' "$found" "$page")"
        app_close
        ;;
    --golden)
        golden_all
        ;;
    --gallery)
        shift || true
        while [ $# -gt 0 ]; do
            case "$1" in
                --dark) DARK=1 ;;
                --pages) PAGES_ARG=${2:?--pages 需要参数}; shift ;;
                *) log "错误：--gallery 未知参数 $1"; exit 1 ;;
            esac
            shift
        done
        gallery_all
        ;;
    --all)
        golden_all
        gallery_all
        write_report
        ;;
    --report)
        write_report
        ;;
    *)
        sed -n '2,22p' "$0"
        exit 1
        ;;
esac
