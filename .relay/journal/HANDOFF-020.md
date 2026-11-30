# HANDOFF-020（sess_567dfd0e / 会话 #21 → 下一会话）
日期：2026-11-29  基线：git main @ 7dac508（T30 之后）
本会话提交：`7dac508`（T30：gallery Menu 页 + 回归报告 13/16 + oracle §4 TSV 驱动）

## 一句话状态
本会话完成 **T30（Menu 页）**：四张 DMenu 静态菜单卡（collections 官方原图）+
DMenu.png 悬停描边往返动画 + 区域右键 QMenu，浅/深截图与交互实测通过；
`tools/regression-pages.tsv` 的 Menu 已置 pass，报告 **13 通过 / 3 占位 / 0 缺失**。
**M5 仍未完成**，还剩 **T31（RubberBand）/ T32（Widget/日历）/ T33（LCDNumber）/
T34（页面滚动统一）**；全部完成后重跑 `bash tools/oracle.sh --all` 并核对 16/16。

## 本会话完成（含证据）
- `gallery/assets/`：collections 原图 5 张（`dmenu-picture-1..4.png`、`dmenu.png`，
  448×982/448×962/408×506/784×252/1120×778），显示尺寸照 menuexample.cpp
  `setFixedSize` + `ScaledContents`：182×400 / 182×391 / 162×211 / 350×113 / 550×373。
- `gallery/src/main.rs` `build_menu_page`（约 +330 行）：
  - 三卡 `items_end + justify_evenly` 复刻 Qt `HBoxLayout` 固定宽项的均分
    （golden 实测首尾也有 ~248px 间距，不是靠左/靠右）；中间 30、图 4 居中、
    70、DMenu.png、30。
  - 悬停描边：`with_animation("dmenu-stroke", 2s repeat)` + 三角波
    `dmenu_stroke_opacity`（前 1s 255→0、后 1s 0→255），canvas 画
    `QColor(15,207,255)` 折线 (76,236)→(278,236)→(278,136)→(537,136)→
    (537,345)→(76,345)→(76,236)，(370,202) 文本「右键点击空白区域」；
    初始不画（golden 无描边）；离开/关闭菜单恢复满 alpha。
  - 右键命中区 `QRect(278,136,259,100) ∪ QRect(76,236,461,109)`；弹出
    `TitlebarMenu`（9 项 + 2 分隔线 + 3 子菜单箭头），点项/点外关闭；
    弹层为内容区 absolute 面板，越界回拉；子菜单只画箭头（同 T25）。
  - 坐标：`MouseDownEvent.position` 是**窗口坐标**（非屏幕坐标）；两个 canvas
    prepaint 分别记录 image/root 的 window 原点，右键时换算。
- gallery 单测 2 个（`menu_page_tests`：命中区矩形并集、三角波相位）；
  `cargo test --workspace` 全绿 **294** = gallery 2 + icons 19 + theme 20 + widgets 253。
- 回归：TSV Menu→pass；`tools/oracle.sh --report` 的 §2/§4 改为 **TSV 状态驱动**
  （`gap_content`/`gap_task` 只给已知 4 页文案；占位清空后自动输出「无」）；
  报告 13 通过 / 3 占位 / 0 缺失。
- 证据：`tools/regression-shots/Menu.png`（正式首屏截图）、
  `tools/regression-shots/extra/Menu-hover.png`（6 帧连拍中 alpha 最大者）、
  `tools/regression-shots/extra/Menu-popup.png`（右键菜单展开）。
  实测：悬停后描边 alpha 0.84→0.2 衰减、2s 往返；菜单关闭后描边回到满 alpha。
- 验证：`cargo build -p gallery --quiet && timeout 30 ./target/debug/gallery
  --page Menu --screenshot /tmp/t30-menu.png && test -s /tmp/t30-menu.png` → 通过。
- 深色对照 `/tmp/t30-menu-dark.png` 正常（静态图本身固定浅色，与 Qt 行为一致）。

## 关键决策与死路（本会话新增，已同步 PLAN.md T30 决策）
- 静态资源直接拷贝 + 固定尺寸拉伸（`ObjectFit::Fill`），不做重绘；卡片布局用
  `justify_evenly`（Qt 实测是均分剩余空间，首尾也有间距）。
- 描边动画用 `with_animation` 2s repeat + 三角波（Qt 是两条 1000ms 动画由
  finished 反向接力；gpui 一条 2s 等价）。`opacity` 包住 canvas+文本，alpha 同步。
- 右键菜单状态放 Gallery 字段（`menu_*`），不用 gpui popup 窗口；弹层点击外关闭用
  全屏透明层（第一下只关菜单，与 QMenu popup 一致），越界按估算尺寸回拉。
- **坑**：`MouseDownEvent.position` 是窗口坐标，不是屏幕坐标；一开始按屏幕坐标
  减 image 原点，右键永远落在区域外。canvas 记录原点后修好（debug 用
  `eprintln!` 验证后已删除）。
- **坑**：`with_animation` 的 paint 闭包在 gpui-pre 0.3.14 里 prepaint 返回 `T`、
  paint 收 `T` 值（不是 `&mut T`）；写成 `&mut ()` 会 E0308。
- MCP `relay_note` 仍把会话记成 `[M5·#9]`；本会话已手工把 findings 行改为
  `[M5·#21]`（正文原带 `[M5·#21]`）。

## 为下一任务预采的真值（本会话顺手测量 golden，避免重复调查）
- **Widget / DCalendarWidget（T32）**：golden 13-Widget.png 顶部是**实时日历**：
  内容 bbox x 1026..1536（宽 510，居中）+ y 91..553；标题行（◀ /「十一月⌄ 2026⌄」/ ▶）
  y≈92..109；周标题（周一…周日）y≈142..157；6 行日期中心间距 **40**
  （189/229/269/309/349/389）；周末与今日强调色实测 **#1F6EE7**
  （31,110,231，本机 accent；注意 PLAN 速查表写的是 Highlight #0081ff，
  现有组件用 `palette.highlight()`，T32 决定跟 palette 还是硬编码并记录）；
  今日 29 为实心圆（bbox 约 1389..1425+，直径 ≈36–40）+ 白字；非本月日期为
  PlaceholderText。日历下 50 spacing 是 `DCalendarWidget.png`(550×406) 静态图
  （内容是 deepin 日历 App 截图，不是控件规格图）。**注意**：collections 的
  Widget 页实际还堆了 DTableWidget(504×252) 和 DMPRISControl 两个子示例在
  日历图之下（pagewindow 对每个 example 都 doLayout 一次）；golden 首屏只看到
  日历，T32 范围按账本只做 DCalendarWidget + 静态图，其余记为已知简化。
- **LCDNumber（T33）**：golden 14-LCDNumber.png 顶部 82×64 的 QLCDNumber
  水平居中（08 墨迹 bbox x 1256..1310 / y 92..142，宽 55 高 51，中心 x≈1283）；
  七段是**细描边**（不是实心块），墨色实测 **#4D4D4D**（= Text 70% on white）；
  背景透明/Base。下方 30 spacing + `DLCDNumber.png`(568×444)（内容是 deepin
  时间设置 App 截图，含「09:40:15」七段样张），再 20 底部（lcdnumberexample.cpp）。
- **RubberBand（T31）**：rubberbandexample.cpp：垂直布局 = stretch +
  `DRubberBand.png`(550×356) 居中 + 30 bottom；鼠标 press 记录 origin 并
  `DRubberBand(Rectangle, this)` 显示，move `setGeometry(QRect(origin,pos).normalized())`，
  release `hide()`。golden 静态图里**没有**橡皮筋框（需要运行时拖拽才出现）→
  T31 必须跑 X11 oracle：进入页面后在示例区按下并拖拽，`grab`/scrot 截取
  in-drag 帧，采样 QRubberBand 的填充色/边框色/线宽（DTK 平台主题可能不是
  Fusion 点线）；`DRubberBand` 在 dwidgetstype.h 里是 QRubberBand 的 typedef。

## 下一步精确动作
1. 认领 **T31**（RubberBand）。资源 `examples/collections/images/example/DRubberBand.png`
   → `gallery/assets/drubberband.png`；页面放 550×356 静态图（居中，底部 30）。
   交互：在图上 `on_mouse_down/move/up` 画拖拽矩形（半透明填充 + 1px 边框，
   颜色按上条 X11 oracle 采样）；释放隐藏。完成后 TSV RubberBand→pass，
   `bash tools/oracle.sh --report`。
2. **T32**：DCalendarWidget 复刻 + 550×406 静态图；网格/星期映射写纯函数
   （周一开头、周日/周未蓝、跨月灰、今日圆）并加单测；截图用固定日期
   （2026-11-29，与 golden 同日；不要依赖系统时钟漂移）。
3. **T33**：QLCDNumber 82×64 两位「08」七段几何（细描边 #4D4D4D）+ 568×444
   静态图；七段表/数字映射写纯函数加单测。
4. **T34**：按 Tooltip/Window 的 `h(725)+min_h_0+flex_shrink_0` 统一所有页根
   （本页已用 `h_full + 内层 flex_shrink_0`，可作参考）；逐页 wheel 验证。
5. 全部完成后：`bash tools/oracle.sh --all`；确认 16/16 通过、更新报告与 README
   状态；关闭 M5（勾选 PLAN.md、`relay.js complete`/state→done、写 RELAY:EXIT）。

## 风险与阻塞
- runner（`relay.js --profile zcode run …`，pid 492704）仍持 `.relay/chain.lock`；
  CLI verify 会等锁超时 → 本地跑 verify 命令后用 MCP `task set … done`（本会话如此）。
- 截图是 GUI 独占操作：跑 `--all` / 交互采样时不要与其他截图会话并行；
  `--all` 会先 `pkill -x gallery`。
- 不要用 `pkill -f target/debug/gallery`（会误杀自身 bash）；用 `pkill -x gallery`。
- 右键坐标要按**窗口坐标**换算（gpui 事件语义），不要再减屏幕坐标。
- `--scale 2` 在 1080p 屏窗口被截到 664 逻辑 px；紧凑模式不是 golden 基准。
- `.relay/board.*`、`.relay/config.json`、`.relay/runs.jsonl` 是 runner 产物，
  本会话未提交；如需重渲染看板由 runner/下一会话决定。

## 交接登记备注
- MCP `relay_note` 的会话号仍可能误记为 #9；若发生按前例手工修正
  `.relay/state.json`（#21 置 done/HANDOFF-020.md）并把 findings 行前缀改为
  `[M5·#21]`。
- 本会话 code+docs 提交 `7dac508`（gallery/assets、main.rs、README、tools/*、
  regression-report、Menu 截图与 extra 证据）；`.relay/*` 另行 docs 提交。

## 上下文指针
- T30 代码：`gallery/src/main.rs`（搜 `Menu 页（T30）` / `build_menu_page` /
  `menu_page_tests`）；资源 `gallery/assets/dmenu*.png`
- 回归：`tools/regression-pages.tsv`（Menu 行）、`regression-report.md` §2/§4、
  生成器 `tools/oracle.sh` 的 `gap_content`/`gap_task`
- 剩余页真值：`.reference/dtkwidget/examples/collections/{rubberbandexample,
  widgetexample,lcdnumberexample}.cpp` + `images/example/{DRubberBand,
  DCalendarWidget,DLCDNumber}.png`
- 测试入口：`cargo test --workspace` / `cargo test -p gallery` / `cargo test -p widgets`
- 截图入口：`./target/debug/gallery --page <Page> [--dark] --screenshot /tmp/x.png`
  （自动置顶、退出 0）；交互采样用 `xdotool` + `scrot -a <x>,<y>,1000,760`
