# HANDOFF-041（会话 #37 / runner-lane1 round3 → 下一会话）
日期：2026-11-29  基线：git main @ `09fb225`（T50 docs）+ 本会话 T51 改动（提交见 git log）
本会话：T51（Message）完成并手动验收；M9 进度 3/9。

## 一句话状态
**T51（Message）done**，`task done` 已落。下一可用任务：**T52（Drawer，账本 todo）**，
其后 T53 Effects → T54 Menu → T55 Window → T56 Widget → T57 FileDialog。
`task verify` 的 600s→600ms 超时插件 bug 仍在（HANDOFF-038）——验收走手动四件套 + `task done`。

## 本会话完成（T51）
### 真值（探针 `tools/probe/t51_message.cpp` + 实机）
- **阴影可见环比源码 α 小一个数量级**：`DDrawUtils::drawShadow` 的 `dropShadow` 内部
  再 `setOpacity(0.3)` + 8px 模糊，且 body 只占阴影矩形中央 → 控件 6px 边距里只剩模糊
  尾巴：light 自控件边 **248,247,246,245,244,244**（峰值 α4/255）、dark 37→36、
  顶边只有 1 级。gpui BoxShadow 直接按 α 画 → 旧 α0.25 峰值 Δ29（重 7 倍）。
  改 `FLOATING_SHADOW_ALPHA = 0.034`；标定后 246,246,245,245,244,244 / dark 36,36。
  **通用结论：DDrawUtils 阴影都要按「可见环峰值」反推 α。**
- **radius 余量 18 的归属**：有动作按钮 → 给按钮（DPushButton sizeHint 92 → 拉伸 110，
  文本 304 不动）；无按钮 → 给文本（临时 160→178）。常驻 519×64 =
  6+8+30+5+304+5+110+5+32+8+6、临时 241×58。旧实现恒给文本 → 卡片 511 宽（窄 8）且
  行溢出 8px（按钮 92、右移 24）。
- **关闭钮 = `window-close_round_30px.svg` ×32/30**：light 白圆 r11.5 + 1px 黑5% 描边
  （白区 24×24）+ 圆外 1px 阴影环；dark 黑8% r11 + r10.5 竖向渐变 **#7A7A7A→#626262**
  + 1px 白3%；X = 填充路径（墨迹 8×8、核心覆盖 0.94）。旧版 flat #6E6E6E/白区 22/X 169。
- **动画分支间距**：布局 spacing 恒 5；icon→label = addSpacing(10)+5 = **15**，其余 5
  （`spacing.cpp` 实测 Fusion 6→16）。宽度只 +10（常驻 534）。本机 DConfig 只读：
  `setAttribute(HasAnimations, true)` 被拒（"read-only option"）→ 动画分支无 oracle。
- **堆叠/贴底**：BottomToTop + AlignHCenter → 旧在下、新在上、逐条居中；实机三条
  129/193/161 宽与公式一致。

### 实现
- `widgets/src/floating.rs`：`FLOATING_SHADOW_ALPHA`；`message_radius_extra_allocation()`；
  `message_width_for(mode, label_width, action_width, has_close, icon_gap)`；
  `message_action_width_for` = 文本+28（原 +20）；`message_icon_gap_for`（5/15）；
  `message_spacing_for` 恒 5；MessageCard 布局（动作按钮 `div().w(110)`+stretch）；
  MessageCloseButton 重写（canvas X + 圆片 absolute 定位 + dark 渐变 + 1px 白3% 描边）。
- `widgets/src/lib.rs`：导出新增（MESSAGE_RADIUS_EXTRA / FLOATING_SHADOW_ALPHA /
  message_icon_gap_for / message_radius_extra_allocation）。
- `tools/probe/t51_message.cpp`（新，亮暗 + `--anim` 尝试 + 阴影环剖面 + 关闭钮矩阵）。
- `tools/regression-pages.tsv`：Message 行写 T51 全量注记。

### 验收证据
- `cargo test --workspace` **324 绿**（16+19+20+269；新增 2 个、改写 3 个）。
- `oracle.sh --gallery --pages Message`（亮）+ `--dark` 重截（tools/regression-shots/）。
- 对齐 diff（卡片 519×64，遮文本/图标/按钮文字/关闭钮）：**0 px 超阈 maxΔ4**；
  唯一例外 = 窗口最底行 519px（页面边缘伪影，非卡片）。文本区为 swash 既定边界；
  图标 118px = 探针 SP_MessageBoxWarning vs gallery 主题 DCI dialog-warning。
- TSV pass；`click_tour.sh --page Message` ok（0 panic）。
- 实机 `t51_live.sh`：临时消息 241 宽、三条堆叠顺序/宽度/居中均正确。

## 探针/环境教训（增量）
- **磁盘满会伪装成链接错误**：本机 `/home` 曾 100%（580M 空闲），`cargo test` 报
  `collect2: ld terminated with signal 7 [Bus error]`。清理 `target/debug/incremental`
  + 旧测试二进制（各 crate 只留最新一个 `deps/<crate>-<hash>`）后恢复（7G 空闲）。
  以后遇到 Bus error/链接诡异失败先 `df -h /home`。
- `DGuiApplicationHelper::setAttribute(HasAnimations, true)` 在 DConfig 下**只读**，
  探针拿不到动画开启分支（T41 结论再次确认）。
- 探针安全区：探针用 `QWidget::grab()` 时阴影环只在控件矩形内可见（Qt 自身裁切），
  与 gallery 的 FloatingWidget `overflow_hidden` 同口径。
- Qt 的 QLabel 在 QHBoxLayout 里被拉高的规则（transient 高 30 / resident 36）由行高决定，
  gpui 用 `h_full + items_center` 精确等价（文本墨迹 x50..344/y25..40 与 oracle 全等）。

## 下一步精确动作（T52 Drawer，M9 第 4 页）
1. `relay.js task claim T52` → 读 PLAN「关键规格速查」DDrawer/DHeaderLine/DSwitchLineExpand
   条目与「T22 决策」。
2. 探针 `tools/probe/t52_drawer.cpp`：DHeaderLine（无内容 30 / setContent 38）+ DDrawer
   折叠/展开（分隔线 3px、圆角 8、FrameBorder）+ DSwitchLineExpand / DArrowLineDrawer
   × 亮暗；本机 `D_DTK_DISABLE_ANIMATIONS`/DConfig 动画关闭 → 直接切高度（无 InQuad 动画）。
3. gallery Drawer 页逐控件 diff，重点：header 高、标题 16px/行高24 左10 右14、分隔线
   10% 前景 3px 槽、SwitchButton 槽 58×32、箭头 12×12、展开后总高公式。
4. 验收四件套 + `relay.js task done T52`（verify 会假超时）。

## 风险与阻塞
- relay `task verify` 超时 bug 未修：手验后 `task done`。
- 磁盘：`/home` 仍只剩 ~7G，`cargo test` 前留意；不要再并行跑大链接。
- 并行会话：本 runner lane1 round3 持有 chain.lock；动 `gallery/src/main.rs` 前照例
  `git log -1` + `git status` 核对。
- `/tmp/probe/out51/` 证据未入库（重跑 `t51_message` + `t51_live.sh` 可重建）。

## 上下文指针
- T51：`widgets/src/floating.rs`（文件头 + 常量/函数注释有完整真值）、
  `tools/probe/t51_message.cpp`、`tools/regression-shots/{,dark/}Message.png`、
  PLAN「T51 决策」。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`。
