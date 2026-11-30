# HANDOFF-037（会话 #31 → 下一会话）
日期：2026-11-29  基线：git main @ `bc2cc17`（T48 代码/探针/回归图已提交）
本会话提交：`7b5aa08`（T45）+ `fd8e258`（HANDOFF-035）+ `bc2cc17`（T48）+ 本 docs

## 一句话状态
**T45（Tree）与 T48（RubberBand）双双 done**——本会话与 runner 各车道并行完成：
T45 与 round7 同做（合并于 `7b5aa08`，对账见 HANDOFF-036），T48 独立完成。
**下一可用任务：T49（ToolTip）**；T47（ImageViewer）由 runner-lane1-round8 进行中
（`tools/probe/t47_imageviewer.cpp` 已落盘，勿动勿重复领）。T49→T61 顺序接力。

## 本会话完成（T48，`bc2cc17`）
- **探针** `tools/probe/t48_rubberband.cpp`：受控背景（F8F8F8/252525）+ collections
  两点构造几何 `QRect(QPoint(100,80),QPoint(399,229)).normalized()` + 四边/角点
  逐像素 dump + `--thin`（w=1、1×1 退化矩形），输出 `/tmp/probe/out48/`。
- **真值（PLAN「T48 决策」）**：
  ① QRubberBand = 1px 描边、无填充；主轮廓恰在 setGeometry 边线上（两点构造含
  端点 → **指针端点即描边线**；gallery 跨度不 +1、描边画 x..x+w 的映射与 Qt 1:1）。
  ② **双轮廓**：内侧 1px 同色余晖，α 主 **71/255≈0.28** + 内 **26/255≈0.10**
  （受控合成回归 light (187,209,243)/(226,234,246)、dark (26,48,82)/(33,41,53)）。
  ③ 源色 = **QPalette::Highlight**：light = 本机 accent `#1F6EE7`、
  **dark = 调色板表 `#024CCA`（非 accent）**——推翻 T31「恒 accent」单色假设。
  ④ 退化矩形（w=1、1×1）重合边**单次绘制**（α 不叠加）、**无内线**；角点直角。
- **实现**：gallery `rubberband_stroke/glow`（α 71/26、dark 分流）+
  `rubberband_inner`（跨度 <2 不画内线）+ canvas 双嵌套 stroke 路径（+0.5px
  半像素对齐）+ `Gallery.dark` 字段（render 时 `cx.dtk_is_dark()` 写入，页构建
  侧可读）；文案与测试更新（α 断言 + inner 用例）。
- **验收证据**：实机 xdotool 拖拽亮/暗描边逐像素 **Δ≤1**、余晖通道精确等值
  （light (188,210,243)/(226,234,246)、dark (27,48,83)/(33,41,54)）；
  `cargo test --workspace` 全绿；`oracle.sh --gallery --pages RubberBand [--dark]`
  重截；TSV pass；`click_tour.sh --page RubberBand` ok；
  证据 `extra/RubberBand-{drag,after,-dark}.png`（client 1000×760 裁剪）。

## 探针/环境教训（勿重踩）
- **实机拖拽取证**：`xdotool search --name "dtk-gpui gallery"`（class 搜不到）；
  窗口 client 原点 (71,78)、内容区 client x≥217（侧栏 192 + 边距）——(250,210)
  屏幕坐标落在**侧边栏**上，拖不出橡皮筋（T48 第一次取证踩坑）。
- `Gallery.dark` 字段是页构建函数读主题深浅的通道（此前页只能拿 palette，
  而本机 accent light ≠ 调色板 Highlight，需要按 dark 分流硬编码）。
- 与 round7 并行写同一文件的教训见 HANDOFF-036：提交前 `git diff` 核对包含
  谁的改动，交接里写明合并关系，避免对账混乱。
- Xvfb 边界（本会话实证）与共享工作树纪律照 HANDOFF-035/034。

## 下一步精确动作（T49 ToolTip）
1. `relay_next_task`（T47 被 round8 持有；当前给 **T49**）。
2. claim T49 → 逐控件校准 SOP：真值来源 `widgets/src/tooltip.rs` 文件头 +
   PLAN「DToolTip/DArrowRectangle 规格」；DArrowRectangle 是真实 dtkwidget
   控件（`.reference/dtkwidget/src/widgets/darrowrectangle.cpp`）→ C++ 探针：
   四向箭头 12×8 / 圆角箭头 40×24 贝塞尔、圆角 8/6、1px 描边、分层阴影平滑度、
   各箭头模式下的内容区几何。
3. 验收四件套：`cargo test --workspace && bash tools/oracle.sh --gallery --pages
   ToolTip && grep TSV && bash tools/click_tour.sh --page ToolTip`，通过后
   `node relay.js task done T49`（不要 MCP verify，会超时）。
4. 簿记：TSV 注记 + known-issues + PLAN 决策 + `relay_note` + HANDOFF-038。

## 为下一会话预采的事实（勿重查）
- **T48 规格**见 `gallery/src/main.rs`（rubberband_stroke/glow/inner + 文件头
  注释）+ PLAN「T48 决策」；探针可复制 t48 骨架（受控背景 + dump_x/dump_y）。
- 深色 palette 关键值同 HANDOFF-034；**dark Highlight = #024CCA**（T48 实证）。
- gallery 窗口 client (71,78) 1000×760；GUI 段互斥；`pkill -x gallery`；
  拖拽取证流程见上（mousemove→mousedown→渐进 move→scrot→mouseup）。
- round8 正在 T47：其交付 `widgets/src/imageviewer.rs` + 探针
  `t47_imageviewer.cpp`，共享工作树提交前照旧白名单 `git add` + 查 HEAD。

## 风险与阻塞
- 无新增阻塞。`.relay/work/T48/` 未建（证据直接放 regression-shots/extra/）；
  `/tmp/probe/out48/` 探针帧（gitignored 区域，重启即失，勿依赖）。

## 上下文指针
- T48：`gallery/src/main.rs::build_rubberband_page`（+ rubberband_* 纯函数）、
  探针 `tools/probe/t48_rubberband.cpp`、
  回归图 `tools/regression-shots/{,dark/}RubberBand.png` + `extra/RubberBand-*.png`
- T49：`widgets/src/tooltip.rs`、`gallery/src/main.rs::build_tooltip_page`、
  `darrowrectangle.cpp`、PLAN「DToolTip 规格」
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39..t48}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37–T48（直接对照勿重查）
