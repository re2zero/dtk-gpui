# HANDOFF-021（sess_2fae2eb8 / 会话 #22 → 下一会话）
日期：2026-11-29  基线：git main @ b3d99fa（T31 之后）
本会话提交：`b3d99fa`（T31：gallery RubberBand 页 + 回归 14/16 + 已知差异）

## 一句话状态
本会话完成 **T31（RubberBand 页）**：DRubberBand.png 550×356 静态图（stretch +
底部 30）+ 鼠标按下/拖动/释放框选；X11 oracle 差分实测 QRubberBand 只有 1px
accent 30% 描边、无填充。浅色截图与交互实测通过，`tools/regression-pages.tsv`
RubberBand 置 pass，报告 **14 通过 / 2 占位 / 0 缺失**，全仓 **297** 测试绿。
**M5 仍未完成**：还剩 **T32（Widget/日历）/ T33（LCDNumber）/ T34（页面滚动统一）**；
全部完成后重跑 `bash tools/oracle.sh --all` 并核对 16/16。

## 本会话完成（含证据）
- `gallery/assets/drubberband.png`：collections 官方原图（1140×786）原样拷入。
- `gallery/src/main.rs` `build_rubberband_page`（约 +283 行）：
  - 页面 = 标题「DRubberBand」+ Qt 描述文案 + 交互提示 + 示例区
    （`stretch + 550×356 图居中 + 底部 30`，对齐 rubberbandexample.cpp）。
    与 Qt 的差异：Qt 示例页有 292 宽描述栏 + DFrame，gallery 内容区仅 799 宽
    放不下，按 gallery 统一页头处理（已记入 regression-known-issues.md）。
  - 交互：press 记录局部起点并置 `rb_dragging`，move（`event.dragging()`）更新
    终点，up / up_out 隐藏；矩形 = `rubberband_rect()`（QRect normalized 语义）。
    局部坐标 = 鼠标窗口坐标 − canvas prepaint 记录的示例区窗口原点。
  - 描边：`PathBuilder::stroke(px(1.))` 画矩形，颜色 `rgba(0x1F6EE74D)`
    （本机 accent #1F6EE7 × 30%），无填充；路径坐标 **+0.5px 半像素对齐**，
    否则 1px stroke 跨 3 行抗锯齿（拟合 α≈0.15）糊成软线。矩形按示例区
    bounds 钳制，拖出区域不会画到侧栏。
- 单测：`rubberband_page_tests` 3 个（normalized 正/反/混合方向、轴向/零拖拽、
  描边 α=77/255）；`cargo test --workspace` 全绿 **297** =
  gallery 5 + icons 19 + theme 20 + widgets 253。
- **oracle 实测证据**（Qt collections RubberBand 页，`/tmp/rb-drag.png` vs
  `/tmp/rb-after.png`）：拖拽中与释放后差分只落在矩形周长（1700 px），
  内部 42336 像素 **零差异** → QRubberBand 无填充；描边像素最小二乘回归
  color=(30,109,229)=本机 accent #1F6EE7、α≈0.28（Qt 30% 不透明度）。
  金标静态图里的淡蓝框/对勾是 PNG 内容，不是控件。
- gallery 交互证据：`tools/regression-shots/extra/RubberBand-drag.png`
  （拖拽中，框 281×151 @窗口 (420,430)）与 `RubberBand-after.png`（释放后，
  差分归零）；正式回归截图 `tools/regression-shots/RubberBand.png`（1000×760）。
  实测：框线单行 1px、内部零变化、释放立即消失。
- 回归：TSV RubberBand→pass；`tools/oracle.sh --report` → 14/2/0。
  README 更新为 14/16、gallery 5 单测。
- 验证：`cargo build -p gallery --quiet && timeout 30 ./target/debug/gallery
  --page RubberBand --screenshot /tmp/t31-rubber.png && test -s ...` → 通过。

## 关键决策与死路（本会话新增，已同步 PLAN.md T31 决策与规格速查）
- 描边真值只能靠 **运行时 oracle 差分**（golden 静态图里没有控件，图内的框是内容）。
- QRubberBand 无填充、1px 描边、Highlight（本机 accent）30% 不透明度；
  `palette.highlight()` 仍是 #0081FF，本页按 oracle 硬编码 #1F6EE7。
  T32 的周末/今日蓝会遇到同样的选择（handoff-020 预采也是 #1F6EE7）。
- gpui 1px stroke 要 +0.5px 对齐才是清晰单行；Qt 是单行 0.28α + 内侧 0.10α 余晖。
- **编译坑**：`on_mouse_down/up` 闭包参数必须全部显式标注
  （`&mut gpui_kit::Window` / `&mut gpui_kit::App`），否则
  「implementation of Fn/FnOnce is not general enough」；同一处理器要注册给
  `on_mouse_up` 与 `on_mouse_up_out` 时闭包不 Copy → 用工厂闭包生成两份。
- `scrot -a` 同名输出已存在时会写 `_000.png`（本会话踩过，分析到旧文件）。

## 为下一任务预采的真值（避免重复调查）
- **Widget（T32）**：`widgetexample.cpp` 证实 Widget 页有 **3 个示例**依次竖排：
  1) `DCalendarWidgetExample`（fixed height **816**）：VBox = 日历（AlignHCenter）
     + spacing **50** + `DCalendarWidget.png` 550×406（AlignHCenter）；
  2) `DTableWidgetExample`（352）：QTableView 504×252（表头周日..周六、6×7）；
  3) `DMPRISControlWidgetExample`（200）：DMPRISControl 居中。
  PageWindowInterface = margins 10、spacing 10、每个示例一个 DFrame（左侧 292
  描述栏 + 竖线 + 示例区）。golden 首屏只露出第 1 个；账本 T32 范围只做
  DCalendarWidget + 静态图，DTableWidget/DMPRISControl 记为已知简化。
- **DCalendarWidget 本体**：它也是 **QCalendarWidget 的 typedef**
  （`include/DWidget/DCalendarWidget` 仅 include dwidgetstype.h），.reference 里
  没有实现源码 → 只能 oracle 实测。handoff-020 已预采（golden 13-Widget.png）：
  金色内容 bbox x **1026..1536**（宽 510，居中）/ y **91..553**；标题行
  （◀ /「十一月⌄ 2026⌄」/ ▶）y≈92..109；周标题（周一…周日）y≈142..157；
  6 行日期中心间距 **40**（189/229/269/309/349/389）；周末与今日强调色实测
  **#1F6EE7**（31,110,231；本机 accent，非调色板 #0081FF）；今日 29 实心圆
  （直径 ≈36–40）+ 白字；非本月日期 PlaceholderText。布局 = 日历 + 50 +
  550×406 静态图（内容是 deepin 日历 App 截图）。
- **LCDNumber（T33）**：golden 14-LCDNumber.png 顶部 82×64 的 QLCDNumber
  水平居中（08 墨迹 bbox x 1256..1310 / y 92..142，宽 55 高 51，中心 x≈1283）；
  七段是细描边（不是实心块），墨色实测 **#4D4D4D**（Text 70% on white）；
  背景透明/Base；下方 30 spacing + `DLCDNumber.png` 568×444（deepin 时间设置
  App 截图，含 09:40:15 样张），再 20 底部（lcdnumberexample.cpp）。
- **RubberBand 可参照的交互代码**：`gallery/src/main.rs` 搜
  `build_rubberband_page` / `rubberband_page_tests`；`widgets/src/imageviewer.rs`
  的裁剪拖拽是同款 press/move/up_out 模式。

## 下一步精确动作
1. 认领 **T32**。资源
   `.reference/dtkwidget/examples/collections/images/example/DCalendarWidget.png`
   → `gallery/assets/dcalendarwidget.png`；读 `widgetexample.cpp`（已预采，见上）。
2. DCalendarWidget 复刻（建议放 `gallery/src/main.rs` 先做页面内自绘；若后续
   要复用再下沉 widgets crate）：
   - 纯函数 `calendar_month_grid(year, month)` → 6×7 `[Option<u32>]`（周一开头，
     `(dayOfWeek+6)%7`），单测覆盖 2026-11（11/1 周日 → 第 0 行第 6 列）与
     闰月/跨年；`calendar_day_grid` 生成 6 行，日格中心距 40。
   - 标题「十一月 2026」+ 左右 ◀/▶ + 月/年下拉箭头；点击换月/换年（state 放
     Gallery 字段）。**固定初始日期 2026-11-29**（与 golden 同日）并允许交互，
     不要依赖系统时钟（截图可复现）。
   - 周末/今日用硬编码本机 accent #1F6EE7（记录同 T31 的选择）；非本月
     PlaceholderText；今日实心圆白字。
   - 布局：页头 + 日历居中 + 50 + 550×406 静态图；窗口 725 高，内容会超出
     → 根先按 `h(px(725.)) + min_h_0 + overflow_y_scroll`（T34 前即可滚动）。
3. 完成后：TSV Widget→pass、`bash tools/oracle.sh --report`、截图证据
   `tools/regression-shots/extra/Widget-*.png`（换月/今日）；`cargo test --workspace`。
4. 再依次 **T33**、**T34**；最后 `bash tools/oracle.sh --all` 核对 16/16，
   更新 README 状态，关闭 M5（勾选 PLAN、relay complete/state→done、RELAY:EXIT）。

## 风险与阻塞
- runner（`relay.js --profile zcode run …`，pid 492704）仍持 `.relay/chain.lock`；
  CLI `task verify` 会误报「验收超时（>600s）」（T31 实测）。先本地跑验收命令，
  再用 MCP `relay_task_set … done`。
- 截图是 GUI 独占操作：`--all` 会先 `pkill -x gallery`；不要与其他截图会话并行。
- 不要用 `pkill -f target/debug/gallery`（会误杀自身 bash）；用 `pkill -x gallery`。
- `scrot -a` 输出文件名已存在时自动改写 `_000.png`，分析前先删旧文件。
- 鼠标事件坐标是**窗口坐标**，减去 canvas 记录的窗口原点才是局部坐标。
- `--scale 2` 在 1080p 屏窗口会被截到 664 逻辑 px；紧凑模式不是 golden 基准。
- `.relay/board.*`、`.relay/config.json`、`.relay/runs.jsonl` 是 runner 产物；
  本会话只提交了 state/plan/findings/board 的最新快照（docs 提交）。

## 交接登记备注
- MCP `relay_note` 仍把时间戳前缀记成 `[M5·#9]`；本会话已手工改回
  `[M5·#22]`（findings 最后一行）。下一会话如遇同样情况照此处理。
- 本会话 code+docs 提交 `b3d99fa`（gallery 源码/资源、TSV、known-issues、
  regression-report、README、RubberBand 截图与 extra 证据）；`.relay/*` 另行
  docs 提交。

## 上下文指针
- T31 代码：`gallery/src/main.rs`（搜 `RubberBand 页（T31）` /
  `build_rubberband_page` / `rubberband_rect` / `rubberband_stroke`）；
  资源 `gallery/assets/drubberband.png`
- 回归：`tools/regression-pages.tsv`（RubberBand 行）、`regression-report.md`
  §2/§4、`tools/regression-known-issues.md`「RubberBand（T31）」
- 剩余页真值：`.reference/dtkwidget/examples/collections/{widgetexample,
  lcdnumberexample}.cpp` + `images/example/{DCalendarWidget,DLCDNumber}.png`
  + `tools/golden/{13-Widget,14-LCDNumber}.png`
- 测试入口：`cargo test --workspace` / `cargo test -p gallery`
- 截图入口：`./target/debug/gallery --page <Page> [--dark] --screenshot /tmp/x.png`
  （自动置顶、退出 0）；交互采样用 `xdotool` + `scrot -a <x>,<y>,1000,760`
