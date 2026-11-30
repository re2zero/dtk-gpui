# HANDOFF-053（会话 #49 → 第三轮 M1 续作）

日期：2026-11-30  基线：git main @ `33dad89`（本会话 T1 提交）
本会话：T1（紧凑 FloatingMessage 高度校准）完成并手动验收；**M1 1/3**。

## 一句话状态

**T1 done**：`t62_message_mode` 探针取到紧凑消息真值（布局边距 6、间距 2、动作按钮
88×28、卡高需 `max(2r)` 下限），修正 `widgets/src/floating.rs` 后紧凑临时 **218×42**、
常驻 **474×46** 与 Qt 一致；普通页截图逐像素 0 差；`cargo test --workspace` **348 绿**；
`oracle.sh --gallery --pages Message` + `click_tour --page Message` 通过。M1 尚余 T2/T3。

## 本会话完成（T1）

### 真值（t62 探针，DTK 6.7.47 二进制 + 本机 X11）

`tools/probe/t62_message_mode.cpp` 同进程 Normal→Compact 各建一套消息（DMessageManager
发送、800×400 宿主、Dump 布局/子控件/字体 + grab）。关键读数：

| 项 | 普通 | 紧凑 |
|---|---|---|
| 布局边距 PM_Layout*Margin | 8 | **6** |
| 布局间距 PM_LayoutHorizontalSpacing | 5 | **2** |
| 动作按钮 QPushButton("重新载入") | 92×36 | **88×28**（advance 64+2×12；高 max(24,行高24+4)） |
| icon / close | 30 / 32 | 20 / 20 |
| 阴影边距 | 6 | 3 |
| 临时消息卡 | 241×58 | **218×42**（内容 6+24+6=36=2r 触底） |
| 常驻消息卡 | 519×64 | **474×46**（行高 28=按钮高，内容 12+28=40） |

radius 余量 18 两模式相同：无动作按钮给文本（160→178），有按钮给按钮（88→106）。
T59 的旧归因「Qt label 用紧致 bbox」被推翻——Qt 紧凑 label 实高仍是 24。

### 改动清单

- `widgets/src/floating.rs`：新增 `MESSAGE_PADDING_COMPACT=6` / `MESSAGE_SPACING_COMPACT=2`
  与 `message_padding_for(mode)` / `message_spacing_for(mode)`；`message_icon_gap_for`
  改为 `(mode, animated)`；`message_action_height_for` 改用
  `sizemode::push_button_height`（28/36）；`message_action_width_for(mode, text)` 用
  `push_button_h_padding`（12/14）；`message_height_for` 补
  `max(2×FLOATING_WINDOW_RADIUS, 内容高)`；`MessageCard` 渲染的 padding/spacing 随模式。
  测试更新 + 新增 `message_compact_matches_t62_oracle`（218×42 / 474×46 直值）。
- `widgets/src/lib.rs`：导出 `MESSAGE_PADDING_COMPACT` / `MESSAGE_SPACING_COMPACT` /
  `message_padding_for`。
- `gallery/src/main.rs`：Message 页说明文案改为「动作按钮 92×36/88×28、行内边距 8/6、
  间距 5/2（普通/紧凑）」。
- `tools/regression-known-issues.md`：T59「已知残留」中紧凑消息条目改标 **T1 已消解**；
  T61「仍在册」删去该条；文末新增 **T1 节**（真值表、公式、改动、证据、bevel 归 T5）。
- `tools/probe/t62_message_mode.cpp`：新探针入库。
- `.relay/`：PLAN 任务账本/当前焦点、findings（真值 + done 证据）、state 快照。
- `tools/regression-shots/Message.png`：oracle 重截（与本任务前逐像素 0 差，仅 PNG 元数据）。

### 验收证据（本会话实测）

- `cargo test --workspace`：**348 绿**（widgets 282 / icons 25 / theme 20 / gallery 21）。
- `bash tools/oracle.sh --gallery --pages Message` 退出 0；
  `tools/regression-pages.tsv` 的 `Message|extra|pass|` 匹配。
- `bash tools/click_tour.sh --page Message`：PASS 无 panic。
- 紧凑截图 `--page Message --compact`：卡实测 474×46（同 Qt t62）；结构并排对照
  图标 20@x9、按钮 x342..438 / Qt 343..438、按钮高 28、关闭钮 20 全部对齐。
  证据图 `/tmp/t1-cmp-compact.png`、`/tmp/t1-cmp-normal.png`、`/tmp/t62/`（未入库，重跑可重建）。
- 普通 Message 页截图 vs 修复前同源码截图：逐像素 **maxdiff 0**。

## 环境/方法教训（增量）

- **探针优先于源码推断**：T59 的「紧致 bbox」解释是错的，t62 直接打印 QLabel
  几何/字体指标才定位到真正差异（PM_Layout 边距/间距随 size_mode）。以后 known-issues
  里带「疑似原因」的条目，先做最小探针复核。
- **尺寸模式清单不完整**：dfloatingmessage.cpp 只写了 icon/close 的 element()；
  布局边距/间距来自 QStyle PM_Layout*，也要按模式取（紧凑 6/2）。
- **CT_FloatingWidget 高有 2×radius 下限**：内容矮于 36 时卡高不再跟内容走。
- **紧凑模式没有回归管线**：`oracle.sh` 只截普通/深色；紧凑验收只能
  `gallery --compact --screenshot` + 数值/并排核对，不能进 regression-pages。
- **PLAN.md 有监管进程回写**：本会话中段 PLAN.md 被外部改写（里程碑列表换成
  M1/M2 两行），编辑前重新 Read；交接时以 plan.json 为准。
- **relay MCP 工具的会话归属会错**：`mcp__plugin_session-relay_*` 在 MCP server 进程
  环境里跑，读到的 `ZCODE_SESSION_ID` 是旧会话（本会话 note/handoff 被记到 #25
  sess_6d24f17f）。正确做法：交接/记账用 Bash 跑
  `node .../session-relay/0.11.0/scripts/relay.js handoff <路径>`（Bash 环境
  `ZCODE_SESSION_ID` 正确 → #49）；若已误记，需把被污染会话的 handoff 指针改回原值
  （本会话已把 #25 恢复为 HANDOFF-050.md）。

## 并发现场（下一会话必读）

- HEAD `33dad89`；工作树干净（复核时 `git status` 空）。
- 本轮无并行会话改动 gallery/widgets；`/tmp/probe/t62_message_mode` 为本机二进制，
  源码已入库，重跑：`bash tools/probe/build.sh tools/probe/t62_message_mode.cpp`。
- `/tmp/t1_verify_test.log`、`/tmp/t1_verify_oracle.log`、`/tmp/t1_verify_tour.log` 为验收日志。

## 下一步精确动作

1. `relay.js next` 领取 **T2（DSpinBox stepper 重排，M1）**。在册真值已在
   `tools/regression-known-issues.md` DSpinBox（T38）条：Qt 高 40、编辑区 221、右侧
   两个独立 38×38 圆角方钮（间隙 13/10、caret 图标）；gpui-kit NumberInput 内置
   stepper 不可重排且数值读写无公开 API → 先评估 fork/包装 NumberInput（任务交付
   `widgets/src/inputs.rs`），必要时做 t63 探针补像素真值。
2. T2 完成后领取 T3（横向滚动条 golden：先做横向 Qt 探针，再修 scrollbar.rs 横向路径）。
3. 每任务完成即 commit（本轮纪律）；T6 压轴全量回归 + 归档。
