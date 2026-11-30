# HANDOFF-010（sess_04c98d79 / 会话 #10 → 下一会话）
日期：2026-11-29  基线：git main @ 7489b0e（T20）

## 一句话状态
本会话完成 **T20（DArrowRectangle + DToolTip）**，MCP `relay_task_verify T20`
通过（`cargo test -p widgets tooltip` **16 passed**；全 crate **111 passed**），
已提交 `7489b0e`。**M4 进度 2/6（T19、T20 done）**；下一任务是 **T21
（DFloatingWidget/DFloatingMessage/DMessageManager）**，当前 unclaimed。

## 本会话已完成（含证据）
- T20 提交 `7489b0e`：
  - `widgets/src/tooltip.rs`（约 1180 行）：`ArrowDirection` / `ArrowSpec` /
    `PathCmd` + 几何纯函数（`arrow_size` / `arrow_content_offset` / `arrow_tip` /
    `arrow_cross` / `arrow_path` / `arrow_shadow_layers` / `tooltip_size`）+
    `ArrowRectangle`（canvas 绘制阴影/body/描边）+ `ToolTip`（DTipLabel 卡片）+
    `ToolTipState` / `show_tooltip` / `schedule_tooltip` / `hide_tooltip` /
    `HoverToolTip`（悬停 2s 延迟、token 作废旧定时器）。
  - `widgets/src/lib.rs` 导出；`gallery/src/main.rs` 新增 ToolTip 页
    （DToolTip 悬停按钮 ×2 + 常显样例；四向默认箭头；圆角箭头「深度音乐」；
    「图标列表」300×300 大卡片），`Gallery` 增加 `tooltip_state` + observe。
  - `tools/golden/06-ToolTip.png`（Qt collections ToolTip 页基准，oracle.sh 生成）。
- 视觉/交互证据（全部目检）：
  - 浅色顶部 `/tmp/g-tooltip-light.png`、深色顶部 `/tmp/g-tooltip-dark.png`
  - 浅色滚动后 `/tmp/g-tooltip-light-scrolled.png`、深色滚动后
    `/tmp/g-tooltip-dark-scrolled.png`（可见大卡片底部圆角箭头）
  - 悬停 2s 出现 `/tmp/tip-hover-final.png`（再移出已确认隐藏）
  - oracle 侧：`/tmp/arrow-oracle/{fw-light.png, tip-widgetgrab-*.png, qtip-light.png}`

## 关键决策与死路（本会话新增）
- **oracle 规格（DTK 6.7 实机）**：
  - `DArrowRectangle(Arrow*, FloatWindow)`（默认构造，DXcb 带平台句柄）实测：
    内容 89×24 → 99×42（Bottom）、62×24 → 72×42（Top）、62×24 → 88×34
    （Left）、`setRadiusArrowStyleEnable` 后内容 101×24 → 111×58；
    内容偏移 = margin 5 +（箭头侧 arrow_height）；body 即控件全矩形。
  - 默认值（`darrowrectangle_p.h`）：radius 3、margin 5、Top/Bottom 箭头
    12×8、Left/Right 16×16、圆角箭头 40×24、border 1px rgba(0,0,0,25)、
    shadow blur 20 / offset (0,5) / rgba(0,0,0,.1)。
  - 路径关键反直觉点：**Left/Right 只圆远离箭头的两角**（箭头侧方角 +
    ±arrow_width/2 的尖点）；Top/Bottom 四角圆 + 箭头 notch；
    radius clamp 到 `h/2 − arrow_height`（Top/Bottom）/ `h/2`（侧向）。
  - `DToolTip` **不是带箭头的气泡**：DTipLabel（QLabel 子类、Qt::ToolTip 窗口）
    无箭头无边框，T7=13px、TextTips 60%、居中、sizeHint = 文本宽 +
    PM_FrameRadius（8/6）、高 = 行高；窗口底色 = QPalette::Window
    （light #f8f8f8 / dark #252525），屏幕上的圆角 8 + 阴影来自平台窗口。
    oracle 像素实测：DToolTip 窗口内 body 248（窗口色）方形；QToolTip（setToolTip
    走 Qt 原生）才是圆角 8 + 阴影，内部同为 248。
- **gpui 阴影实现**：gpui `paint_path` 无模糊；`box_shadow` 只认矩形边界，会在
  箭头缺口漏出阴影线。最终用 body 路径的 **16 层渐宽 stroke**（宽 2.5→40，
  alpha 1/2 交替，累计 ≈0.094 ≈ DTK 0.1）在 (0,+5) 偏移处叠加，body 填充
  盖住内侧；元素四周另留 `ARROW_SHADOW_BLEED=25`（blur+offset）透明边距，
  否则 content mask 会把阴影裁掉。仅 arrow 侧无 bleed（与 DTK 几何一致，
  oracle 显示该侧阴影本来就很淡）。
- **gallery 滚动坑**：gpui 的 `overflow_y_scroll` 容器在「交叉轴高度 auto」的
  父级里不产生可滚动区域（`flex_1()` / `h_full()` / `min_h_0()` 都不行）。
  ToolTip 页用 `.h(px(726.))`（窗口 760 − 标题栏 34）才可滚；同时内层内容
  列必须 `.flex_shrink_0()`。后续新页若内容超屏，直接照此写。
- **hover 定时器**：`Entity<ToolTipState>` + `cx.spawn` + `background_executor
  .timer(2000ms)`，token 作废旧计划；Gallery 用 `cx.observe(&tooltip_state)`
  重渲染。按钮的 on_hover 由 `HoverToolTip` 统一挂载（target 是 AnyElement）。
- **未实现**：`setLeftRightRadius`（左右箭头另一套圆角分支，DTK 默认关闭，
  collections 未用）；FloatWidget 模式的 delta 边距公式（我们采用默认
  FloatWindow 的对称几何 + 自留 shadow bleed）；跨窗口 tooltip/Popup。

## 下一步精确动作
1. 认领 **T21**（unclaimed）：`relay_task_claim T21` → 读
   `.reference/dtkwidget/src/widgets/dfloatingwidget.cpp`、
   `dfloatingmessage.cpp`、`dmessage*.cpp`（DMessageManager 在 dtkwidget
   的 `dmessageManager`？先 `grep -rn "DMessageManager" .reference/dtkwidget`）
   + `dstyle.cpp` 的 PM_FloatingWidget* 常量；可复用 T19 alert.rs 里
   DFloatingWidget 的规格注释与 T20 的阴影分层。
2. 验收：`cargo test -p widgets floating`（链路上 runner 持 `.relay/chain.lock`
   时 CLI verify 会超时 → 优先 MCP `relay_task_verify`，或本地跑绿后
   `task set T21 done`）。
3. 之后 M4 顺序：T22 Drawer → T23 特效 → T24 编辑扩展。
4. 每任务提交前 `cargo test -p widgets <模块>`；gallery 新页要补浅/深截图；
   完成里程碑或上下文将满时做交接三步（PLAN.md + HANDOFF + 登记）。

## 风险与阻塞
- `.relay/config.json` 与 `.relay/runs.jsonl` 仍是 runner 运行时产物（未跟踪）：
  本次仍未提交；按需决定 gitignore。
- `tools/golden/06-ToolTip.png` 是 oracle.sh 用侧边栏坐标标定点击生成的；
  若应用记住上次页面，脚本会先点击目标页——本次一次成功。
- gallery 窗口固定 1000×760；页高常量 726 依赖标题栏 34px，若 gpui-kit
  标题栏高度变化需同步调整。
- 并行 runner（lane1）仍可能持有 chain.lock 或抢占 T21：认领被拒时先用
  `relay_status` 看持有人，是同一 runner 就继续做（本会话 T20 即被
  runner-lane1-round2 预先认领）。

## 上下文指针
- 视觉基准：`tools/golden/{00-check,02-Slider,06-ToolTip,08-Dialog,15-ImageViewer}.png`
- T20 产物：`widgets/src/tooltip.rs`、gallery `build_tooltip_page`
- oracle 工作目录：`/tmp/arrow-oracle/`（probe.cpp / probe2.cpp / probe5.cpp +
  浅深 grab + `qtip-light.png`）
- 规格速查：`.relay/PLAN.md`「关键规格速查」新增 DArrowRectangle/DToolTip 条目
- 测试入口：`cargo test -p widgets tooltip` / `cargo test -p widgets`
