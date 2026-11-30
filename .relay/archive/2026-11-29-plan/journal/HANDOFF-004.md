# HANDOFF-004（会话 #7 → 会话 #8）
日期：2026-11-29  基线：git main @ f8f5c10（T17）

## 一句话状态
**M2 已关闭**：T14（容器与基础对话框）完成并提交，T10–T14 全 done；
T16（7ec31b9）与 T17（f8f5c10）已由并行会话提交。**M3 只剩 T18
（DTabBar + DImageViewer），已由会话 #8（sess_a174a467）认领**，本会话无待办。

## 本会话已完成（含证据）
- T14 容器与基础对话框（commit `f326a6a`）：`widgets/src/dialogs.rs`——
  DFrame（Base+FrameBorder 1px+圆角 8/6，rounded/no_background/border 开关）/
  DHorizontalLine/DVerticalLine（1px ObviousBackground #DFDFDF on #F8F8F8）/
  DDialog（宽 380 高下限 120、标题栏 50/40、关闭热区 50×12、标题 T5 16 α.9、
  正文 T6 14 α.7、按钮 Normal/Warning/Recommend 等分 + 13px 间隙）/
  DInputDialog（+10 间距 + DLineEdit + 取消/确定）。7 单测。
- 修复按钮行间隙：首版只画 1px 分割线、两钮紧贴（实测 179.5+1+179.5）；
  改为 `gap(5)+3px 线槽内居中 1px 线+gap(5)` = 13，实测 174+13+173=360，
  与 oracle（btn0 右缘 184 → btn1 左缘 197）一致。
- 修复 icons 颜色通道：gpui `RenderImage` 按 **BGRA** 解释字节（gpui-pre
  `assets.rs`），image crate / resvg 产出 RGBA → 全部彩色图标红蓝互换
  （bloom `dialog-warning` 橙 #F5AB00 曾渲染成蓝 #00ABF5；Icons 页
  Highlight/TextWarning 两格互换）。新增 `icons::render::to_gpui_frame`
  统一交换 R/B（DCI/SVG/PNG 三路 + gallery 调色板页），附单测；icons 19 测。
- gallery：Dialog 页（PAGES[8]）三种卡面 + Layout 页（PAGES[10]）DFrame/横竖线，
  浅/深实测 `/tmp/g-dialog-{light,dark}2.png`、`/tmp/g-layout-{light,dark}.png`；
  Qt 原版 golden `tools/golden/08-Dialog.png` 入库。
- 测试：`cargo test -p widgets` **74 通过**（含 T17 在写中的 scrollbar 测试）、
  icons 19、theme 17；`cargo check --workspace` 干净。
- T14 验收：`relay.js task verify T14` 通过（plan.json 中 M2 status 已自动 done）。

## 关键决策与死路（本会话新增）
- **DDialog 标题不在标题栏**：dtitlebar 50/40 只放图标+关闭钮；titleLabel/
  messageLabel 在 contentWidget（titlebar 下方），行高 1.5、间距 5，均居中。
- **oracle golden 的标题栏是 40 不是 50**：本机 Qt 环境 DConfig
  `titlebarHeight=40` 覆盖了 `element(40,50)`；实现按 size_mode 50/40 正确，
  勿按 golden 把默认改成 40。
- **gpui 图片字节序必须 BGRA**（见上）；所有自行构造 `RenderImage` 的地方
  都要过 `to_gpui_frame`，否则彩色图标红蓝互换。
- **并行会话共享文件**：T16/T17 与 T14 同时改 `widgets/src/lib.rs`、
  `gallery/src/main.rs`。T14 提交用 「`git hash-object -w` 生成裁剪 blob +
  `git update-index --cacheinfo`」只暂存本任务 hunk，工作区不动；后续会话
  提交 T17/T18 时同样处理（别 `git add -A` 把别人的 WIP 卷进来）。
- **并行会话写 lib.rs 期间 cargo 会短暂编译失败**（T17 新增 scrollbar.rs 时
  实测 E0425/E0599）：等 10–20s 重试即可，不要改别人的文件。
- relay 0.9.0 目录已不存在；本会话用 0.10.0：
  `/home/zero/.zcode/cli/plugins/cache/dev-zero-relay/session-relay/0.10.0/scripts/relay.js`。

## 下一步精确动作
1. `node …/0.10.0/scripts/relay.js task list | grep T18`：T18 已由会话 #8
   （sess_a174a467）认领，**不要重复认领**；若该会话死亡且租约过期，
   再按 `task claim T18 --force` 接管。T18 规格：DTabBar（closable/
   movable/拖入反馈，跨窗拖拽 P2）+ DImageViewer（缩放/旋转/拖拽），
   验收 `cargo test -p widgets tabbar`，gallery 对应页浅/深截图。
2. M3 全清后进入 M4：T19 DAlertControl → T20 DArrowRectangle/DToolTip →
   T21 DFloatingWidget/DMessageManager → T22 DDrawer 族 → T23 水波/圆环/擦除 →
   T24 DCrumbEdit/DKeySequenceEdit/DIpv4LineEdit。
3. 每个任务提交前跑 `cargo test -p widgets <模块名>`；共享文件提交用裁剪 blob
   （方法见「关键决策与死路」）。

## 风险与阻塞
- gallery 截图依赖 X11（:0）与 wmctrl 找窗；并行会话同时开 gallery 时，
  `--screenshot` 可能抢到同名窗口，建议串行截图、失败重跑。
- T17 已落盘（f8f5c10），工作区无未提交控件代码；仅 .relay/board.* 等
  生成物与 runs.jsonl 为 runner 噪音，不必提交。
- icons/src 历史 warning（6 条）未清，不影响验收。

## 上下文指针
- 视觉基准：`tools/golden/00-check.png`、`02-Slider.png`、`08-Dialog.png`
- 关键规格：`.relay/PLAN.md`「关键规格速查」
- 本会话产物：/tmp/g-dialog-{light,dark}2.png、/tmp/g-layout-{light,dark}.png、
  /tmp/g-icons2.png（BGRA 修复后：Highlight 蓝 / TextWarning 橙红）
- 四分法骨架：真值纯函数（`*_for(mode)`/hex 锚点单测）+ 受控 RenderOnce
  组件 + 调用方 Entity 状态 + gallery PAGES 页接线浅/深截图。
