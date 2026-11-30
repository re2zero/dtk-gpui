# HANDOFF-033（会话 #30 → 下一会话）
日期：2026-11-29  基线：git main @ `0aa8621`（T44 代码/探针/回归图已提交）
本会话提交：`0aa8621`（T44）+ 本次 docs

## 一句话状态
**T44（ScrollBar 页逐控件校准）done，M8 进行中。**
任务账本下一可用任务 = **T46（TabBar 页）**；T45（Tree）已在进行中（doing，持有人
runner；并行会话 #31 活跃），工作树有未跟踪 `tools/probe/t45_tree.cpp`，不要动、
不要提交它。T46→T61 顺序接力。

## 本会话完成（含证据）
- **T44 ScrollBar**（done，`0aa8621`）：
  - **真值来源冲突已判**：`/usr/include/dtk6/DWidget/DScrollBar` 只是 `#include <QScrollBar>`
    typedef；观感来自 Dtk DStyle + chameleon 风格插件
    （dde-qt6integration `styleplugins/chameleon/chameleonstyle.cpp`，用
    `apt-get source` 取 6.7.52 源码对照）。任务文案「手柄 2px/hover 4px、圆角 4」与旧
    dtkdeclarative QML 版（padding2/把手4/hover12/药丸）**都不是真值**，已按 QScrollBar
    像素实测重写 `widgets/src/scrollbar.rs`（文件头 + PLAN「T44 决策」）。
  - **真值**：条带 **16**（CT_ScrollBar；PM_ScrollBarExtent=20 只用于 sizeHint）；
    手柄 normal **6** / hover·pressed **8**（`setWidth(w/2)`、`!MouseOver` 再 −2），
    圆角 = 厚/2（**3/4**）；沿长度两端内缩 `PM_FocusBorderSpacing=2`；min
    `PM_ScrollBarSliderMin=36`；贴右/底 2；轨道**透明**。浅 fill 黑 α0.5/0.7/0.6、
    深 fill 白 α0.2/0.5/0.4；内描边 1px（浅黑/深白 α0.1）、外描边 1px（浅白/深黑 α0.1）。
  - **transient 显隐**：`SH_ScrollBar_Transient=1`；静止与**仅悬停都不绘制**；
    valueChanged（滚轮/翻页/拖拽）→ 450ms 保持 + 1500ms 线性渐隐（总 1950ms）；
    显现期间悬停保持全不透明，动画结束即隐藏（即使指针仍在条带上）。
  - **实现**：`ScrollBar`（Qt 整数几何 `len=page*trough/(range+page)`、
    `start=round(off/range*(trough−len))`，horizontal 分支镜像）+ `ScrollArea` 状态机
    （`reveal_scrollbar`：reveal_epoch + 16ms tick；拖拽 1:1、空白点击翻页）；
    gallery `build_scrollbar_page` 改 live ScrollArea + 五条陈列
    （normal 6px / hover50 / hover20 min36 / hover100 / pressed）。
  - **验收证据**：探针 `tools/probe/t44_scrollbar.cpp`（度量 + 真实 QScrollArea 几何 +
    16×220 × 占比 50/20/100 × normal/hover/sunken × 亮暗）→ `/tmp/probe/out44{,d}/`；
    widget_diff 逐状态 **亮 0.34–0.54%**（meanΔ 0.31–1.11、maxΔ≤22）、**暗 0.23–0.34%**
    （maxΔ≤17），残差仅手柄圆端 AA（超阈像素都在两端 2–3 行）。
    实机交互（滚轮显现 / 悬停 / 按下 / 拖拽 / 释放渐隐）截图 `.relay/work/T44/live2/`，
    行为与 Qt 一致（含「滚轮到边界不显现」）。`cargo test --workspace` **316 绿**；
    `oracle.sh --gallery [--dark] --pages ScrollBar` 重截；TSV pass；
    `click_tour.sh --page ScrollBar` ok。
  - **回归图**：`tools/regression-shots/ScrollBar.png` + `dark/ScrollBar.png`（新增）已重截。

## 探针/环境教训（勿重踩）
- **CC_ScrollBar 合成态**：必须 `opt.activeSubControls = SC_ScrollBarSlider`，否则
  chameleon 的 `hoveredOrPressed` 不成立，MouseOver/Sunken 渲染与 normal 相同。
- **探针 opt.rect 必须 16×trough**（不是 trough×trough）：chameleon 用 opt->rect
  宽/高的一半算厚度，曾把 220×220 传进去导致整条几何错位。
- **横向合成探针不可靠**：QStyleOptionSlider 不设 `State_Horizontal` 会走竖直线程；
  且本机 Qt6 插件 6.7.47 的横向 CE_ScrollBarSlider 误用竖直线程（右半宽贴右）。
  横向按 6.7.52 源码镜像实现即可，已记 known-issues，不做像素 diff。
- **1px 笔的 AA**：Qt 笔居中于边界 → 相邻两列各 50% 覆盖；gpui `PathBuilder::stroke(1px)`
  整数边界只染满一列 → 用两条 offset 的半 α（0.05）描边模拟（`half_ring`），
  亮色 diff 从 6–12% 降到 0.4–0.5%。同理适用于其他 1px 描边控件。
- **定时器驱动的动画必须 `cx.observe`**：gallery 若不在 state 创建处
  `cx.observe(&scroll_state, |_,_,cx| cx.notify())`，`reveal_scrollbar` 的 tick
  `cx.notify()` 不会触发 Gallery 重渲染，live 条永远不出现。
- **transient 语义**：悬停（不滚动）**不显现**；滚轮/拖拽/changed 才显现；显现窗口结束后
  即隐藏（不因悬停续命）。`ScrollBar` 的 normal 相不是「不绘制」，而是 α0.5 的 6px 形态，
  显隐由 `opacity` 控制（gallery 陈列里 normal 用 opacity 1 展示「滚动中」形态）。
- **relay_task_verify 会超时**（>600s，runner 跑 GUI 验收）：本会话沿用 HANDOFF-032
  结论，本地跑验收后 `task done`，不要用 MCP verify。
- **截图模式指针**：gallery `--screenshot` 已自动把指针移到屏幕右下角；交互抓图先
  `wmctrl -l` + `xwininfo -id` 取窗口 absolute 坐标（WM 放在 ~(71,78)）。
- **窗口 X 错误**：click_tour 收尾偶发 `BadWindow`（窗口已关）不影响 PASS 判定。

## 下一步精确动作（T46 TabBar）
1. `relay_next_task`（当前给 **T46**；T45 由并行会话处理，勿领勿碰）。
2. claim T46 → 按 PLAN「逐控件校准方法论」SOP：
   - 真值来源：`widgets/src/tabbar.rs` 文件头 + PLAN「关键规格速查 DTabBar/DImageViewer」
     （T18 oracle 实测：条高 40、命中 36、绘制矩形内缩 6/1、圆角 8/6、
     宽=文本+50/+60/closable、关闭槽 22×22 右距 3、添加钮 36×36、flash 500ms×3）。
   - TabBar 在 `tools/regression-pages.tsv` 是 **extra** 页（Qt collections 无对应页），
     无 Qt golden → 以组件级探针（可仿 T18 的 QTabBar 真实截图）为准；页面在
     `gallery/src/main.rs::build_tabbar_page`。
3. 验收：`cargo test --workspace && bash tools/oracle.sh --gallery --pages TabBar &&
   grep -qE '^TabBar\|[^|]*\|pass\|' tools/regression-pages.tsv &&
   bash tools/click_tour.sh --page TabBar`，通过后 `task done T46`（不要用 MCP verify）。
4. 簿记：TSV 注记 + known-issues（残差）+ PLAN 决策 + `relay_note`；上下文将满则写
   HANDOFF-034。

## 为下一会话预采的事实（勿重查）
- **T44 规格**见 `widgets/src/scrollbar.rs` 文件头 + PLAN「T44 决策」。
- `widgets/src/scrollbar.rs` 导出：`SCROLLBAR_STRIP_WIDTH=16`、`SCROLLBAR_MIN_HANDLE=36`、
  `SCROLLBAR_HANDLE_SPACING/MARGIN=2`、`SCROLLBAR_FADE_PAUSE_MS=450`、
  `SCROLLBAR_FADE_DURATION_MS=1500`、`scrollbar_fill/inside_border/outside_border`、
  `handle_thickness/cross_offset/length/offset`、`fade_opacity`、
  `ScrollBarPhase{Normal,Hover,Pressed}`、`ScrollBar`、`ScrollArea/ScrollAreaState/
  ScrollDrag/reveal_scrollbar`。
- **深色 palette 关键值**：Window #252525、Base #282828、Highlight #024CCA、
  HighlightedText #F1F6FF、WindowText 白 α178、ItemBackground #FFFFFF0C。
- **并行会话**：工作树有 `tools/probe/t45_tree.cpp`（未跟踪）属会话 #31 的 T45，
  commit 时用精确 `git add` 白名单，先 `git log -1` 确认 HEAD 未被推进。
- 本机屏幕 3440×1440@X11；gallery 窗口由 WM 放在 ~(71,78)；GUI 段互斥执行；
  `pkill -x gallery` 后再截图；改码后先 `cargo build -p gallery`。

## 风险与阻塞
- 无新增阻塞。共享工作树：并行会话 #31 正在做 T45（Tree），可能同时改
  `gallery/src/main.rs` / `.relay/*` —— 提交前 `git status` + `git diff` 核对，
  只暂存本任务文件，避免把别人的半成品纳入提交。
- 横向滚动条像素 diff 缺失（见 known-issues），属已知简化。

## 上下文指针
- T44：`widgets/src/scrollbar.rs`、`gallery/src/main.rs::build_scrollbar_page`、
  探针 `tools/probe/t44_scrollbar.cpp`、回归图 `tools/regression-shots/{,dark/}ScrollBar.png`、
  证据 `.relay/work/T44/`（探针帧/ours 裁片/diff 三联/live2 交互）
- T46：`widgets/src/tabbar.rs`、`gallery/src/main.rs::build_tabbar_page`、
  PLAN「DTabBar/DImageViewer 规格」
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39..t44}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`、`tools/edge_metrics.py`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37–T44（直接对照勿重查）
