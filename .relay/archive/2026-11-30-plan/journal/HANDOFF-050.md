# HANDOFF-050（会话 #46 → 下一会话）

日期：2026-11-30  基线：git main @ `5583ce0`（T58 已提交）+ 本会话 T59 未提交改动
本会话：T59（SizeMode 页复核）完成并手动验收；**M10 2/4**。

## 一句话状态

**T59（SizeMode 页）done**：用 `t59_sizemode` 探针（DTK 6.7.47 二进制）把尺寸模式
从“源码常量假设”改成运行时真值——**PM_ButtonMinimizedSize 24/36 只是最小高**（按钮实际
36/**28**、输入 36/**30**、图标钮 36/**28**、spin 40/34、进度 40/**36**、滑条行高 32/28），
并发现发行版 Qt 给 QCommonStyle 也接了模式分支（TabSpace 16/12、MenuButtonIndicator 普通
**12**、MenuVMargin 恒 8）。`sizemode.rs` 真值表补全 + 贯穿 buttons/inputs/progress/
selectors/tabbar/window；SizeMode 页改双表 + 样例实时标注。cargo test **344 绿**、
oracle SizeMode 亮/暗重截、TSV pass、click_tour ok。下一任务：**T60 LCDNumber**。

## 本会话完成（T59 SizeMode 页复核）

### 真值（探针 `tools/probe/t59_sizemode.cpp`）

1. **`PM_ButtonMinimizedSize` = 最小高，不是控件高**（推翻 T28 表述）：
   - QPushButton 高 = `max(最小高, 行高 + 4)`：16px 字体（行高 24）→ 普通 **36** / 紧凑 **28**；
     宽 = 文本 advance + 2×padding（普通 14 / 紧凑 12）。字体 24px（行高 35）→ 39（两模式同值，
     证明是 max 公式）。
   - QLineEdit / DLineEdit 高 = `max(最小高, 行高 + 6)`：**36 / 30**（空/有文本同高）。
   - DIconButton 外框 = `max(最小高, iconSize + 12)`：icon 16 → **36 / 28**；icon 32 → 44。
   - DSpinBox = 行编辑 + 4：**40 / 34**。DTextEdit 256×192 不变。
   - QProgressBar（200 宽）：有文本 **40 / 36**、无文本 **16 / 12**（= 厚度+16 / 厚度−8，
     厚度即 PM_SliderControlThickness 24/20）。
   - DSlider 行高 = 厚度 + 8：**32 / 28**（柄 20×24 / 16×20，垂直宽 32/28）。
   - DSwitchButton 58×32 / **48×28**；DTabBar（2 标签）237×36 / **217×28**（标签宽基数 50/46、
     条高 40/32）；DMenu 188×114 / **180×114**（项高恒 32，宽 extra 60/52）；DTitlebar 144×50 /
     **118×40**；DDialog 380×120 两模式同宽，按钮 **36 / 28**、竖线 **30 / 20**；
     DFloatingMessage 卡 207×58 / **184×42**（icon 30/20、close 32/20、label 行高 30/24、
     layout spacing 5/2）；DButtonBox 段 58/59×36 → 54/55×28（段内边距 10/8）。
2. **发行版 Qt 的 QCommonStyle 也有模式分支**（`.reference` 源码里没有）：
   `PM_TabBarTabHSpace/VSpace` 16/12；`PM_MenuButtonIndicator` 普通 **12**（旧表按注释写 14，
   错）；`PM_MenuVMargin` 恒 **8**（源码的 `PM_TopLevelWindowRadius=18` 分支在 6.7.47 未生效）。
   **结论：源码与二进制冲突时以探针为准。**
3. **完整指标表（65 项）已实测**：固定值 FrameMargins 1、Shadow 0/0/1、ContentsMargins/Space 10、
   FocusBorder 2/2、Indicator 16、SliderTickmarkOffset 14、ScrollBarSliderMin 36、
   LineEditIconSize 20 + margin 3、Small/Button/ListView·Large/IconView/ToolBar icon
   14/16/24/24/32/16、ButtonMargin 8、DefaultFrameWidth 1、MenuBar 6/10/6、MenuHMargin 0、
   MenuVMargin 8、TabBarBase 1 / Overlap 0、ToolTip 300、TopLevelWindowRadius 18、FloatingButton
   FrameMargin 3。
4. **HiDPI 读数复核**：`QT_SCALE_FACTOR=1.5` → 逻辑 100×50 控件 grab **150×75**；逻辑 1px 线
   在 y=0.5 画出后占 **2 物理行**（round(1×1.5)，对齐 1.333 逻辑 px）→ 与 `snap_to_device` /
   `device_pixels` 一致；2x → 200×100 / 2 行。DCI `pixmap(dpr,16)` = 16/20/24/32 @dpr
   1/1.25/1.5/2（round），层比例 ceil(dpr)。

### 实现改动

- `widgets/src/sizemode.rs`：`menu_button_indicator` 普通 14→**12**；新增固定值 API +
  TabSpace/MenuExtras；新增控件级公式（`push_button_height`/`push_button_h_padding`/
  `line_edit_height`/`icon_button_size`/`spin_box_height`/`progress_bar_height`/
  `slider_row_height`/`switch_button_size`/`tab_width_base`/`button_box_segment_padding`）+
  `APP_FONT_LINE_HEIGHT=24`；模块文档表补两节。
- `widgets/src/buttons.rs`：PushButton 高/内边距按公式（普通值不变）、IconButton 外框
  `icon+12`、ButtonBox 段宽按模式 10/8。
- `widgets/src/inputs.rs`：行输入 30/36、spin 34/40。
- `widgets/src/progress.rs`：`progress_height_for(mode, text)`（36/12 紧凑），渲染改用。
- `widgets/src/selectors.rs`：`SliderMetrics`（柄长/厚/行高随模式）、`slider_handle_offset_for`、
  `outer_size_for(mode)`；绘制/拖拽全部走 metrics。
- `widgets/src/tabbar.rs`：`tab_width_for` / `tab_paint_rect_for` / 条高/命中高随模式；
  状态机（press/drag/measure）穿 mode。
- `widgets/src/window.rs`：`menu_width_for_items_for` / `menu_width_for_text_for`
  （extra 60/52），TitlebarMenu 渲染用当前模式。
- `gallery/src/main.rs`：SizeMode 页重排——标题 + 说明/HiDPI 行 + 样例（带当前尺寸标注）+
  切换器 + 双表（PM 指标 16 行 / 控件 sizeHint 10 行，当前列整列高亮）+ 固定值段；
  样例进度条补 `format("45%")`（文本态 40/36）；图标钮改非 flat 面板（匹配 Qt DIconButton）。
- `tools/regression-pages.tsv` SizeMode 行重写；`tools/regression-shots/{,dark/}SizeMode.png`
  重截（dark/SizeMode 首次入库）；`tools/regression-known-issues.md` T59 小节。
- 探针：`tools/probe/t59_sizemode.cpp`（新，≈600 行；含 TabBar subclass 读 tabSizeHint）。

### 验收证据（本会话实测）

- `cargo test --workspace` **344 绿**（18+25+20+281；widgets +3 单测）。
- `bash tools/oracle.sh --gallery --pages SizeMode` 与 `--dark` 重截。
- `grep -qE '^SizeMode\|[^|]*\|pass\|' tools/regression-pages.tsv` → pass。
- `bash tools/click_tour.sh --page SizeMode` → ok（0 崩/0 早退）。
- 实机点按 普通→紧凑→普通（xdotool 371,356 / 311,356）无 panic；样例与表格即时切换
  （截图 `/tmp/t59-live-after-click2.png`、`/tmp/t59-live-roundtrip.png`）。
- 样例行逐像素对 Qt 探针：DSwitchButton 普通/紧凑 **mean 0.09 / 0.13，max 12，>12 = 0**；
  QProgressBar 普通 mean 1.04（T40 文本栅格化残差）、紧凑 3.2（文本 + 渐变 ±1）。

## 环境/方法教训（增量）

- **PM 值可能是“最小/下限”而非实际值**：凡 DSizeModeHelper 常量，先在探针里量控件
  sizeHint 再写公式；`PM_ButtonMinimizedSize`/`PM_TabBarTabHSpace` 都是这种。
- **`.reference` 源码 ≠ 本机二进制**：MenuVMargin/MenuButtonIndicator 两处已证；探针里同时
  打印 `pixelMetric` 与控件 sizeHint，别只读源码。
- **QCommonStyle 级指标也会随模式变**（发行版补丁）：新增模式敏感指标时必须两模式全表打印，
  不能只看 `DSizeModeHelper::element` 调用点。
- **DTabBar::tabSizeHint 是 protected**：探针里派生子类暴露（`TabBarProbe`）。
- **DIconButton flat 与非 flat 的 sizeHint 不同**（iconSize vs max(最小高, icon+12)）：
  页面比较尺寸时先确认 flat 特征。
- **页面双表别塞“当前值”列**：右侧会被窗口裁掉（本页 1000 宽、内容 ~760），改为当前列
  整列高亮即可；长指标名会折行压到下一行（行高固定时重叠），名字要控制在 ~200px。

## 并发现场（下一会话必读）

- HEAD = `5583ce0`（T58 已提交）；本会话改动**未提交**（widgets/gallery/probe/docs/截图，
  见下方 `git status`）。提交前先 `git log -1` + `git status`，避免覆盖并行会话。
- `/tmp/t59b/`（探针 1x 亮全量 + 1.5x + 2x 日志/grab）、`/tmp/t59f/`（含 ButtonBox/ToolButton）、
  `/tmp/t59j-*`（页面四态截图）、`/tmp/t59-live-*`（实机切换）——重跑探针 + gallery 可重建。
- `task verify` 仍可能假超时（600s），手动跑 verify 命令串再 `task done`。

## 下一步精确动作（M10 → T60 LCDNumber）

1. 读账本（`relay.js task list` 应显示 T60 LCDNumber todo），按 T58/T59 SOP：探针取真值 →
   实现 → diff → 四件套验收 → `task done`。
2. T60 目标：七段斜边 AA（现 meanΔ 1.7/255、>40 像素 33/3477 集中在斜边）→ **meanΔ≤1.0 且
   >40 像素≤10**；浮雕线 +0.5px 对齐复核。QLCDNumber 真值见 PLAN 速查（T33：segLen 26 /
   厚 5 / 步进 31 / 偏移 (12,6)、Filled 段 + Light/Dark 1px 浮雕、painter translate(0.5,0.5)）。
   探针可复用/改写 `tools/probe/t33_lcdnumber.cpp`（如存在）；斜边残差先量化 AA 覆盖带
   （gpui PathBuilder fill vs Qt 扫描线），必要时按扫描线偏移 0.5px 或分条绘制。
3. T60 之后 T61 全量收尾（`oracle.sh --all` 16/16、README/known-issues 更新关闭已消解条目、
   深色全套、交接）。

## 风险与阻塞

- GUI 独占：oracle/click_tour/实机点击不要并行；截屏前 `pkill -x gallery` + 指针移开。
- 本会话改动含**全库紧凑模式尺寸**：其他页面在普通模式像素不变（已 cargo test + 抽查），
  但 T61 全量截图时若发现某页紧凑态异常，先查该控件是否用了 `button_minimized_size` 旧语义。
- 文本光栅化差异（swash vs Qt）仍是 Out of scope；DCI/SVG 残差 ≤1 级。

## 上下文指针

- 真值/证据：`/tmp/t59b/`、`/tmp/t59f/`；探针 `tools/probe/t59_sizemode.cpp`。
- 回归：`tools/regression-shots/{,dark/}SizeMode.png`、`tools/regression-pages.tsv` SizeMode 行、
  `tools/regression-known-issues.md` T59 小节、PLAN「T59 决策」。
- 账本：T59 done；T60/T61 见 `.relay/plan.json`。
