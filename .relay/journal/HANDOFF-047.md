# HANDOFF-047（会话 #43 → 下一会话）
日期：2026-11-30  基线：git main @ `4050c74`（T54 交接）+ 工作树中的 T55/T56 改动（**未提交**）
本会话：T56（Widget）完成并手动验收；M9 进度 8/9。

## 一句话状态
**T56（Widget 页 DCalendarWidget）done**：探针 `tools/probe/t56_widget.cpp` 把 QCalendarWidget
固定为 golden 的 **392×337** 后与 golden 13-Widget **0 像素差**（mean 0/max 0），据此全量重写
页面自绘；对探针逐像素：日历亮 **meanΔ0.78** / 暗 **0.77**、导航 hover **1.27** / press
**0.73**、年编辑框 3.45。cargo test **335 绿**、oracle Widget 亮/暗重截、TSV pass、
click_tour ok。下一可用任务：**T57（FileDialog）**（M9 最后一个页面）。
⚠️ 工作树同时含 T55 的未提交改动（window.rs/lib.rs/Window 截图/探针 t55）；本会话**没有 commit**。

## 本会话完成（T56 Widget 页）
### 探针与真值（`tools/probe/t56_widget.cpp`，亮 /tmp/probe/out56、暗 out56d）
- 建立 `DApplication` + `QCalendarWidget` 宿主（1542×800），`setCurrentPage(2026,11)` +
  `setSelectedDate(2026-11-29)`，再 `setFixedSize(392, 337)`、`setFocusPolicy(Qt::NoFocus)` +
  `view->clearFocus()` + `qApp->setActiveWindow(...)`（否则 grab 里选中圆是 40×40 带白色焦点环）。
  此配置下 **cal-light.png 与 golden crop (1088,70)-(1480,407) 逐像素相同（mean 0 / max 0）**。
- **几何**：日历 392×337 = 7×56 + 导航 58 + 周标题 40 + 5×40 + 末行 **39**；导航 margins 9；
  prev/next geom (9,9)/(347,9) 36×40（最小 36×36 被拉高）；月按钮 (127,9) 76×40、年按钮
  (203,9) 62×40（十一月/2026）；周标题分隔线 y=96..97、x=9..381（373 宽、#F3F3F3）。
- **字体/文字**：月/年 18px **Normal**（`[year font] px=18 weight=400 height=26 ascent=21`），
  月 advance 54、年 40；单元格 16px（height 24 ascent 19）。Qt ink：月名 x131..181、年号
  x207..245、周标题首格 x12..43/y72..86、日号 “26” x19..36/y113..124（均在 56×40 cell 内居中）。
  贴着字形看，Source Han Sans 18px 的左侧留白比 gpui 的 Noto CJK 多 3px。
- **配色**（亮/暗）：Text = rgba(0,0,0,178) / rgba(255,255,255,178)（叠底后 77 / 190）；
  非本月 = Disabled Text（light rgba(0,0,0,71)）；周末/选中 = runtime accent（light #1F6EE7 /
  dark #024CCA，opaque）；HighlightedText light 白 / dark #F1F6FF；日历整块背景 = Base
  （light #FFFFFF / dark #282828，无 header 底色）；分隔线 = FrameBorder×0.05（#F3F3F3/#323232）。
- **交互态**（prev/next 与月/年按钮共用 chameleon CE_ToolButtonLabel）：hover 底 =
  Button∓10L（#CECECE / #565656）、press 底 = adjustColor(Button,−20L,+20S) 混 highlight
  α0.1（#A3ABC3 / #30385F，theme 的同函数在无彩色 H=−1 分支不产生蓝调 → 硬编码），press 时
  字形 = accent；**底色画在按钮 rect 内缩 1px 的圆角矩形（radius 8）里**（label.rect.adjust(fw)）。
  图标 = 16×16 盒 @(10,12)、45° 折线 1.5px、墨迹按钮内 x13..21/y12..27；hover/press 时
  图标颜色 = Text α（随底叠色）。
- **月菜单**：QMenu 162×400，锚 = 按钮 bottomLeft + (0,1)（实测 relToBtn=(0,40)，即日历
  y=49），12 项 32 高、padding 8。
- **年编辑器**：原位 QSpinBox，geom (203,9) 108×40，`maximumWidth=108`、`sizeHint 135×38`；
  行编辑区 81 宽、2px ring = adjustColor(Highlight,−10L)（#1662D4 / #0246B4）、左圆角 8、
  右角被裁（角上露 Base 3..4px）；选中块 = accent、x13..48（4 位×9px）、y8..31；
  文本 16px/24 起点 (13,8)；分隔线 y=20、x81..107（#DADADA）；上下 45° 折线墨迹 x89..99、
  y6..11 / y27..32；上半 +1 / 下半 −1。
- **日期格**：选中/今日圆 = cell 取宽=高、moveCenter 后 adjusted(1,1,−1,−1) → 直径 = 行高−2
  （40 行 → 38、末行 39 → 37），左上 = cell+(9,1)（抗锯齿椭圆）；文字居中，通式
  top = floor((row_h−24)/2)（40→8、39→7，末行比固定 8 高 1px 的写法要抬 1px）。

### 推翻的 T32 结论（PLAN/known-issues 已同步）
1. 控件宽 **392**（7×56），不是 391 / 列距 55.86（T32 按字心测列距的误差）；
2. 月/年按钮 **18px Normal**，不是 16px Bold；
3. 年按钮 = **原位 QSpinBox**，不是弹层（旧实现的 Years 列表已删）；
4. 非本月 = **Disabled Text**，不是 PlaceholderText（周末色被它覆盖的优先级结论仍成立）。

### 实现（本会话改动）
- `gallery/src/main.rs`：删除 T32 Widget 段（4502–5211），换成新段（~1180 行）：
  - 常量：`CAL_W 392 / COL 56 / NAV 58 / HEADER 40 / ROW 40 / LAST 39 / NAV_MARGIN 9 /
    NAV_BTN 36×40 / NAV_TEXT 18/26 / DECO 22 / INDICATOR 18 + GAP 4 / YEAR_EDIT 108(81+27) /
    16px/24 / CJK 18 / digit 10 / edit digit 9 / 1752..9999`。
  - 日期算法保留（网格/加月/裁日/配色优先级），新增 `cal_nav_group`（组左/月宽/年宽）、
    hover/press 色、ring 色、`CalPopup::Months` 单弹层。
  - `calendar_widget`：4 个导航按钮（底色 inset 1 + 折线 canvas）、年编辑器（track_focus +
    on_key_down：Esc/Enter/Backspace/数字 + 全选态、上下步进点击区、selection/caret/文本层，
    环形 border 2px）、周标题行 + 2px 分隔线、6×7 日期格（选中圆 + 文本 top floor 居中）、
    原点记录 canvas。
  - `build_widget_page`：页头/面板/静态图不变；根层记录 root origin/size；月弹层复用
    `TitlebarMenu`（162×400）锚在 cal_origin+group_left、y=+49 并夹进内容区；Dismiss 层
    **只在月菜单**启用（QMenu grab：点外部只关菜单）；年编辑无 Dismiss（点其它控件先 commit、
    点空白不提交——已知简化）。
  - 文本补偿：nav 文本 `.pl(3)`（Qt 字形左侧留白差）；`whitespace_nowrap()` 防 “2026”
    （advance 40.4 > 40px 盒）折行；年按钮指示器 +2px（探针 ink 相对月按钮多 2px）。
  - 单测新增 `nav_group_matches_probe_geometry`、`widget_geometry_matches_golden`；
    “非本月 → PlaceholderText” 注释改为 Disabled Text。
- `tools/probe/t56_widget.cpp`：新增（亮暗两轮，含日历 grab/模型 cell 配色/导航 hover/press/
  月菜单/年编辑框/年按钮的 QSpinBox 切换）。
- 证据：`tools/regression-shots/{,dark/}Widget.png` 重截；
  `tools/regression-shots/extra/Widget-{month-popup,menu-dark,year-edit,year-edit-dark,hover-prev,press-prev,next,day}.png`
  刷新（旧的 Widget-year-popup.png 已删除——年不再弹层）。

### 验收证据（本会话实测）
- 探针 vs gallery 日历（392×337，对 `/tmp/probe/out56{,d}/cal-*.png`）：
  - 亮：meanΔ **0.778** / max 178 / >12 **3929 px**（≈3%）；暗：**0.770** / 150 / 4075。
    残差全部集中在 16/18px 文本的 subpixel-AA（字 bbox 与 Qt 相同，仅边缘彩边不同）。
  - oracle 重截与直接 `--screenshot` 的日历 **亮度通道逐像素 0 差**（RGB 差来自窗口落点
    奇偶导致的 subpixel 相位，属截图环境噪声）。
- 导航交互态（实机 scrot vs 探针）：hover meanΔ **1.27**（gt12 30）、press **0.73**（gt12 29），
  底色/字色逐像素一致；年编辑框（暗）meanΔ 3.35（亮 3.45；ring #0246B4 逐像素、text AA 为主）。
- 月菜单：几何/项 ink 与探针逐像素对齐（item0 ink (33,17)-(60,30) 完全相同）；面板色走
  TitlebarMenu 的 T54 近似（亮 #F8F8F8 vs Qt #FBFBFB、暗 #252525 vs #242424 → 亮 meanΔ4.4 /
  暗 3.0，均含文字 AA）。
- 交互实测（实机）：月份菜单打开/选项（七月换月正确）、点外部只关菜单、年编辑器
  （全选蓝块 → 输入 2027 → Enter 提交；Esc 取消；↓ 2027→2026、Enter 生效）、◀/▶ 换月、
  日号点选（8/10 圆点移动）、hover/press 视觉。
- `cargo test --workspace` **335 绿**（18+19+20+278）；`tools/oracle.sh --gallery --pages
  Widget`（亮/暗）重截；TSV Widget 行重写为 T56 全量注记（pass）；`tools/click_tour.sh
  --page Widget` → ok（崩溃 0 / 提前退出 0 / 跳过 0）。

## 探针/环境教训（增量，重要）
- **截图前必须 `pkill -x gallery`**：`capture_and_exit` 用 `wmctrl -l` 按标题找窗口，
  若还有上一个 gallery 实例，`scrot` 会截到**旧窗口**（本会话曾因此把 dark 截图截成亮色）。
- **悬停会进截图**：`--screenshot` 是抓实屏，指针落点若在控件上会带 hover 态；截图前
  `xdotool mousemove` 到屏幕角落（capture_and_exit 自己也会把指针移到右下角）。
- **scrot 位置奇偶会影响文本 subpixel 彩边**：同一二进制两次 `--screenshot` 可能只有 RGB
  彩边不同、亮度通道逐像素相同；逐像素验收以亮度或同源截图为基准，别被彩边差异误导。
- 探针 grab 的选中圆若出现白圈/40×40：是 Qt 焦点框 + 未拉伸布局；加
  `setFocusPolicy(Qt::NoFocus)` + 清 view focus + `setFixedSize(392,337)`。
- 月按钮真实 press 会进 `QMenu::exec` 阻塞探针（>3min）→ 用
  `menu->popup(button.mapToGlobal(rect().bottomLeft()) + (0,1))` 手动弹。
- 年编辑框的 ring/selection 必须在**按钮新的 group_left**下取景：月份变为 2 字后组左从
  127 → 136（本会话第一次裁剪偏 9px，误判 ring 缺失）。
- `xdotool type` 送数字可触发 gpui `key_char`（年编辑器输入实测）；Enter 用 `key Return`。

## 并发现场（下一会话必读）
- 工作树在 HANDOFF-046 的 T55 未提交改动之上，又叠加本会话 T56（gallery/main.rs、探针、
  截图、TSV/known-issues/PLAN）。HEAD 仍是 `4050c74`。
- 若下一会话发现别的未提交改动（多会话共写），先 `git log -1` + `git diff` 核对；T55/T56
  以本 HANDOFF + PLAN「T55/T56 决策」为准。
- `task verify` 仍可能假超时（HANDOFF-038）；本会话直接手动跑完 verify 命令串，走 `task done`。

## 下一步精确动作（T57 FileDialog，M9 第 9 页）
1. `.relay/PLAN.md`「T57」+ T27 决策：FileDialog 是 QFileDialog 薄封装，视觉按 collections
   `DFileDialog_1/_2.png` 逐像素测量（T27 已实现 0.72 预览版）；本轮按 T56 SOP 用
   dtk6widget 探针取真值，核对 T27 的 1074×658 几何、侧栏/工具条/页脚、过滤器布局。
2. 探针建议 `tools/probe/t57_filedialog.cpp`（QFileDialog 非 native？dtkwidget 的
   DFileDialog 需要 DApplication + DTK 主题；亮暗两轮；抓工具条/侧栏/内容/页脚各状态）。
3. 逐像素对齐 → 修复 → 四件套验收；`task done T57`；TSV FileDialog 行、PLAN 决策、
   HANDOFF-048；M9 全部完成后勾选 M9。
4. M9 之后 M10：Icons/SizeMode/LCDNumber + 全量回归 + README/known-issues。

## 风险与阻塞
- GUI 独占：oracle/click_tour/实机点击不要并行；截屏前按上面的 pkill + 置顶流程。
- 文本光栅化差异（subpixel AA）不可能逐像素消除，已按项目 Out of scope 记录；
  验收以亮度通道/结构对齐 + meanΔ 量化。
- 月菜单面板色是 T54 的已知近似（不透明 Window 色替代 Qt window α0.3 + 背景模糊）。

## 上下文指针
- T56 真值：`tools/probe/t56_widget.cpp`、`/tmp/probe/out56{,d}/`、`/tmp/probe/out56{,d}.log`；
  golden `/tmp/golden-13-Widget-crop.png`、`tools/golden/13-Widget.png`。
- 回归证据：`tools/regression-shots/{,dark/}Widget.png`、
  `tools/regression-shots/extra/Widget-*.png`。
- 实机交互截图（未入库）：`/tmp/t56/live-*.png`、`/tmp/t56/dark-*.png`。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/oracle.sh`、`tools/click_tour.sh`。
