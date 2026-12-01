# HiDPI 与缩放证据（T17）

> 原则（design.md）：`window.scale_factor()`（dpr）是**唯一**缩放真值；位图/
> 字形缓存键必须包含 dpr；禁止进程级 `UI_SCALE`/`GPUI_X11_SCALE_FACTOR`
> 作为库内缩放源。代码入口：`theme::scale`（sanitize/device_px/snap_to_device）。

## 1. dpr 语义与合法化

- `sanitize_dpr(dpr)`：0/NaN/负 → 1.0；越界 clamp [0.5, 4.0]。
- `device_px(logical, dpr) = round(logical × dpr)`：位图目标物理边长。
- `snap_to_device(v, dpr) = round(v·dpr)/dpr`：逻辑值对齐设备栅格
  （round-half-up；1.25 下 1px 线 = 0.8 逻辑 = 1 物理；1.5 下 = 4/3 逻辑
  = 2 物理；整数倍下逻辑宽不变）。

## 2. 覆盖矩阵（按缓存/绘制路径）

| 路径 | 缩放处理 | 缓存键含 dpr | 证据 |
|---|---|---|---|
| `DtkIcon`（DCI/SVG/PNG） | 物理画布 = round(逻辑 × dpr)（`PixmapKey.raster_size`） | ✓（requested/raster_size 为物理值） | icons `pixmap_cache_reuses_identical_arc` |
| 标题栏字形（window.rs） | `glyph_image_at` 按 `round(size×dpr)` CPU 预缩放，1:1 贴图 | ✓（键含 px = size×dpr） | widgets `hidpi_glyph_cache_keys_on_dpr` |
| LCD 位图（gallery lcd_raster） | `render(shapes, w, h, scale=dpr)` | ✓（scale.to_bits() 入键） | T14 改造 + `scale_dpr_is_the_only_source` |
| About 产品图标/预览 | DtkIcon 路径（同上） | ✓ | — |
| ImageViewer | `set_viewport_dpr(viewport, dpr)`；裁剪/绘制按物理像素 | ✓（状态字段 dpr） | imageviewer 既有 dpr 测试 |
| gallery 静态图 | `init_ui_scale(window)` 注入 dpr → CPU Lanczos 预缩放 | 进程内单值（窗口级常量；dpr 变化重启生效） | `scale_dpr_is_the_only_source` |
| 1px 描边/分隔线 | progress 环形描边 `snap_to_device(1.0, dpr)` | — | widgets `fractional_scale_hairlines_align_to_device_grid` |

已知取舍：
- scrollbar 的「两条半浓度 1px 描边」是 Qt 50% 覆盖语义的探针标定
  （1x 基准），不随 dpr 改写。
- gallery 静态图预缩放比例是进程级单值（`OnceLock`），显示器间拖动导致
  dpr 变化需重启——DTK C++ 同样按 QApplication 初始化时的 dpr 处理。

## 3. 测试锚点

```bash
cargo test -p widgets hidpi              # 字形缓存键/dpr（T15/T17 验收）
cargo test -p widgets fractional_scale   # 1.25/1.5 栅格对齐（T16）
cargo test -p gallery scale              # dpr 唯一真值（T14）
cargo test -p theme scale_device_px_and_snap_anchored   # 基础换算
```

## 4. 人工冒烟清单（发布门禁，非 CI）

- [ ] X11 下 `--scale 1.25 / 1.5 / 2`：窗口尺寸、标题栏字形、图标、LCD、
      ImageViewer、静态图全部清晰（无 1x 位图被 GPU 放大发糊）。
- [ ] Wayland 原生分数缩放（合成器设置 125%/150%）：同上。
- [ ] 双显示器不同 dpr 间拖动：图标/字形按新 dpr 重栅格化（缓存 miss 生效）。
- [ ] Windows 125%/150% 与 macOS Retina：启动冒烟（编译 + 逻辑测试在 CI；
      运行冒烟为发布前人工门禁）。
