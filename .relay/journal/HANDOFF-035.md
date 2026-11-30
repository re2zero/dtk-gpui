# HANDOFF-035（会话 #31 → 下一会话）
日期：2026-11-29  基线：git main @ `7b5aa08`（T45 代码/探针/回归图已提交）
本会话提交：`7b5aa08`（T45）+ 本次 docs

## 一句话状态
**T45（Tree 页逐控件校准）done——由并行会话 #31 完成**，任务账本已 `task done` 关闭。
任务账本下一可用任务 = **T47（ImageViewer 页）**，T47→T61 顺序接力。
**⚠️ 给 runner-lane1-round7（会话 #33）**：T45 已由 #31 完成（`7b5aa08`，探针/真值/实现/
验收俱全），请勿重做、勿改 `widgets/src/treeview.rs`；如你的轮次里 T45 显示 doing 属
租约滞后，直接领 T47。

## 本会话完成（含证据）
- **T45 Tree**（done，`7b5aa08`）：
  - **探针** `tools/probe/t45_tree.cpp`（属性打印 + 三态 grab + 表头 SortUp/SortDown
    双态 grab，输出 `/tmp/probe/out45/{light,dark}/`）；
    `tools/probe/t45_tree_ref.cpp` = gallery Tree 页四控件 1:1 Qt 复刻
    （groupbox(216,136,280,115) / bgv(520,136,280,109) / bgh(216,287,202,52) /
    tree(520,287,280,322) / header(216,644,480,32)，`--sort2` 单指示器分段对照）。
  - **真值（已写入 treeview.rs 文件头 + PLAN「T45 决策」）**：
    ① **DTreeView**：行带 = visualRect（**x=(depth+1)*20**，分支格在其前 depth*20），
    圆角 8 相邻无间隙；hover = generatedBrush **顶边内缩 1px**；选中 = **全行宽直角**
    Highlight——**viewOptions 把 State_Active 绑 hasFocus**：有焦点 #1F6EE7/#024CCA、
    无焦点 #75A5ED/#173466（gallery 恒活动 → 用 Active 真值）；文本 16px
    **pen_x = 行中心 +10 −1**（PM_ContentsSpacing 布局副作用，ink 复核
    depth0=158/depth1=168）；分支指示 **›7×10 / ⌄9×4**（QCommonStyle，无折叠线）；
    树自带 1px 边框 palette Dark。
    ② **DHeaderView**：段高 **32**；dark 段底 **#202020**（非 Base）；hover/pressed
    **无底色变化**；分隔线 1px E5E5E5/#333333 y6..25；底线只铺段宽总和；文本 16px
    居中（带箭头段在「段宽−25」标签区内居中）；排序箭头 12×11 右距 8、
    **不反画 SortUp→⌃ / SortDown→⌄**（QCommonStyle CE_HeaderLabel 直绘，
    DStyle PE_IndicatorHeaderArrow 反画注释是死代码——SortUp/Down 双 grab 实证，
    推翻旧「反画」真值）；**QHeaderView 单一指示器**（gallery 双指示器陈列 →
    `--sort2` 分段 diff，交互语义保留）。
    ③ **DGroupBox**：底 = **ItemBackground ⊗ Window**（#F1F1F1/#2F2F2F）radius 8
    **无描边**；顶弧 y = label.height/2 = 12；标签 x=10、行高 24；内容顶 = 25。
    ④ **DBackgroundGroup**：子项**内缩 itemMargins**、背景恰好铺满容器
    （修正旧实现背景外溢 8px）；项间净距 5/2（亮/暗）。
  - **实现**：`widgets/src/treeview.rs` 三控件渲染重写 + 常量族
    （TREE_TEXT_CENTER_OFFSET/HEADER_*/GROUPBOX_*，删 BRANCH_SIZE 等旧量）；
    `lib.rs` 再导出更新；gallery 树页文案更新。
  - **验收证据**：widget_diff 非文字残差（tol12）——groupv/grouph/表头 sec2-3
    **0 px**（亮暗同）、tree 94/84 px（4 支分支箭头 1px AA）、hdr-sec0 30 px
    （排序箭头 AA）、groupbox 177/747 px（T37 按钮内缩 1px 无描边行 vs Qt 直绘
    1px 边框行，按钮族既定边界）；`cargo test --workspace` **320 绿**；
    `oracle.sh --gallery --pages Tree` 亮/暗重截；TSV pass；
    `click_tour.sh --page Tree` ok。

## Xvfb 并行调试边界（本会话实证，回答「Xvfb 调试应该一样」）
- **gpui 定性调试：可用**。`Xvfb :99 + openbox` 跑 gallery/交互验证逻辑完全等价
  （hover/点击/布局行为与 :0 一致）。
- **像素 oracle：不可用**。Xvfb 走 llvmpipe，与 :0 的 NVIDIA 逐像素不同
  （ListView meanΔ 0.375、36k px Δ>12）——残差校准链必须在 :0。
- **Qt 探针真值：不可用**。dtkgui 需要真实 DDE 会话才有正确 DTK palette，
  Xvfb 上取色全错——真值链保持 `:0` + grab-only（不动窗口，可与会话并行）。

## 探针/环境教训（勿重踩）
- **焦点决定选中色组**：QAbstractItemView viewOptions 的 State_Active 绑
  hasFocus，探针树必须 `setFocus()` 后 grab 才拿 Active 组；「窗口激活≠视图有焦点」。
- **paintSection 强制态死路**：QHeaderView 合成 hover/press 事件不生效；手拼
  QStyleOptionHeader 走 CE_Header 不出文字/箭头 → 结论靠 SortUp/SortDown 真实
  setSortIndicator + live grab（无 hover/press 底色变化本身就是真值）。
- **探针 show-all 会 re-show `tree->header()`**：循环后必须再 `header()->hide()`，
  否则全部 dump y 偏移 32px。
- Qt6：`QModelIndex::child()` 已删（用 `model->index/.sibling`）；
  `QStyleOptionGroupBox.text` 非 title；`SE_HeaderIndicator` 不存在；
  DBackgroundGroup 无 addWidget（走 `layout()->addWidget`）。
- 共享工作树纪律照 HANDOFF-034：精确 `git add` 白名单、提交前查 HEAD。

## 下一步精确动作（T47 ImageViewer）
照 HANDOFF-034「下一步精确动作」原样执行（claim T47 → 探针
`dimageviewer.cpp` 真值 → 逐控件校准 → 验收四件套 → `relay.js task done T47`），
补充：GUI 段（gallery 截图/click_tour）互斥；探针 grab-only 可并行。

## 为下一会话预采的事实（勿重查）
- **T45 规格**见 `widgets/src/treeview.rs` 文件头 + PLAN「T45 决策」；
  导出：`TREE_TEXT_CENTER_OFFSET(9)/HEADER_SECTION_HEIGHT(32)/HEADER_ARROW_W(12)/
  H(11)/MARGIN(8)/ZONE(25)/HEADER_SEPARATOR_*/HEADER_SECTION_BG_DARK/
  GROUPBOX_LABEL_X(10)/GROUPBOX_LABEL_HEIGHT(24)`、`branch_arrow/chevron_points/
  chevron_at/header_sort_arrow`。
- 深色 palette 关键值同 HANDOFF-034（Window #252525、Base #282828、
  Highlight #024CCA、HighlightedText #F1F6FF、Button #444444、Light #484848、
  Dark #414141、WindowText 白 α178）。
- 本机屏幕 3440×1440@X11；gallery 窗口 WM 放 ~(71,78)；GUI 段互斥；
  `pkill -x gallery`（勿 `pkill -f`，会杀到自己 shell）。
- Xvfb :99 已验证流程：`Xvfb :99 & DISPLAY=:99 openbox &`，gallery 可跑可截。

## 风险与阻塞
- runner-lane1-round7 仍持有 T45 旧租约（账本已 done 关闭）：若其后续写账本报
  「非持有人」，属预期，令其转 T47。
- 无其他阻塞；`.relay/work/T45/`（探针帧/对齐裁剪）保留作证据（gitignored）。

## 上下文指针
- T45：`widgets/src/treeview.rs`、`gallery/src/main.rs`（Tree 页文案）、
  探针 `tools/probe/{t45_tree.cpp,t45_tree_ref.cpp}`、
  回归图 `tools/regression-shots/{,dark/}Tree.png`
- T47：`widgets/src/imageviewer.rs`、`gallery/src/main.rs::build_imageviewer_page`、
  `dimageviewer.cpp`、PLAN「DTabBar/DImageViewer 规格」
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39..t45}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37–T45（直接对照勿重查）
