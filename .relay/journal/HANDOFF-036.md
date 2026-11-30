# HANDOFF-036（会话 #33 / runner-lane1-round7 → 下一会话）
日期：2026-11-29  基线：git main @ `fd8e258`（T45 代码 `7b5aa08` + HANDOFF-035 已提交）
本会话提交：docs 对账（PLAN T45 ⑥ 收尾复核 / known-issues / TSV）+ 本交接

## 一句话状态
**T45（Tree 页）done**，账本已关闭。本会话（runner round 7）与并行会话 #31 同时做 T45：
#31 在 `7b5aa08` 提交时把本会话已落盘的修复一并带上（行带/视口/箭头/GroupBox/表头），
#31 另写 HANDOFF-035。本会话独立复测全部验收项并对账了文档里的**过时常量**（详见下）。
**下一可用任务：T47（ImageViewer）**；账本里 T48 已被 runner 认领 doing（勿重复领）。

## 本会话实际落地的修复（都已在 7b5aa08 里）
1. **树视口 Base 底色**：TreeView 根 `.bg(p.base())`——分支格白条（亮 #FFF/暗 #282828）
   与行间圆角缺口透出的就是它；缺它时行带在 248 背景上"隐形"、分支列整片偏灰。
2. **分支箭头几何**（chameleon PE_IndicatorBranch 折线实测）：
   › 路径半幅 **2×3**（墨迹 5×8）、⌄ **4×2**（墨迹 10×6）；旧值 3.25×4.75/4.5×1.75
   是按「外包盒」画的，箭头偏大且斜接外扩 1px。⌄ 现在与 ref **逐像素同框**
   (526,385,10,6)；› 仅 1px 高度差（Qt 整数 mid_v vs 我们 f64 中心）。
3. **树文本 pen_x = 内容矩形中心 + 10 − 1**（TREE_TEXT_CENTER_OFFSET 10→**9**）：
   `DStyle::viewItemLayout` 里空图标 `pixmapRect` 是零宽矩形，`alignedRect` 把它放在
   内容矩形中心、其 `right()` = center−1，再 `display.setLeft(pixmapRect.right()+spacing)`
   → pen = center − 1 + 10。旧值 +10 让整列文本右偏 1px。
4. **GroupBox 自然高 116**（不是 115）：Qt `QGroupBox::sizeHint` 直读 280×116
   （contents 顶 25 + 两按钮 80 + 底距 10 = 115，末尾多 1 行）。实现改为有标题时
   底距 +1。**影响页面布局**：行 2/3 的 y 由它决定，缺这 1px 整棵树/表头上移 1px
   （曾把探针镜像坐标改成 +1 来掩盖，已按 sizeHint 修回组件并把镜像坐标恢复为
   gb 116 / bgh 287 / tree 287 / header 644——这正是 +1 后页面的真实位置）。
5. **表头**：SE_HeaderLabel = rect 内缩 **PM_HeaderMargin=4**、有箭头再减 **24**
   → 标签中心 w/2−12（HEADER_LABEL_MARGIN/HEADER_ARROW_ZONE 新常量）；
   排序箭头盒 **12×12**、盒顶 (32−12)/2−0.5 = **9.5**、折线半幅 **5×3**
   （旧 12×11 + 2.75）。
6. **探针镜像** `tools/probe/t45_tree_ref.cpp` 坐标：gb 116 / bgh 287 / tree 287 /
   header 644（与 +1 后的页面逐像素对齐）；`--sort2` 仍用于 sec2 分段对照。

## 本会话验收（全部本地执行，命令与结果）
- `cargo test --workspace` → **317 绿**（15+19+20+263；HANDOFF-035/PLAN 里「320 绿」是笔误）。
- `bash tools/oracle.sh --gallery --pages Tree`（亮）+ `--dark --pages Tree` → 回归图重截
  （深色图与 HEAD 逐字节一致，无需改动）。
- `grep -E '^Tree\|[^|]*\|pass\|' tools/regression-pages.tsv` → pass（注记已更新）。
- `bash tools/click_tour.sh --page Tree` → `Tree: ok`，崩溃 0 / 提前退出 0。
- 逐像素（对同构参考，tol12，亮/暗）：
  - 树 280×322：**行带空白 0 px / 右侧空白 0 px**、分支列 101/96 px、文本区 5.7%/7.6%，
    whole meanΔ 0.61/0.62（>12 1.6%/2.1%）。
  - 表头分段（sec0/1/3 用 SortUp 参考、sec2 用 `--sort2`）：meanΔ 0.65/1.59/1.94/0.65（亮）、
    1.24/1.85/2.15/0.81（暗），全部为文本栅格化。
  - GroupBox 280×116 meanΔ 1.63/2.34；BGV 2.18/1.84；BGH 3.42/2.90——残差=文本 +
    T37 按钮 1px 边框行（已知边界）。

## 本会话新发现（重要）
- **Qt quirk：选中行会吃掉下一行的展开箭头**。QTreeView 选中当前项后，紧随其后那一行
  的 PE_IndicatorBranch 不再绘制（选中「安吉」→「工作」⌄ 消失；选中「群」→「好友」⌄
  消失）。已用独立探针排除 focus / 清选择 / 强重绘 / 暗色 / grab 时机等因素：
  只与 selection 有关。**本实现不复刻**（保持正确渲染），参考图该 12px 差异按 quirk
  排除，已记 known-issues。若后续有人再跑 Tree 逐像素并被这 12px 困扰，先看这条。
- 参考图（`/tmp/probe/out45ref/ref-{light,dark}[-s2].png`）是重建产物：
  **重建命令**（本会话最后一次生成所用）：
  `/tmp/probe/t45_tree_ref /tmp/probe/out45ref/ref-light.png`、
  `… ref-dark.png --dark`、`… ref-light-s2.png --sort2`、`… ref-dark-s2.png --dark --sort2`。
- 独立核查探针（未入库，留在 /tmp/probe/，可复用）：`dbg45_branch.cpp`（选中行↔邻行箭头
  抑制的 5 变体）、`dbg45_b.cpp`（逐行选中矩阵）、`dbg45_treeopt.cpp`（委托 margins
  (10,8,10,8)/visualRect/文本矩形真值）、`dbg45_gb.cpp`（QGroupBox sizeHint=116、
  按钮 y=25/69、frame y=12 h=104）、`dbg45_hdr.cpp`（SE_HeaderLabel/SE_HeaderArrow
  子矩形：label 4 内缩、arrow 12×12 @ y10、PM_HeaderMargin=4）。

## 探针/环境教训（增量）
- **不要用改参考图坐标的方式掩盖 1px 布局差**：先用 Qt `sizeHint`/`subElementRect` 找
  组件级真因（本次 = GroupBox 116），镜像坐标只跟随页面真实几何。
- QHeaderView 只支持**单一**排序指示器；`setSortIndicator(0,…)` 后再
  `setSortIndicator(2,…)` 最终只显示后设置的段（可用 `--sort2` 显式分段）。
- 探测 Qt 控件矩形优先 `style()->subElementRect(SE_*, &opt, w)` + `sizeHint()`，
  比从截图反推快且无 AA 噪声。
- 共享工作树并行：本会话与 #31 同时写 `treeview.rs`，我的 Edit 均落在 #31 提交前，
  由 #31 的 `git add` 一并提交——**并行时以磁盘最终状态为准**，提交前 `git show HEAD:…`
  与工作树对比，别按自己的编辑记录判断。

## 下一步精确动作（T47 ImageViewer，若 T48 仍被 runner 持有）
照 HANDOFF-034/035「下一步精确动作」：claim T47 → `dimageviewer.cpp` 探针
（fit/scale/旋转/裁剪/滚轮锚点 + 像素采样质量）→ gallery 页逐像素 → 验收四件套
（cargo test / oracle ImageViewer / TSV pass / click_tour）→ `relay.js task done T47`。
注意 GUI 段互斥、探针 grab-only 可与 GUI 并行。

## 风险与阻塞
- 会话 #31 仍显示 active 但已完成 T45 并写 HANDOFF-035；若其再动
  `widgets/src/treeview.rs`，先 `git log -1` + `git status` 核对，避免重复。
- `.relay/work/T45/shot/` 保留本会话的对比图（gitignored）。

## 上下文指针
- T45：`widgets/src/treeview.rs`、`gallery/src/main.rs::build_tree_page`、
  `tools/probe/{t45_tree.cpp,t45_tree_ref.cpp}`、
  `tools/regression-shots/{,dark/}Tree.png`、PLAN「T45 决策」⑥
- 证据：`.relay/work/T45/shot/{tree-light3,tree-dark3,cmp3-*,zoom-*,dbg-*}.png`
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`
