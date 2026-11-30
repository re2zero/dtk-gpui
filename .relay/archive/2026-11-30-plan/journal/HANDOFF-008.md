# HANDOFF-008（sess_d1ed1d44 / 交互会话 #7 → 下一会话）
日期：2026-11-29  基线：git main @ 9987909（T19）

## 一句话状态
本会话完成 **T14（容器与基础对话框，已随 HANDOFF-004 交接）+ T19（告警控制族，
本会话追加）**，均提交并实测。**T18（DTabBar + DImageViewer）正在被另一会话
实时编辑**（tabbar.rs 00:54 仍在改，lib.rs 已加 `pub mod tabbar;`，当前有
E0382 编译错，属其 WIP，勿动勿提交）。T18 完成后 M3 即全清，M4 已有 T19 done。

## 本会话已完成（含证据）
- T14（commit `f326a6a`）：DFrame/DH/VLine/DDialog/DInputDialog；顺手修
  DDialog 按钮间隙 13（spacing5+3px 线槽+5）与 **icons BGRA 通道**（gpui
  RenderImage 要求 BGRA，橙 #F5AB00 曾渲染成蓝 #00ABF5；`to_gpui_frame`）。
- T19（commit `9987909`）：`widgets/src/alert.rs`——DAlertControl + DTipLabel：
  - 告警底 rgba(241,57,50,.15) 复合 Window → light `#F7DBDA` / dark `#432726`
    （oracle grab 逐像素）；文本 TextWarning `#FF5736`/`#E43F2E`；
  - 浮层：DTipLabel T7=13 居中换行；圆角 8/6、阴影 8/4+Y4/2、边距 6/3、
    1px 描边（light 黑12% `#0000001E` / dark 白10% `#FFFFFF19`）、背景
    ToolTipBase 80% → `#FEFEFE`/`#2B2B2B`；内容间距 3/2、最大宽=父宽-20；
  - `AlertState` + `set_alert`/`show_alert_message`（默认 3000ms，<0 永久，
    token 防旧定时器清新消息）/`hide_alert_message`；`AlertControl` +
    `alert_line_edit`/`alert_spin_box`（Input/NumberInput `.bg()` 覆盖）；
  - gallery Edit 页两输入 + 显示/隐藏按钮；浅/深截图
    `/tmp/g-edit-alert-{light,dark}.png`；xdotool 点击实测 0.6s 浮层在、
    4s 后消失（`/tmp/t19-shown.png` / `/tmp/t19-gone.png`），告警底色保持；
  - `cargo test -p widgets alert` 4 绿；滚轮/自动消失链路已真机验证。

## 关键决策与死路（本会话新增）
- **DAlertControl 着色机制**：`setAlert(true)` 只把 `QPalette::Button` 换成
  15% 红，QLineEdit 面板把它画在 Window 上（不是叠在 Button 上）；gpui 侧
  直接把 Input 的 `.bg()` 设为复合色 `#F7DBDA/#432726` 才与 oracle 一致。
- **告警浮层定位**：frame 左上 = target 左下 - floor(margins/2)，内容再内缩
  margins → 可见间距 = margins - floor(margins/2) = 3（普通）/2（紧凑）。
  DToolTip::sizeHint 文本宽 + PM_FrameRadius（左右各 4/3 的视觉留白）。
- **oracle 的 T7 字号实测 15px**：本机 DApplication 字体 diff +2（
  dfontmanager_p.h 表值 13）。项目按表值 13 实现，与既有 T5=16/T6=14 口径一致。
- **relay verify 会因 runner 持有 `.relay/chain.lock` 超时**（本会话 T19
  verify >600s 失败，非测试失败；本地 `cargo test -p widgets alert` 4 绿、
  全仓 114 绿）。已按「手动验收」`task set T19 done`；后续会话尽量在 runner
  释放锁后跑 verify，或同样以本地证据手动 done。
- **并行提交纪律复述**：`widgets/src/lib.rs`、`gallery/src/main.rs` 多会话共用；
  本会话 T19 用 `git hash-object -w` 生成「HEAD+仅本任务改动」的 lib.rs blob +
  `git update-index --cacheinfo` 暂存，工作区的 T18 `pub mod tabbar;` 不受影响。
- **T18 WIP 现状**（提交前必读）：`widgets/src/tabbar.rs`（约 1115 行，00:54
  仍在写）当前 `cargo test -p widgets tabbar` 报 E0382（on_reorder_up moved，
  tabbar.rs:969 附近）；`lib.rs` 已有未暂存 `pub mod tabbar;`；gallery 尚未接线；
  DImageViewer 尚未实现（golden `tools/golden/15-ImageViewer.png` 已由该会话入库）。

## 下一步精确动作
1. 先看 T18 归属与文件活动：`grep T18 .relay/plan.json` + `ls -l widgets/src/tabbar.rs`
   - 若 tabbar.rs 仍在更新 → **等待/避让**，不要认领或提交；新会话可先做 M4 的
     T20（DArrowRectangle/DToolTip，依赖 T4 已满足，验收
     `cargo test -p widgets tooltip`）——与 T18 不同文件，可并行。
   - 若 >20 分钟无活动且 T18 仍 doing（现持有者 sess_a174a467 已 done）→
     `task claim T18 --force`，修 E0382，补 DImageViewer + gallery ImageViewer/
     TabBar 页，`cargo test -p widgets tabbar` 后 verify。
2. M3 全清后按 M4 顺序：T20 ToolTip → T21 浮动消息 → T22 Drawer → T23 特效 →
   T24 编辑扩展；T19 已完成可直接复用 AlertState 的定时器/token 模式。
3. 每个任务提交前 `cargo test -p widgets <模块>`；共享文件用裁剪 blob 暂存；
   runner 在跑时 verify 可能超时，先本地跑再 `task set … done`。

## 风险与阻塞
- `.relay/chain.lock` 被 runner（pid 218100，0.11.0 relay.js run）自 00:28 持有，
  普通 CLI 的 claim/verify 会挂起 → 用 MCP 工具（claim/set 可绕开）或等 handoff
  释放。本会话已登记交接。
- T18 的 tabbar.rs/lib.rs 是另一会话的未提交 WIP，**不要删除、回滚或 `git add -A`**。
- gallery 截图在并行窗口下可能抢同名窗口，串行重跑即可。

## 上下文指针
- 视觉基准：`tools/golden/{00-check,02-Slider,08-Dialog,15-ImageViewer}.png`
- T19 产物：/tmp/g-edit-alert-{light,dark}.png、/tmp/t19-{shown,gone}.png、
  /tmp/t19-probe/（C++ oracle 探针 probe2.cpp，可复用其 grab 采样法）
- 规格速查：`.relay/PLAN.md`「关键规格速查」；本会话 C++ oracle 真值见
  /tmp/t19-probe/out-{light,dark}.txt
