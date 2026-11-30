# HANDOFF-051（会话 #47 → 下一会话）

日期：2026-11-30  基线：git main @ `59c2835`（T60 已提交，父 `89ef7b5`）
本会话：T60（LCDNumber 斜边 AA 复核）完成并手动验收；**M10 3/4**。

## 一句话状态

**T60（LCDNumber 页）done**：Qt 的 1px 浮雕线是 **cosmetic 笔**（`QPen` 默认 width 0 → `fast_pen`，
AA 开启也走 `QCosmeticStroker::drawLineAA`）——16.16 定点 DDA 每列/行把**恰好 1.0** 覆盖率
按 1/256 分摊到相邻两像素（45° 斜边 = 0.5/0.5），不是几何 1px 面积。gpui `paint_path`（Slug）
给 0.35/0.7/0.35 三像素带 → 斜边 33 个 >40 差值。改为 **CPU 光栅位图**
（`gallery/src/lcd_raster.rs`）：填充 = 逐像素多边形裁剪面积、浮雕 = 逐边 `drawLineAA` 移植，
`img()` 1:1 贴图并按参数缓存。**82×64 对 Qt 探针亮 meanΔ0.015/max2、暗 0.009/max1，
>4 与 >40 像素均为 0**；golden LCD 区域同样 meanΔ0.0154/max2（旧口径 meanΔ1.7、>40=33）。
cargo test **347 绿**、oracle LCDNumber 亮/暗重截、TSV pass、click_tour ok。下一任务：**T61**。

## 本会话完成（T60 LCDNumber 页复核）

### 真值（探针 `tools/probe/t60_lcdnumber.cpp` + `t60_lines.cpp`）

1. **Qt cosmetic 笔 = 真实覆盖率来源**：`QRasterPaintEngine::ensurePen` 里
   `fast_pen = pen_style>NoPen && blend && ((cosmetic && penWidth<=1) || …)`——即使
   `QPainter::Antialiasing` 开启，QLCDNumber 的 `drawLine`（QPen 默认 width 0）仍走
   `QCosmeticStroker::drawLineAA`（注释：cosmetic 1-width pens, using midpoint drawlines）。
   ⇒ 斜线不是 1px 宽的几何带，而是 **DDA 覆盖率**：水平主导线按列步进，每列把 1.0 按
   y 的小数（1/256 量化）分给上下两行；竖直主导线按行步进分给左右两列；首/末像素再乘
   `alphaStart=64-(x1&63)` / `alphaEnd=x2&63` 的 1/64 权重；SquareCap 两端各外伸 32（26.6
   = 0.5px）并把起始相位减半拍。45° 实测 line l0：每行两像素 242/243（0.52/0.48）。
   本会话把该算法逐行移植到 Python 后对四条单线探针 **逐像素 0 差**，再原样移植进 Rust。
2. **单线标定** `t60_lines.cpp`：45°（12,7)-(17,12)、45° 偏移一像素、slope −0.4、非整数端点
   四条线；Qt 输出 45° = 0.5/0.5、缓斜线 = 0.2/0.6/1.0/0.6/0.2（总 1/sinθ），角色是
   **每行总覆盖 = 1.0**（DDA），不是几何面积（45° 应为 1.414）。
3. **QLCDNumber 绘制顺序**（`q lcdnumber.cpp`）：每段先 `drawPolygon` 填充（前景 =
   `WindowText`，alpha 0.7；Filled 模式下 painter 整体 `translate(0.5,0.5)`），再在
   `if (shadow)` 分支里**逐条 `LINETO` 单独 `drawLine`**（Light/Dark 各 1px、方帽），
   不是一条折线。填充色带 alpha、浮雕色不透明，必须按此顺序 source-over。
4. **整幅真值**：82×64「08」Filled/亮 = `qt-light.png`，暗 = `qt-dark.png`；Flat/Outline
   另外输出用于拆解（见坑①）。

### 实现改动

- 新增 `gallery/src/lcd_raster.rs`（≈390 行）：`LcdStyle`/`Shape` + `render()`。
  - 填充：每个像素对多边形做 Sutherland–Hodgman 裁剪（4 半平面）+ 鞋带面积 → 覆盖率，
    前景 `fg_alpha*cov` 混合（等价 QRasterizer 的 256 级面积覆盖）。
  - 浮雕：`draw_line_aa()` 逐行移植 `QCosmeticStroker::drawLineAA`（16.16 FDot16、
    `FDot16FixedDiv`、SquareCap、`alpha>>8 & 0xFF`、首末列 alphaStart/End、SourceOver）。
  - 设备坐标 `(x+0.5)*scale`（Qt 的 translate + dpr），1px 笔恒为设备像素；
    输出不透明 RGBA（底色烘入面板 Base）。
- `gallery/src/main.rs`：
  - `lcd_number()` 保留几何构造（metrics/segments/polygon/bevel），改为调用
    `lcd_raster_element()`；删掉原来的 canvas + `PathBuilder` 绘制。
  - `lcd_raster_element()`：按（文案、尺寸、ui_scale、bg/fg/light/dark 四色）哈希缓存
    `Arc<RenderImage>`（`Gallery::render` 每帧重跑，不缓存会每帧新建贴图）；`img()` 显式
    `.w(82).h(64).object_fit(Fill)` 保证 1:1。
  - 新增单测 `full_render_matches_qt_probe_samples`：整幅渲染对探针 18 个采样点容差 ±1
    （斜边相位 152/198/214、垂直浮雕 230/227、中横 188 等）。
- `gallery/src/lcd_raster.rs` 内单测 2 个：多边形裁剪面积（0.5/1/0.25）、45° 线覆盖率
  242/243（对 `t60_lines` 真值）。
- `tools/probe/t60_lcdnumber.cpp`（Filled/Flat/Outline × 亮暗，透明区合成 Base）、
  `tools/probe/t60_lines.cpp`（四条单线）；`tools/regression-pages.tsv` LCDNumber 备注
  更新；`tools/regression-known-issues.md` LCDNumber 小节重写；PLAN 增「T60 决策」。

### 验收证据（本会话实测）

- `cargo test --workspace` **347 绿**（21+25+20+281；gallery +3）。
- `bash tools/oracle.sh --gallery --pages LCDNumber` 与 `--dark` 重截。
- `grep -qE '^LCDNumber\|[^|]*\|pass\|' tools/regression-pages.tsv` → pass。
- `bash tools/click_tour.sh --page LCDNumber` → ok（0 崩/0 早退）。
- 逐像素：
  - 82×64 vs Qt 探针：亮 **meanΔ0.0154 / max2 / >4=0**；暗 **0.0093 / max1 / >4=0**。
  - vs golden 14-LCDNumber 的 LCD 框（1243,85 82×64）：**meanΔ0.0154 / max2 / >40=0**
    （旧对比口径 meanΔ1.7、>40=33）。
  - 页内 LCD 框外像素：**0 变化**（换位图不影响布局：仅数字区 263 px 改变）。
- 证据 `/tmp/t60/`（`qt-light.png`、`qt-dark.png`、`-flat/-outline`、`lines-l0..3.png`、
  `ours*.png`、模型脚本 `t60_model.py`/`t60_cosmetic.py`）——未入库，重跑探针可重建。

## 环境/方法教训（增量）

- **AA 开启 ≠ 走几何描边**：cosmetic 1px 笔（width 0/≤1）在 Qt 光栅引擎里走
  `QCosmeticStroker`（DDA 覆盖率），与 `QRasterizer::rasterizeLine`/Slug 面积覆盖完全不同。
  遇到「斜边过渡相位差」先判笔型（`QPen::isCosmetic`/width），别默认几何 1px 带。
- **DDA 覆盖率模型**：水平主导线 = 每列 1.0 分上下两行；竖直主导 = 每行 1.0 分左右两列；
  1/256 量化 + 首末列 1/64 缩放 + 方帽 0.5px。移植时务必照抄 26.6/16.16 定点与
  `(y>>8)&0xFF`，浮点重写会得到 0.35/0.7/0.35 的几何面积（实测差 33 px >40）。
- **探针坑**：① `QLCDNumber::Flat`（无 shadow）**不做** `translate(0.5,0.5)`——拿 Flat 做
  填充真值要自己补半像素；② 同一父容器叠两枚 QLCDNumber 再 grab，上层半透明前景会二次合成
  到下层（0.302×已有值 → 23/46/69 假色），必须先 `hide()` 上一枚；③ QLCDNumber 自身不画底，
  直接 grab 控件会被填 Window #F8F8F8（字色 4B 而非 4D），需放到同尺寸白/深灰父容器里 grab。
- **gpui 位图管线可信**：`image::RgbaImage` → `icons::render::to_gpui_frame`（RGB→BGR 交换）
  → `RenderImage::new` → `img()`，在 1:1 设备尺寸下对 Qt grab 只剩 ≤1 级舍入（本次
  mean 0.015/max2）。比矢量路径更适合「按像素覆盖率」的绘制。
- **RenderImage 要缓存**：每帧新建 `Arc<RenderImage>` 会反复上传贴图并驻留；按参数哈希
  + `OnceLock<Mutex<HashMap<u64, Arc<RenderImage>>>>` 缓存（本页两条）。
- **`img()` 尺寸要显式**：不写 `.w/.h` 时按图片像素尺寸当逻辑尺寸，dpr≠1 会缩放；显式
  `.w(逻辑宽).h(逻辑高)` + 位图 = 逻辑×scale 才能 1:1。

## 并发现场（下一会话必读）

- HEAD = `59c2835`（T60 已提交：`gallery/src/lcd_raster.rs` + main.rs + 两个探针 +
  docs/截图/交接）；工作树干净。
- `/tmp/t60/`：真值图为探针产物（未入库）；`/tmp/t60/t60_cosmetic.py` 是 `drawLineAA` 的
  Python 参考实现（与 Rust 版同构），调覆盖率时对照用。
- `.relay/{board.*,plan.json,state.json,runs.jsonl}` 是 runner 产物；提交按既有惯例带上快照。
- 工作树里无并行会话对 gallery/lcd_raster 的改动（提交前 `git log -1` + `git status` 已查）。

## 下一步精确动作（M10 → T61 全量收尾）

1. 读账本确认 T61 todo；`relay.js next-task`。
2. `bash tools/oracle.sh --all`（Qt 16 页 golden + gallery 25 页；**GUI 独占**，约 2 分钟），
   确认 16/16 pass、0 占位 0 缺失；`cargo test --workspace` 全绿。
3. 深色全套：`bash tools/oracle.sh --gallery --pages "<全部>" --dark`（或直接 `--all` 的
   dark 分支按脚本约定），抽查各页 `--dark`；本次 T60 已重截 dark/LCDNumber。
4. 更新 README / `tools/regression-known-issues.md`：关闭本轮已消解条目（例如 LCDNumber
   的 meanΔ1.7 已消解、Menu 子菜单仅画箭头等仍保留），补齐 T61 记录；重生成
   `regression-report.md`（`oracle.sh --all` 自动生成）。
5. 交接：PLAN 勾 M10、写 HANDOFF-052、`relay.js task done T61` + `handoff`。

## 风险与阻塞

- GUI 独占：oracle/click_tour/实机截图不要并行；截图前 `pkill -x gallery`。
- LCDNumber 现在依赖 `ui_scale()` 与调色板四色：改主题/缩放会生成新缓存图（仅 2–4 条，
  不泄漏）；若以后把 LCD 放到非 Base 底上，记得改 `LcdStyle.bg`。
- 位图是 82×64 × scale 的 CPU 渲染：`--scale 2` 时 164×128，笔宽仍 1 **设备**像素（Qt
  cosmetic 语义）；非整数缩放（1.25）下 gpui 可能对图片做一次重采样，属可接受边界。
- 文本光栅化差异（swash vs Qt）仍是 Out of scope；LCD 无文本，不受影响。

## 上下文指针

- 真值/证据：`/tmp/t60/`；探针 `tools/probe/t60_lcdnumber.cpp`、`tools/probe/t60_lines.cpp`。
- 实现：`gallery/src/lcd_raster.rs`（新）、`gallery/src/main.rs` 的 `lcd_number`/
  `lcd_raster_element`、`lcd_page_tests::full_render_matches_qt_probe_samples`。
- 回归：`tools/regression-shots/{,dark/}LCDNumber.png`、`tools/regression-pages.tsv` LCDNumber 行、
  `tools/regression-known-issues.md` LCDNumber 小节、PLAN「T60 决策」+ 速查 QLCDNumber 段。
- 账本：T60 done；T61 见 `.relay/plan.json`。
