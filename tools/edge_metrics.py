#!/usr/bin/env python3
# edge_metrics.py —— 边缘平滑度量化（T35）：锯齿 = 边缘处「硬跳变」占比高于 Qt golden。
#
# 口径：对每页截图做水平/垂直扫描，d[i]=相邻像素 RGB 距离。
#   强跳变 d>JUMP(60)；向两侧扩展到 d<=SOFT(12) 为止得到「变化带宽」：
#   带宽==1（两侧都是平坦色、中间没有任何过渡像素）→ 硬边（无 AA，锯齿源）；
#   带宽>=2 → 软边（有 AA 插值）。硬边率 = hard/(hard+soft)。
# 直线 1px 描边在 Qt/gpui 中都是刻意硬边，属于正常口径；锯齿主要出现在斜边/圆角，
# 因此看的是 ours 与 golden 同页「硬边率之差」，不是绝对值。
#
# 用法：
#   python3 tools/edge_metrics.py --report                 # 全页对比 + 汇总
#   python3 tools/edge_metrics.py --report --fail          # 超阈值退出非零（T35 验收）
#   python3 tools/edge_metrics.py --pages "Button Slider"  # 只看指定页
#   python3 tools/edge_metrics.py --detail Button          # 打印该页 ours 硬边样本坐标
#
# ours 默认 tools/regression-shots/（gallery --screenshot 产物，1000×760）；
# golden 默认 tools/golden/（Qt collections，2064×828@1x，文件名 00-Button.png 形式）。
import argparse
import os
import re
import sys

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OURS_DIR = os.path.join(ROOT, "tools", "regression-shots")
GOLDEN_DIR = os.path.join(ROOT, "tools", "golden")

JUMP = 60.0   # 强跳变阈值
SOFT = 12.0   # 平坦判定（低于它视为同一平色）
# ours 硬边率 - golden 硬边率 的容忍余量（T35 修复后基线：最差 ScrollBar Δ+0.0140，
# 为文本细字茎的统计残留；0.05 收紧后仍留 3 倍余量，锯齿回归会显著越限）
MARGIN = 0.05


def dist(a, b):
    return np.sqrt(((a.astype(np.float32) - b.astype(np.float32)) ** 2).sum(axis=-1))


def run_lengths(mask):
    """每个 True 元素所在连续 True 段的长度（段不跨行/列）。mask: 2D bool。"""
    padded = np.zeros((mask.shape[0], mask.shape[1] + 2), bool)
    padded[:, 1:-1] = mask
    flat = padded.ravel()
    starts = flat & ~np.concatenate(([False], flat[:-1]))
    ids = np.cumsum(starts) * flat  # 0 对应 False
    lengths = np.bincount(ids)[ids]
    return lengths.reshape(padded.shape)[:, 1:-1]


def edge_stats(path, detail=False):
    img = np.asarray(Image.open(path).convert("RGB"))
    # 强跳变对，两个方向
    dx = dist(img[:, :-1, :], img[:, 1:, :])
    dy = dist(img[:-1, :, :], img[1:, :, :])
    hard = 0
    soft = 0
    hard_pts = []
    for d, line_axis in ((dx, 0), (dy, 1)):
        strong = d > JUMP
        if not strong.any():
            continue
        band = run_lengths(d > SOFT)  # 每个变化对所在带宽（对数）
        h = strong & (band == 1)
        s = strong & (band >= 2)
        hard += int(h.sum())
        soft += int(s.sum())
        if detail and h.any():
            ys, xs = np.nonzero(h)
            for k in range(0, len(ys), max(1, len(ys) // 24)):
                y, x = int(ys[k]), int(xs[k])
                if line_axis == 0:
                    c1, c2 = img[y, x], img[y, x + 1]
                else:
                    c1, c2 = img[y, x], img[y + 1, x]
                hard_pts.append((x, y, tuple(c1), tuple(c2)))
    total = hard + soft
    return {
        "hard": hard,
        "soft": soft,
        "ratio": hard / total if total else 0.0,
        "pts": hard_pts,
    }


def norm_name(fn):
    return re.sub(r"^\d+-", "", fn)


def load_dir(directory):
    out = {}
    for fn in sorted(os.listdir(directory)):
        if fn.endswith(".png") and not fn.startswith("00-check"):
            out[norm_name(fn[:-4])] = os.path.join(directory, fn)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ours", default=OURS_DIR)
    ap.add_argument("--golden", default=GOLDEN_DIR)
    ap.add_argument("--pages", default="", help="空格分隔的页面名过滤")
    ap.add_argument("--report", action="store_true")
    ap.add_argument("--fail", action="store_true", help="超 MARGIN 退出 1")
    ap.add_argument("--detail", default="", help="打印某页 ours 硬边样本")
    ap.add_argument("--margin", type=float, default=MARGIN)
    args = ap.parse_args()

    ours = load_dir(args.ours)
    golden = load_dir(args.golden)
    pages = sorted(set(ours) & set(golden)) if os.path.isdir(args.golden) else sorted(ours)
    if args.pages:
        want = set(args.pages.split())
        pages = [p for p in pages if p in want]

    if args.detail:
        st = edge_stats(ours[args.detail], detail=True)
        print(f"{args.detail}: hard={st['hard']} soft={st['soft']} ratio={st['ratio']:.4f}")
        for x, y, c1, c2 in st["pts"]:
            print(f"  ({x},{y}) {c1} -> {c2}")
        return

    rows = []
    for p in pages:
        o = edge_stats(ours[p])
        g = edge_stats(golden[p]) if p in golden else None
        rows.append((p, o, g))

    if args.report:
        print(f"{'page':<14}{'ours硬边率':>10}{'golden':>10}{'Δ':>9}   hard/soft (ours | golden)")
        for p, o, g in rows:
            if g is None:
                print(f"{p:<14}{o['ratio']:>10.4f}{'—':>10}{'—':>9}   {o['hard']}/{o['soft']}")
                continue
            print(f"{p:<14}{o['ratio']:>10.4f}{g['ratio']:>10.4f}{o['ratio']-g['ratio']:>+9.4f}"
                  f"   {o['hard']}/{o['soft']} | {g['hard']}/{g['soft']}")
        worst = max((r for r in rows if r[2] is not None), key=lambda r: r[1]["ratio"] - r[2]["ratio"], default=None)
        if worst:
            print(f"\n最差页: {worst[0]}  Δ={worst[1]['ratio']-worst[2]['ratio']:+.4f}  (margin={args.margin})")

    if args.fail:
        bad = [(p, o["ratio"] - g["ratio"]) for p, o, g in rows if g is not None and o["ratio"] - g["ratio"] > args.margin]
        if bad:
            for p, d in sorted(bad, key=lambda r: -r[1]):
                print(f"[FAIL] {p}: ours 超出 golden {d:+.4f}（margin {args.margin}）", file=sys.stderr)
            sys.exit(1)
        print("edge_metrics: PASS")


if __name__ == "__main__":
    main()
