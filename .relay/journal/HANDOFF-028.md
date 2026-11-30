# HANDOFF-028（会话 #26 → 下一会话）
日期：2026-11-29  基线：git main @ `434189e`（T39 完成后）
本会话提交：`434189e`（T39）+ 本次 docs

## 一句话状态
**T39（Slider 页逐控件校准）done**；M7 进行中。下一个任务是 **T40（ProgressBar 页）**，
其后 T41→T61 顺序接力。

## 本会话完成（含证据）
- **T39 Slider 页**（done，`434189e`）：
  - 真值链：`tools/probe/t39_slider.cpp`（active_grab 复用 T38；DSlider 水平
    0/50/100/禁用/图标、垂直、7 刻度校准；DSwitchButton/DCheckBox/DRadioButton 全状态；
    亮暗两轮 → `/tmp/probe/out39/*.png`）。
  - 落地（`widgets/src/selectors.rs` 全部重写，导出 `Slider/SliderOrientation` + 常量）：
    - 开关 58×32（轨道 50×24、柄 **25×24** = 轨道/2；PM 30 只属 DCI 动画路径），
      三态与 Qt **零像素差**（亮暗均 0 >tol 像素）。
    - 复选 16 双 1px 描边（内外两条圆角描边复现 Qt 1px 笔的 50/50 覆盖；α：
      light 147/147、disabled 60、dark 147/103、dark-disabled 42/22），部分选 8×2 线；
      勾选 = 18×18 图标矢量近似（17×17 半径 5 盒 + 1.6px 勾，white α225/black α240）。
    - 单选 16：选中 16 实心 + 8 白/黑孔；未选 1px 环 r7；禁用环 α120（dark 42）。
    - DSlider 自绘：虚线 2on/1off（**左段锚 a、右段锚 b**）、水平槽行 14..17 /
      垂直列 13..16、柄 20×24（垂直 24×20）圆角 8、尖角刻度柄、7 刻度
      x=floor(14+k(W-28)/(n-1))、左右 16px 图标（#455A64 圆 r7 + 白 −/+），
      拖拽/点击绝对定位 + step 吸附。
  - 修复 3 个几何 bug：①图标行程区起点 2×16→16（柄整体偏 16px）；②垂直 area
    `.w(length).h(32)`→`.w(32).h(length)`（槽画到区域外，垂直只剩柄）；③
    `paint_groove_segment` 的 `p` 起点 `b`→`from_right?b:a`（from_left 段永不画，
    垂直上段全丢）。
  - diff（亮色）：水平图标 mean 1.19 / 7 刻度 0.56 / **垂直 0.02（0 超阈）**；
    开关三态 0；复选/单选指示器 3–7（checked 图标软边 mean≈18 为已知残差，见
    known-issues）。暗色：开关 0、滑条 0.43–0.65、选择器同量级。
  - 验收：`cargo test --workspace` 全绿、`oracle.sh --gallery --pages Slider` 重截、
    TSV Slider pass、`click_tour.sh --page Slider` ok（无 panic）。
  - gallery：开关三态、复选四态（未选/选中/半选/禁用）、单选四项（含禁用）；
    四滑条（300 基础 / 447+图标 / 507+7 刻度 / 垂直 283）；两张 collections 静态图
    （`gallery/assets/dslider-1.png` 550×426、`dslider-2.png` 550×350，
    源自 `.reference/.../DSlider_1/2.png`）。

## 下一步精确动作
1. `relay.js next-task` / MCP `relay_next_task` → 领 **T40（ProgressBar 页纵控件校准）**。
2. 按 PLAN「逐控件校准方法论」SOP：写 `tools/probe/t40_progressbar.cpp`（复用
   `probe_lib.h` 的 active_grab：activateWindow + 250ms 事件泵 + clearFocus + hide 上一个）
   → gallery 裁剪 → `tools/widget_diff.py` → 改 `widgets/src/progressbar.rs` → verify
   （本地跑验收命令 + **MCP relay_task_set done**，CLI task verify 有 chain.lock 问题）→ 提交。
3. 每任务完成即：TSV 注记 + known-issues + PLAN 决策追加 + findings note。
4. 上下文将满时写 HANDOFF-029 + relay.js handoff 三步。

## 为下一会话预采的事实（勿重查）
- **Slider 页规格已定**（T39）：开关 58×32/轨 50×24/柄 25×24；复选 16 双描边 α 表；
  勾选 18 图标近似；单选 16 环 + 禁用 α120；滑条槽 4px 虚线 2/1、柄 20×24（垂直 24×20）、
  垂直槽列 13..16、刻度公式、图标 16/#455A64。见 PLAN「T39 决策」。
- **`--screenshot` 与运行中的 gallery 冲突**：本机 --screenshot 会抓到已运行的实例窗口
  （实测抓到滚动后的 live 窗口）。截图前必须 `pkill -x gallery` 并确认无窗口。
- **探针激活模式**（T38 固化）：activateWindow + raise + 250ms processEvents 泵 +
  clearFocus + resize + grab；多控件时 hide 上一个；Qt 主题图标先验证存在（search/icon 等）。
- **文本栅格化**仍是各页残差主源（排除在验收外，勿回退 Medium 字重，T35 决策）。
- GUI 独占段互斥执行；`pkill -x gallery`（不要 -f）；oracle.sh 不含构建，改码后先
  `cargo build -p gallery`。
- 账本：plan.json T39 done，T40–T60 todo（依赖 T35,T36），T61 收尾；M7 进行中
  （T37/T38/T39 已勾）。

## 风险与阻塞
- 勾选态 checkbox 的 DCI 图标是 20×20 栅格平滑缩放到 18×18，矢量近似有软边残差
  （mean≈18/指示器区）；如需 1:1 需引入主题位图资产（许可/资源依赖，未做）。
- 滑条交互为简化版（Qt 点击槽=PageStep，本实现按下/拖拽绝对定位）；click_tour 已覆盖
  拖拽与键盘路径。
- 改 `widgets/src/selectors.rs` 的公开常量/导出会影响其它页引用（lib.rs 已同步）；
  T40 动 ProgressBar 时注意 token 共享（progressbar 相关 token 被 Spinner/Layout 复用）。

## 上下文指针
- T39：`widgets/src/selectors.rs`（选择器+滑条全量）、`widgets/src/lib.rs`（导出）、
  `gallery/src/main.rs`（build_selectors_page）、探针 `tools/probe/t39_slider.cpp`、
  assets `gallery/assets/dslider-{1,2}.png`
- 工具链：`tools/probe/{probe_lib.h,build.sh,t37_*,t38_edits,t39_slider}`、
  `tools/widget_diff.py`、`tools/click_tour.sh`、`tools/oracle.sh`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37/T38/T39（直接对照勿重查）
