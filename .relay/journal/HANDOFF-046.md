# HANDOFF-046（会话 #42 → 下一会话）
日期：2026-11-30  基线：git main @ `4050c74`（T54 交接）+ 本会话 T55 代码/文档（**未提交**）
本会话：T55（Window）完成并手动验收；M9 进度 7/9。

## 一句话状态
**T55（Window）done**：探针 `tools/probe/t55_window.cpp` 建立四杆 + 实时 DMainWindow +
hover/press + 阴影 + QMenu 真值；四杆亮/暗逐像素校准（bar1/3/4 meanΔ0.3、bar2 8.7），
hover/press 亮态 **meanΔ0 / max 0–1**；cargo test **333 绿**、oracle Window 亮暗重截、
TSV pass、click_tour ok。下一可用任务：**T56（Widget）**，其后 T57 FileDialog。
⚠️ 本会话产物**未提交**（用户未要求 commit）；`git status` 见文末文件清单。

## 本会话完成（T55 Window 页）
### 真值（`tools/probe/t55_window.cpp`，亮 /tmp/probe/out55、暗 out55d）
- **窗口壳**：运行时 `windowRadius()` = **12**（推翻 T25 的 18；18 只是
  `PM_TopLevelWindowRadius` style metric）；`borderWidth=0 / shadowRadius=0`（DXcb），
  可见 1px 8% 边框由内容侧画；独立 ExampTitlebar 才是字面量 **18**。
- **三键字形**：DCI 3x 图层（150×150 画布）→ Qt `SmoothTransformation` 缩放 =
  **整数比面积平均**（3×3 盒式平均与 golden 矩阵逐像素一致；GPU 双线性角/芯值差很远）。
  墨迹：菜单 12×11、最小 12×1、最大 12×9、关闭 10×10，50×50 盒内居中、右缘贴齐。
- **hover/press**：hover = 10% 前景叠 Base（亮 #E6E6E6 / 暗 #3D3D3D，整 50×50）；
  press 保持 hover 底、字形改画 Highlight（亮 #1F6EE7 / 暗 #024CCA）。探针日志里
  `press center=E6E6E6` 是采样点落在字形空隙（看 PNG：底色 230、最小化字形行
  为 31,110,231），hover/press 实现已与 PNG 逐像素一致。
- **布局**：图标槽 42（x=10 边距 + 32 图标，墨迹 11..40）、侧栏钮 48（x=47..95）、
  左区间距 5；bar1/3/4 左区 0、右区 200；bar2 左区被钳 **325 = 530−200−5**。
- **bar2**：背景 = `background.png`（纯黑 α≤0.30 叠层）550×70 at (−10,−5)，
  `setScaledContents` = Hamming 窗 sinc；字幕 `addWidget(QLabel, AlignLeft)` =
  **应用默认字重 Regular 16px**、不换行、超出 label rect **截断**（墨迹尾 312..323）。
- **DShadowLine**：`titlebar_shadow_20px.svg` 只有 stop-opacity、无 fill → **黑色**渐变
  （light .03 / dark .10，20 行到 0；探针首行 241@248 / 33@37）。
- **分隔线**：1px 10% 前景（标题栏底部）；侧边栏 DVerticalLine 是侧栏最后一列 → x=199，
  内容从 200 起；DBlurEffectWidget 无模糊回退 **#D2D2D2 / #202020**（标题栏条带与侧栏体同源）。
- **QMenu**：`popup(optionButton.bottomLeft)` 落标题栏底 −1（rel y=49），面板几何/色值沿用
  T54 真值（radius 12、8% 边框、项高 32、padding 8）。

### 实现（本会话改动）
- `widgets/src/window.rs`：
  - 新增 `resize_area`（预乘两遍面积平均）+ `glyph_image_at`（按 (glyph,color,size) 缓存、
    1:1 贴图），`glyph_element` 不再用 `ObjectFit`（GPU 缩放不对）。
  - `titlebar_left_width` 改为「槽 42 + 5 + 侧栏 48 + 5 + extra」；左侧路径 `.gap(5)`、
    图标槽容器 `.w(42).pl(10)`、侧栏钮 `.w(48).h(48).flex_shrink_0()`。
  - 左侧自定义控件槽 `.w(w).flex_shrink_0().overflow_hidden()`（Qt QWidget 只在自己
    rect 内绘制；bar2 字幕截断靠它）。
  - framed titlebar：`.rounded_tl/tr(18).overflow_hidden()` + 顶部圆角 1px 边框 canvas
    （半径 17.5 内缩 0.5）；`WindowFrame` 内层 `.rounded(12).overflow_hidden()` + 全圆角
    1px 边框 canvas 画在内容**之上**（不占布局）。
  - `titlebar_shadow_color`（**黑** α .03/.10）+ `titlebar_shadow_gradient` 用它
    ——修掉暗色把阴影画成白色叠层的 bug。
  - 模块头按上述真值全量改写；新增/更新 22 项单测（面积重采样、阴影黑、侧栏条带等）。
- `widgets/src/lib.rs`：导出 `titlebar_shadow_color`、`TITLEBAR_FRAME_RADIUS`、
  `TITLEBAR_ICON_OFFSET`、`TITLEBAR_LAYOUT_SPACING`；删 `MENU_ARROW_HALF_*`（T54 遗留）。
- `gallery/src/main.rs`：
  - `movie_titlebar_background(dark)`（Hamming 550×70）+ `xdg_theme_icon`（XDG SVG，
    collections 的 `QIcon::fromTheme` 语义；DCI 不对）。
  - bar2 字幕 Regular 16px + `.left(278.0)`（左区 325）；wrapper 圆角改
    `TITLEBAR_FRAME_RADIUS`(18)。
  - 侧栏分隔线 `.left(sidebar_w − 1)`、内容起点随侧栏、菜单 `.top(tb_h − 1)`、
    侧栏体 `titlebar_sidebar_strip_color`；文案「12px 圆角」。

### 验收证据（本会话实测）
- 四杆 vs 真值（对齐后 tol12）：
  - 亮：bar1/bar3/bar4 **meanΔ0.31 / max21 / 80px 超阈**；bar2 meanΔ8.74（=背景叠色
    ~7 级 + movie-logo SVG 光栅化 + 文本 AA）。
  - 暗：bar1/3/4 **meanΔ0.30**（对**实机 collections 深色**截图
    `/tmp/golden-window-dark.png`）；bar2 meanΔ5.74。
  - 深色必须用实机 collections（`浅色/深色模式` 切换后截图）——探针 `out55d/bar*.png`
    的边框行是伪影（见下）。
- hover/press（bar1 最小化钮，亮）：hover meanΔ**0.0 / max1**、press **0.0 / max0**；
  连顶/底行（219）与字形（#1F6EE7）逐像素一致。
- 实时窗口标题栏 vs `demo-titlebar.png`：buttons 0.51、strip 1.76（#D2 vs 探针 211）、
  icon 3.41（resvg vs QtSvg）、中心标题 5.68（墨迹 bbox 完全相同 (257,18)-(442,33)，
  逐字列级 ±1px）。
- DShadowLine：亮 241→248、暗 33→37（gpui 渐变 ±1 抖动）；分隔线/侧栏分隔线位置逐像素。
- `cargo test --workspace` **333 绿**（16+19+20+278；widgets 新增 3 项）。
- `tools/oracle.sh --gallery --pages Window` 亮/暗重截；`tools/regression-shots/
  extra/Window-{bars,bars-dark,hover-min,press-min}.png` 存证。
- TSV Window 行更新为 T55 全量注记；`grep '^Window|collection|pass'` → pass。
- `tools/click_tour.sh --page Window` → ok（崩溃 0 / 提前退出 0 / 跳过 0）。

## 探针/环境教训（增量，重要）
- **探针深色 frameBorder 伪影**：`t55_window.cpp --dark` 的 `DPaletteHelper::palette()`
  缓存浅色 → bar 边框行 38；实机 collections 深色 = **61**（白 10% over #282828），
  dtkgui 静态表 dark FrameBorder 白 α25/255 亦为 61。深色对照只用实机截图。
- **探针 demo 侧栏体 229 不是 DTK 真值**：那是探针自建 side QWidget 的 palette
  （`sp.setColor(Window,229)`）；DTK 侧栏背景 = DBlurEffectWidget 回退 #D2D2D2/#202020。
- **桌面前台窗口会抢输入**：ZCode 窗口盖住屏幕后，`xdotool mousemove/click` 不再送达
  gallery（`on_hover` 不触发，页面滚动也不动）。截图前用
  `wmctrl -i -r <id> -b add,above` 把 gallery 置顶 + `xdotool windowraise`，完事
  `-b remove,above`；否则 scrot 抓到的是前台应用。
- **scrot 必须 `-o`**（已有教训）：目标存在时会静默写 `_000.png`，分析读到旧图。
- **pkill 用 `-x`**（`pkill -x gallery`），不要 `-f`（会匹配执行它的 shell 自身）。
- 本会话曾误把 `(71,78)` 当作 gallery 固定位置：**每次重启动都要重新 `xwininfo` 校验
  几何**；collections 的窗口在 (688,276)，两者会混淆。

## 并发现场（下一会话必读）
- 本会话开始时工作树已有 T54 的未提交改动（plan/state/gallery/lib/window）+
  `tools/probe/t55_window.cpp` 未跟踪；HEAD=`4050c74`。**本会话没有 commit**。
- 若下一会话发现 `git status` 又出现新的未提交改动（另一会话写同一工作树），先
  `git log -1` + `git diff` 核对，T55 以本 HANDOFF + PLAN「T55 决策」为准合并。
- `task verify T55` 仍会假超时（HANDOFF-038）：已手动跑完 verify 命令串，走 `task done`。

## 下一步精确动作（T56 Widget，M9 第 8 页）
1. `.relay/PLAN.md`「T56」+「T32 决策」：Widget 页 = DCalendarWidget（QCalendarWidget
   typedef）逐像素实测 + 页面内自绘；先读 T32 的列距 55.83/导航 58/字重 BOLD/周末色
   accent/初始日期固定 2026-11-29 等结论，勿重新调查。
2. 探针可复用 `/tmp/probe` 或新写 `tools/probe/t56_widget.cpp`（日历导航/月年菜单/
   日期格状态 × 亮暗）；验收 SOP 与 T55 相同。
3. 验收四件套 + `task done T56`；TSV Widget 行、PLAN 决策、HANDOFF-047。

## 风险与阻塞
- 磁盘与 GUI 独占：oracle/click_tour 不要并行；截屏前按上面的置顶流程。
- 暗色 hover/press 实机截图本会话未重拍（前台窗口抢输入）；亮态已逐像素、暗态颜色由
  同一公式 + 单测覆盖（known-issues T55）。
- 已知简化：菜单子菜单不展开、窗口拖拽不做、合成器阴影用 BoxShadow 近似。

## 上下文指针
- T55 真值：`tools/probe/t55_window.cpp`、`/tmp/probe/out55{,d}/`、`/tmp/probe/out55{,d}.log`、
  `gallery/assets/{movie-background.png,movie-logo.svg}`。
- 实机深色基准：`/tmp/golden-window-dark.png`（collections 切深色后的 Window 页）。
- 回归证据：`tools/regression-shots/{,dark/}Window.png`、
  `tools/regression-shots/extra/Window-*.png`。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、
  `tools/oracle.sh`、`tools/click_tour.sh`。
