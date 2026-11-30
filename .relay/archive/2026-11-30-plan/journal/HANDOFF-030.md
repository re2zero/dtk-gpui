# HANDOFF-030（会话 #27 → 下一会话）
日期：2026-11-29  基线：git main @ `e0830cf`（T41 代码/工具已提交）
本会话提交：`e0830cf`（T41）+ 本次 docs

## 一句话状态
**T41（Spinner 页逐控件校准）done**；M7 进行中（T37/T38/T39/T40/T41 已勾）。
下一个任务是 **T42（Layout 页：DFrame 圆角 8/6 与直角变体、
DHorizontalLine/DVerticalLine 1px 10% 前景、布局间距 10）**，其后 T43→T61 顺序接力。

## 本会话完成（含证据）
- **T41 Spinner**（done，`e0830cf`）：
  - 真值链：`tools/probe/t41_spinner.cpp`（DSpinner 16/32/48 真实 timer 连续 10 帧 +
    stop 冻结帧；DIndeterminateProgressbar 300×35 `findChildren` 拿 slider(150)/spot(200)，
    停 timer/animation 后逐格 move 到确定位置抓 15 组；亮暗两轮 → `/tmp/probe/out41{,d}/`）。
  - **本机 `enableDtkAnimations=false`**（DConfig 默认）→ 不确定条 **不画光斑**
    （探针 s75 五个 spot 位置 maxdiff=0）。实现默认无光斑，`spot(true)` 保留动画开启分支。
  - 菊：连续帧相位差恰 14°/30ms；27 圆模型（ir=r/4×1.1、orbit=r-ir、拖尾 10°、
    组距 120°、整数 alpha 255/76/38/25/12/10/7/5/2）拟合 mean|Δα| 0.022。
  - **关键坑：gpui `Window::paint_quad` 吸附设备像素**（`snap_bounds`，
    gpui-pre-0.3.14 window.rs:5112/3692）→ 分数坐标小圆被量化成方块。菊改用
    **PathBuilder 填充路径**（k=0.5522848 四次三次贝塞尔，与 Qt addEllipse 同构）+
    `paint_path`（Slug 覆盖）。逐像素（同相位 14°、同背景）：亮 meanΔ
    16/32/48 = 0.71/0.59/0.47，暗 0.71/0.51/0.47；超阈（>12 级）1–29 px/256–2304。
  - 不确定条：1px 笔居中于路径 → 轨道用**内侧半 α 环**（探针 224→213 / dark 58→69）；
    滑块用**内环+外环各半 α**（≈探针 x=74/75 各 0.4）；300×35 diff 亮 0.25 / 暗 0.23
    （残差=四角弧线 SDF AA vs Qt 扫描线，94–98 px/10500 超阈）。
    修正：光斑终点 = `rect().right()` = w-1（原 w 偏 1px）；light 边 #1457BC α0.8 /
    dark 边 #025AE8。
  - gallery：`--screenshot` 置 `SCREENSHOT_MODE` 冻结相位（菊 rotation 14° = Qt 首 tick、
    条 phase 0.25 → x=75，均与探针同相位）；交互模式动画正常（两帧 diff 验证）。
    页面改为 16/32/48 + 单条 300×35（去 stopped / 500×16）。
  - 验收：`cargo test --workspace` 313 全绿；`oracle.sh --gallery --pages Spinner` 重截；
    TSV Spinner pass；`click_tour.sh --page Spinner` ok。`relay_task_verify` 又一次
    600s 超时（runner 环境，T27 同款），本地链路全绿后 `relay_task_set T41 done`。

## 下一步精确动作（T42）
1. `relay_next_task` → claim **T42（Layout 页：DFrame 圆角 8/6 与直角变体、
   DHorizontalLine/DVerticalLine 1px 10% 前景、布局间距 10，oracle diff）**。
2. 真值：`.reference/dtkwidget/src/widgets/dframe.cpp`（PE_FrameDrawerFrame /
   PE_Frame）+ `dstyle.cpp` 的 PM_FrameRadius 6/8、PM_FrameMargins；DHorizontalLine 是
   `DBaseLine`（3px 槽 + 1px 线居中，颜色 10% 前景——T22/T26 已实测过同款，可直接复用）。
   probe 建议 `tools/probe/t42_layout.cpp`：DFrame 三种（普通/NoFrame/直角）+ 横/竖线
   × 亮暗，`active_grab` 模式复用 t38。
3. 截 gallery Layout 页 vs Qt golden `tools/golden/10-Layout.png` 逐像素 diff；注意本机
   accent/字号与文本残差。
4. 验收：`cargo test --workspace && bash tools/oracle.sh --gallery --pages Layout &&
   grep -qE '^Layout\|[^|]*\|pass\|' tools/regression-pages.tsv &&
   bash tools/click_tour.sh --page Layout`；verify 超时则本地跑绿后手动 done。
5. 簿记：TSV 注记 + known-issues + PLAN 决策 + findings note；上下文将满则写 HANDOFF-031。

## 为下一会话预采的事实（勿重查）
- **paint_quad 吸附**：`Window::paint_quad` 先 `snap_bounds`（四舍五入到设备像素）再
  `snap_border_widths`；凡亚像素几何（0.5px 描边、分数圆心、细弧）都不能用 quad，
  用 `paint_path`（Slug 解析覆盖率）或 canvas 逐像素。spinner 的圆路径 helper 在
  `widgets/src/progress.rs::circle_path`，可直接复用。
- **本机动画关闭**：`/usr/share/dsg/configs/org.deepin.dtk.preference.json`
  `enableDtkAnimations` 默认 false → `ENABLE_ANIMATIONS=0`。凡 C++ 控件有
  `ENABLE_ANIMATIONS` 分支（DFloatingWidget 描边、不确定条光斑等）本机 oracle 只能取
  关闭分支；开启分支只能按源码实现并在 known-issues 标注无 oracle。
- **探针背景**：`QWidget::grab()` 会带窗口底色（#f8f8f8 / #252525），不是透明/白底；
  与 gallery 截图（同为 Window 色）可直接逐像素比，不要再做白底重合成（T41 首轮
  误判 meanΔ=12 就是重合成错）。
- **gallery 冻结相位**：`gallery/src/main.rs` 顶部 `SCREENSHOT_MODE`（`--screenshot`
  置位）；新动画页照此加冻结入口（Spinner `rotation_deg`、Indeterminate `phase`）。
- 截图前必须 `pkill -x gallery`；oracle.sh 不含构建，改码后先 `cargo build -p gallery`。
  GUI 独占段互斥执行。relay verify 超时属 runner 环境（无 DISPLAY/GUI），本地跑绿手动 done。
- 文本栅格化残差仍是主要超阈来源（gpui 亚像素彩边 vs Qt 灰度 AA）；勿回退 Medium 字重（T35）。

## 风险与阻塞
- Spinner 菊残差 = Slug vs Qt 扫描线 AA（maxΔ≤35）；条残差 = 四角弧线 SDF AA
  （94–98 px/10500 超阈、meanΔ 0.23–0.25）。均已记 known-issues，不再追。
- `IndeterminateProgressBar` 默认无光斑是**本机环境真值**；若将来在
  `enableDtkAnimations=true` 的机器验收，需打开 `spot(true)` 并补该分支 oracle。
- `phase()`/`rotation_deg()` 是新增公开 API（冻结相位用），不影响默认动画语义。

## 上下文指针
- T41：`widgets/src/progress.rs`（Spinner/Indeterminate + circle_path/spot_gradient_color/
  paint_indeterminate）、`gallery/src/main.rs`（build_spinner_page + SCREENSHOT_MODE）、
  探针 `tools/probe/t41_spinner.cpp`、回归图 `tools/regression-shots/Spinner.png`
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39_slider,t40_progressbar,t41_spinner}`、
  `tools/widget_diff.py`、`tools/click_tour.sh`、`tools/oracle.sh`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37–T41（直接对照勿重查）
