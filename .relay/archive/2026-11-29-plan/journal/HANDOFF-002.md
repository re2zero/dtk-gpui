# HANDOFF-002（会话 #2 → 会话 #3）
日期：2026-11-28  基线：git main @ aa8c5c8（T12）

## 一句话状态
M2 已完成 T10（按钮族）/T11（输入族）/T12（选择器族）并逐个 relay verify 通过；
下一个任务是 **T13 进度与加载（DProgressBar/DColoredProgressBar/DIndeterminate
/DSpinner）**，验收 `cargo test -p widgets progress`。

## 本会话已完成（含证据）
- T10 按钮族（commit `4c663f0`）：widgets/src/buttons.rs——generatedBrush 逐行移植
  （dstyle.cpp L2417）+ 8 种按钮；15 单测；gallery Button 页浅/深截图实测
  （/tmp/g-buttons-light.png、/tmp/g-buttons-dark.png）；标题栏浅/深切换改用 DTK DButtonBox。
- T11 输入族（commit `5911954`）：widgets/src/inputs.rs——6 件（内核 gpui-kit Input，
  DTK 规格装饰）；10 单测；gallery Edit 页浅/深实测。
- T12 选择器族（commit `aa8c5c8`）：widgets/src/selectors.rs——Switch/CheckBox(三态)/
  Radio/Slider+刻度；9 单测；gallery Slider 页浅/深实测。
- icons 查找链两处修复（T8 缺口，验收暴露）：find_xdg_icon 走 XDG Inherits 继承链
  （bloom-dark→bloom，否则深色图标消失）+ 尺寸目录全序遍历（visibility.svg 仅 24 目录
  按 16 请求也命中）；各 +1 单测（系统 bloom-dark 实测）。
- 工作区：cargo check 0 错；69 测试全绿（theme 17 / icons 18 / widgets 34）。

## 关键决策与死路（本会话新增）
- gpui-pre 老坑重现：自研 RenderOnce 组件必须 `#[derive(Clone, gpui_kit::IntoElement)]`。
- ElementId 无 `.join()`：子 id 用 `ElementId::from((parent_id, name))`（NamedChild），
  buttons.rs 的 `pub(crate) fn child_id` 可复用。
- hover 图标放大动画（150ms, 1.2×）实现：hover 态存 `window.use_keyed_state(id/"hover")`
  （on_hover 回调内同样调 use_keyed_state 写入——事件分发在 paint 阶段，element state
  可用），动画用 `with_animation`，hover 切换时改元素 id 触发重挂载。
- 按钮/选择器配色真值以 QML v23（dtkdeclarative FlowStyle.qml）为准、C++ dstyle.cpp
  为辅：Switch 轨道 light rgba(50,50,50,.2)/dark #1A1A1A、柄未选 #8C8C8C/#444444；
  QPalette 端点色的 L 增量是 no-op（黑 L-50 = 0，白 L+20 = 255）——按钮文本 hover 实际不变色。
- bloom DCI 尺寸匹配死区："search" 18px 不渲染（16px 正常）；ButtonBox 图标固定 16px 绕开。
- 双 Slider 共用 SliderState → a11y id 冲突 panic；一个状态实体一个 Slider。
- InputState::new(window, cx) 带 builder（`.placeholder(...)`）；placeholder 在 state 上
  不在 Input 上；set_masked/set_value 需要 &mut Window。
- 已知简化（待后续）：DSlider 柄形是 gpui-kit 圆点（DTK 20×24 竖椭圆）；DSearchEdit
  图标常驻 x=10（DTK 空闲居中+聚焦滑动动画未做）；DButtonBox checked 滑块无移动动画
  （颜色/圆角/段位正确）。

## 下一步精确动作
1. `python3 relay.py task claim T13` → 进度与加载族（DProgressBar/DColoredProgressBar/
   DIndeterminateProgressBar/DSpinner 三尺寸）。
2. 参考：dstyle.cpp PE_ProgressBar 相关 + dcoloredprogressbar.cpp / dindeterminateprogressbar.cpp
   / dspinner.cpp（DS.Style 值在 dtkdeclarative FlowStyle.qml spinner/progress 节）；
   gpui-kit 有 `progress::{Progress, ProgressCircle}` 与 `spinner::Spinner` 可作内核。
3. 实现位置 widgets/src/progress.rs（新增模块 + lib.rs 再导出，命名对齐
   buttons/inputs/selectors 三文件模式：几何/颜色真值纯函数 + 单测锚点 + 受控组件）。
4. gallery 接线：PAGES[7] = "Spinner"（index 7）路由 + 可选 ProgressBar 页（PAGES[9]）；
   浅/深截图目检。
5. M2 收尾任务：T14（容器对话框族，验收 `cargo test -p widgets containers`）——
   认领后注意与 T13 无依赖可并行。

## 风险与阻塞
- gallery 截图依赖 X11（本机 :0）；scrot 偶尔截到遮挡窗口，重跑即可。
- icons/src 有 6 个历史 warning（unused imports 等，T9 遗留），未清不影响验收。
- relay MCP 工具 next-task 超时（>15s 被杀）；一律用 Bash 跑 relay.py：
  `/home/zero/.zcode/cli/plugins/cache/dev-zero-relay/session-relay/0.9.0/scripts/relay.py`
  （0.10.0 目录同样存在 relay.py，勿混淆）。

## 上下文指针
- 视觉基准：`tools/golden/00-check.png`；oracle 管线 `tools/oracle.sh`（wmctrl→xdotool→scrot）
- 关键规格速查：`.relay/PLAN.md`「关键规格速查」
- 本会话产物：/tmp/g-buttons-{light,dark}.png、/tmp/g-edit-{light,dark2}.png、
  /tmp/g-selectors-{light,dark}.png
- 三分法惯例：A=gpui-kit 组件+主题映射（输入族）、B=gpui 原语拼装（按钮/选择器）、
  C=纯自研。真值纯函数（`*_for(mode)`）+ hex 锚点单测是三个文件的公共骨架，照抄即可。
