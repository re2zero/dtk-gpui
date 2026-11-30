# HANDOFF-018（sess_576f40f6 / 会话 #19 → 下一会话）
日期：2026-11-29  基线：git main @ 6fde473（T28 之后）
本会话提交：`6fde473`（T28 代码 + gallery）

## 一句话状态
本会话完成 **T28（SizeMode 紧凑模式贯穿 + HiDPI）**：新增
`widgets/src/sizemode.rs`（DStyle pixelMetric 全表 + `element` 等价 + HiDPI 辅助，
8 单测）、theme 的 SizeMode 环境变量/紧凑圆角、逐族贯穿（floating message/inputs/
tooltip/edits/titlebar/slider/FloatingButton），gallery 新增 SizeMode 页 +
`--compact` + `--scale`。`cargo test -p widgets sizemode` **8 passed**；widgets
**253 passed**；全仓 **292**（widgets 253 + icons 19 + theme 20）。**M5 进行中，
下一任务 T29（16 页全回归 + README/使用文档）**。

## 本会话完成（含证据）
- `widgets/src/sizemode.rs`（新，约 470 行）：
  - `element(mode, compact, normal)` = `DSizeModeHelper::element`；
    `is_compact`/`bool_element`。
  - DStyle `pixelMetric` 表：frame radius 6/8、top-level 18、contents margins 10、
    focus 2、button min 24/36、switch 柄 24×20/30×24 + 轨道 40×20/50×24、
    floating shadow 4/8 + offset 2/4 + margins 3/6、icon button 12/20、
    floating button 42/54（内容 36/48 + 3px 边）、layout margin/spacing 6/8+2/5、
    slider 16×20/20×24、menu indicator 8/14、tooltip 宽 300。
  - 控件私有：DLineEdit 图标 18/24 + 侧钮 28/40、DTitlebar 40/50 + 图标 24/32 +
    三键 = 标题栏高、DDialog 竖线 20/30 + 标题图标 24/32、DKeyLabel 最小高 18/24、
    DFloatingMessage 图标 20/30 + 关闭 20/32 + 动作高 24/36、DToolTip 圆角 6/8。
  - HiDPI：`normalize_device_scale`、`snap_to_device`（round(v·s)/s）、
    `device_pixels`、`icon_pixel_size`（round(逻辑×dpr)）、`icon_layer_ratio`
    （ceil(dpr)）、`preview_px`（预览缩放四舍五入）。
  - 单测 8 个（模块名 `sizemode`，verify 过滤命中）：element 语义、全表取值、
    固定值、控件私有、每族两值防回归、HiDPI snap/DPR 取整、图标尺寸/层比例、
    预览缩放。
- `theme/src/state.rs`：`SizeMode::{is_compact, frame_radius, from_env_value,
  from_env}`；`DtkTheme::init_with_size_mode`（`D_DTK_SIZEMODE=1` 初始化紧凑）；
  `set_size_mode` 重新应用 theme_json（圆角 token 6/8）；新增 3 个主题测试。
- `theme/src/theme_json.rs`：`config_json/load_config/apply` 增加 SizeMode，
  `radius`/`radius.lg` = `frame_radius`（整数，浮点会导致 ThemeConfig 解析失败）；
  紧凑 JSON 测试。
- 贯穿修复：
  - `floating.rs`：消息宽/高/内容高接收 mode；icon/close/action 尺寸按模式；
    `MessageCard::measure` 带 mode；关闭钮圆/字按 20/32 等比缩放；阴影委托 sizemode。
  - `inputs.rs`：DLineEdit 右侧图标 18/24；**`Input` 固有 `h()` 只对多行生效，
    改用 `gpui::Styled::h`**（普通模式输入框由 32 修正为 DTK 36，紧凑 24 生效）。
  - `tooltip.rs`：渲染圆角/内距按模式（sizeHint 同源）。
  - `edits.rs`：`key_label_height_for = max(最小高 18/24, 行高+2=26)`。
  - `buttons.rs`：`frame_radius_for`/`button_minimized_size_for` 委托 sizemode；
    DFloatingButton 外框 42/54 + 内容圆 36/48（DTK 探针实测）。
  - `window.rs`：titlebar 高/图标尺寸委托；gallery 标题栏图标按模式 24/32。
  - `selectors.rs`：switch 柄/轨道/圆角委托；slider 行高/柄厚 16×20/20×24。
  - `dialogs.rs`/`alert.rs`/`treeview.rs`：全部收敛到 sizemode。
  - `about.rs`/`filedialog.rs`：预览缩放 `preview_px` 四舍五入；`fd_px` round。
- `gallery/src/main.rs`：
  - `EXTRA_PAGES` 8→9，新增 **SizeMode** 页（第 25 项）：普通/紧凑 ButtonBox
    实时切换 + 10 行指标对照表（当前值高亮）+ HiDPI 读数（device_scale、1px
    设备像素、16px 图标位图/层比例）+ 样例（PushButton/IconButton/Switch/
    ProgressBar/LineEdit）。
  - `--compact`（覆盖 `D_DTK_SIZEMODE`）、`--scale <dpr>`（设
    `GPUI_X11_SCALE_FACTOR`，必须在 application 前）。
  - `--screenshot` 的 `capture_and_exit` 先 `wmctrl -i -r <id> -b add,above`
    + 激活，再 scrot（固化 T27 的置顶教训）。
  - 静态说明文案补 50/40、8/6、30/20 等双值。
- 验证：
  - `cargo test -p widgets sizemode` → 8 passed；`cargo test -p widgets` → 253；
    `cargo test -p theme` → 20；`cargo test --workspace` → icons 19 + theme 20 +
    widgets 253 全绿。
  - 截图（X11 1000×760，浅/深）：
    - `/tmp/t28/sizemode-normal-light.png`、`sizemode-compact-light.png`、
      `sizemode-compact-dark.png`、`sizemode-env-compact.png`（D_DTK_SIZEMODE=1）。
    - 交互切换：`sizemode-toggle-compact_000.png`（普通→紧凑）、
      `sizemode-toggle-back_000.png`（紧凑→普通）。
    - HiDPI：`sizemode-2x.png`（2000×1329，device_scale 2.00）、
      `sizemode-1_5x.png`（1500×1140，1.50，1px→2 设备像素/对齐 1.333 逻辑 px）。
    - 紧凑模式其他页：`Button-compact.png`、`Message-compact.png`、
      `Dialog-compact.png`、`Window-compact.png`、`Edits-compact.png`、
      `ToolTip-compact.png`；普通对照：`Button-normal.png`、`Edit-normal.png`、
      `Message-normal.png`。
  - DTK 探针 `/tmp/t28/qt/probe.cpp`（dtk6widget + offscreen）：
    normal floating 54×54 / icon 36×36 / flat 12×12；compact floating 42×42 /
    icon 24×24 / fbIconSize 20×20。

## 关键决策与死路（本会话新增，已同步 PLAN.md T28 决策）
- 尺寸模式统一收敛到 `widgets/src/sizemode.rs`，各控件 `*_for(mode)` 委托，
  不再保留第二份常量。
- `theme_json` 的 `radius` 必须是整数 usize（JSON `6`/`8`）；写 `6.0` 会让
  gpui-kit `ThemeConfig` 解析失败（本会话踩过）。
- `set_size_mode` 必须重新 apply theme JSON；否则 gpui-kit 自带组件（Input/Menu）
  圆角不切换。
- **gpui-kit `Input` 的 `h()` 是固有方法**（只对多行 Textarea 生效）→ 单行输入框
  必须 `gpui::Styled::h(...)` 才能覆盖默认 32；这也修正了普通模式 DLineEdit
  长期偏矮（32→36）。
- QML FlowStyle 派生控件（ProgressBar/ScrollBar）没有 sizeMode 概念
  （dtkdeclarative 无该逻辑）→ 保持固定半径 8/宽度 4 等；gpui-kit Slider 仅行高/
  柄厚取值切换，柄形仍是圆点（已知边界）。
- DFloatingButton 按 dtk6 探针改为 42/54 外框 + 36/48 内容圆（原实现 36/24 偏小）；
  normal 模式视觉有变化但符合 DTK。
- `GPUI_X11_SCALE_FACTOR` 是 gpui-pre 的 X11 缩放开关（winit 的
  `WINIT_X11_SCALE_FACTOR` 对本项目无效）；`--scale 2` 在 2.0 下窗口物理
  2000×1329（受屏幕高限制）。
- 截图必须置顶：`capture_and_exit` 已内置 `wmctrl -b add,above`，T29 可直接用。

## 下一步精确动作
1. 认领 **T29**：`relay_task_claim T29`（verify
   `bash tools/oracle.sh --all && test -s regression-report.md`）。
2. **先扩 oracle 覆盖**：`tools/oracle.sh --all` 目前只覆盖 collections 16 页，
   gallery 现有 25 页（16 + EXTRA_PAGES 9）。要么扩 oracle 脚本支持新增 9 页，
   要么给 SizeMode/Icons/Tree/TabBar/Message/Drawer/Effects/Edits/FileDialog
   补独立对照入口；否则 `--all` 不覆盖新页。
3. **统一 gallery 页滚动**：多数页根仍是 `.flex_1()...overflow_y_scroll` 不产生
   滚动；Dialog/FileDialog/SizeMode 已显式 `.h(px(725.))`。T29 全回归截图需要
   滚动时逐页改成显式高度。
4. 生成 `regression-report.md`（16 页 + 新增页的对照结论/已知差异/截图路径）。
5. 写 `README.md`（构建/运行、gallery 用法 `--page/--dark/--compact/--scale/
   --screenshot`、图标查找链与 DCI 使用说明、组件清单、验收方法）。
6. 每个任务提交前 `cargo test -p widgets`；共享文件只暂存本任务 hunk。
   `relay_task set done` 可能触发无头链代提交——提交前确认无其他会话 WIP。

## 风险与阻塞
- runner（`relay.js run --fuse 8 --max 12`，pid 218100）仍持 `.relay/chain.lock`；
  CLI verify 会等锁超时 → 本地跑 verify 命令后用 MCP 手动置 done（本会话 T28
  已如此）。
- 截图：已加自动置顶；但窗口位置随 WM 变化，交互脚本需用 `xwininfo` 取绝对
  坐标再加窗口内坐标（本会话踩过 `wmctrl -a` 后窗口移到 (71,78)）。
- `pkill -x gallery`（勿用 `pkill -f target/debug/gallery`，会误杀自身 bash）。
- 紧凑模式不是 collections 16 页 golden 的基准（golden 均为普通模式）；
  T29 对照时不要用 `--compact` 截基准页。
- `--scale 2` 在 1080p 屏上窗口高被截到 664 逻辑 px，页面需滚动；HiDPI 基准
  建议用 SizeMode 页（固定 725 高 + 自滚动）。

## 交接登记备注
- `relay_note` / `relay_handoff` 的 MCP 服务仍把会话误记为 **#9**（本会话实际
  #19）：按前例手工修正 `.relay/state.json` —— #19 置 `done/HANDOFF-018.md`；
  findings 条目被工具加了 "[M5·#9]" 前缀，正文自带 "[M5·#19]"，以正文为准。
- 本会话 code commit `6fde473` 只含 `widgets/src/*`、`theme/src/*`、
  `gallery/src/main.rs`；docs 提交只含 PLAN/findings/plan.json/state.json/HANDOFF。

## 上下文指针
- T28 产物：`widgets/src/sizemode.rs`（新）、`theme/src/state.rs`、
  `theme/src/theme_json.rs`、`gallery/src/main.rs`（`build_sizemode_page`、
  `--compact/--scale`、`capture_and_exit` 置顶）
- 规格速查：`.relay/PLAN.md`「T28 决策」+ `sizemode.rs` 模块文档表格
- DTK 探针：`/tmp/t28/qt/probe.cpp`
- 截图：`/tmp/t28/*.png`（normal/compact light/dark、交互 toggle、1.5x/2x、
  多页紧凑）
- 测试入口：`cargo test -p widgets sizemode` / `cargo test -p widgets` /
  `cargo test --workspace`
- gallery 截图：`./target/debug/gallery --page SizeMode [--compact] [--dark]
  [--scale 2] --screenshot /tmp/x.png`（退出 0，自动置顶）
