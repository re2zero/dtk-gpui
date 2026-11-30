# 项目计划：dtk-gpui（第三轮：收尾打磨）

<!-- 本文件是接力的「计划层」真相源。前两轮已完整归档：
     .relay/archive/2026-11-29-plan/（第一轮 M0–M5，T1–T34）
     .relay/archive/2026-11-30-plan/（第二轮 M6–M10，T35–T61，27/27） -->

## 目标与范围

**一句话目标**：清偿前两轮记账的「仍在册」差异——known-issues 三项（紧凑 FloatingMessage
高度、DSpinBox stepper 排布、横向滚动条 golden）+ T37/T38 两处像素遗留（bevel 1px 描边、
聚焦 2px 实边）+ DSearchEdit 空闲居中/编辑滑动动画。每任务仍走
「C++ oracle 真值 → gallery 截图 → widget_diff → 修复 → verify」SOP。

**Out of scope（延续归档 PLAN，不翻案）**：文本光栅化像素级一致；Wayland 专属效果；
菜单子菜单展开；第一轮已定死 quirk（accent 硬编码等）。

## 里程碑

- [x] M1 在册清单清偿
- [ ] M2 像素遗留+收尾
## 任务账本（以 `.relay/plan.json` 为准）

- **T1 ✅ 紧凑 FloatingMessage 高度校准**：t62 探针真值 → 紧凑 padding 6/spacing 2/
  按钮 88×28、卡高补 `max(2r)`；紧凑临时 218×42、常驻 474×46 与 Qt 一致。
- **T2 ✅ DSpinBox stepper 重排**：t63 探针真值（视觉方钮 38×38/32×32、间隙 13/10、
  Light→Dark 渐变+FrameBorder、caret 1px 折线）→ 自绘 SpinBox + 数值读写；
  对 Qt grab 亮/暗 meanΔ0.55/0.52，实机点击 0→1→0。
- **T3 ✅ 横向滚动条 golden 校准**：t64 探针证 subControlRect 几何正确（85×16@0/118/235）
  但本机 6.7.47 绘制误用竖直线程；实现按 6.7.52 源码镜像（贴底 2px、厚度=高/2），
  ScrollBar 页新增 220×16 横向三态陈列入 oracle，直值测试锁定。
- **T4 ✅ DSearchEdit 补全**：t65 探针真值（空闲 iconWidget 70/90×24 居中、组尾 12、
  聚焦 action 图标 x=3/y=7、文本左缘 30、清除钮 26×22 白圆 14+#838C9C X）→ 自绘 SearchEdit
  + 200ms OutCubic（交叉淡入）+ 内置 search_indicator/edit-clear SVG；
  对 Qt grab 空闲亮/暗/紧凑 meanΔ 0.43/0.53/0.51，60fps 实测滑行动画。
- T5 按钮 bevel 1px 顶/底 shade + 聚焦 2px 实边（T37/T38 遗留）。
- T6 第三轮全量回归收尾 + 归档（依赖 T1–T5）。
## 逐控件校准方法论

沿用第二轮固化的 SOP 与工具链：`tools/probe/`（**active_grab 模式**：activateWindow+
250ms 事件泵+clearFocus+多顶层 hide 链）、`tools/widget_diff.py`、`tools/oracle.sh`、
`tools/click_tour.sh`、`tools/edge_metrics.py`。探针图标先验证存在（list/grid/caret-up 缺失
走回退分支）。关键规格速查与决策死路见两轮归档。

## 决策与死路（追加式）

- 2026-11-30 **T5 决策**（bevel+聚焦描边，链 API 故障后监工直接完成）：①Qt bevel 线的来源
  链 = CE_PushButtonBevel→PE_PanelButtonCommand（QCommonStyle）→`qDrawShadePanel`
  （qdrawutil.cpp L335，raised 顶/左 Light、底/右 Dark，lineWidth 1）；DTK 运行时合成线色
  非表值，按探针剖面反推 α。②**gpui inset box-shadow 是唯一不占布局的 1px 内描边通道**：
  必须带 `blur 1 + spread 1`（blur0/spread0 的 inset 线不渲染——SDF hole 与 bounds 重合
  被裁），offset ±0.5px 决定顶/底；dark 侧 α 与 light 不对称（0.13/0.10 vs 0.05/0.055），
  白线在深底上感知更灵敏。③聚焦 ring：gpui-component FOCUS_RING_WIDTH/OPACITY 是私有
  const，外部只能改 ring 色——α0.9 近似 2px 实边观感；真 2px 仅自绘面板可做（edits.rs）。
  顺带：非 inset drop shadow 在按钮上会画到元素外（y164/201 灰边），inset 是正确通道。

- 2026-11-30 **第三轮启动**：范围 = known-issues 在册三项 + T37/T38 遗留两项 + DSearchEdit
  动画；T6 全量收尾压轴。**每任务完成即 git commit（第二轮链上会话漏提交 6 次，监工代提
  已成惯例——本轮把「完成即提交」写进任务验收纪律）。** archive 归档第二轮于 5dc93da。
- 2026-11-30 **T1 结论**：T59 曾把紧凑消息 46 vs 42 归因于「Qt label 用紧致 bbox」，
  t62 实测**推翻**——Qt 紧凑 label 仍是行高 24；真因是紧凑布局边距 6（非 8）、间距 2
  （非 5）、动作按钮 88×28（非 24 高），且 `CT_FloatingWidget` 高要
  `max(2×radius=36, 内容高)`。旧 gallery 缺这三项且未做 2r 下限 → 46。已按真值修
  `widgets/src/floating.rs`（`message_padding_for`/`message_spacing_for` 随模式、
  动作按钮用 `push_button_height`、卡高补 clamp）。紧凑临时常驻实测
  **218×42 / 474×46**，普通页截图逐像素 0 差。t62 探针入库
  `tools/probe/t62_message_mode.cpp`。
- 2026-11-30 **T2 结论**：DSpinBox 的 stepper 不是 QCommonStyle 的「右侧竖排」
  （源码公式），运行时是 chameleon 覆写的横向双钮——以 t63 探针 `subControlRect`
  为准（普通编辑 223 + 上钮 (235,0,37×37) + 下钮 (282,0,37×37)；视觉方钮外扩 1px
  = 38×38，紧凑 32×32；间隙恒 13/10）。方钮不是 Suggest 色：`PE_PanelButtonBevel`
  raised = `Light→Dark` 垂直渐变 + `FrameBorder` 1px 描边；caret 也不是 go-up
  主题图标（中性灰），是 DStyle `drawArrowElement` 的两条 1px 斜线（V 半宽 5/4、
  高=半宽）。gpui-kit NumberInput 无法重排，改用自绘 `SpinBox` 并直接读写
  `InputState`（`value`/`set_value` 均为公开 API，原「无公开 API」结论是 T38 时
  只看 gpui-kit 包装层的误判）。t63 探针入库 `tools/probe/t63_spinbox.cpp`。
- 2026-11-30 **T3 结论**：横向滚动条的真实情况是「几何对、绘制错」——本机
  chameleon 6.7.47 的 `SC_ScrollBarSlider` 返回正确横向 subrect（320 条
  range 880/page 320 → 85×16，位置 0/118/235），但 `CE_ScrollBarSlider` 的
  横向分支走竖直线程（只画中点到右缘的半长、cross 轴 12px），不能当像素 oracle。
  实现按 6.7.52 源码镜像不变：沿轴共用 `handle_length/offset`（内缩 2）、cross
  `strip−2−thickness`（贴底 2px）、厚度 6/8、圆角=厚/2。T3 的交付是「证据 +
  可见性 + 回归锁定」：t64 探针入库、ScrollBar 页右侧新增 220×16 横向三态陈列
  （进入 oracle 亮暗 golden）、`horizontal_handle_rect_mirrors_cross_axis`
  直值测试（50/20/中点/满槽）。

- 2026-11-30 **T4 结论**：DSearchEdit 的图标不是 bloom XDG `search`（20px 盒内字形
  仅 12px），而是 dtkgui 内置 `search_indicator_20px.svg`（translate 2、环 R6.6/5.4、
  柄 1.2）——内置 SVG 以 WindowText 着色光栅化后与 Qt 墨迹逐列相同。空闲布局是
  「iconWidget（20+6+文本+**12/dpr 尾距**）整体居中」→ 视觉左偏 6px；聚焦动画终点
  x=10 是 iconWidget 位置，动画结束后 action 图标实际落在 x=3、文本左缘 30。本机
  HasAnimations=0，Qt 无动画像素 oracle，动画按源码 200ms OutCubic 实现并用 60fps
  x11grab 逐帧验证（127→103→80→62→47→36→10）。清除钮用内置 edit-clear_30px
  SVG（亮白圆/暗渐变圆）缩 20px，点击复刻 `_q_clearFocus`（清文本+失焦回居中）。
  聚焦 ring 的 2px 实边差仍归 T5（T38 在册）。t65/t4_live/t4_anim 入库。

## 接力索引

- 会话账本：`.relay/state.json`；交接：`.relay/journal/HANDOFF-*.md`（最新为准）
- 归档：`.relay/archive/{2026-11-29,2026-11-30}-plan/`
- 参考源码：`.reference/{dtkwidget,dtkgui}` + `~/work/repo/dde/dde-tray-loader/qtbase-opensource-src-5.15.8/`

## 当前焦点（2026-11-30 会话 #51）

M1 完成（T1/T2/T3）+ M2 首项 T4 完成：T4 自绘 DSearchEdit（空闲组居中/聚焦
200ms OutCubic/内置 search_indicator + edit-clear SVG），对 t65 Qt grab 空闲
亮/暗/紧凑 meanΔ 0.43/0.53/0.51、聚焦图标 1.87，60fps 实测滑行动画；
`cargo test --workspace` 353 绿，Edit 亮暗 golden 重截，click_tour Edit ok。
下一任务 T5（按钮 bevel 1px 顶/底 shade + 聚焦 2px 实边，T37/T38 遗留）；T6 压轴。
