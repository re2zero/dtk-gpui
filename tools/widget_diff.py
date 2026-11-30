#!/usr/bin/env python3
# widget_diff.py —— 探针真值图 vs gallery 实现图的逐像素对比（T37+ 每控件任务共用）。
#
# 用法：
#   python3 tools/widget_diff.py ours.png truth.png [--scale 5] [--out /tmp/diff.png]
#     ours.png   = gallery 截图裁剪出的控件区域（1x）
#     truth.png  = C++ 探针 grab 的真值（1x）
#     --scale    = 并排放大倍数（NEAREST）
#   输出：尺寸对齐提示、逐像素差分统计（mean/max/超阈像素数/差异质心）、
#   并排放大图（左 ours / 右 truth / 中间差异热区）。
import argparse

import numpy as np
from PIL import Image


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("ours")
    ap.add_argument("truth")
    ap.add_argument("--scale", type=int, default=5)
    ap.add_argument("--out", default="/tmp/widget_diff.png")
    ap.add_argument("--tol", type=int, default=12, help="通道差容忍（0-255）")
    args = ap.parse_args()

    a = np.asarray(Image.open(args.ours).convert("RGB"), dtype=np.int16)
    b = np.asarray(Image.open(args.truth).convert("RGB"), dtype=np.int16)
    if a.shape != b.shape:
        print(f"[尺寸不一致] ours={a.shape[1]}x{a.shape[0]} truth={b.shape[1]}x{b.shape[0]} "
              f"— 先裁剪/缩放到同尺寸再对比")
        return
    d = np.abs(a - b).max(axis=2)
    bad = d > args.tol
    n = int(bad.sum())
    print(f"tol={args.tol} 超阈像素: {n}/{bad.size} ({100.0*n/bad.size:.3f}%)  "
          f"meanΔ={d.mean():.2f}  maxΔ={d.max()}")
    if n:
        ys, xs = np.nonzero(bad)
        print(f"差异质心: ({xs.mean():.0f},{ys.mean():.0f})  "
              f"x∈[{xs.min()},{xs.max()}] y∈[{ys.min()},{ys.max()}]")

    s = max(1, args.scale)
    ha, wa = a.shape[:2]
    panel = Image.new("RGB", (wa * 3 * s + 16, ha * s), (255, 0, 255))
    panel.paste(Image.fromarray(a.astype(np.uint8)).resize((wa * s, ha * s), Image.NEAREST), (0, 0))
    heat = np.zeros((ha, wa, 3), dtype=np.uint8)
    heat[..., 0] = np.clip(d * 3, 0, 255)
    heat[bad] = [255, 255, 0]
    panel.paste(Image.fromarray(heat).resize((wa * s, ha * s), Image.NEAREST), (wa * s + 8, 0))
    panel.paste(Image.fromarray(b.astype(np.uint8)).resize((wa * s, ha * s), Image.NEAREST), (2 * wa * s + 16, 0))
    panel.save(args.out)
    print(f"并排图: {args.out}（左 ours / 中 差异热区 / 右 truth）")


if __name__ == "__main__":
    main()
