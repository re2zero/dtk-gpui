# HANDOFF-017（sess_602a7660 / 会话 #18 → 下一会话）
日期：2026-11-29  基线：git main @ 33b924f（T26 之后）
本会话提交：`1087448`（T27 代码 + gallery）

## 一句话状态
本会话完成 **T27（DFileDialog）**：新增 `widgets/src/filedialog.rs`（约 2600 行，
22 单测），gallery 新增 FileDialog 页（0.72 预览，真实 HOME/Desktop 目录、
侧栏 11 项、历史、三视图、格式过滤、文件名编辑、三模式）。`cargo test -p widgets
filedialog` **22 passed**；widgets **244 passed**；全仓 **280 passed**（widgets 244
+ icons 19 + theme 17）。**M5 进行中，下一任务 T28（SizeMode + HiDPI）**，当前 todo。

## 本会话完成（含证据）
- `widgets/src/filedialog.rs`：
  - 规格常量（native 1074×658 / 圆角 18 / 工具条 58 / 侧栏 163.5 / 卡片
    197.5×194 / 页脚 141.5、有格式行 195.5），全部取自 collections
    `DFileDialog_1.png`（无格式行）与 `_2.png`（有格式行）逐像素测量
    （`.reference/dtkwidget/examples/collections/images/example/`）。
  - `file_dialog_metrics(scale, has_filters)`：统一产出编辑框/取消/保存/格式行
    矩形；无格式行时取消(151)+保存(154)并排，有格式行时编辑框加宽到 x=82.5、
    w=812.5，取消/保存改右列 x=909 上下堆叠（`_2` 布局）。
  - 模型层（纯函数）：`FileSidebarKey` 11 项（默认路径、分隔线、resolve_path）、
    `FileEntry::from_path`/`scan_directory`（目录在前、`show_hidden` 过滤、
    大小/格式名）、`FileFilter::parse`（无 `*`/`?` 模式丢弃 → 「所有文件」空模式
    匹配全部）/`matches`/`filter_entry_indices`（目录恒保留）、`FileHistory`
    （back/forward/can_*）、`xdg_user_dir`（`~/.config/user-dirs.dirs` 优先，
    英文目录存在则用，否则中文兜底）、`glob_match`、`format_size`、
    `joined_path`、`file_count_text`/`file_dialog_title`/`file_name_label`/
    `file_accept_text`（保存/打开/选择目录）。
  - 绘制层：`FileGlyph` 手绘 20×20 矢量字形（chevron/home/搜索/网格/列表/
    详情/关闭/清除，canvas + PathBuilder），`glyph_paths` 可单测；滑块
    （136×18、2×6 点距 5、18 圆手柄、蓝/灰分界 55%）。
  - `FileDialog` 元素：无状态卡面 + 全回调（sidebar/activate/navigate_history/
    home/close/cancel/accept/view_mode/filter/clear_filename/search），
    图标网格按行 chunk（无 gap_x/gap_y）；列表/详情行为补充实现。
- `widgets/src/lib.rs`：`pub mod filedialog;` + 全部类型/常量导出；
  `gallery/src/main.rs`：FileDialog 页（`EXTRA_PAGES` 第 8 项，页根
  `.h(px(725.))` 可滚）、`fd_navigate`/`fd_filters`/`fd_visible`、
  `fd_filename: Entity<InputState>`、模式切换 Save→Open→Directory、重开按钮。
- 交互/视觉实测（X11 1000×760，全部目检）：
  - 浅色：`/tmp/t27/final-light3.png`（带格式行，对齐 `_2`）、
    `/tmp/t27/fd3-dir.png`（选择目录/无格式行，对齐 `_1`）、
    `/tmp/t27/compare-light2.png`（与 golden `_2` 并排）。
  - 深色：`/tmp/t27/final-dark5.png`；深色初版误截到全屏 ZCode 窗口，
    `wmctrl -i -r <id> -b add,above` 后正确。
  - 交互序列 `/tmp/t27/fd-*.png`：侧栏 桌面/主目录、返回/前进、双击进入、
    选中、清除/输入文件名、过滤切换、列表/详情、保存/打开/目录模式、
    接受/取消/关闭/重开、内容滚动（浅深）。
- golden 局部裁片：`/tmp/t27/crop-*.png`、`/tmp/t27/gold2-footer.png`。

## 关键决策与死路（本会话新增，已同步 PLAN.md T27 决策）
- `dfiledialog.cpp` **只是 QFileDialog 薄封装**（仅设 `_dtk_widget_custom_combobox_list`
  / `_dtk_widget_custom_lineedit_list` / `_dtk_widget_filedialog_mixed_selection`），
  可见 UI 由 DDE 平台主题绘制 → 视觉真值只能取 collections 截图，C++ 源码无布局。
- 实现为「纯函数模型层 + 无状态元素 + 回调」，与 About/License/Dialog 同用法；
  gallery 的 scale 与 native 同源（所有几何经 `file_dialog_metrics`）。
- 侧栏/工具条字形无 DCI 对应物 → 手绘矢量，避免打包图标。
- 「最近访问」无历史后端 → 映射 HOME（已知简化）。
- 过滤器下拉无 popup → gallery 点击循环切换（已知简化）；搜索钮无面板
  （仅图标态 + 状态提示）；列表/详情为补充视图；不做橡皮筋框选。
- `_2` 实测：编辑框右缘 = 按钮列左缘 − 14 = 895，宽 812.5；按钮列
  x=909、w=154（finding 里“918”是早期笔误，以代码/规格 812.5 为准）。
- 截图陷阱：scrot 前必须把 gallery 置顶（`wmctrl -i -r <id> -b add,above`），
  鼠标停 (5,5) 并等待数秒，否则截到 ZCode 或 hover 态。

## 下一步精确动作
1. 认领 **T28**：`relay_task_claim T28`（SizeMode 紧凑模式贯穿 + HiDPI，
   verify `cargo test -p widgets sizemode`）。要点：DSizeModeHelper 的两种
   模式切换（圆角 6/8、边距/槽位等全量取值），先梳理已在各文件写死的尺寸
   常量，再抽 `sizemode` 模块 + 逐族取值；HiDPI 检查 `scale` 与 `device_scale`
   在截图/gallery 里的取整路径。
2. T29 回归：`bash tools/oracle.sh --all` 只覆盖 collections 的 **16 页**；
   gallery 现有 **24 页**（16 + EXTRA_PAGES 8：Icons/Tree/TabBar/Message/
   Drawer/Effects/Edits/FileDialog）。T29 需扩展 `tools/oracle.sh` 或补
   额外页对照，否则 verify 的 `--all` 不覆盖新增 8 页。
3. T29 前统一修 gallery 页面滚动：多数页根仍是 `.flex_1()...overflow_y_scroll`
   不产生滚动；已修 Dialog（`.h(725)`）与 FileDialog（`.h(725)`），其余页
   截图需要滚动时会踩坑。
4. 每个任务提交前 `cargo test -p widgets`；共享文件只暂存本任务 hunk。
   **`relay_task set done` 会触发无头链自动代提交工作树**——提交前确认没有
   别的会话 WIP；`.relay/board.*`、`config.json`、`runs.jsonl` 保持未提交。

## 风险与阻塞
- runner（`relay.js run --fuse 8 --max 12`，pid 218100）仍持
  `.relay/chain.lock`；CLI verify 会等锁超时（T27 即“验收超时 >600s”）→
  本地跑 verify 命令后用 MCP `relay_task_set T27 done` 手动验收。
- 交互截图：`pkill -x gallery`（勿用 `pkill -f target/debug/gallery`，会误杀
  执行命令的 bash 自身）；`wmctrl -i -r <id> -b add,above` 置顶后再 scrot；
  光标停 (5,5) 避免 hover。
- 其他窗口会遮挡 gallery；实测截图以 `/tmp/t27/*.png` 为准。
- DFileDialog 的 X11 oracle **不可用**（DDE 平台主题不在本机）→ 只能对
  collections 静态截图，交互行为（侧栏历史/过滤/按钮）按 QFileDialog 语义。

## 交接登记备注
- `relay_note` / `relay_handoff` 的 MCP 服务仍把会话误记为 **#9**（本会话实际
  #18）：按前例手工修正 `.relay/state.json` —— #18 置 `done/HANDOFF-017.md`；
  findings 条目被工具加了 "[M5·#9] 06:19" 前缀，正文自带 "[M5·#18]"，以正文为准。
- 本会话 code commit `1087448` 只含 `widgets/src/filedialog.rs`、
  `widgets/src/lib.rs`、`gallery/src/main.rs`；docs 提交只含
  PLAN/findings/plan.json/state.json/HANDOFF。

## 上下文指针
- T27 产物：`widgets/src/filedialog.rs`（约 2600 行）、gallery `build_filedialog_page`
  + `fd_filters`/`fd_visible`/`fd_navigate`（`gallery/src/main.rs`）
- 规格速查：`.relay/PLAN.md`「DFileDialog 规格」+ T27 决策
- 视觉 golden：`.reference/dtkwidget/examples/collections/images/example/DFileDialog_1.png`、
  `DFileDialog_2.png`（`.reference` 为 gitignore，环境重建需重新解包）
- 截图：`/tmp/t27/final-light3.png`、`/tmp/t27/final-dark5.png`、
  `/tmp/t27/compare-light2.png`、`/tmp/t27/fd-*.png`
- 测试入口：`cargo test -p widgets filedialog` / `cargo test -p widgets` /
  `cargo test --workspace`
- gallery 截图：`./target/debug/gallery --page FileDialog --screenshot /tmp/x.png`
  （退出 0）
