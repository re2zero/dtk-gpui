# HANDOFF-043（会话 #39 / runner-lane1 round5 → 下一会话）
日期：2026-11-29  基线：git main @ `9c094dd`（T53 代码提交）+ 本会话 relay 文档
本会话：T53（Effects）完成并手动验收；M9 进度 5/9。

## 一句话状态
**T53（Effects）done**，验收四件套全过（cargo test **329 绿** / oracle Effects 亮暗重截 /
TSV pass / click_tour ok）。下一可用任务：**T54（Menu，账本 todo）**，
其后 T55 Window → T56 Widget → T57 FileDialog。
`task verify` 的 600s→600ms 超时插件 bug 仍在（HANDOFF-038）——已手动跑完 verify 命令串
（rc=0），走 `task done`。

## 本会话完成（T53）
### 真值（探针 `tools/probe/t53_effects.cpp` + 辅助三支）
- **圆环笔帽 = Qt QPen 默认 SquareCap**：前景 `drawArc(90°, −percent·16·360)`、
  背景 `drawArc(90°, +16·360+splitPos)` 在 90° 共享端点重叠，方帽沿切线各外伸 lw/2
  → 端点处出现 lw 宽的暗带（旧 Flat 实现没有）。`t53_arc_cap.cpp` 的
  square/round/flat 三图对比是判据（square 输出 = oracle）。
- **QRect 收缩语义**：`setWidth/Height(w−(lw−1)·2)`、`setTop/Left` 保持
  right/bottom（QRect 语义）→ 100/lw3：路径 span [2,96]、中心 (49,49)、半径 47；
  120/lw6、100/lw8 同公式（旧实现按理想 w/2−lw 现在差 0.5–1px）。残留 = Qt
  QStroker 轮廓比理想偏移内缩 ~0.1px 的 AA 边。
- **水波渐变是预乘色**：#1F08FF α1 → #50FFF7 α0.28，Qt 直接画预乘合成色
  （150 尺寸 y=20 实测 (53,40,254)）。gpui 按 sRGB 直画会偏亮，且圆角 div 的 AA
  与水面路径 AA 叠加成边环 → 改 canvas 内画**不透明预乘 2px 横带**（底色取 Window），
  边环消失。
- **气泡**：`yOffset += 25/(1000/33)·ySpeed` 每 tick；`> value` **直接清零**
  （非取模，溢出量丢弃）；`xOffset = qSin(y/100·2·**3.14**)·18·xSpeed+50`
  （源码字面量 3.14，不是 M_PI）；`addEllipse(x·w/100, (100−y)·h/100, …)` 是左/上
  语义 → 中心 = 左上 + size/2。实现按 tick 数求 reset 周期再取余；tick 数用
  `round(t·1000/33)` 避免 61.999… 浮点截断。
- **文字盒**：数字字号 `h·40/100`（value==100 用 `h·35/100`）；数字盒
  `num_w=max(int(.45w), advance)`、`num_left=trunc(.225w)`、
  `num_top=h/2−(box_h−1)/2`；百分号盒 `left=num_left+num_w−1`、
  `top=num_bottom−descent_diff−box_h`、宽 `int(.2w)+1`；value==100 只画数字。
  实测盒：60% 68×88@(33,32)、99% 54×70@(27,26)、100 60×52@(21,25)。
- **DTickEffect**：动画值 QPoint 每帧 qRound 吸附（分数位移会让快照文本重采样发虚）；
  主副本 0→±len、副副本落后 len；时长 `int(len/30)·1000`。Qt 的 len 是**内容
  widget 的自然宽高**（MPRIS 长标题常超视口）；旧实现用视口宽，内容超宽时两份
  副本会重叠重影。
- **波形相位不追**：`t53_water_phase.cpp` 证构造宽 640、首 tick clamp 存在，但
  probe 91 tick 与 gallery 冻结 3003ms 的波面逐列比对：shot−probe 均值
  **−0.027±0.68px**，没有系统相位差 → 不实现 clamp quirk。

### 实现
- `widgets/src/effects.rs`：
  - `push_ring` 两端补 **SquareCap**（沿椭圆切线外伸 lw/2、内外半径同步），
    新增 `ring_tangent(rx, ry, deg, dir)`；先画前景后画背景复刻叠色顺序。
  - `circle_progress_geometry` 保留 QRect 语义（本会话只补注释/复核，逻辑未变）。
  - 新增 `paint_water_gradient(window, ox, oy, w, h, bg)`：2px 不透明预乘横带；
    `water_progress` 去掉 `.bg(gradient)` 圆角 div。
  - `water_level_y` 整数除；`water_pop_y` 周期化（reset 语义）；`water_pop_x`
    改字面量 3.14；`water_text_font`/`water_percent_font`/`water_line_height`/
    `water_descent` 整数化；文字层按 Qt 盒公式绝对定位；气泡左上加 size/2、
    半径 `size/200·w`（修正曾经的二次减半）。
  - `TickEffect` 新增 `content_length: Option<f64>` + builder；render 按内容长
    设副本宽高（缺省 = 视口长）。
  - 单测更新/新增：`effects_water_level_y(98,99)==−8`、
    `effects_water_pop_resets_past_value`（30/60/61/62 tick）、
    `water_percent_font(100,100)==17`、
    `effects_tick_frame_snaps_to_integers_like_qt`（(90,−270)/(120,−240)/(−90,270)…）。
- `gallery/src/main.rs`：Effects 水波在 `SCREENSHOT_MODE` 冻结 3003/6039/9009ms；
  tick 冻结 phase 0.4；`build_effects_page` 接 `window`，按
  `measure_text_width(...14px).ceil()+20+12` 设 `content_length`（+12 是
  Medium 500 与测量默认字重的余量）。
- `tools/probe/build.sh`：加 `-I tools/probe/shim`（dtk6 dev 包缺大写
  `DThemeManager` 转发头，新增 `tools/probe/shim/DThemeManager`）。
- `tools/probe/t53_{effects,arc_cap,icon_dump,water_phase}.cpp`（新，入库）。
- `tools/regression-pages.tsv`：Effects 行写 T53 全量注记；
  回归图 `tools/regression-shots/{,dark/}Effects.png` 重截。

### 验收证据
- `cargo test --workspace` **329 绿**（16+19+20+274）。
- SSD 对齐后遮文字 meanΔ（亮/暗）：
  - 圆环：默认 0.851/0.639（>12 452/254，全在环两侧 AA）、点击 0.443/0.309
    （196/162）、粗线 0.294/0.211（69/66）；
  - 水波 150/120/100：1.723/1.322/1.463 亮、1.378/0.945/1.023 暗
    （>12 = 波面 ±1px 贴图重采样 + 气泡 AA + 遮罩圆边）。
- 截图两次逐像素 **0 差**（`SCREENSHOT_MODE` 冻结相位；oracle 重截与手工截图
  mean 0.0/max 0/diffpx 0）。
- 实机 tick：两帧（间隔 ~1.17s）文本平移 35px，重叠区 **逐像素 0 差**；接缝无重叠。
- oracle Effects 亮/暗重截；TSV pass；click_tour Effects ok（崩溃 0/跳过 0）。

## 探针/环境教训（增量）
- **`| head` 会 SIGPIPE 杀掉探针**：T53 暗色探针输出到 `head -25`，进程死在
  thick/tick 之前，导致 `circle-thick-dark.png` 缺失。探针一律重定向到日志文件再读。
- **探针颜色必须取主题 palette**：暗色 Highlight = #024cca，硬编码 #1F6EE7 会在
  暗色点击圆环造成 2.3 meanΔ 的假差异；改读 applicationPalette 后降到 0.76。
- **dtk6 开发包头文件缺口**：`DThemeManager` 大写转发头缺失 → `tools/probe/shim/`。
- **预乘色模型**：Qt 渐变直接按预乘插值并输出预乘色；gpui 侧按 sRGB 直画会不一致。
  凡出现「颜色方向对但值偏亮」先怀疑预乘。
- **内容长度与视口长度不是一回事**：DTickEffect 的 len 是内容自然尺寸；组件 API
  必须允许显式给出，否则长文本会重叠。

## 下一步精确动作（T54 Menu，M9 第 6 页）
1. `relay.js task claim T54` → 读 PLAN「关键规格速查」Menu 条目与「T10/T18 决策」。
2. 探针 `tools/probe/t54_menu.cpp`：右键 DMenu 面板（radius 8、1px 8% 边框、
   项高 32、hover Highlight 白字、分隔线 2px、子菜单箭头 4×9）、悬停描边动画
   alpha 曲线、四卡静态图采样，亮暗两轮；子菜单展开本机可能不可用（known-issues）。
3. gallery Menu 页逐控件 diff（面板圆角/项高/hover 白字/分隔线/箭头），重点
   菜单项 hover 过渡帧与面板阴影（探针 grab 的边界前填色见 HANDOFF-042）。
4. 验收四件套 + `relay.js task done T54`（verify 会假超时）。

## 风险与阻塞
- relay `task verify` 超时 bug 未修：手动跑 verify 命令串后 `task done`。
- 磁盘：`/home` 空间偏紧，大链接/全量回归前留意。
- 并行会话：HEAD `9c094dd`（本会话代码提交）；动 `gallery/src/main.rs` /
  `widgets/src/lib.rs` 前照例 `git log -1` + `git status` 核对，用外科手术式 Edit。
- `/tmp/probe/out53*` 证据未入库（重跑 `t53_effects` 可重建；`head` 坑见上）。

## 上下文指针
- T53：`widgets/src/effects.rs`（文件头 + 常量/函数注释含完整真值）、
  `tools/probe/t53_effects.cpp`（主探针）、`t53_arc_cap.cpp`（笔帽）、
  `t53_icon_dump.cpp`（SVG 拉伸）、`t53_water_phase.cpp`（首 tick）、
  `tools/regression-shots/{,dark/}Effects.png`、PLAN「T53 决策」。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`。
