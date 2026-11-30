# HANDOFF-031（会话 #28 → 下一会话）
日期：2026-11-29  基线：git main @ `f84dcd2`（T42 代码/工具/回归图已提交）
本会话提交：`f84dcd2`（T42）+ 本次 docs

## 一句话状态
**T42（Layout 页逐控件校准）done，M7 全部完成**（T37–T42 六页）。
下一个任务是 **T43（ListView 页：DStyledItemDelegate 三背景型
ClipCorner/Rounded/NoBackground、选中/hover 行背景、行高 40、DBounceAnimation 回弹）**，
其后 T44→T61 顺序接力（M8 起）。

## 本会话完成（含证据）
- **T42 Layout**（done，`f84dcd2`）：
  - 真值链：`tools/probe/t42_layout.cpp`（DFrame 圆角/直角/NoFrame/NoType 四变体 +
    DH/VLine 20/3/sizeHint 高 + **隔离 CE_ShapedFrame 手绘**（自定义 palette Base=绿、
    WindowText=蓝、笔=品红）+ 纯 QFrame 对照；亮暗两轮 → `/tmp/probe/out42{,d}.png`）。
  - 真值/落地（详见 PLAN「T42 决策」）：
    ① **圆角 DFrame** = `drawRoundedRect(rect 内缩 0.5, PM_FrameRadius 8/6)`：先填
    **painter 背景刷**（Base）再描 **painter 现有笔**（FrameBorder 1px）同一路径。
    直边像素底衬 = 50% 填充 + 50% 父底 → light 240（父底 #F8F8F8）/243（父底白）、
    dark 59；内部 Base。旧实现的 div `border_1`（border 叠满覆盖 bg）恒 243，已弃用。
    ② **直角变体翻转**：无填充 + 1px **WindowText 70%**（light 75 / dark 189）——
    旧实现「Base 白卡 + FrameBorder」是错的。
    ③ **NoFrame** 完全不绘制（无底无框）。
    ④ NoType quirk：Qt 圆角分支仍填白（QPainter 缺省背景刷白）→ 不复制，
    `no_background()` 保持不填。
    ⑤ **DH/VLine** = **3px 槽**（QFrame sizeHint）+ 1px 线居中
    （`floor((slot-1)/2)`），线色 ObviousBackground 10%（light 223 / dark 59）。
    `HorizontalLine::new` 高度 1→3；新增 `.slot()`、`line_offset_in_slot()`。
    ⑥ 实现：`Frame` 改 canvas + PathBuilder（fill+stroke 两条同几何圆角路径，
    `rounded_rect_into` 与 `QPainterPath::addRoundedRect` 同构），
    `frame_paint_spec()` 产出 (fill, stroke) 规格；新增 `CONTENTS_MARGINS/
    CONTENTS_SPACING = 10`。
  - gallery Layout 页重写：300×120 校准卡（圆角/直角/NoFrame）+ 间距 10 演示卡 +
    620 宽横线 + 28 高竖线（校准卡尺寸与探针一致，便于裁剪 diff）。
  - 验收：widget_diff 圆角 meanΔ 0.03/max4/超阈 0（亮）、0.01/max7（暗）；
    直角 **逐像素 0 差**；线 max1；`cargo test --workspace` 314 全绿；
    `oracle.sh --gallery --pages Layout`（亮+暗）重截；TSV Layout pass；
    `click_tour.sh --page Layout` ok；`edge_metrics.py --report` Layout 0.0026 <
    golden 0.0145（最差页仍是 ScrollBar Δ+0.0140，未变）。
  - 附带：ToolTip 页图标卡（`arrow-card-line`）因线槽 1→3px +2px，已重截；
    Tree 页回归图是旧 accent 基线（#0081FF）→ 顺带刷新（现为 #1F6EE7）。

## 下一步精确动作（T43）
1. `relay_next_task` → claim **T43**（ListView 页）。
2. 真值：`widgets/src/listview.rs` 顶部注释已固化第一轮结论（委托背景型三态、
   directions=Vertical 分段圆角、内容 margins (10,r,10,r)、hover generatedBrush
   light adjust(L-10,α+10)/dark adjust(L+10,α+10)、选中不绘 item 背景 + HighlightedText、
   行高 40/宽 204/图标 24/文本 t9=14px、DBounceAnimation 100ms InQuart / 回 1000ms、
   位移 deltaSum/16）。**探针建议 `tools/probe/t43_listview.cpp`**：
   - `DListView` 三背景型 × 选中/悬停/普通 × 亮暗（`QListView::setItemDelegate`
     换 DStyledItemDelegate，`setBackgroundType`；hover 用 QStyleOption 强制态或
     `QAbstractItemView::setMouseTracking` + 事件）；
   - 行 40 高、204 宽、图标 24、文本 t9（14px/行高 20）；
   - 圆角 8/6 与分段（首/中/末）真值；
   - 回弹：`DBounceAnimation` 位移曲线（可在 C++ 里手动 `setValue`/计时抓帧）。
   探针复用 `probe_lib.h` + `active_grab`（T38 模式：activate + 250ms 泵 + clearFocus；
   多顶层逐个 hide）。
3. 截 gallery ListView 页 vs Qt golden `tools/golden/04-ListView.png`；页面结构在
   `gallery/src/main.rs::build_listview_page`（可滚动列表 280×160 视口 + Rounded 列表 +
   选中态）。
4. 验收：`cargo test --workspace && bash tools/oracle.sh --gallery --pages ListView &&
   grep -qE '^ListView\|[^|]*\|pass\|' tools/regression-pages.tsv &&
   bash tools/click_tour.sh --page ListView`；verify 超时则本地跑绿后手动
   `relay.js task done T43`。
5. 簿记：TSV 注记 + known-issues（残差）+ PLAN 决策 + `relay_note`；
   上下文将满则写 HANDOFF-032。

## 为下一会话预采的事实（勿重查）
- **DFrame 绘制模板（可复用到任何要 Qt 级 AA 的圆角矩形）**：
  ```rust
  div().id(id).relative()
     .child(canvas(|_,_,_| (), move |bounds,_,window,_| {
         let x = bounds.origin.x + px(0.5); // 内缩 0.5：1px 笔对齐设备像素边界
         let y = bounds.origin.y + px(0.5);
         let w = bounds.size.width - px(1.); let h = bounds.size.height - px(1.);
         let mut b = PathBuilder::fill();  rounded_rect_into(&mut b, x,y,w,h, px(r));
         window.paint_path(b.build()?, fill.to_hsla());
         let mut b = PathBuilder::stroke(px(1.)); rounded_rect_into(&mut b, x,y,w,h, px(r));
         window.paint_path(b.build()?, stroke.to_hsla());
     }).absolute().inset_0())
     .children(...)
  ```
  要点：canvas 必须 `.absolute().inset_0()` 且放在 children 之前；Path 坐标是**窗口
  绝对坐标**；`rounded_rect_into` 的 arc_to 半径会 clamp 到半短边。
- **Qt 混合取整**：直边 240 vs 我们 239、线 223 vs 224（1 级）——wgpu 与 Qt 的整数
  混合取整差异，<12 阈值，不要追。
- **paint_quad 吸附**（T41）：分数坐标/亚像素几何一律 `paint_path`。
- **本机动画关闭**（T41）：DConfig `enableDtkAnimations=false`。ListView 的
  DBounceAnimation 属自管动画（不读该 DConfig），可正常取真值；但若 C++ 侧有
  `ENABLE_ANIMATIONS` 分支需注意只能取关闭分支。
- **探针 grab 背景**：`QWidget::grab()` 带窗口底色（#f8f8f8/#252525），不要重合成白底。
- **回归图基线**：Tree/ToolTip 已在本会话刷新；其余页若有 accent 旧基线（#0081FF）属
  历史遗留，随各任务刷新即可。
- 截图前 `pkill -x gallery`；oracle.sh 不含构建，改码后先 `cargo build -p gallery`；
  GUI 段互斥执行。relay verify 超时属 runner 环境（无 DISPLAY/GUI）。

## 风险与阻塞
- 无新增阻塞。DFrame/Line 残差（直边 1 级、角部 2–4 级）已记
  `tools/regression-known-issues.md`「DFrame / DHorizontalLine / DVerticalLine」。
- Qt 的 `setBackgroundRole(DPalette::NoType)` 圆角仍填白属 quirk，本实现故意不复制
  （`no_background()` 不填）——若后续对照发现依赖该行为再说。

## 上下文指针
- T42：`widgets/src/dialogs.rs`（Frame/HorizontalLine/VerticalLine/frame_paint_spec/
  rounded_rect_into/line_offset_in_slot/CONTENTS_*）、`gallery/src/main.rs::
  build_layout_page`、探针 `tools/probe/t42_layout.cpp`、回归图
  `tools/regression-shots/Layout.png` + `dark/Layout.png`
- T43：`widgets/src/listview.rs`（信号级真值在文件头注释）、
  `gallery/src/main.rs::build_listview_page`、golden `tools/golden/04-ListView.png`
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39..t42}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`、`tools/edge_metrics.py`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37–T42（直接对照勿重查）
