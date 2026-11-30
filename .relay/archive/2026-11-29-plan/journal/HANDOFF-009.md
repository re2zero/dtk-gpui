# HANDOFF-009（sess_a174a467 / 会话 #8 → 下一会话）
日期：2026-11-29  基线：git main @ e5ab2cb（T18）

## 一句话状态
本会话完成 **T18（DTabBar 基础 + DImageViewer）**，已 verify（MCP
`relay_task_verify`：`cargo test -p widgets tabbar` 9 绿）并提交 `e5ab2cb`。
**M3 已关闭（T15–T18 done），M0–M3 全部完成**；M4 已由 T19（告警控制）开头，
下一任务是 **T20（DArrowRectangle + DToolTip）**，当前 unclaimed。

## 本会话已完成（含证据）
- T18 提交 `e5ab2cb`：`widgets/src/tabbar.rs`（约 1140 行）、
  `widgets/src/imageviewer.rs`（约 1000 行），`widgets/Cargo.toml` 加 `image`，
  `lib.rs` 导出，gallery 新增 TabBar 页 + ImageViewer 页（550×350），
  `tools/golden/15-ImageViewer.png` 入库。
- 测试：`cargo test -p widgets tabbar` **9 passed**；`cargo test -p widgets`
  **96 passed / 0 failed**；`cargo check --workspace` 0 error。
- TabBar 支持：closable（选中/hover 才显示关闭钮）、movable（10px 阈值拖动、
  插入位按 tab 中心判定、拖拽预览空槽）、add 按钮、外部拖入闪烁（500ms×3 圈）
  与拖入遮罩；`TabBarState::demo()` 供 gallery 使用。
- ImageViewer 支持：Auto/NormalSize/FitWidget/Unfit 四模式、fit=min、滚轮
  `1.2^(delta/240)` 锚点不动、±90° 旋转、左键平移（clamp）、裁剪模式
  （四块压暗 + Highlight 1px 框，裁剪后旋转归 0）。
- 视觉/交互证据：`/tmp/g-tabbar-light.png`、`/tmp/g-tabbar-dark.png`、
  `/tmp/g-iv-light.png`、`/tmp/g-iv-dark.png`；交互
  `/tmp/tb2-{select,closed,drag,drag-done,flash,mask}.png`、
  `/tmp/iv-{rotated,zoom,crop-drag2,crop-done2}.png` 均目检通过。

## 关键决策与死路（本会话新增）
- **oracle 规格（DTabBar）**：条高 40、命中高 36 top=2、绘制矩形左右内缩 6/
  上下内缩 1（高 34）、圆角 8（紧凑 6）；宽=文本宽+50（无 close）/+60
  （closable）/有图标再 +14+10；关闭槽 22×22 右距 3、17px 圆、仅选中/hover
  显示；添加钮 36×36、加号 12；mask=flash=`rgba(0,0,255,125)`；插入位=指针
  在 tab 中心左→该下标否则 +1。真值来自 DTK6 C++ oracle
  `/tmp/tabbar-oracle/probe.cpp` + chameleonstyle.cpp。
- **DImageViewer 怪癖**：autoFit 判定是 `width >= viewport_w || height > viewport_h`
  （宽度用 >=、高度用 >，C++ 原样）；scale 范围 0.02–20；裁剪矩形按显示方向
  应用后旋转归 0；视口默认 550×350、背景 Base。
- **关闭钮 double-offset 修复**：`tab_close_rect` 返回 bar 坐标，直接当 tab 子
  元素 `left` 用会让 px>0 的标签关闭钮被裁掉；改为 tab 局部坐标计算
  （`pw - 3 - 22 + inset`），任意标签均可关闭。
- **gpui-pre 0.3.14 API**：`canvas` prepaint 闭包 3 参 `(bounds, window, cx)`、
  paint 4 参；`.occlude()`；`rgba().into()`；事件处理器 `&mut App` 用
  `App::notify(EntityId)`；`Entity::update` 闭包内 `cx.notify()`；读 Entity
  用 `.read(cx)`；edition 2024 的 `gen` 是保留字（改 `generation`）；
  canvas PathBuilder 用绝对坐标。
- **oracle 坑**：collections 行高实际约 36（不是理论 38.7）且应用会记住上次
  打开的页；截图前必须 `xdotool windowactivate --sync` 并确认浅色主题。
  ImageViewer golden 的原图是
  `.reference/dtkwidget/examples/collections/images/example/DArrowRectangle.png`
  （峡谷桌面截图），不是系统壁纸。
- **提交纪律**：本次提交只含 T18 文件 + plan/state/PLAN；`.relay/board.*`、
  `findings.md` 留给 docs/relay 交接提交。并行会话仍在跑（runner pid 218100，
  `relay.js run --fuse 8 --max 12`），共享文件提交前先看 `git status`/HEAD。

## 下一步精确动作
1. 认领 **T20**（unclaimed）：`relay_task_claim T20` → 读
   `.reference/dtkwidget/src/widgets/darrowrectangle.cpp`、`dtooltip.cpp`、
   `dstyle.cpp` 与 `.reference/dtkgui` 相关常量；先用 C++ oracle 取
   DArrowRectangle 四向箭头/圆角/阴影与 DToolTip 尺寸/颜色真值，再实现
   `widgets/src/`（建议名为 `tooltip.rs`，含 DArrowRectangle）。
2. 验收：`cargo test -p widgets tooltip`（链路上 runner 持有 `.relay/chain.lock`
   时 CLI verify 会超时 → 优先 MCP `relay_task_verify`，或本地跑绿后
   `task set T20 done`）。
3. 之后 M4 顺序：T21 浮动消息 → T22 Drawer → T23 特效 → T24 编辑扩展。
   M5 的 T25/T26/T27/T28 依赖 T14 等已完成，可并行排。
4. 每任务提交前 `cargo test -p widgets <模块>`；gallery 新页要补浅/深截图；
   完成里程碑或上下文将满时做交接三步（PLAN.md + HANDOFF + 登记）。

## 风险与阻塞
- `.relay/chain.lock` 被 runner（pid 218100）持有；0.11.0 CLI 的 claim/verify
  可能挂起。可用 MCP relay 工具绕过，或直接本地验收 + `task set … done`。
- `.relay/config.json` 与 `.relay/runs.jsonl` 是 runner 运行时产物（未跟踪），
  本次未提交；后续按需决定是否 gitignore。
- gallery 截图在并行窗口下可能抢同名窗口，串行重跑即可。
- T20/T21 会新增 widgets 文件与 gallery 页；`lib.rs`/`gallery/src/main.rs`
  是共享文件，必须只暂存本任务 hunk（`git hash-object -w` + `update-index`）。

## 上下文指针
- 视觉基准：`tools/golden/{00-check,02-Slider,08-Dialog,15-ImageViewer}.png`
- T18 产物：`widgets/src/tabbar.rs`、`widgets/src/imageviewer.rs`、
  `/tmp/tabbar-oracle/`（C++ probe + 浅/深 grab）
- 规格速查：`.relay/PLAN.md`「关键规格速查」新增 DTabBar/DImageViewer 条目
- 测试入口：`cargo test -p widgets tabbar` / `cargo test -p widgets imageviewer`
