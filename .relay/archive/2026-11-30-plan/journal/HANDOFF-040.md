# HANDOFF-040（会话 #36 / runner-lane1 round2 → 下一会话）
日期：2026-11-29  基线：git main @ `b16a1aa`（T50 feature；本交接随后提交 docs(relay)）
本会话：T50（Dialog）完成并手动验收；M9 进度 2/9。

## 一句话状态
**T50（Dialog）done**，`relay.js task done T50` 已落。下一可用任务：**T51（Message，账本 todo）**，
其后 T52 Drawer → T53 Effects → T54 Menu → T55 Window → T56 Widget → T57 FileDialog。
`task verify` 的 600s→600ms 超时插件 bug 仍在（HANDOFF-038）——验收走手动四件套 + `task done`。

## 本会话完成（T50）
### 真值（探针 + 实机；全文见 PLAN「T50 决策」）
- **字号整体 +2 是根因**：DFontSizeManager 基准 `{40,30,24,20,16,14,13,12,11,10,8}` 加
  `app 字体 − 14`；本机 app=16px → T4=22/T5=18/T6=16/T8=14/T10=12。旧实现全部按
  T4=20/T5=16/T6=14/T8=12/T10=10（少 2px）。
  - DDialog：标题 T5 18px（label 高 27）、正文 T6 16px（高 24）。
  - About：标题/产品名 18（标题行 27、产品名行 26）；tips 12 Thin/行 18；正文 14/行 21。
  - License：名称 22 Bold/行 32；版本/版权 16 DemiBold/行 24；正文 16/行 24；列表行文本 16。
- **按钮高 36**：`DIALOG::BUTTON_HEIGHT=28` 在 `ddialog.cpp` 中**未被引用**（任务标题的
  28 假设不成立）；按钮行 `y = 标题栏50 + 内容 + spacer10`，高 36、底边距 10。
- **三色按钮**：Normal=QPushButton、Warning=DWarningButton（文本 #FF5736）、
  Recommend=DSuggestButton（Active accent #1F6EE7 系渐变）——与 gallery PushButton
  逐像素同色；Normal 的 1px bevel+微渐变沿用 T37「视觉不可见」结论，masked 残差 0%。
- **两字 CJK 文本 quirk**：`DDialog::insertButton` 对「恰 2 字符且均为 Han/Katakana/
  Hiragana/Hangul」的文本插 `QChar::Nbsp` → 「取 消」「授 权」。已实现
  `dialog_button_text()` + 单测。
- **关闭钮 X**：DCI window_close 墨迹 **10×10**（50×50 钮内 bbox 350..359/20..29）。
  12px 画布端点内缩 **1.6** + 1.2 笔宽（旧 0.75 → 12×12）；端角 AA 196/188 vs Qt 161/190。
- **DInputDialog**：DDialog + addSpacing(10) + DLineEdit 36 + 取消/确定（Normal，Confirm
  默认）。DLineEdit 有文本时清除钮**常驻**（QLineEditIconButton 26×22 = 白圆 14 +
  8×8 X #838C9C，右 3/上 7）。gallery 的 line_edit 是 placeholder 状态（无清除钮）；
  为真实输入态在 InputDialog 内叠加清除钮（点击 `set_value("")`，已实机截图验证）。
- **About/License 预览**：0.75 卡 405×218、0.8 卡 720×640；License 列表 0.8 后行高 32、
  文本左 16、chevron 右缘 8、row0/row1 底色 241/234 与 oracle 一致；详情页 0.8 与
  原生×0.8 逐带对齐（名称 ink y 66..84 vs 66..84，各行 ±1–3px）；About 原生右列
  Version/6.0.19/Homepage/链接/Description 逐带对齐（右列视口 193、从 y=77 开始）。

### 实现
- `widgets/src/dialogs.rs`：T5/T6 18/16；`dialog_button_text()`；关闭 X inset 1.6；
  InputDialog 清除钮覆盖层（常量 `DIALOG_CLEAR_*`）。
- `widgets/src/about.rs`：About/License 全部字号与行高上调；close_button inset 1.6。
- `gallery/src/main.rs`：页描述文案 16/14 → 18/16。
- `tools/regression-pages.tsv`：Dialog 行写成 T50 全量注记。
- 探针：`tools/probe/t50_dialog.cpp`（plain/icon/kinds/input × 亮暗）、
  `t50_about.cpp`（About 原生 + License 列表/详情）、`t50_live.sh`（滚动实机）。

### 验收证据
- `cargo test --workspace` **322 绿**（16+19+20+267）。
- `oracle.sh --gallery --pages Dialog`（亮）+ `--dark` 重截（tools/regression-shots/）。
- masked diff（遮文本/图标，tol12）：restore **1.05%** / mean 0.66、input **2.70%**
  （按钮残差=探针未加载翻译的 Cancel/Confirm）、About 8.55%（残差=文本栅格化+logo AA）、
  License 列表/详情几何逐带对齐；titlebar 残差 0.09–0.66%。
- TSV pass；`click_tour.sh --page Dialog` ok（0 panic）。

## 探针/环境教训（增量）
- **grab 含 DAbstractDialog 的 DBlurEffectWidget**（80% AutoColor）→ 半透明蒙层。做法：
  `findChildren` 里 hide 掉类名含 Blur 的直系子控件，再 `w->render()` 到预填 Window 色的
  QImage —— 与 gallery「卡面=Window」口径一致（T26 约定）。
- `QWidget::grab()` 的 X11 焦点：必须 activateWindow + 250ms 事件泵（T38 方法学），
  且 DInputDialog 会把焦点给内部 QLineEdit → 探针里 `setFocusPolicy(Qt::NoFocus)` +
  `setSelection(0,0)` 才拿到 gallery 的未聚焦静态态。
- **实机滚动取证**：轮询指针必须放页面左边距（如 x+210），放到卡片中央会把滚轮事件
  送给内部 ScrollArea（About 右列滚到底、License 页被跳过）。
- DInputDialog 的 lineEdit 只是 placeholder（gallery `mk_input` 只设 placeholder）——
  比较前先对齐状态，否则会误判「缺清除钮」。
- 临时验证清除钮：`InputState::new(...).default_value("abc")` 一行即可（改完还原）。

## 下一步精确动作（T51 Message，M9 第 3 页）
1. `relay.js task claim T51` → 读 PLAN「关键规格速查」DFloatingWidget/DFloatingMessage/
   DMessageManager 条目与 T21 决策（T21 决策在档案/PLAN 里搜「T21」）。
2. 探针 `tools/probe/t51_message.cpp`：DFloatingWidget（FloatWidget 模式，父窗口内）
   + DFloatingMessage（icon 30/关闭 32/动作按钮 36）+ DMessageManager 四条消息的
   亮/暗 grab；本机 `enableDtkAnimations=false` → **无滑入动画/无 1px 描边**分支。
   注意 FloatingWidget 的 CT 尺寸 = 内容+2×margins（宽再 max(2r, ...)）。
3. gallery Message 页逐控件 diff（tools/widget_diff.py），重点：圆角 18、阴影
   radius 8/4 + offset (0,4)/(0,2) α.25、icon 30、关闭钮 X、消息宽度公式。
4. 验收四件套 + `relay.js task done T51`（verify 会假超时）。

## 风险与阻塞
- relay `task verify` 超时 bug 未修：手验后 `task done`。
- 并行会话：本 runner lane1 round2 持有 chain.lock；动 `gallery/src/main.rs` 前照例
  `git log -1` + `git status` 核对（本会话提交后 HEAD 前进）。
- `/tmp/probe/out50/` 证据未入库（重跑 t50_* 可重建）。

## 上下文指针
- T50：`widgets/src/dialogs.rs`（文件头 + 常量注释有完整真值）、`widgets/src/about.rs`、
  `tools/probe/{t50_dialog.cpp,t50_about.cpp,t50_live.sh}`、
  `tools/regression-shots/{,dark/}Dialog.png`、PLAN「T50 决策」。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`。
