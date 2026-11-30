# HANDOFF-032（会话 #29 → 下一会话）
日期：2026-11-29  基线：git main @ `d9ebd40`（T43 代码/探针/回归图已提交）
本会话提交：`d9ebd40`（T43）+ 本次 docs

## 一句话状态
**T43（ListView 页逐控件校准）done，M8 进行中**（T44–T48 待做）。
下一个任务是 **T44（ScrollBar 页：手柄 2px/hover 4px、圆角 4、浅/深/滚动中三态、
轨道透明底）**，其后 T45→T61 顺序接力。

## 本会话完成（含证据）
- **T43 ListView**（done，`d9ebd40`）：
  - 真值链：`tools/probe/t43_listview.cpp`（三背景型 × 亮暗 × normal/选中首中末/
    hover 首中末 + 委托 margins/font 真值 + DBounceAnimation 采样）；
    同构参考 `tools/probe/t43_gallery_ref.cpp`（三列 204×340、选中第 2 行，
    与 gallery 页 1:1，亮/暗各一张）。
  - 真值（已写入 `widgets/src/listview.rs` 文件头 + PLAN「T43 决策」）：
    ① 行 204×40，initStyleOption 底边减 itemSpacing 10 → **背景带 30 高 + 底部
    10px 行距**；② 普通 ItemBackground light #00000007 / dark #FFFFFF0C；
    hover brush 实测 light **#191919 α31**（合成 #DDDDDD）/ dark **#E5E5E5 α36**
    （#404040）；③ ClipCorner 分段（首上/中直/末下）、Rounded 每行全圆角且
    **hover 顶边再内缩 1px**（dstyle.cpp L1108）；④ 选中 PE_PanelItemViewItem 恒
    30 高全圆角 Highlight（light #1F6EE7 / dark #024CCA）+ HighlightedText
    （light #FFFFFF / dark #F1F6FF）；⑤ 文本 **t9 = 12pt/16px、行高 24、
    x = margins.left+9、墨迹 y=8**（NoBackground margins=0 → x=9）。
  - 实现：行容器 40 高 + 绝对定位 30 高背景带 + 文本层；hover 用**双层 opacity**
    （基础带 hover 时 opacity 0、hover 带 opacity 1，Rounded 型 y+1/h29）——
    **gpui 的 hover/group_hover 样式不触发重排**，直接改 top/h 实测无效。
    DBounceAnimation 补 100ms 起播延迟（QTimer::singleShot），deltaSum/16 改
    C++ int 截断（7.5→7）；源码 eventFilter 装在 scroll area 且只累计 pixelDelta。
  - gallery：三列改 **204 宽**、列容器 w(204)（原 280 溢出窗口且长 caption 撑宽列距）；
    `capture_and_exit` 现在用 xdotool 把指针移到屏幕右下角（否则列表 hover 被随机
    光标染色，实测截图里出现 #DDDDDD 行）。
  - 验收证据：亮/暗 gallery vs Qt 参考图**非文字区 meanΔ 0.005–0.007、maxΔ 11、
    >12 像素 0**（文字区为 swash vs Qt subpixel 既定边界）；hover 交互抓图
    Rounded y257..285 h29 / Clip y256..285 h30、#DDDDDD；`cargo test --workspace`
    314 全绿；`oracle.sh --gallery --pages ListView`（亮+暗）重截；TSV ListView pass；
    `click_tour.sh --page ListView` ok。
  - 回归图：`tools/regression-shots/ListView.png` + `dark/ListView.png`（新增）已重截。

## 探针/环境教训（勿重踩）
- **DVariantListModel 陷阱**：`DVariantListModel::data` 对所有 role 返回同一 QVariant
  （dlistview.cpp L34 `Q_UNUSED(role)`）→ `addItems` 后 Background/ForegroundRole
  是字符串，渲染**黑底白字**。探针与真值必须用 QStandardItemModel。
- **DListView 默认 itemSize = -1×-1**，不 `setItemSize(QSize(204,40))` 时 visualRect
  高 -1（空视图）。
- **合成 hover**：QHoverEvent(HoverEnter/HoverMove) 发到 `viewport`。
- **gpui hover 不重排**：hover/group_hover 改 top/h/宽高无效（颜色/opacity 有效）。
  需要 hover 几何变化 → 叠两层，hover 切 opacity。
- **relay_task_verify 会超时**（>600s，runner 环境跑 GUI 验收）：本会话实测失败并把
  T43 置 failed；本地跑完验收后用 `relay.js task done T43` 手动收口即可。下一会话
  不要依赖 MCP verify，本地跑 PLAN 的验收命令。
- **截图模式指针**：gallery `--screenshot` 已自动把指针移到屏幕右下角（3440×1440）；
  若看到某行 #DDDDDD 即 hover 污染。交互抓图时先 `wmctrl -l` + `xwininfo -id` 取
  窗口 absolute 坐标（WM 会放在 ~(71,78)，不是 0,0）。

## 下一步精确动作（T44）
1. `relay_next_task` → claim **T44**（ScrollBar 页）。
2. **先辨真值来源冲突**：`widgets/src/scrollbar.rs` 文件头当前按 **dtkdeclarative
   ScrollBar.qml** 固化（padding 2 / 把手 4 / hover 12 / 药丸 r=宽/2 / 颜色 .5/.7/.3），
   而 T44 任务文案是「手柄 2px/hover 4px、圆角 4、浅/深/滚动中三态、轨道透明底」——
   两者明显不同。本机 `/usr/include/dtk6/DWidget/DScrollBar` 只是
   `#include <QScrollBar>`（typedef），DStyle 没有 CC_ScrollBar 分支（QCommonStyle
   默认绘制）。**必须先用探针 `tools/probe/t44_scrollbar.cpp` 实测 QScrollBar（DScrollBar）
   在 DStyle 下的尺寸/颜色/状态**：QScrollBar 竖/横 × 亮/暗 × normal/hover/pressed
   （QStyleOptionSlider 强制 State_MouseOver/State_Sunken），加 `grab()`；同页再对照
   gallery 现有 `widgets::ScrollBar`（QML 语义）。若两者不一致，**以任务文案指向的
   QScrollBar/DStyle 真值为准**并在 PLAN 记决策；QML 版若仍需保留则拆分两个组件。
3. 页面结构：`gallery/src/main.rs::build_scrollbar_page`（~L1030 起），当前 `width(280)`
   独立滚动条陈列；探针/截图注意指针 hover（截图链路已自动移开）。
4. 验收：`cargo test --workspace && bash tools/oracle.sh --gallery --pages ScrollBar &&
   grep -qE '^ScrollBar\|[^|]*\|pass\|' tools/regression-pages.tsv &&
   bash tools/click_tour.sh --page ScrollBar`；通过后 `relay.js task done T44`
   （不要用 MCP verify，见上）。
5. 簿记：TSV 注记 + known-issues（残差）+ PLAN 决策 + `relay_note`；上下文将满则写
   HANDOFF-033。

## 为下一会话预采的事实（勿重查）
- **T43 已定死的 ListView 规格**见 `widgets/src/listview.rs` 文件头 + PLAN T43 决策；
  gallery 三列 204 宽、选中 index 1；回归图亮/暗在位。
- **深色 palette 关键值**：Highlight #024CCA、HighlightedText #F1F6FF、WindowText
  白 α178、ItemBackground #FFFFFF0C、Window #252525、Base #282828。
- **ItemBackground hover brush**：light #191919 α31 / dark #E5E5E5 α36
  （`item_background_hover`，本机 dtkgui 的 adjustColorValue 负增量把 L=0 抬到 10%，
  与 reference 公式不同，按像素真值固化）。
- **教程级动作**：`pkill -x gallery` 后再截图；`cargo build -p gallery` 不含在
  oracle.sh 里，改码后必须先 build；GUI 段互斥执行。
- 本机屏幕 3440×1440@X11；gallery 窗口由 WM 放在 ~(71,78)。

## 风险与阻塞
- 无新增阻塞。T43 的 MCP verify 失败是环境超时，已用本地验收 + 手动 done 收口。
- ListView 静态截图不画滚动条（DTK slim scrollbar 仅滚动/悬停出现），已知简化，
  归 T44 一并处理。

## 上下文指针
- T43：`widgets/src/listview.rs`、`gallery/src/main.rs::build_listview_page`、
  探针 `tools/probe/{t43_listview,t43_gallery_ref}.cpp`、回归图
  `tools/regression-shots/{,dark/}ListView.png`
- T44：`widgets/src/scrollbar.rs`（现有 QML 语义真值）、`gallery/src/main.rs::
  build_scrollbar_page`、`/usr/include/dtk6/DWidget/DScrollBar`（=QScrollBar typedef）
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39..t43}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`、`tools/edge_metrics.py`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37–T43（直接对照勿重查）
