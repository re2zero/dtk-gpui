# HANDOFF-003（会话 #3 → 会话 #4）
日期：2026-11-29  基线：git main @ a80596a（T15）

## 一句话状态
本会话完成 **T13（进度与加载）+ T15（列表族）**，均 relay verify 通过并提交；
**T14（容器对话框，M2 收尾）仍被 `runner-lane1-round1` 无头 runner 持有**
（23:46:32 认领，本会话结束时未见其提交）。下一任务优先确认 T14 归属，
其次 T16（树视图族，M3，依赖 T15 已满足）。

## 本会话已完成（含证据）
- T13 进度与加载族（commit `fc4a46a`；另有 `87ecd1b` 为外部代提交，内容与
  fc4a46a 的 progress.rs 逐字节相同——是有人把我未提交的工作先行收尾，
  后续会话勿当作两条实现）：widgets/src/progress.rs——DProgressBar/DColoredProgressBar
  （别名+add_threshold）/DIndeterminateProgressBar/DSpinner；12 单测；
  gallery Spinner 页（PAGES[7]）+ ProgressBar 页（PAGES[9]）浅/深实测
  （/tmp/g-spinner-{light,dark}.png、/tmp/g-progress-{light,dark}.png）。
- T15 列表族（commit `a80596a`）：widgets/src/listview.rs——DStyledItemDelegate 等价
  （三背景型四角圆角/margins(10,FR,10,FR)/ItemBackground hover generatedBrush）+
  DListView（选中/hover/on_select）+ DBounceAnimation（位移 Δ/16、去程 100ms InQuart、
  回程 1000ms，自管滚动）；7 单测；gallery ListView 页三列浅/深实测，
  xdotool 滚轮实测滚动截断+越界回弹无 panic。
- 全仓 88 测试绿（theme 17 / icons 18 / widgets 53）；cargo check 0 错。

## 关键决策与死路（本会话新增）
- **DSpinner 三组彗星是 120° 间隔**（360/count，count=3 组），不是 360/27：
  截图目检抓出（首版误用 360/27，27 个圆挤成一束）。组内拖尾每档 -10°。
- **滚轮事件分发期不能 `window.use_keyed_state`**（panic "only during
  request_layout, prepaint, or paint"；on_hover 恰在 paint 期所以 T10 可用）。
  解法：调用方持有 `Entity<ListViewState>`（对齐 SliderState 模式）。
  listview 行 hover 只需样式级 `.hover()`，不要挂 on_hover 回调。
- `f64::sin_cos()` 返回 **(sin, cos)** 顺序，别当 (cos, sin) 解构。
- gpui `linear_gradient` 最多 **2 停靠点**：进度条填充用「高光平台→尾色」两停近似
  QML 三停；光斑渐变拆去/回两段在 t=0.5 切换。
- 自研 RenderOnce 组件 + `with_animations` 改自身字段（如 rotation）可实现
  div 无 transform 的旋转动画（SpinnerCircles 模式）。
- 闭包经 helper 返回再传给 `Rc<dyn Fn>` 会撞 "implementation of Fn is not
  general enough"（HRTB）；按 T12 模式内联写 `move |i: &usize, _: &mut Window,
  cx: &mut App|` 即可。
- 无头 runner 租约机制实测有效：T14 认领被拒（防撞车），本会话转投 T15。

## 下一步精确动作
1. `python3 relay.py task list | grep T14` 看归属：若仍 runner 持有且已过租约/
   有其提交 → 正常推进 T16；若确认死链（无提交、无 work 目录活动）→
   `task claim T14 --force` 接管（验收 `cargo test -p widgets dialogs`，
   规格：DDialog 宽 380/圆角 4/按钮 Normal-Warning-Recommend）。
2. `python3 relay.py task claim T16` → DBackgroundGroup/DGroupBox/DTreeView/
   DHeaderView（参考 dstyleditemdelegate.cpp 已就位，分组背景 GroupForward/
   GroupBackward 色 + DHeaderView 段头）。验收 `cargo test -p widgets tree`。
3. M3 全清后（T15 done + T16/T17/T18）按 PLAN 里程碑顺序推进 M4。

## 风险与阻塞
- gallery 截图依赖 X11（:0）；scrot 偶发截到遮挡窗口重跑即可。
- icons/src 6 个历史 warning（T9 遗留）仍在，未清不影响验收。
- relay MCP 工具 next-task 超时（>15s 被杀）；一律用 Bash 跑 relay.py
  （0.9.0 与 0.10.0 目录都有，本会话用 0.9.0）。

## 上下文指针
- 视觉基准：`tools/golden/00-check.png`；oracle 管线 `tools/oracle.sh`
- 关键规格速查：`.relay/PLAN.md`「关键规格速查」
- 本会话产物：/tmp/g-spinner-{light,dark}.png、/tmp/g-progress-{light,dark}.png、
  /tmp/g-list-{light,dark}.png（g-list-zoom.png 为 ClipCorner 直角中行放大验证）
- 四分法骨架已定：真值纯函数（`*_for(mode)`/hex 锚点单测）+ 受控 RenderOnce
  组件 + 调用方 Entity 状态（需事件写入时）+ gallery PAGES 页接线浅/深截图。
