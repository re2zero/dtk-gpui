# HANDOFF-034（会话 #32 → 下一会话）
日期：2026-11-29  基线：git main @ `0b8d3d7`（T46 代码/探针/回归图已提交）
本会话提交：`0b8d3d7`（T46）+ 本次 docs

## 一句话状态
**T46（TabBar 页逐控件校准）done，M8 进行中。**
任务账本下一可用任务 = **T47（ImageViewer 页）**；T45（Tree）仍由并行会话 #31 进行中
（工作树有未跟踪 `tools/probe/t45_tree.cpp` + 未提交 `widgets/src/{treeview,lib}.rs`，
**不要动、不要提交它们**）。T47→T61 顺序接力。

## 本会话完成（含证据）
- **T46 TabBar**（done，`0b8d3d7`）：
  - **探针** `tools/probe/t46_tabbar.cpp`：DTabBar 4 标签（标签一 / Tab 2 / 一个比较长的
    标签名称 / 带图标[folder]，closable+movable+addButton）与 gallery 页 1:1，bar
    767×40 @ (16,16)，**激活窗口后** grab 选中 0 / 选中 2 / hover 1 × 亮暗；
    输出 `/tmp/probe/out46{,/dark-}*.png`。
  - **真值（T46 固化，已写入 tabbar.rs 文件头 + PLAN「T46 决策」）**：
    ① **字号 16px**（QFontInfo：Source Han Sans SC 12pt / pixelSize 16 / 行高 24）；
    T18 的「DTK T6=14px」错误 → 标签宽 108/100/220/132 与 Qt 逐值一致（旧实现全窄 6px）。
    ② 文本区 = 绘制矩形内 **[8(+图标 14+4), 宽−7)**（PM_TabBarTabHSpace/2=8；右端 −7
    复刻 `drawItemText(tr.adjusted(1,0,0,0))`）；**DTabBar::paintEvent 强制
    `tab.rightButtonSize = QSize()` → 关闭钮不占文本区**（T18 猜的 −26px 预留不存在）。
    图标盒 14（PM_SmallIconSize）@ paint-local (7,9)（label 矩形整型中心 −7，比居中高
    1px），**用图标自身配色**（Qt 直接 drawPixmap，不做 SourceIn）。
    ③ **关闭钮仅当前标签**（`updateCloseButtonVisible` 只 setVisible(i==current)；
    hover 不显示，T18 规格错误已改 `tab_close_visible` + 单测）。槽 22、圆 17、
    右缘内缩 3；X 实测 4–5px、最深合成 (123,133,150) = #536076 × 0.77 覆盖。
    ④ **选中标签文字右端渐变淡出**（T18 未实现）：chameleon selected 分支，
    `stop=(tr.right−22−text_x−5)/tw`，[0,stop−5/w] 不透明、stop 处 α100、右缘透明；
    gpui `linear_gradient` 只有两个停靠点 → 拆两段 Highlight 底色覆层（纯色底精确等效）。
    ⑤ **添加钮**：DIconButton → chameleon PE_PanelButtonCommand = **36×36**（旧实现 34）
    圆角 8 的 **Light→Dark 渐变**（亮 #E6E6E6→#E3E3E3 / 暗 #484848→#414141）+ 1px
    FrameBorder；**hover/press 不改底色**。加号 = DCI button_add 12×12、≈1.3px 笔、
    前景 α.6；位置 (tabs_end+10, 2)。
    ⑥ **flash 填命中矩形**（`p.fillRect(tab.rect)`：36 高、方角、含左右 6px 边距）→
    独立层，不再被标签圆角裁切；条级 rounded 去掉（Qt 条无圆角无底）。
  - **验收证据**：对齐裁剪（gallery bar 原点 (217,178) vs 探针 (16,16)，767×40）
    亮 meanΔ **5.43** / 暗 **5.38**；分区：tab 背景 **0**、添加钮 **0.60/0.69**、
    条边缘 0.05、文字区 4.9–20.8（= 栅格化）、关闭钮 8.8–9.6（quad 吸附 0.5px + X
    矢量近似）；`cargo test --workspace` **317 绿**；`oracle.sh --gallery [--dark]
    --pages TabBar` 重截；TSV pass；`click_tour.sh --page TabBar` ok；实机 hover
    （无关闭钮）/模拟拖入 flash 填满命中矩形截图 `.relay/work/T46/live/`。
  - **回归图**：`tools/regression-shots/TabBar.png` 重截 + `dark/TabBar.png`（新增）。

## 探针/环境教训（勿重踩）
- **活动窗口是硬性前提**：失焦窗口 palette 走 Inactive 组（实测标签文字 #8D8D8D=α.4、
  Button 236），与 gallery（活动窗口：α.7→#484848、Button 229）差一整级；探针一律
  `host.activateWindow(); raise(); 泵 250ms; clearFocus()` 后 grab（T38 的 active_grab）。
- **QT5/Qt6 样式真值链**：`DTabBar` = QTabBar + chameleon（`CE_TabBarTab` 用
  TabBar_TabMargin/2=5 与 PM_FrameMargins=1；文本排版在
  `ChameleonStyle::drawTabBarLabel` + `QCommonStylePrivate::tabLayout`；关闭钮是
  QTabBar 的 CloseButton 子控件，几何走 `SE_TabBarTabRightButton`：右缘 −8）。
  Qt6 源码可取：`cd /tmp && apt-get source qt6-base`（62MB，含 qtabbar.cpp/qcommonstyle.cpp）。
- **gpui `linear_gradient` 只有两个停靠点**：三段渐变要拆成多个绝对定位 div 叠层。
- **div 背景会被设备像素吸附**（paint_quad）：17px 关闭钮圆落在 .5 边界 → 比 Qt 的 AA
  圆偏 0.5px；要亚像素几何必须用 `paint_path`（同 T41 结论）。
- **共享工作树 + 并行会话**：本会话期间 session #31 改 `widgets/src/treeview.rs` 导致
  `cargo build` 短暂失败（10 个 E0425）——**不要回滚/暂存别人的半成品**，重试构建或等其
  提交；提交时用精确 `git add` 白名单，`gallery/src/main.rs` 用「HEAD 版 + 本任务 hunk」
  生成补丁 `git apply --cached` 精确定向暂存，避免带进 T45 的 Tree 页改动。
- **relay_task_verify 会超时**（runner 跑 GUI 验收）：本地跑验收后 `task done`。

## 下一步精确动作（T47 ImageViewer）
1. `relay_next_task`（当前给 **T47**；T45 由并行会话处理，勿领勿碰）。
2. claim T47 → 按 PLAN「逐控件校准方法论」SOP：
   - 真值来源：`widgets/src/imageviewer.rs` 文件头 + PLAN「DTabBar/DImageViewer 规格」
     （T18 oracle 实测）+ **DImageViewer 是真实 dtkwidget 控件**
     （`.reference/dtkwidget/src/widgets/dimageviewer.cpp`，头文件
     `/usr/include/dtk6/DWidget/dimageviewer.h`）→ 可写 C++ 探针直接测：
     fit/scale/旋转/裁剪/滚轮锚点与像素采样质量。
   - gallery 页：`gallery/src/main.rs::build_imageviewer_page`；Qt 侧有 collections
     ImageViewer 页（`tools/golden/15-ImageViewer.png`？以 `oracle.sh --list` 为准）。
   - 重点：**缩放采样质量**（1.2^ 步进、锚点不动：用真实 QWheelEvent 或
     `scaleAtPoint` 直接调用 + grab 前后图 diff 定位锚点漂移）、旋转/裁剪后的
     重采样（Qt `QGraphicsPixmapItem` 变换 vs 我们 `image` crate 的重建）、
     工具按钮态（DImageViewer 内部 DIconButton 探针取真值）。
3. 验收：`cargo test --workspace && bash tools/oracle.sh --gallery --pages ImageViewer &&
   grep -qE '^ImageViewer\|[^|]*\|pass\|' tools/regression-pages.tsv &&
   bash tools/click_tour.sh --page ImageViewer`，通过后 `task done T47`（不要用 MCP verify）。
4. 簿记：TSV 注记 + known-issues（残差）+ PLAN 决策 + `relay_note`；上下文将满则写
   HANDOFF-035。

## 为下一会话预采的事实（勿重查）
- **T46 规格**见 `widgets/src/tabbar.rs` 文件头 + PLAN「T46 决策」；探针
  `tools/probe/t46_tabbar.cpp`（可复制其 active-grab 骨架）。
- `tabbar.rs` 导出：`TAB_*` 常量（含 `TAB_TEXT_LEFT/RIGHT`、`TAB_ICON_LEFT/TOP`、
  `TAB_CLOSE_X_SIZE/STROKE`、`TAB_ADD_*`）、`tab_width/tab_paint_rect/tab_close_rect/
  tab_close_visible/tab_insert_index/drag_preview_order/remap_index/flash_opacity`、
  `TabBarState::measure_layout`（返回 (文本宽, 标签宽)）。
- **深色 palette 关键值**：Window #252525、Base #282828、Highlight #024CCA、
  HighlightedText #F1F6FF、Button #444444、Light #484848、Dark #414141、WindowText 白 α178。
- **并行会话**：T45 未提交 `widgets/src/{treeview,lib}.rs` + `tools/probe/t45_tree.cpp`；
  提交前 `git log -1` 确认 HEAD 未被推进，再按白名单 `git add`。
- 本机屏幕 3440×1440@X11；gallery 窗口由 WM 放在 ~(71,78)；TabBar 页 bar 原点 (217,178)
  （窗口坐标 = 屏幕 −(71,78)）；GUI 段互斥执行；`pkill -x gallery` 后再截图。

## 风险与阻塞
- 无新增阻塞。共享工作树：T45 进行中，可能同时改 `gallery/src/main.rs`（Tree 页）/
  `widgets/src/*` / `.relay/*` —— 提交前 `git status` + `git diff` 核对，只暂存本任务文件。
- `.relay/work/T46/`（探针帧/对齐裁剪/实机交互）保留作证据（gitignored）。

## 上下文指针
- T46：`widgets/src/tabbar.rs`、`gallery/src/main.rs::build_tabbar_page`、
  探针 `tools/probe/t46_tabbar.cpp`、回归图 `tools/regression-shots/{,dark/}TabBar.png`、
  证据 `.relay/work/T46/{probe,align,live}/`
- T47：`widgets/src/imageviewer.rs`、`gallery/src/main.rs::build_imageviewer_page`、
  `dimageviewer.cpp`、PLAN「DTabBar/DImageViewer 规格」
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39..t46}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`、`tools/edge_metrics.py`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37–T46（直接对照勿重查）
