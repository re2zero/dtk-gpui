# HANDOFF-029（会话 #26 → 下一会话）
日期：2026-11-29  基线：git main @ `e115b5e`（T40 代码/工具已提交）
本会话提交：`434189e`+`c4f8c23`（T39，上一段）+ `e115b5e`（T40）+ 本次 docs

## 一句话状态
**T40（ProgressBar 页逐控件校准）done**；M7 进行中（T37/T38/T39/T40 已勾）。
下一个任务是 **T41（Spinner 页：DSpinner 16/32/48 + DIndeterminateProgressBar 300×35）**，
其后 T42→T61 顺序接力。

## 本会话完成（含证据）
- **T40 ProgressBar**（done，`e115b5e`）：
  - 真值链：`tools/probe/t40_progressbar.cpp`（文本 500×40：0/45/100；无文本 500×16：62；
    禁用 70×2；DColoredProgressBar 500×35：20/45/75/95 × 9 阈值；亮暗两轮 →
    `/tmp/probe/out40/*.png`；print sizeHint/geom/groove/label/contents）。
  - 落地（`widgets/src/progress.rs` 重写填充/文本，新增 `align_center()`）：
    - 尺寸 500×40 / 16；圆角 h/2；槽 ObviousBackground（禁用派生 rgba(148,148,148,25)）。
    - **逐列实色 sRGB 渐变**（canvas 每 1px 列一色 + 圆帽 16×16 覆盖率）——绕开
      gpui-pre-wgpu 渐变着色器 bug（见下）；有文本 pill∩fillRect 右直边，无文本
      drawRoundedRect(fillRect,h/2) 右圆帽；100% 两端圆角。
    - 文本切换点 = **填充右缘**（SE_ProgressBarLabel 内缩 8：drawWidth=val*((w-16)+16)）；
      默认**左对齐**（Qt默认 AlignLeft；collections 彩色条文本贴左白字），文本条显式居中。
    - diff（亮 meanΔ / 超阈）：t0 1.03 / 231、t45 1.94 / 599、t62 0.24 / 22、
      t100 1.42 / 391、禁用 0.62 / 127、禁用无文本 0.46 / 16；彩色四色 3.4–3.8 / 约 400
      （几乎全为文本栅格化；圆帽 AA 每色 30–40 px；修正前彩色 6.6/10.2）。暗色同量级。
  - 验收：`cargo test --workspace` 311 项全绿（新增
    `progress_fill_shape_matches_chameleon_paths`）；`oracle.sh --gallery --pages ProgressBar`
    重截；`regression-pages.tsv` ProgressBar pass；`click_tour.sh --page ProgressBar` ok。
  - gallery：ProgressBar 页改为纵向 group（0/45/62/100、禁用×2、彩色×4、两张
    collections 550×426 图 `gallery/assets/progressbar-{1,2}.png`）。

## 下一步精确动作（T41）
1. `relay_next_task` → claim **T41（Spinner 页：DSpinner 16/32/48 + DIndeterminateProgressBar
   300×35 speed 150，动画平滑度与 AA oracle diff）**。
2. 真值：DSpinner 是 3 组圆×9 档拖尾（T13 已读过 dspinner.cpp；`spinner_*` 纯函数与测试
   已在 progress.rs 内）；DIndeterminateProgressbar 真值在 T13 已落地（`indeterminate_*`）。
   本轮要做**逐像素校准**：写 `tools/probe/t41_spinner.cpp` 冻结相位（DSpinner 有 rotation
   属性；DIndeterminateProgressbar 的滑块/光斑动画需 `setEnabled` 或停 timer + 手动设
   slider/spot 位置，否则 grab 相位随机）→ 亮暗 → 与 gallery 裁剪 diff。
   注意：gallery 的动画相位截图不可复现 → 优先给组件加 `.with_elapsed_ms()` 类冻结入口
   （WaterProgress T23 的先例），或在探针里直接抓整数相位时刻。
3. gallery Spinner 页现有 `build_spinner_page`（T13）：三尺寸菊 + 两条不确定进度条 +
   静态图；按需补齐 16/32/48 与 300×35 speed 150 的陈列基准。
4. 验收：`cargo test --workspace && bash tools/oracle.sh --gallery --pages Spinner &&
   grep -qE '^Spinner\|[^|]*\|pass\|' tools/regression-pages.tsv &&
   bash tools/click_tour.sh --page Spinner`；MCP `relay_task_set T41 done`。
5. 簿记：TSV Spinner 注记 + known-issues + PLAN 决策 + findings note；上下文将满则写
   HANDOFF-030 并登记。

## 为下一会话预采的事实（勿重查）
- **gpui-pre-wgpu 渐变着色器 bug**（T40 最大发现）：`shaders.wgsl::prepare_background` 对
  LinearGradient 的端点先 `linear_to_srgba`（HSL→RGB 结果已是 sRGB，被再编码一次），
  `background_color` 里 mix 后又 `srgba_to_linear`；净效果 `decode(mix(encode(c0),
  encode(c1), t))`，中点显著偏暗（红 0→77 中点 G=18，Qt 39）。实色 Solid 正常。
  逐像素渐变必须自绘（参考 progress.rs `paint_progress_fill` 逐列实色 + 圆帽覆盖率）。
  DSpinner 用实色 Highlight 不受影响；DIndeterminate 的 200px 光斑渐变会被此 bug 影响，
  校准前先决定是否同样逐列铺色。
- **ProgressBar 规格**（T40）：40/16/35、h/2 圆角、槽 ObviousBackground、填充渐变
  Highlight→adjustColor(L+30)、文本切换点=填充右缘、label 内缩 8、默认 AlignLeft；
  无文本填充右端圆帽。详见 PLAN「T40 决策」。
- **探针坑（T40 新增）**：① host 必须声明在控件之前（析构顺序；否则 `free(): invalid
  pointer` 双 free）；② 未 show/polish 的控件不画 groove → 放进已 show 的 host+layout，
  300ms 事件泵；③ `setFixedWidth` 不够，grab 前需 `setFixedSize(500, sizeHint().height())`，
  child_grab 不要 resize；④ Qt6 `QStyleOptionProgressBar` 没有 `orientation` 成员。
- 截图：`--screenshot` 前必须 `pkill -x gallery`；直接跑会抓到已运行的实例窗口（T39 教训）。
  页面低于折叠时用 live gallery + xdotool 滚动 + `scrot -a`（T40 彩色条 c75/c95 用过：
  `windowmove 0 0 / windowsize 1000 760 / click 5 若干`）。
- GUI 独占段互斥执行；`pkill -x gallery`（不要 -f）；oracle.sh 不含构建，改码后先
  `cargo build -p gallery`。
- 文本栅格化残差仍是主要超阈来源（gpui 亚像素彩边 vs Qt 灰度 AA），验收时排除；
  勿回退 Medium 字重（T35）。

## 风险与阻塞
- ProgressBar 圆帽 AA 每色 30–40 px 超阈（16×16 覆盖率 vs Qt 扫描线，1–3 灰度级）；
  彩色条文本 300–400 px 属文本栅格化残差。均已记 known-issues。
- `ProgressBar::new` 默认改为左对齐（Qt 语义）：其它页若依赖旧居中需补 `.align_center()`
  （当前仅 gallery SizeMode 页 sm-progress 无文本，不受影响）。
- 无文本条填充右帽仅在 `!has_text` 时启用；若未来支持 QProgressBar 的 vertical 方向需
  另判（当前只做水平）。

## 上下文指针
- T40：`widgets/src/progress.rs`（ProgressBar 渲染/paint_progress_fill/覆盖率）、
  `gallery/src/main.rs`（build_progress_page / progress_picture）、探针
  `tools/probe/t40_progressbar.cpp`、assets `gallery/assets/progressbar-{1,2}.png`
- 工具链：`tools/probe/{probe_lib.h,build.sh,t39_slider,t40_progressbar}`、
  `tools/widget_diff.py`、`tools/click_tour.sh`、`tools/oracle.sh`
- 规格真值：PLAN.md「关键规格速查」+ 决策层 T37/T38/T39/T40（直接对照勿重查）
