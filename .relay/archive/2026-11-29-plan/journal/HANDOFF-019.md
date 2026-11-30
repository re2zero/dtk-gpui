# HANDOFF-019（sess_d5ee37c4 / 会话 #20 → 下一会话）
日期：2026-11-29  基线：git main @ 691264a（T29 之后）
本会话提交：`691264a`（T29：oracle 回归管线 + regression-report + README + 证据截图）

## 一句话状态
本会话完成 **T29（全量回归 + README/使用文档）**：重构 `tools/oracle.sh` 为
「Qt 16 页 golden → gallery 25 页截图 → 汇总报告」一条命令（`--all`，1m50s），
新增 `regression-report.md`（16 页 **12 通过 / 4 占位 / 0 缺失**、9 补充页全通过）、
`README.md`（含图标查找链/DCI/palette/HiDPI 用法）、`tools/regression-pages.tsv`、
`tools/regression-known-issues.md` 与 41 张证据截图。回归发现 collections 的
**Menu/RubberBand/Widget/LCDNumber 四页一直没有实现任务**（gallery 是占位页），
已登记 **T30–T33**（四页）+ **T34**（页面滚动统一）。**M5 仍未完成**，
下一任务 **T30**；T30–T34 完成后重跑 `--all` 并核对 16/16 才能关闭 M5。

## 本会话完成（含证据）
- `tools/oracle.sh` 重构（+272/−? 行）：
  - `--all`：Qt 16 golden + gallery 25 页 + 写报告；`--golden` / `--gallery`
    （`--dark`、`--pages "A B"`）/ `--report` / `--page` / `--check` / `--list`。
  - **收尾挂死修复**：collections 用 `setsid --fork` 启动（后台子进程留在 shell
    作业表里，脚本会一直等它退出；实测 `--all` 5 分钟不返回，`kill` App 后立刻完成）。
  - `app_close` 改为 `pkill -x collections`（旧 pattern `examples/collections` 匹配
    不到 `./collections`，从未真正关掉 App）。
  - Qt 侧 xdotool 调用加 `timeout 5`，避免 WM 不响应时挂死。
  - gallery 单页 `timeout 25`；缺二进制时明确报错。
  - 报告生成：读 `tools/regression-pages.tsv` + `tools/regression-known-issues.md`，
    自动填 golden/截图路径与尺寸、通过/占位/缺失计数、生成时间与 HEAD。
- **侧边栏标定修正（重要）**：用 16 张 golden 的蓝色选中条实测 —— **行高 40、
  首行中心 y=70**（选中条底边 89+40*i）。旧值 `38.7/69` 到第 15 行累计偏移一行，
  第一次 `--all` 把 **15-ImageViewer 截成了 LCDNumber**（两文件 md5 相同）。
  修正后 16 页 golden 全部重截，15-ImageViewer 与 14-LCDNumber 已分离。
- `regression-report.md`（生成物，§1 方法 / §2 摘要 / §3 16 页明细 / §4 占位缺口 /
  §5 补充页 / §6 已知差异 / §7 复现）：
  - 16 页：**12 通过 / 4 占位 / 0 缺失**；9 补充页全通过；25/25 截图非空、退出码 0。
  - 量化证据：gallery 按钮高 36px（y=165..200）、单行输入框 36px（y=270..305）；
    golden 单行输入框同样 36px（y=105..140），确认 T28 的 32→36 修正与 DTK 一致；
    golden 进度条厚 8px（y=455..462）。
  - `06-ToolTip.png` 重新采集为页面顶部初始视图（旧 golden 是滚动后的状态）。
- `README.md`（约 300 行）：状态表、目录结构、环境要求、构建/测试、gallery 参数表、
  组件库接线示例、主题 API、**图标使用说明**（查找链/DCI 布局/palette 4 角色/HiDPI/
  自定义资源放置）、组件清单（按族）、oracle 回归方法、已知差异摘要、参考致谢。
- `tools/regression-pages.tsv`（25 行人工结论：page|kind|status|note）+
  `tools/regression-known-issues.md`（通用平台边界 + 控件族 + 页面层三节）。
- 证据：`tools/golden/` 16 张（6 张更新 + 10 张新增，2.4MB）、
  `tools/regression-shots/` 25 张 1000×760（2.4MB）。
- 验证：
  - `cargo test --workspace` → icons 19 + theme 20 + widgets 253，全绿（292）。
  - `bash tools/oracle.sh --all && test -s regression-report.md` → **通过**（1m50s）；
    收尾无残留 collections/gallery 进程。

## 关键决策与死路（本会话新增，已同步 PLAN.md T29 决策）
- 回归报告 = 「脚本采集证据 + TSV 人工结论」两层：脚本不臆造视觉判断；
  `--all` 会重写 `regression-report.md`，改结论请改 TSV/known-issues 后 `--report`。
- Qt golden 采集必须 `setsid --fork`；否则脚本在收尾等待 App 进程（本次踩坑）。
- 侧边栏点击坐标以 golden 选中条实测为准（40/70），不要再沿用 38.7 目测值。
- collections 的 4 个缺失页不是「新控件族」，而是 Qt 控件 typedef + 官方静态截图
  （`dwidgetstype.h`：DMenu=QMenu、DCalendarWidget=QCalendarWidget、
  DLCDNumber=QLCDNumber、DRubberBand=QRubberBand），所以拆成 T30–T33 四页，
  资源可直接从 `.reference/dtkwidget/examples/collections/images/example/` 拷贝。
- gallery 页滚动未重构：组件级对照不依赖整页滚动；登记 T34，
  模式 = Tooltip/Window 的 `h(726)+min_h_0+内层 flex_shrink_0`。
- M5 不勾选、不写 RELAY:EXIT：16 页验收尚未真正满足（4 页占位）。

## 下一步精确动作
1. 认领 **T30**（Menu 页）。资源：
   `.reference/dtkwidget/examples/collections/images/example/`
   → `DMenuPicture_1.png`(182×400) `_2`(182×391) `_3`(162×211) `_4`(350×113)、
   `DMenu.png`(550×373)；拷入 `gallery/assets/`。布局见
   `.reference/dtkwidget/examples/collections/menuexample.cpp`：
   外边距 10、上 30 → 三图 HBox(spacing 10, AlignBottom) → 30 → 350×113 居中 →
   70 → 550×373 图片；悬停时以 1000ms 在图上描 `QColor(15,207,255)` 路径
   （矩形并集：`(278,136,259,100)` 与 `(76,236,461,109)`，沿路径 76,236→278,236→
   278,136→537,136→537,345→76,345→76,236），alpha 255→0 循环；右键上述区域弹出
   DMenu（9 项 + 子菜单箭头，用 window.rs 的菜单绘制模式或新写通用菜单）。
   截图 `--page Menu` 通过后把 `tools/regression-pages.tsv` 的 Menu 改成 `pass`
   并 `bash tools/oracle.sh --report`。
2. **T31** RubberBand：`DRubberBand.png`(550×356) 放页面底部居中 + 30 spacing；
   鼠标按下/移动/释放画半透明矩形（fill/border 颜色从 golden 采样）；
   完成后 TSV → pass。
3. **T32** Widget：DCalendarWidget（QCalendarWidget 复刻）：
   标题「十一月 2026」+ ◀/▶ + 年下拉箭头；周标题「周一…周日」（周一开头）；
   6×7 日格；非本月日期 PlaceholderText、本月 TextTitle、周末 `#0081FF`、
   今日 29 实心圆白字；下方 50 spacing + `DCalendarWidget.png`(550×406)。
   建议日历网格/星期映射写成纯函数加单测（golden 日期=2026-11-29，截图对比用固定日期）。
4. **T33** LCDNumber：82×64、2 位、显示 "08"（七段几何，黑/Text 色，背景透明）；
   下方 30 spacing + `DLCDNumber.png`(568×444)。七段/数字表可加单测。
5. **T34** 滚动统一：按 Tooltip 模式给所有页根加 `h(px(725/726)) + min_h_0`，
   内容列 `flex_shrink_0`；逐页 wheel 验证。
6. 全部完成后：`bash tools/oracle.sh --all`；确认 16/16 通过、更新报告与 README 状态；
   关闭 M5（勾选 PLAN.md、`relay.js complete`/state→done、写 RELAY:EXIT）。

## 风险与阻塞
- runner（`relay.js run --fuse 8 --max 12`，pid 218100）仍持 `.relay/chain.lock`；
  CLI verify 会等锁超时 → 本地跑 verify 命令后用 MCP 手动置 done（本会话 T29 如此）。
- 截图是 GUI 独占操作：运行 `--all` / `--gallery` 时不要与其他截图会话并行；
  `--all` 会先 `pkill -x gallery` 再逐页启动，误杀只在同一工作树并发时发生。
- Qt golden 依赖集合窗口位置：capture 会 `wmctrl -a` + 移开鼠标；若 WM 改位置，
  坐标全部相对窗口左上，仍成立；但别在 golden 采集时操作鼠标/滚动页面
  （旧 06-ToolTip 就是滚动后状态）。
- 不要用 `pkill -f target/debug/gallery`（会误杀自身 bash）；用 `pkill -x gallery`。
- `--scale 2` 在 1080p 屏窗口被截到 664 逻辑 px；HiDPI 基准用 SizeMode 页。
- 紧凑模式不是 collections golden 基准（golden 均普通模式），对照勿用 `--compact`。

## 交接登记备注
- `relay_note` / `relay_handoff` 的 MCP 服务仍可能把会话误记为 #9（本会话实际 #20）。
  若发生：按前例手工修正 `.relay/state.json` —— #20 置 `done/HANDOFF-019.md`，
  findings 前缀 `[M5·#9]` 忽略（正文自带 `[M5·#20]`）。
- 本会话 code+docs 提交 `691264a` 只含 README/regression-report/tools（含截图）；
  `.relay/*` 另行 docs 提交；board.* 与 `.relay/config.json`/`runs.jsonl` 是 runner
  产物，未触碰/未提交。

## 上下文指针
- T29 产物：`tools/oracle.sh`、`tools/regression-pages.tsv`、
  `tools/regression-known-issues.md`、`regression-report.md`、`README.md`、
  `tools/golden/`、`tools/regression-shots/`
- 回归结论：`regression-report.md` §3/§4/§6；报告生成：`tools/oracle.sh --report`
- 4 个待补页真值：`.reference/dtkwidget/examples/collections/{menuexample,
  rubberbandexample,widgetexample,lcdnumberexample}.cpp` +
  `include/widgets/dwidgetstype.h`（typedef）+
  `examples/collections/images/example/*.png`
- 任务账本：`.relay/plan.json` T30–T34（均依赖 T29；verify 为 build+截图非空）
- 测试入口：`cargo test --workspace` / `cargo test -p widgets`
- 截图入口：`./target/debug/gallery --page Menu [--dark] [--compact] [--scale 2]
  --screenshot /tmp/x.png`（自动置顶，退出 0）
