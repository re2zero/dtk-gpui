# HANDOFF-022（sess_61c50870 / 会话 #23 → 下一会话）
日期：2026-11-29  基线：git main @ 687a8ea（T32 之后）
本会话提交：`687a8ea`（T32：gallery Widget 页 + 回归 15/16 + known-issues/README）

## 一句话状态
本会话完成 **T32（Widget 页）**：DCalendarWidget 实时日历（◀/▶ 换月、月/年下拉列表、
周标题周末蓝、非本月灰、今日 2026-11-29 38px 实心圆白字）+ `DCalendarWidget.png`
550×406 静态图；golden 实测推翻旧预估（控件宽 **391** 而非 510）。浅/深截图与换月/
选日/月年弹层/页面滚动实测通过，`tools/regression-pages.tsv` Widget 置 pass，报告
**15 通过 / 1 占位 / 0 缺失**，全仓 **303** 测试绿。
**M5 仍未完成**：还剩 **T33（LCDNumber）/ T34（页面滚动统一）**；全部完成后重跑
`bash tools/oracle.sh --all` 并核对 16/16。

## 本会话完成（含证据）
- `gallery/assets/dcalendarwidget.png`：collections 官方原图（1140×852）原样拷入，
  显示 550×406（`setScaledContents` → `ObjectFit::Fill`）。
- `gallery/src/main.rs`（约 +839 行）：
  - 纯函数（`CalDate`）：`cal_is_leap/cal_days_in_month/cal_weekday_index`（周一=0，
    Sakamoto）、`cal_add_days`、`calendar_month_grid`（6×7，首行从 1 日所在周的周一开始）、
    `cal_add_months`、`cal_clamp_day`、`cal_day_kind`（Selected > OtherMonth > Weekend >
    Current 的优先级）。
  - `calendar_widget`：导航 58（◀/▶ 50×58 热区，图标 8×14/3px、中心距边 25.4；
    居中标题组「十一月 +7+ ⌄ +10+ 2026 +7+ ⌄」，16px **BOLD**；下箭头 11×6/2px）、
    周标题 40（周一开头，周六/日 accent，底部 2px FrameBorder 线左右内缩 9）、
    6×40 日期格（选中/今日 = 38×38 accent 实心圆 + HighlightedText）。
  - `build_widget_page`：白色 DFrame 感面板（base + 8 圆角 + FrameBorder）+ 日历 + 50 +
    550×406 图；根结构照 T30（relative 根 + canvas 记根/日历原点 + absolute 滚动层）；
    月/年弹层用 `TitlebarMenu`（12 月 / 年 ±5），点层外关闭，越界回拉。
  - `Gallery` 新字段：`cal_year/cal_month/cal_selected`（初始 2026-11-29）、`cal_popup`、
    `cal_origin/cal_root_origin/cal_root_size`；方法 `cal_shift_month/cal_set_month/
    cal_set_year`（选中同步 + `QDate::addMonths` 裁 31 日）。
- 单测：`widget_page_tests` 6 个（周一开头网格 / 2026-11 首末行与 42 格 / 闰年 2 月 /
  年月加减与裁切 / 配色优先级 / 月名周名）。`cargo test --workspace` 全绿 **303** =
  gallery 11 + icons 19 + theme 20 + widgets 253。
- **golden 实测真值**（13-Widget.png，绝对坐标）：日历列中心 1116.5/1172.3/1228.1/1284/
  1339.8/1395.7/1451.5（列距 55.83）、导航文字中心 y≈99.5、周标题中心 148.5、日期行中心
  188.5+40k、今日圆点 bbox x 1433..1470 / y 329..366（38×38）、周标题底分隔线 y 166..167
  x 1097..1469（2px #F3F3F3，左右内缩 9）；颜色：文本 #4D4D4D、非本月 #B8B8B8、
  周末/圆点 #1F6EE7。
- 与 golden 的对照结论：列中心、行距、分隔线宽/色、圆点直径、导航组位置均 ±1.5px 内；
  差异只剩 CJK bold 字形 ink 宽（我们 45px vs golden 48-50px，字体光栅化差异，项目约定允许）。
- 交互证据：`tools/regression-shots/extra/Widget-{next,month-popup,year-popup,day}.png`
  （下月 2026-12、月列表、年列表 2021..2031、选中 12 后圆点移动）；正式回归截图
  `tools/regression-shots/Widget.png`（由 `bash tools/oracle.sh --gallery --pages "Widget"` 生成）。
- 验证：`cargo build -p gallery --quiet && timeout 30 ./target/debug/gallery --page Widget
  --screenshot /tmp/t32-widget.png && test -s ...` → VERIFY_OK（本地跑；T32 已置 done）。

## 关键决策与死路（本会话新增，已同步 PLAN.md）
- **尺寸预估纠正**：handoff-020 说日历宽 510（bbox 1026..1536）→ 实际 **391**。
  判据：周标题/日期文字列中心间距 55.83（×7=391），且表头分隔线宽 373（左右各内缩 9）
  只有在 391 宽下才自洽。导航条 58 由「导航文字中心→周标题中心 49、行高 40」联立解出。
- **Qt 月/年按钮是 bold**：`QCalToolButton` 构造里 `font.setBold(true)`；gpui
  `font_weight(BOLD)` 后「十一月」从 41px → 45px ink，整组位置才与 golden 对齐。
- **Qt 6.8 周末色 = accent #1F6EE7**（不是 QCalendarWidget 构造函数里的 `Qt::red`，
  也不是调色板 Highlight #0081FF）；非本月日期用 `Disabled Text`（#B8B8B8）且
  `setForeground` 覆盖周末色 → golden 第 6 行 Dec 5/6 是灰不是蓝。继续按 oracle 硬编码。
- **交互语义**：点日期只改选中不换月（`QCalendarView::mousePressEvent` 只 setCurrentIndex，
  release 才发 clicked）；◀/▶ 与月/年选择走 updateCurrentPage，选中日期同步并按
  `QDate::addMonths` 裁切（31 → 30/28）。
- **弹层**：月按钮 Qt 弹 QMenu、年按钮弹 QSpinBox；gallery 统一 `TitlebarMenu` 列表
  （年份 ±5 年），列表项 hover 高亮是补充行为 → 已记 `regression-known-issues.md`。
- 复用 T30 的坐标坑：gpui 事件是**窗口坐标**；弹层锚点 = 日历原点（canvas prepaint 记录）
  − 根原点 + 日历局部偏移，滚动时随 prepaint 更新。
- 编译坑复现：`on_click`/`on_item` 闭包在工厂闭包里返回时必须**全部显式标注参数类型**
  （`&gpui_kit::ClickEvent`/`&mut gpui_kit::Window`/`&mut gpui_kit::App`），否则
  「implementation of Fn is not general enough」（同 T31 的 on_mouse_down 教训）。

## 为下一任务预采的真值（避免重复调查）
- **LCDNumber（T33，golden 14-LCDNumber.png 本会话实测）**：
  - `QLCDNumber` 82×64 水平居中（示例区中心 x≈1283）；「08」墨迹 bbox
    **x 1255..1311（57 宽）/ y 90..144（55 高）**，中心 (1283,117)；
    两个数字之间空隙在 x≈1281 一列（"0" 约 1255..1280、"8" 约 1282..1311）。
  - 七段是**细描边的空心段**（不是实心块）：每段是 1-2px 深灰描边，内部白；段为
    带斜边的梯形（经典 LCD 造型：竖段上下收窄、横段两端斜切）。墨色 **#4D4D4D**（Text 70%）。
  - 布局（lcdnumberexample.cpp）：顶部 LCDNumber → spacing **30** → `DLCDNumber.png`
    568×444（示例区中心 1283.5，内容 bbox 约 x 999..1567 / y 207..651）→ 底部 20。
    资源 `.reference/dtkwidget/examples/collections/images/example/DLCDNumber.png`
    → `gallery/assets/dlcdnumber.png`。
  - 七段几何/数字表建议写纯函数（段集合 + 段多边形）并加单测；先画 0-9，只显示两位「08」。
- **T34（页面滚动统一）**：本会话 Widget 页已用「relative 根 + absolute 滚动层
  （`.id(...).absolute().left(0).top(0).w_full().h_full().overflow_y_scroll()`）」成功滚动；
  另一条已验证路径是 Dialog/Message 页的 `.h(px(725.)).min_h_0().overflow_y_scroll()`。
  T34 需把其余页面统一（注意：页面根若同时是 flex 容器，内容子项要 `flex_shrink_0`）。
- **截图/交互脚本配方（本会话实际用的）**：
  ```bash
  nohup ./target/debug/gallery --page Widget >/tmp/g.log 2>&1 &
  id=$(wmctrl -l | grep "dtk-gpui gallery" | awk '{print $1}'); wmctrl -i -a $id
  xwininfo -id $id -stats | grep -E "Absolute|Width|Height"   # 窗口原点 71,78
  xdotool mousemove $((71+LX)) $((78+LY)) click 1            # 绝对 = 窗口原点 + 局部
  scrot -a 71,78,1000,760 /tmp/shot.png
  ```
  局部坐标：日历 left 404/top 165.5；◀ (429,194)、▶ (770,194)、月名 (557,195)、
  年号 (628,195)、日期格 col k 中心 x=404+55.86k+27.9、row k 中心 y=165.5+98+40k+20。

## 下一步精确动作
1. 认领 **T33**。拷图 `DLCDNumber.png` → `gallery/assets/dlcdnumber.png`；按上面的
   预采真值实现 82×64 七段显示「08」+ 568×444 静态图（顶部 + 30 + 图 + 20）。
   建议纯函数：`lcd_segments(digit) -> [bool;7]` + `lcd_segment_polygon(seg, w, h)`，
   单测覆盖 0-9 的段表与 0/8 的几何。
2. 页面根用 T32/Widget 同款可滚动结构；截图对照 golden 14-LCDNumber.png。
3. 完成后：TSV LCDNumber→pass、`bash tools/oracle.sh --gallery --pages "LCDNumber"`、
   `bash tools/oracle.sh --report`、截图证据 `extra/LCDNumber-*.png`、
   `cargo test --workspace`。
4. 再做 **T34**（页面滚动统一）；最后 `bash tools/oracle.sh --all` 核对 16/16，
   更新 README 状态，关闭 M5（勾选 PLAN、relay complete/state→done、RELAY:EXIT）。

## 风险与阻塞
- runner（pid 492704，`relay.js --profile zcode run …`）仍持 `.relay/chain.lock`；
  CLI `task verify` 仍会误报超时。本会话做法：先本地跑验收命令，再
  MCP `relay_task_set … done`（本次成功）。
- 截图是 GUI 独占操作：`--all` 会先 `pkill -x gallery`；不要与其他截图会话并行。
- 不要用 `pkill -f target/debug/gallery`（会误杀自身 bash）；用 `pkill -x gallery`。
- `scrot -a` 输出文件名已存在时自动改写 `_000.png`，分析前先删旧文件。
- 鼠标事件坐标是**窗口坐标**，减窗口原点才是局部坐标（本会话第一次点日期少减了 y 偏移，
  点到上一行 → 复核坐标公式再点）。
- `.relay/board.*`、`.relay/config.json`、`.relay/runs.jsonl` 是 runner 产物；
  本会话只提交了 state/plan/findings/board 的最新快照（docs 提交）。

## 交接登记备注
- MCP `relay_note` 仍把时间戳前缀记成 `[M5·#9]`；本会话已手工改回 `[M5·#23]`
  （findings 最后一行）。下一会话如遇同样情况照此处理。
- 本会话 code+docs 提交 `687a8ea`（gallery 源码/资源、TSV、known-issues、
  regression-report、README、Widget 截图与 extra 证据）；`.relay/*` 另行 docs 提交。

## 上下文指针
- T32 代码：`gallery/src/main.rs`（搜 `Widget 页（T32）` / `calendar_widget` /
  `calendar_month_grid` / `build_widget_page` / `widget_page_tests`）；
  资源 `gallery/assets/dcalendarwidget.png`
- 回归：`tools/regression-pages.tsv`（Widget 行）、`regression-report.md` §3/§4、
  `tools/regression-known-issues.md`「Widget（T32）」
- 剩余页真值：`.reference/dtkwidget/examples/collections/lcdnumberexample.cpp` +
  `images/example/DLCDNumber.png` + `tools/golden/14-LCDNumber.png`
- 测试入口：`cargo test --workspace` / `cargo test -p gallery`
- 截图入口：`./target/debug/gallery --page <Page> [--dark] --screenshot /tmp/x.png`
