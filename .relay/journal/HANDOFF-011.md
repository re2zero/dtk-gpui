# HANDOFF-011（sess_ea204da0 / 会话 #11 → 下一会话）
日期：2026-11-29  基线：git main @ 3cb6719（T21）

## 一句话状态
本会话完成 **T21（DFloatingWidget / DFloatingMessage / DMessageManager）**，
MCP `relay_task_verify T21` 通过（`cargo test -p widgets floating` **15 passed**；
全 crate **126 passed**），已提交 `3cb6719`。**M4 进度 3/6（T19、T20、T21
done）**；下一任务是 **T22（DDrawer/DDrawerGroup/DHeaderLine/
DSwitchLineExpand）**，当前 unclaimed。

## 本会话已完成（含证据）
- T21 提交 `3cb6719`：
  - `widgets/src/floating.rs`（1050 行）：浮层常量/几何纯函数
    （`floating_size_for` / `message_width_for` / `message_height_for` /
    `manager_content_width_for` / `manager_bottom_offset_for` / `ease_out_cubic`）+
    `FloatingWidget`（Window 底 + 18 圆角 + 阴影 + 6px 裁切边距）+
    `MessageManagerState`（消息栈、临时上限 3、4000ms 定时、animated 开关）+
    `send_message` / `send_message_with_cap` / `close_message` /
    `remove_message` / `clear_messages` + `MessageManager` 元素（绝对全页
    overlay、底部对齐、旧下新上、动画滑入/滑出）+ `MessageCloseButton`
    （32px `window-close_round` 自绘圆 + 7.2px X）。
  - `widgets/src/buttons.rs`：`PushButton::font_size()`（缺省 14，消息动作按钮
    用 16，与 QLabel 同字号）。
  - `gallery/src/main.rs`：新增 **Message 页**（EXTRA_PAGES 第 4 项）；常驻
    样例（警告图标 + 「磁盘中的原文件已被修改，是否重新输入？」+「重新载入」+
    关闭钮）在 `Gallery::new` 预置；页面按钮：临时消息、常驻消息、连续 3 条
    堆叠、清空、滑入动画 Switch；侧边栏改为可滚动（20 项 × 38px 超出内容区）。
- 测试：`cargo test -p widgets floating` 15 passed；`cargo test -p widgets`
  126 passed。
- oracle（本机 DTK 6.7 Qt6）：
  - `/tmp/msg-oracle/probe2.cpp`（`DApplication` + `DFloatingMessage` +
    `DMessageManager` + `DPushButton` 动作 + grab + 子控件 geometry）：
    offscreen（默认 9pt 字体）临时消息 **201×58**、常驻 427×64（内容
    171×46 / 397×52，contentsRect 内缩 6）；`DISPLAY=:0`（12pt→16px 字体）
    临时 241×58、常驻 **519×64**（label 304、动作按钮 92/110、关闭 32）。
    QLabel `ptF=12`/`fmPx=16`、`fmH=24`、WindowText alpha 178（0.7）；
    图标 30×30、hBox 边距 8 / 间距 5、内容底 = 父底（本机
    `DGuiApplicationHelper::HasAnimations=false`）。
  - `/tmp/msg-oracle/probe3.cpp`：3+1 条堆叠——旧在下、新在上
    （item0 y=174 … item3 y=0），内容 `max宽 + 40`；`sendMessage(par, floMsg)`
    直调不受 3 条上限（只有 icon+text 快捷接口限）。
  - 关闭钮真值：`window-close_round` 30px SVG（light 白圆 r11.5 + `#536076`
    X + 黑 5% 描边；dark 灰渐变圆 + `#C0C6D4` X）。
- 视觉/交互证据（全部目检）：
  - `/tmp/g-message-light.png`、`/tmp/g-message-dark.png`（常驻卡片贴底，
    与 probe 几何一致）
  - `/tmp/msg-transient-gallery.png`（临时消息出现在常驻上方）→
    `/tmp/msg-transient-gone.png`（4s 后消失）
  - `/tmp/msg-stack-gallery.png`（第三条/第二条/第一条 自上而下）
  - `/tmp/msg-anim-mid.png`（滑入中间帧：宽高/透明度渐变、底距 50）→
    `/tmp/msg-anim-end.png`（落位、1px 描边）→ `/tmp/msg-anim-gone.png`
  - `/tmp/msg-closed.png`（点关闭钮后消息移除）

## 关键决策与死路（本会话新增）
- **DMessageManager 不是「窗口顶部滑入」**：源码 `dmessagemanager.cpp` 内容
  容器 = 消息 `sizeHint + (40,0)`，水平居中，`moveBottom(par.bottom())`
  （动画开启时 `-50`）；布局 `QBoxLayout::BottomToTop` + 追加到末尾 → 旧消息
  在下、新消息在上，向上生长。任务标题的「顶部」是早期猜测，已按真值实现。
- **动画在本机是关闭的**：`ENABLE_ANIMATIONS = DGuiApplicationHelper::
  testAttribute(HasAnimations)`（DConfig `enableDtkAnimations`），本机
  offscreen 与 `:0` 都返回 0 → 无 1px 描边、间距 5、贴父底、无快照动画。
  gpui 版缺省 `animated=false` 对齐本机；打开后按源码规格：间距 10、
  描边 light 黑 12% / dark 白 10%、内容底 −50、400ms OutCubic。
- **gpui 无 transform**：DTK 用快照 QLabel `setScaledContents` 缩放；gpui 用
  「flex 居中的 0×0→目标宽高 + opacity 0→1」近似（中心/底边不动，与 Qt
  geometry 插值等价），内容在动画中裁切而非等比缩放；已知简化。
- **gpui 布局坑**：
  1. 消息行必须建独立 `.flex().flex_row()` 容器再挂 icon/gap/label/按钮；
     曾把子项直接串在 30×30 的 icon 容器上，导致内容纵向堆叠、卡片内容被裁。
  2. `.overflow_y_scroll()` 只实现在 `Stateful<Div>` 上：链上 **必须 `.id()`**
     才能调用（本会话第一次加滚动时漏 id，报 no method）。
  3. 绝对定位 overlay 以父级 padding 内边缘为基准：页面根有 `p(16)` 时消息
     离底 16px；Message 页把 padding 移到内层内容列，根只 `.relative()`。
  4. gpui scroll 容器需显式高度；gallery 侧边栏 `.h(px(725.))` =
     760 − 标题栏 34 − 行上边框 1，否则 min-height:auto 把整行撑高、消息贴底
     超出窗口。
- **消息宽度模型**：`icon 30 + text + 18(radius 余量) + [5+动作] + [5+关闭] +
  5 + 16 padding + 12 shadow margins`，与 oracle 全等（16px 字体下 Qt 519 vs
  我们 511，差 8 来自 DPushButton 左右 padding 14 vs 10；字号/行高一致）。
  18px 余量在 Qt 由 QBoxLayout 分给可伸展项（临时消息给 label、常驻给按钮）。
- **已知简化**：消息文本单行测量（DTK MessageLabel 会按最大宽度换行）；
  Resident 自定义控件只支持动作按钮标签（任意 QWidget 用 `FloatingWidget`
  自由组合）；卡片阴影用 gpui box-shadow + 6px 裁切近似 Qt 窗口合成。

## 下一步精确动作
1. 认领 **T22**：`relay_task_claim T22`（runner-lane1 可能已预认领，被拒先
   `relay_status`；同一 runner 就继续做）。读
   `.reference/dtkwidget/src/widgets/ddrawer.cpp`、`ddrawergroup.cpp`、
   `dheaderline.cpp`、`dswitchlineexpand.cpp` + dstyle 相关
   （PM_Drawer*/CE_Drawer*）；M4 里 DDrawer 是标题栏抽屉（不是侧边抽屉）。
2. 验收：`cargo test -p widgets drawer`（持 chain.lock 时 CLI verify 会超时 →
   优先 MCP `relay_task_verify`，或本地绿后 `task set T22 done`）。
3. 之后 M4 顺序：T23 水波/圆环/擦除特效 → T24 编辑扩展 → M5 收尾（16 页回归）。
4. 提交前 `cargo test -p widgets`；gallery 新页补浅/深截图；共享文件
   （`widgets/src/lib.rs`、`gallery/src/main.rs`）只暂存本任务 hunk；
   完成里程碑或上下文将满时做交接三步。

## 风险与阻塞
- gallery 侧边栏现在是滚动容器（20 项，`.h(725)`）：再加页需同步该常量，
  且新增项要 `flex_shrink_0`。
- 消息页截图依赖 `Gallery::new` 预置的常驻消息；`clear_messages`（堆叠/清空
  按钮）会清掉它，之后需重开窗口或点「常驻消息」按钮恢复。
- `.relay/config.json`、`.relay/runs.jsonl` 仍是 runner 未跟踪产物；
  `.relay/board.*` 为 relay 工具生成、未提交（沿用前几任务做法）。
- 并行 runner（`relay.js run --fuse 8 --max 12`，pid 218100）仍持
  `chain.lock`；T22 认领被拒按上述流程处理。

## 上下文指针
- 视觉基准：`tools/golden/{00-check,02-Slider,06-ToolTip,08-Dialog,15-ImageViewer}.png`
- T21 产物：`widgets/src/floating.rs`、gallery `build_message_page`
- oracle 工作目录：`/tmp/msg-oracle/`（probe2.cpp/probe3.cpp + light/dark/
  anim 截图 + `close-zoom.png`）
- 规格速查：`.relay/PLAN.md`「关键规格速查」新增 DFloatingWidget/
  DFloatingMessage/DMessageManager 条目
- 测试入口：`cargo test -p widgets floating` / `cargo test -p widgets`
