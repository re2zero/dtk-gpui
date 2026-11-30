# HANDOFF-013（sess_7a966048 / 会话 #13 → 下一会话）
日期：2026-11-29  基线：git main @ 91692cb（T23）

## 一句话状态
本会话完成 **T23（DWaterProgress / DCircleProgress / DTickEffect）**，MCP
`relay_task_verify T23` 通过（`cargo test -p widgets effects` **18 passed**；
全 crate **160 passed**；全 workspace **196 passed**），已提交 `91692cb`。
**M4 进度 5/6**（T19、T20、T21、T22、T23 done）；下一任务是 **T24
（DCrumbEdit / DKeySequenceEdit / DIpv4LineEdit）**，当前 unclaimed。

## 本会话已完成（含证据）
- T23 提交 `91692cb`：
  - `widgets/src/effects.rs`（约 1200 行）：
    - 常量/纯函数：`water_level_y` / `water_image_size` /
      `water_front_offset` / `water_back_offset` / `water_pop_y` /
      `water_pop_x` / `water_text_font` / `water_percent_font` /
      `water_wave_color` / `wave_y_at`（`WAVE_Y_TABLE` 767 点）/
      `circle_progress_geometry` / `circle_progress_ratio` /
      `circle_chunk_sweep_deg` / `tick_duration_ms` / `tick_offsets`。
    - `WaterProgressState` + `start_water_progress` / `stop_water_progress`
      + `water_progress(state, w, h, cx)`（canvas 路径）。
    - `CircleProgress`（RenderOnce，`on_click` / `size` / `value` /
      `line_width` / `chunk_color` / `background_color` / `text` /
      `bottom_text` / `text_size`）。
    - `TickEffect<F: Fn() -> AnyElement>`（RenderOnce，`size` / `direction` /
      `speed` / `playing`）。
  - `widgets/src/lib.rs`：模块 + re-export。
  - `gallery/src/main.rs`：EXTRA_PAGES 6 项（新增 **Effects** 页，第 22 项）：
    - 三圆环：默认 cyan/darkCyan（value 40、lw3）、点击 +10%
      （value 40→…→100→0、lw6、Highlight + ObviousBackground）、
      lw8 双标签（30% / 下载中）。
    - 三水波：运行 60%（150×150）、冻结相位 99%（120×120，6000ms）、
      value 100（100×100，9000ms）；按钮「停止/开始水波」「值 +10」。
    - 跑马灯：360×32（`item_background` 背景、14px 文本），
      播放/暂停 + 四向循环切换按钮。
- 测试：`cargo test -p widgets effects` 18 passed；`cargo test -p widgets`
  160 passed；`cargo test --workspace` 196 passed。
- oracle（本机 DTK 6.7 / Qt6.7，`/tmp/effects-oracle/probe.cpp`）：
  - DCircleProgress：默认 sizeHint 16×24（来自 QLabel），value 40、lw3、
    cyan/darkCyan；100×100 时环路径 span [2,96]（中心 49、半径 47），
    外沿 [0.5, 97.5]；lw8/150 → span [7,136]（中心 71.5、半径 64.5）；
    弧从 12 点顺时针 value%，背景弧从 12 点逆时针补足；文本默认 WindowText。
  - DWaterProgress：波层贴图 500%×110%，浅 front #01C4FF / back #007DFF，
    深 #0172FF / #0031A7；水面 y=(100−value−10)%h（value50/200px → 80px）；
    渐变圆 #1F08FF→#50FFF7 α0.28；文本白色（100 → 35%h 居中，否则 40%h）；
    气泡白色 30%；投影 rgba(1,153,248,.25) offset(0,6) blur12，
    oracle 底边浓度 ≈0.92、约 15px 衰减。
  - DTickEffect：内容快照两份，时长 int(len/fixPixel)×1000ms（LTR 默认）。
    `widget->grab()` 在带 QGraphicsEffect 时全黑（改用父窗口 grab）。
- 视觉/交互证据（全部目检）：
  - `/tmp/g-effects-final-light.png`、`/tmp/g-effects-final-dark.png`（整页浅/深）
  - `/tmp/i-ring.png`（点圆环 40→50）、`/tmp/i-water-plus.png`（水波 60→70）、
    `/tmp/i-stop1.png` 与 `/tmp/i-stop2.png`（停止后 1s 无变化，仅跑马灯
    可见区差异）
  - `/tmp/tick-a.png` / `/tmp/tick-b.png`（1.5s 间隔文本右移 46px≈45px 预期）、
    `/tmp/tick-dir.png`（方向 RightToLeft 切换、播放标签保持）
  - `/tmp/water-compare.png`（oracle 200px/50% 与 gpui 150px/60% 并排）
  - oracle 对照：`/tmp/effects-oracle/effects-{light,dark}.png`、`c1/c2/c3/w1/w2/w3-*.png`

## 关键决策与死路（本会话新增）
- **水波不用 SVG 栅格化**：`.reference` 在 .gitignore 内，不能 `include_bytes!`；
  且 gpui 的圆角 clip 对 `PaintedPath` 不可依赖（只确认了 quad 子元素场景）。
  改为编译期把 `water_front.svg` 顶边 18 段三次曲线采样成 `WAVE_Y_TABLE`
  （0.5 单位步长，767 点），运行时线性插值 → 逐列求「水面 ∩ 椭圆」多边形，
  再用 `arc_to(rx,ry)` 补下半椭圆闭合；AA 由路径填充保证。
- **水波相位闭式化**：Qt 33ms 定时器累加 double，这里用
  `Entity<WaterProgressState>` + `cx.spawn` 33ms 循环（`epoch` 守卫旧循环）
  累加 `elapsed_ms`；绘制时由闭式函数算 front/back/气泡位置（周期 25s =
  12.5 与 25/3 的公倍数）。`.with_elapsed_ms(ms)` 可冻结相位供可复现截图。
- **投影校准**：`BoxShadow{blur:12}` 在 gpui 下比 Qt 更散更淡；实测取
  `blur_radius: 4` 才对齐 oracle 的底边浓度（≈0.92）与 ~15px 衰减。
- **圆环几何复刻 QRect 怪癖**：`setWidth/setHeight/setTop/setLeft` 会保留
  right/bottom 收缩另一侧 → `circle_progress_geometry` 返回椭圆中心/半径；
  `lw3/100 → (49,49,47,47)`、`lw8/150 → (71.5,71.5,64.5,64.5)`、
  `120×100 → (54,49,42,47)`。扇区用外弧→内弧反向填充（平头端），
  chunk `-90° + value%×360` 顺时针、背景 `-90°` 逆时针补足。
- **跑马灯两份副本**：`TickEffect` 持有 `Fn() -> AnyElement`，每帧调用两次；
  两份各用 `with_animation` 只改 `left/top`（与 Spinner 同机制）。
  限制：内容必须无状态、无 ElementId；`playing(false)` 回初始相位
  （Qt 的 pause 保留当前相位——已知简化，未做 Entity 化）。
- **已知简化**：非正方形水波用椭圆遮罩（Qt 也是椭圆，公式一致）；圆环
  `lineWidth=0` 不画（Qt 画 1px cosmetic pen）；Qt 的 `%` 框位置按
  「数字框左 22.5%w / 宽 45%w、% 宽 20%w」近似（未做字体度量）。

## 下一步精确动作
1. 认领 **T24**：`relay_task_claim T24`（runner 可能已预认领；被拒先
   `relay_status`，同一 runner 就继续做）。读
   `.reference/dtkwidget/src/widgets/dcrumbedit.cpp`、
   `dkeysequenceedit.cpp`、`dipv4lineedit.cpp` + private 头 +
   `dstyle.cpp` 相关 CE_ 绘制；verify `cargo test -p widgets edits`
   → 新模块建议 `widgets/src/edits.rs`（`mod tests` 路径天然带 edits）。
2. gallery 新增 **Edits** 页（EXTRA_PAGES 变 7 项，侧边栏注释同步 23 项；
   `.h(725.)` 不变）——DCrumbEdit（路径面包屑、可编辑、删除/新增）、
   DKeySequenceEdit（按键录制、清空）、DIpv4LineEdit（四段 0–255、方向键
   跳段、掩码显示开关）。
3. 之后 **M5 收尾**：T25 DMainWindow/DTitlebar 完整 + 窗口壳 → T26–T29
   （按 plan.json），最后 16 页全回归 + README/使用文档。
4. 提交前 `cargo test -p widgets`；共享文件（`widgets/src/lib.rs`、
   `gallery/src/main.rs`）只暂存本任务 hunk；完成/上下文将满时做交接三步。

## 风险与阻塞
- gallery 侧边栏现 22 项；再加 Edits 页后在 `Render` 的注释里把「22 个」改 23。
- `Widgets/src/effects.rs` 的 `WAVE_Y_TABLE` 是手工生成数据：若 DTK 更新
  water_front.svg 需重新采样（脚本思路见 HANDOFF 决策；生成后 767 点）。
- `TickEffect` 内容构造器两份副本会共享 ElementId（若内容带 `.id()` 会撞），
  新增页面时不要把带 id 的交互元素直接塞进去。
- `WaterProgressState` 的 33ms 循环在 Gallery 每次渲染时不会重建（epoch 稳定），
  但 `water_progress` 每帧重建 canvas 路径（2 层×~130 点 + 气泡），成本可接受。
- `.relay/config.json`、`.relay/runs.jsonl` 仍是 runner 未跟踪产物；
  `.relay/board.*` 为 relay 工具生成、未提交（沿用前几任务做法）。
- 并行 runner（`relay.js run --fuse 8 --max 12`）仍持 `chain.lock`；T24
  认领被拒按上述流程处理。

## 上下文指针
- 视觉基准：`tools/golden/{00-check,02-Slider,06-ToolTip,08-Dialog,15-ImageViewer}.png`
- T23 产物：`widgets/src/effects.rs`、gallery `build_effects_page`
- oracle 工作目录：`/tmp/effects-oracle/`（probe.cpp/probe + light.log/dark.log
  + effects-*.png；编译需 `-Ishim` 提供 `DThemeManager` 头）
- 规格速查：`.relay/PLAN.md`「关键规格速查」新增
  DCircleProgress/DWaterProgress/DTickEffect 条目；决策区新增 T23 决策
- 测试入口：`cargo test -p widgets effects` / `cargo test -p widgets`
