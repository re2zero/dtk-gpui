# HANDOFF-012（sess_bb3428f5 / 会话 #12 → 下一会话）
日期：2026-11-29  基线：git main @ ca7930a（T22）

## 一句话状态
本会话完成 **T22（DDrawer / DHeaderLine / DSwitchLineExpand / DArrowLineDrawer /
DDrawerGroup）**，MCP `relay_task_verify T22` 通过（`cargo test -p widgets drawer`
**16 passed**；全 crate **142 passed**），已提交 `ca7930a`。**M4 进度 4/6**
（T19、T20、T21、T22 done）；下一任务是 **T23（DWaterProgress 水波 /
DCircleProgress 圆环 / DTickEffect 擦除特效）**，当前 unclaimed。

## 本会话已完成（含证据）
- T22 提交 `ca7930a`：
  - `widgets/src/drawer.rs`（约 900 行）：规格常量 + 纯函数
    （`header_height_for` / `drawer_height` / `ease_in_quad` /
    `drawer_content_height` / `switch_slot_size` / `switch_slot_top` /
    `drawer_separator_color` / `drawer_separator_blended` /
    `drawer_frame_color` / `drawer_radius_for` / `next_expand_id` /
    `collapse_targets`）+ `DrawerState` + `set_expand` / `toggle_expand` /
    `set_separator_visible` / `set_expanded_separator_visible` /
    `set_animation_duration` / `set_animation_enabled` + `HeaderLine` +
    `Drawer` + `SwitchLineExpand` + `ArrowLineDrawer` + `DrawerGroupState`
    + `add_expand` / `set_id` / `remove_expand`。
  - `widgets/src/lib.rs`：模块与 re-export。
  - `gallery/src/main.rs`：EXTRA_PAGES 增至 5 项（新增 **Drawer** 页，第 21 项）：
    DHeaderLine 两态（30/38，带 DSwitchButton）/ 自定义 header DDrawer
    （标题与按钮均可切，内容 68）/ DSwitchLineExpand（内容 36）/
    DArrowLineDrawer（内容 36）/ DDrawerGroup（组 A 初展开，组 B 收起，
    标题或开关点击互斥切换，底部显示 checkedId）。
- 测试：`cargo test -p widgets drawer` 16 passed；`cargo test -p widgets`
  142 passed（126 + 16）。
- oracle（本机 DTK 6.7，Qt6，480 宽；`/tmp/drawer-oracle/probe.cpp`）：
  - DHeaderLine 无内容高 30（label 176×30）、带 DSwitchButton 高 38
    （label 245×38、switch geom (408,3 58×32)）。
  - DDrawer 展开 106 = 1+30+3+68+3+1；折叠 35 = 1+30+3+0+1；
    DSwitchLineExpand 82 = 1+38+3+36+3+1；DArrowLineDrawer 74 = 1+30+3+36+3+1。
  - 分隔线 3px（线在中间行）：light #E5E5E5（白底）、dark #3E3E3E（#282828 底）
    → 10% 前景色；卡片边框 light #F0F1（FrameBorder 5% 黑）/ dark #3B3B3B
    （FrameBorder 10% 白），圆角 8（紧凑 6）。
  - 标题 16px / fmH 24 / WindowText 70%；左边距 10、右边距 14。
  - 箭头 DIconButton 12×12：go-down 收起 / go-up 展开，右边距 14、y=9。
  - DSwitchButton sizeHint 58×32 = 可见轨道 50×24 + 四周 4px focusRect；
    header 38 中槽顶 y=3。
  - 展开动画 400ms `QEasingCurve::InQuad`（t²）。
- 视觉/交互证据（全部目检）：
  - `/tmp/g-drawer-light.png`、`/tmp/g-drawer-dark.png`（整页浅/深）
  - `/tmp/g-drawer-mid.png`（展开 120ms 中间帧：内容被裁切、下方面板已让位）
    → `/tmp/g-drawer-expanded.png`（落位，双分隔线）
  - `/tmp/g-drawer-switch-off.png`（点标题收起开关抽屉，开关回未选中）
  - `/tmp/g-drawer-group-b.png`（点组 B：A 收起 / B 展开 / 说明「当前展开：组 B」）
  - `/tmp/g-drawer-group-a-switch.png`（点组 A 开关：A 展开 / B 收起）
  - `/tmp/g-arrow-off-crop.png` / `/tmp/g-arrow-expanded2.png`（标题收起、
    箭头图标点击展开）
  - oracle 对照：`/tmp/drawer-oracle/drawer-{light,dark}.png`、`d1/d2/d3-*.png`

## 关键决策与死路（本会话新增）
- **gpui 无 sizeHint**：Qt 的 ContentBox 高度来自 DVBoxWidget 测量；gpui 侧
  `Drawer` 必须显式 `.content_height(h)` 才能动画，否则展开取自然高、折叠 0，
  无动画（已写入模块文档）。
- **动画 key 用 epoch**：`with_animation` 的 ElementId 带 `animation_epoch`；
  初次渲染 epoch=0 直接落位（Qt 不可见时 setExpand 直接切高度），之后每次
  `set_expand` 自增并从 0→1 播 400ms InQuad（收起用 `1−t`）。快速连点时从
  0/满值重启（与 Qt 的 startValue 0/满值一致，不续播）。
- **点击分区**：`HeaderLine` 标题区 `flex_1` 承接 `on_title_click`；开关/箭头
  作为右内容独立绑定，点击不会冒泡到标题区（避免一次点击切换两次）。
- **DrawerGroup 用 Entity + `cx.defer`**：observe 抽屉展开事件后把待收起的
  实体收集好，`cx.defer` 到本轮 effect 之后执行，避免观察者重入借用冲突。
  `add_expand` 时抽屉已展开则补记 checked（Qt 在 connect 前已发信号，
  checkedMap 漏记）。
- **分隔线颜色**独立取 10% 前景（10% 黑 / 10% 白）；不能直接用
  `Palette::frame_border()`（light 5% → #F2，oracle 实测 #E5）。
- **已知简化**：DTK 的 DDrawer 用 QPropertyAnimation 改 ContentBox 高度，
  内容被裁切；gpui 实现等价（overflow_hidden + 高度插值）。DSwitchButton
  沿用 T12 的选择器实现（可见轨道/柄形状与 DTK 的 QStyle 绘制略有差异）。

## 下一步精确动作
1. 认领 **T23**：`relay_task_claim T23`（runner 可能已预认领；被拒先
   `relay_status`，同一 runner 就继续做）。读
   `.reference/dtkwidget/src/widgets/dwaterprogress.cpp`、
   `dcircleprogress.cpp`、`dtickeffect.cpp` + `dstyle.cpp` 的
   `CE_WaterProgress / CE_CircleProgress / CE_TickEffect`；verify 命令
   `cargo test -p widgets effects` → **测试函数名/模块路径需含 `effects`**
   （建议新模块 `widgets/src/effects.rs`，`mod tests` 内的测试天然带
   `effects` 前缀）。
2. gallery 新增 **Effects** 页（EXTRA_PAGES 变 6 项，侧边栏注释同步 22 项；
   `.h(725.)` 不用改，超出即滚动）。截图浅/深 + 交互（圆环可点击、水波动画随
   `with_animation` 或定时进度）。
3. 之后 M4 收尾：T24 编辑扩展（DCrumbEdit/DKeySequenceEdit/DIpv4LineEdit，
   `cargo test -p widgets edits`）→ M5 收尾（16 页回归）。
4. 提交前 `cargo test -p widgets`；共享文件（`widgets/src/lib.rs`、
   `gallery/src/main.rs`）只暂存本任务 hunk；完成/上下文将满时做交接三步。

## 风险与阻塞
- gallery 侧边栏现 21 项；再加 Effects 页后在 `Render` 的注释里把「21 个」
  改 22（`.h(725)` 常量无需变）。
- `Drawer`/`SwitchLineExpand`/`ArrowLineDrawer` 的展开动画依赖显式
  `content_height`；新页面若内容高度与传入值不一致，会出现裁切或留白。
- `DDrawerGroup` 的 `set_id` 会新增一条 observe，旧订阅保留但用 id 守卫
  （不会误触发）；同一抽屉重复 `add_expand` 会被忽略。
- `.relay/config.json`、`.relay/runs.jsonl` 仍是 runner 未跟踪产物；
  `.relay/board.*` 为 relay 工具生成、未提交（沿用前几任务做法）。
- 并行 runner（`relay.js run --fuse 8 --max 12`）仍持 `chain.lock`；T23 认领
  被拒按上述流程处理。

## 上下文指针
- 视觉基准：`tools/golden/{00-check,02-Slider,06-ToolTip,08-Dialog,15-ImageViewer}.png`
- T22 产物：`widgets/src/drawer.rs`、gallery `build_drawer_page`
- oracle 工作目录：`/tmp/drawer-oracle/`（probe.cpp/probe + light.log/dark.log
  + drawer-*.png）
- 规格速查：`.relay/PLAN.md`「关键规格速查」新增 DDrawer/DHeaderLine/
  DSwitchLineExpand 条目；决策区新增 T22 决策
- 测试入口：`cargo test -p widgets drawer` / `cargo test -p widgets`
