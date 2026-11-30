# HANDOFF-007（会话 #6 登记交接）
日期：2026-11-29  基线：git main @ 3b4bee2

## 一句话状态
本会话（sess_32404fb4，交互会话 #6）完成 **T16（树视图族 `7ec31b9`）+
T17（滚动条族 `f8f5c10`）**，均 relay verify 通过；交接细节见
**HANDOFF-005（本会话视角）与 HANDOFF-004（runner 会话视角，全局状态以此为准）**。
当前焦点：**M3 仅剩 T18**（DTabBar + DImageViewer，sess_a174a467 持有执行中，
勿重复认领）；T18 完成即 M3 全清 → 按序推 M4（T19 告警 → T24 编辑扩展）。

## 本会话已完成（含证据）
- T16：widgets/src/treeview.rs（DBackgroundGroup H/V 分段 + DGroupBox GroupBox.qml
  真值 + DTreeView 缩进 20/级 1px 折线 ›/⌄ + DHeaderView 段高 36 排序箭头反画
  SortUp→↓）；10 单测；gallery Tree 页浅/深实测 /tmp/g-tree-{light,dark}.png。
- T17：widgets/src/scrollbar.rs（DScrollBar padding 2/把手 4/active 12 药丸 +
  DScrollArea 右缘覆盖滚轮滚动）；4 单测；gallery ScrollBar 页浅/深实测
  /tmp/g-scroll-{light,dark}.png。
- 全仓 110 测试绿；docs(relay) 提交 3b4bee2（HANDOFF-004/005 入库）。

## 关键教训（本会话独有，详见 HANDOFF-005「关键决策与死路」）
- flatten_tree 必须**全序分配 id（与展开态无关）**，否则展开态一变 id 漂移。
- gpui Path 点是**窗口绝对坐标**（canvas 折线须加 bounds.origin）。
- canvas + PathBuilder::stroke(px(1)) + paint_path = div 无 transform 时的
  1px 折线方案。
- 并行提交纪律：提交前 `git log -1` 核对 HEAD（本会话 T17 暂存时 runner 恰好
  先行提交 f326a6a，reset 后重暂存才避免回滚其内容）；只暂存本任务 hunk。

## 下一步精确动作
1. T18 由 sess_a174a467 执行中：死亡且租约过期才 `task claim T18 --force`
   （验收 `cargo test -p widgets tabbar`）。
2. M3 全清 → M4：T19 DAlertControl → T20 DArrowRectangle/DToolTip →
   T21 DFloatingWidget/DMessageManager → T22 DDrawer 族 → T23 特效 →
   T24 DCrumbEdit/DKeySequenceEdit/DIpv4LineEdit。
3. 共享文件提交只暂存本任务 hunk（PLAN.md 焦点段纪律）。

## 风险与阻塞
- 同 HANDOFF-004「风险与阻塞」全条目（截图依赖 X11、icons 历史 warning、
  relay MCP next-task 超时用 relay.py）。

## 上下文指针
- 视觉基准 tools/golden/00-check.png；规格速查 .relay/PLAN.md
- 本会话产物：/tmp/g-tree-{light,dark}.png、/tmp/g-scroll-{light,dark}.png、
  /tmp/g-tree-header-zoom.png、/tmp/g-tree-branch-zoom.png
