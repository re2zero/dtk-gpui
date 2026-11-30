# HANDOFF-052（会话 #48 → 计划完成）

日期：2026-11-30  基线：git main @ `b90bb5e`（HANDOFF-051 记录 T60 提交号）；
T61 提交：`b6fb388`
本会话：T61（全量回归收尾）完成并手动验收；**M10 4/4，第二轮计划完成（RELAY:EXIT）**。

## 一句话状态

**T61 done**：`oracle.sh --all` 重截 Qt 16 页 golden + gallery 25 页，报告 **16 通过 /
0 占位 / 0 缺失**、25/25 截图非空；`cargo test --workspace` **347 全绿**；
`regression-shots/dark/` 补齐为 **25 页全套**（新增 Slider/Spinner/ProgressBar/Edits，
其余重截）；README 补 M6–M10 与测试计数、更正 T58 图标语义；known-issues 更正图标/
ScrollBar 口径并新增 T61「已消解 / 仍在册」清单。**计划无剩余任务**。

## 本会话完成（T61 全量收尾）

### 验收证据（本会话实测）

- `cargo build -p gallery` 成功后直接取数（避免陈旧二进制，T52 教训）。
- `cargo test --workspace`：**347 绿**（widgets 281 / icons 25 / theme 20 / gallery 21；
  root 0 + doc-test 1 ignored）。
- `bash tools/oracle.sh --all`（后台串行）：Qt golden 16 页 + gallery 25 页，
  `regression-report.md` 生成于 2026-11-30 04:43 CST（HEAD `b90bb5e`），
  §2「16 页通过 / 0 占位 / 0 缺失」、§4「无」、§5 九补充页全部通过。
- 深色：`oracle.sh --gallery --dark --pages "<全 25 页>"` 退出 0，`dark/` 25/25、均
  1000×760、meanL 40–100（亮色 211–245）。
- 光色复截 vs HEAD 基线（tol12）：ProgressBar 0、Icons 0、Widget 0、LCDNumber 0、
  SizeMode 0、ImageViewer 9 级；Spinner/Layout 1 px（右下角）；Button/Window/Dialog/
  ToolTip/Message ≤664 px（图标 T58 palette + 底行）；Edits 5312 / FileDialog 4421 /
  ListView 5671 px 均来自 T38/T57/T58 已改页面；ScrollBar/Tree/RubberBand/Menu/TabBar
  的 130–190 px 全部在 y≥743 底边伪影。无错页/整页错位。
- 深色复截 vs 旧基线：Message/Widget/Icons/LCDNumber/SizeMode/Dialog 0；
  Tree 13462 px 全为文本/箭头亚像素相位（背景与行几何一致）→ **判旧基线由陈旧二进制
  拍摄**（同一时刻亮色 Tree 只差底边 131 px），以当前源码重截为准；FileDialog 2377 px
  为真实目录内容（29 项）；其余 ≤664 px。目视抽查 dark Slider/ProgressBar/FileDialog 正常。

### 改动清单

- `README.md`：里程碑表补 M6–M10（全 ✅）；测试数 347；Qt 16 页结论改为 M10 收尾口径；
  图标查找链更正「XDG SVG 默认不染色（followColorScheme=false）」；DCI 调色板/滤波/
  逻辑 iconSize 匹配；已知差异摘要更新（ScrollBar 条带 16 等）。
- `tools/regression-known-issues.md`：图标小节 HiDPI 匹配与 XDG 染色重写；Slider 小节
  删除过期的「FlowStyle ProgressBar/ScrollBar 无 sizeMode」并更正 ScrollBar 条带口径
  （`PM_ScrollBarExtent` 20/16 是默认 sizeHint，控件/页面显式 16）；文末新增
  **T61（全量收尾）**：验收口径、本轮已消解条目（LCDNumber/Icons/SizeMode/FileDialog/
  Window/Widget/TabBar/ScrollBar）、仍在册边界、光/暗复截核验。
- `.relay/PLAN.md`：M10 勾选；当前焦点改为 M10 完成 + T61 证据；新增 T61 条目与
  「T61 决策」（两条管线、取证顺序、Tree 深色基线判读、归因口径、计划收尾步骤）；
  顶部写 `<!-- RELAY:EXIT -->`。
- 截图/golden：`tools/golden/*.png` 16 张、`tools/regression-shots/*.png` 25 张、
  `tools/regression-shots/dark/*.png` 25 张（含 4 张新增）按本轮源码重截；
  `regression-report.md` 重新生成。`.relay/` 下 board/plan/state/runs 为 runner 快照。

### 结论/遗留

- 第二轮（M6–M10，T35–T61）全部完成，无剩余任务；未归档（`.relay/archive/` 保留
  runner 自觉，如需开始新一轮可 `relay.js archive` 后再 `new`）。
- 仍在册的已知边界见 known-issues T61 节（文本光栅化、合成器阴影、子菜单不展开、
  FileDialog 无 popup、横向滚动条无 golden、紧凑 FloatingMessage 高 46 vs 42、
  DSpinBox stepper 布局、8% 边框位置差 ~1px）。

## 环境/方法教训（增量）

- **oracle --all 不含深色**：深色必须 `--gallery --dark --pages "<25 页>"` 单独跑；
  全量取证顺序 = build → cargo test → oracle --all → dark → 像素对照 + 目视抽查。
- **截图确定性可信**：同一源码重复截 ProgressBar/Icons/Widget/LCDNumber/SizeMode 与
  基线 0 px；出现「仅文本相位差」时先查二进制时间戳（本次 dark/Tree 旧基线即陈旧产物）。
- **底边伪影**：多个页面截图 y≥743 有 ~130–190 px 差异（窗口底边/圆角），归一时不要
  当控件误差；Iconpalette（T58）会让图标区出现低 maxΔ 的成片差异（Button 339/Window 614）。
- **报告 HEAD 口径**：`regression-report.md` 记录生成时 HEAD（本次 `b90bb5e`），提交后
  自然落后一提交，属既有惯例（T60 同样）。

## 并发现场（下一会话必读）

- HEAD 在本会话提交后为 T61 提交（`docs(relay)` 再补记哈希）；工作树应干净。
- 本轮无并行会话改动 gallery/lcd_raster（提交前 `git status` 已查）。
- `/tmp/t61_oracle_all.log`、`/tmp/t61_oracle_dark.log`：本轮两条管线日志（未入库）；
  对照脚本命令见本文件「验收证据」，可复算。

## 下一步精确动作

计划已完成（无 todo）：
1. 若要继续开发：`relay.js archive` 归档本轮 PLAN/账本/交接，再 `relay.js new "<新目标>"`。
2. 若要修已知边界：从 `tools/regression-known-issues.md` T61「仍在册」清单取候选
   （建议优先级：紧凑 FloatingMessage 高 46→42、DSpinBox stepper、横向滚动条 golden）。
