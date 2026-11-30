# HANDOFF-027（sess_6d24f17f 续 / 会话 #26 → 下一会话）
日期：2026-11-29  基线：git main @ `6b57aa2`（T38 完成后）
本会话提交：`c9d5e91`（T37）+ `6b57aa2`（T38）+ 本次 docs

## 一句话状态
**第二轮逐控件校准进行中：T35/T36/T37/T38 均 done**。下一个任务是 **T39（Slider 页逐控件
校准）**，其后 T40→T61 顺序接力。

## 本会话完成（含证据）
- **T37 Button 页**（done，`c9d5e91`）：
  - 真值链：`tools/probe/t37_{buttons,brush,hsl,box,metrics}.cpp`（HSL 管线/字体度量/按钮盒）。
  - 修复：运行时 accent（light Highlight #1F6EE7）覆盖层；`get_hsl` 色相 bug（Qt = floor(deg+0.005)，
    原 round(deg/360×359) 在 >181° 偏 1°）；按钮边距 15→14（advance 64+2×14=92）；ButtonBox 整盒
    bevel+段叠层 35/34/35（图标 12）；IconButton panel 圆 30×30；浮动钮阴影 α0.2（diff 31%→2.3%）。
  - 调整 Color 全链与 Qt 真身逐位一致（t37_hsl：accent+10L=(53,125,233)）。
  - 验收：cargo test 全绿、edge_metrics Button exit 0、click_tour Button ok、widget_diff 8 变体×亮暗。
- **T38 Edit 页**（done，`6b57aa2`）：
  - 探针 `t38_edits.cpp`：六控件×{normal,focus,disabled,alert}×亮暗；**active_grab 固化三个方法学坑**
    （失焦 Inactive 调色板 → activateWindow+250ms 事件泵；show 自动抢焦点 → normal 态 clearFocus；
    多顶层连续激活被拒 → 抓前 hide 上一个）。**后续任务的探针直接复用此模式。**
  - 修复：输入填充 Button（`.bg()` 静态 refine，内核 bg=Window 不符）；input.border token→Button
    （未聚焦隐形边框、内容不位移）；ring token→adjustColor(Highlight,−10L)（light (22,98,212)/
    dark (2,70,180)）；眼钮/文件钮外置兄弟元素（填充 270+缝 10+钮 40，suffix 做不出透明缝）；
    spin 高 40；TextEdit 底 Button+显式 96。
  - 残差：演示文案/图标内容差 + spin stepper 布局（NumberInput 内核限制，known-issues）；
    line 掩文后残差 16px≈结构完美。
- **T36 收口**：增强巡检 25/25 零 panic（/tmp/click_tour/summary.txt 全 ok）。

## 下一步精确动作
1. `relay.js next-task` / MCP `relay_next_task` → 领 **T39（Slider 页）**。
2. 按 PLAN「逐控件校准方法论」SOP：写 `tools/probe/t39_slider.cpp`（复用 t38 的 active_grab 模式；
   DSlider/DCheckBox/DRadioButton = QCheckBox/QRadioButton typedef，含 DSwitchButton 58×32 真值）→
   gallery 裁剪 → widget_diff → 修 widgets/src/slider.rs 等 → verify（本地跑验收命令 +
   **MCP relay_task_set done**，CLI task verify 有 chain.lock 问题）→ 提交（样式 `T39: ...`）。
3. 每任务完成即：TSV 注记（regression-pages.tsv）+ known-issues + PLAN 决策追加 + findings note。
4. 上下文将满时写 HANDOFF-028 + relay.js handoff 三步。

## 为下一会话预采的事实
- **探针激活模式**（T38 固化）：activateWindow + raise + 250ms processEvents 泵 + clearFocus +
  resize + grab；多控件时 hide 上一个。失焦探针的 Inactive 组伪影不再复现。
- **Qt 主题图标缺失**：list/grid/caret-up/caret-down 在本机 Qt 主题 actualSize 0×0 → DButtonBoxButton
  走 "XXXX" 回退（48×50 伪影）；探针用图标前先验证存在（search/icon/ok 等可用）。
- **输入族已定规格**（勿重查）：填充 Button/无描边/聚焦 ring=adjustL(hl,−10)/36 高/侧钮外置缝 10/
  spin 40/TextEdit 底 Button。Line mask 残差 16px，结构已 1:1。
- **警示**：改 input.border/ring token 会影响所有 gpui-kit 输入类（gallery 全部页）；T39 若动
  Slider 相关 token 记得跑全页截图对比。
- GUI 独占段互斥执行；`pkill -x gallery`（不要 -f）；oracle.sh 不含构建，改码后先
  `cargo build -p gallery`。
- 账本：plan.json T35–T38 done，T39–T60 todo（依赖 T35,T36），T61 收尾。里程碑 M7 进行中
  （T37/T38 已勾）。

## 风险与阻塞
- 每会话开工先查 `/tmp/click_tour/summary.txt`（若有新巡检结果）。
- 文本 Medium 字重影响宽度：逐控件以 golden 为准，勿回退字重（T35 决策）。
- edge_metrics --fail 口径仅 T35 验收用；逐控件任务验收不跑，但大改渲染后建议复跑看趋势。
- gallery 截图窗口原点配方见 HANDOFF-023（71,78）。

## 上下文指针
- T37：`widgets/src/buttons.rs`（button_geometry 14、ButtonBox/IconButton/Floating 重写）、
  `theme/src/color.rs`（get_hsl）、`theme/src/palette.rs`（runtime_accent）、探针 t37_*
- T38：`widgets/src/inputs.rs`（input_fill/外置侧钮/spin 40）、`theme/src/theme_json.rs`
  （input.border/ring）、`gallery/src/main.rs`（text_edit 高）、探针 t38_edits
- 工具链：`tools/probe/{probe_lib.h,build.sh,t37_*,t38_edits}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/edge_metrics.py`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37/T38（直接对照勿重查）
