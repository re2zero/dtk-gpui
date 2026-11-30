# HANDOFF-042（会话 #38 / runner-lane1 round4 → 下一会话）
日期：2026-11-29  基线：git main @ `0dd5078`（T51 docs）+ 本会话 T52 改动（提交见 git log）
本会话：T52（Drawer）完成并手动验收；M9 进度 4/9。

## 一句话状态
**T52（Drawer）done**，验收四件套全过（cargo test 328 绿 / oracle Drawer 亮暗重截 /
TSV pass / click_tour ok）。下一可用任务：**T53（Effects，账本 todo）**，
其后 T54 Menu → T55 Window → T56 Widget → T57 FileDialog。
`task verify` 的 600s→600ms 超时插件 bug 仍在（HANDOFF-038）——已手动跑完 verify 命令串
（rc=0），走 `task done`。

## 本会话完成（T52）
### 真值（探针 `tools/probe/t52_drawer.cpp` + `t52_live.sh`）
- **DHeaderLine 30/38**：标题 QLabel 被布局拉满 header 整高、文字 VCenter →
  墨迹 card-local (10,8)-(235,24) / (10,12)-(299,28)；实现（24 行高盒 + items_center）
  与 oracle 逐像素相同（header 样例区亮暗 maxΔ0）。标题 16px/行高 24/左 10/右 14。
- **分隔线**：3px 槽、1px 线在槽中间行（card-local 31..33、行 32）、10% 前景
  #E5E5E5 / #3E3E3E、横向铺满内容区 1..765。
- **两个变体的 2px 右移 quirk**（本任务最大发现）：`DSwitchLineExpand::resizeEvent` /
  `DArrowLineDrawer::resizeEvent` 把 header `setFixedWidth(e->size().width())`
  = 整卡宽 767（内容区只有 765）→ 右侧开关/箭头整体右移 2px：
  开关轨道 x 700..749、箭头按钮 742..753（767 宽卡片）。旧实现右内容偏左 2px。
- **箭头 = dtkgui 内置 12px SVG**：`texts/go-up_12px.svg`（12×12 折线
  (1,8.5)-(6,3.5)-(11,8.5)、stroke 1.2、miter、butt；go-down 关于 y=6 镜像）。
  Qt 的 DBuiltinIconEngine 按原生 12px 画进 12×12 DIconButton（iconSize 16 不缩放）：
  墨迹 12 列×7 行、臂合成 115 light / 158 dark、WindowText 70% 着色。本机 XDG 没有
  go-up 的 DCI/内置副本（只有 bloom 24px `actions/24/go-up.svg`，缩到 12 只有 9×5 细线），
  所以按内置几何自绘（见实现）。
- **底分隔线 quirk**：`setExpandedSeparatorVisible(true)` 立刻 `show()`（折叠态也显示），
  下一次 setExpand 才回到跟随。
- **动画**：400ms InQuad。探针停 `D_DTK_DISABLE_ANIMATIONS` 后采样内容盒高度：
  t=289ms → h=18/36=0.50，t²=0.522，吻合。
- **DDrawerGroup**：expand B 收起 A、checkedId 跟随、collapse 后 checkedId 保留（quirk）；
  实机验证（A 开关蓝 532px→0、B 反之、caption 变「组 B」）。

### 实现
- `widgets/src/drawer.rs`：
  - `DRAWER_HEADER_BLEED = 2`、`HeaderLine::bleed_right()`（负右外边距 + 父级 stretch；
    **bleed 分支必须省略 `w_full()`**，否则负外边距被宽度覆盖、内容不动——本会话踩过）。
  - `DRAWER_ARROW_STROKE_WIDTH=1.2`、`DRAWER_ARROW_POINTS`、`drawer_arrow_outline()`
    （6 点 miter 描边轮廓）+ `ArrowLineDrawer` 改 canvas `PathBuilder::fill`
    （不用 `PathBuilder::stroke`：lyon 是 bevel、尖端少一行）。
  - `DrawerState::expanded_separator_forced` + `drawer_bottom_separator_visible()`
    （setExpandedSeparatorVisible(true) 的即时 show() quirk；apply_expand 清除）。
  - 单测 +4：`drawer_arrow_glyph_is_builtin_12px_polyline`、
    `drawer_bottom_separator_follows_expand_except_forced_show`、
    `drawer_forced_separator_clears_on_next_expand_change`、
    `drawer_variant_headers_bleed_to_full_card_width`。
- `widgets/src/lib.rs`：导出新常量/函数（DRAWER_HEADER_BLEED / DRAWER_ARROW_POINTS /
  DRAWER_ARROW_STROKE_WIDTH / drawer_bottom_separator_visible；移除未用的 16px paint 常量）。
- `tools/probe/t52_drawer.cpp`（新）：767 宽同构布局 + 几何/字体/分隔线/边框/墨迹/箭头矩阵
  + `--anim` 高度采样；`tools/probe/t52_live.sh`（新）：默认/折叠/展开三态 × 亮暗。
- `tools/regression-pages.tsv`：Drawer 行写 T52 全量注记；
  回归图 `tools/regression-shots/{,dark/}Drawer.png` 重截。

### 验收证据
- `cargo test --workspace` **328 绿**（16+19+20+273；+4）。
- 逐控件 diff（遮标题/内容文本/开关/箭头）**非文本区全部 0 px 超阈 maxΔ7**：
  header30/38、drawer 折叠/展开、switchline 折叠/展开、arrow 折叠/展开 × 亮暗；
  开关区亮 1 px / 暗 0 px（maxΔ13 圆角 AA）；箭头区 4 px（maxΔ32，AA 分布）；
  分隔线行 maxΔ3。
- oracle Drawer 亮/暗重截（tools/regression-shots/）；TSV pass；click_tour Drawer ok。

## 探针/环境教训（增量）
- **渲染与源码矛盾先强制重建**：本会话 19:49 的 `target/debug/gallery` 与源码不同步
  （Drawer 页 switchline 初始展开态丢失、卡片 43 高），rebuild 后恢复 82 高。诊断过程：
  加 eprintln（state 已是 expanded=true 但布局是折叠）→ 重建后即正常。以后再遇到
  「组件状态对但渲染不对」先 `touch`/强制重编再排查代码。
- **grab 的边界像素是不透明前填色**：Qt `QWidget::grab()` 会把 pixmap 预填成 Window 色
  （本机 light #F8F8F8，但探针里边缘读数是 240 —— CE_ShapedFrame 的 50% 填充 + 50% 前填
  + 1px 描边），圆角外不是透明。逐像素对比时 gallery 侧裁到卡片首像素即可（边缘仅 Δ2–3）。
- **`QWidget::grab()` 的子控件背景**：DHeaderLine 是透明 QLabel（父底透出），探针需垫
  Base 底板（header 样例）；DDrawer 自身不透明。
- **`--screenshot` 与实机点击互斥**：本次用 `setsid gallery &` + xdotool/scrot 抓三态，
  点击后必须等 400ms 动画完全落位（switch 收起后箭头抽屉上移 39px，600ms 仍偶发未落位 →
  1.2s 才稳）。

## 下一步精确动作（T53 Effects，M9 第 5 页）
1. `relay.js task claim T53` → 读 PLAN「关键规格速查」DCircleProgress/DWaterProgress/DTickEffect
   条目与「T23 决策」。
2. 探针 `tools/probe/t53_effects.cpp`：DCircleProgress 圆环 QRect 怪癖几何（lw3/100→span[2,96]、
   lw8/150→[7,136]、非正方形为椭圆）+ 点击 +10；DWaterProgress 波形/气泡/投影（停 33ms timer
   后手摆相位，亮暗）；DTickEffect 四向快照位移（`int(len/30)` ms 位移）。本机 HasAnimations=0
   注意 DTickEffect 的 timer 是否仍跑（T23 用闭式相位）。
3. gallery Effects 页逐控件 diff（页面元素多、注意 25s 截图与滚动），重点圆环弧端点/水波
   圆形遮罩/跑马灯两份副本相位。
4. 验收四件套 + `relay.js task done T53`（verify 会假超时）。

## 风险与阻塞
- relay `task verify` 超时 bug 未修：手动跑 verify 命令串后 `task done`。
- 磁盘：本会话清理 incremental + 旧测试二进制后 `/home` 约 3.5G 空闲；大链接前留意。
- 并行会话：HEAD 仍是 `0dd5078`（无他人新提交）；动 `gallery/src/main.rs` / `widgets/src/lib.rs`
  前照例 `git log -1` + `git status` 核对，用外科手术式 Edit。
- `/tmp/probe/out52*/` 与 `.relay/work/T52/` 证据未入库（重跑 `t52_drawer` + `t52_live.sh` 可重建）。

## 上下文指针
- T52：`widgets/src/drawer.rs`（文件头 + 常量/函数注释含完整真值）、
  `tools/probe/t52_drawer.cpp`、`tools/probe/t52_live.sh`、
  `tools/regression-shots/{,dark/}Drawer.png`、PLAN「T52 决策」。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`。
