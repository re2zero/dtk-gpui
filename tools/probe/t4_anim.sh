#!/usr/bin/env bash
# t4_anim.sh —— 录 DSearchEdit 聚焦动画（60fps x11grab），拆帧供逐帧测量。
#
# 用法：bash tools/probe/t4_anim.sh [outdir]
# 输出：<outdir>/fNNN.png（约 1.2s）。测量脚本示例：
#   python3 - <<'PY'
#   from PIL import Image
#   import numpy as np, glob
#   for f in sorted(glob.glob('/tmp/probe/out65/anim/f*.png')):
#       a=np.asarray(Image.open(f).convert('RGB')).astype(int)
#       ink=(a[274:306,217:537].max(axis=2)<200)
#       cols=np.where(ink.any(axis=0))[0]
#       print(f, cols.min() if len(cols) else None)
#   PY
# 已实测：图标组 x 127→103→80→62→47→36→…→10（OutCubic 200ms），
# 末段交叉淡入 x=3 action 图标与 x=30 占位文本。
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT="${1:-/tmp/probe/out65/anim}"
mkdir -p "$OUT"; rm -f "$OUT"/*.png "$OUT/raw.mkv"
pkill -x gallery 2>/dev/null || true
sleep 0.3
"$ROOT/target/debug/gallery" --page Edit >/tmp/t4-gallery-anim.log 2>&1 &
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
xdotool mousemove $((X + 5)) $((Y + 5)); sleep 0.3
ffmpeg -hide_banner -loglevel error -f x11grab -framerate 60 \
    -video_size ${WIDTH}x${HEIGHT} -i "$DISPLAY+$X,$Y" -t 1.2 \
    -c:v ffv1 "$OUT/raw.mkv" &
ffpid=$!
sleep 0.15
xdotool mousemove $((X + 217 + 160)) $((Y + 270 + 18)) click 1
wait $ffpid
pkill -x gallery 2>/dev/null || true
wait $pid 2>/dev/null
ffmpeg -hide_banner -loglevel error -i "$OUT/raw.mkv" "$OUT/f%03d.png"
echo "done -> $OUT ($(ls "$OUT"/f*.png | wc -l) frames)"
