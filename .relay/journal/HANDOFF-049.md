# HANDOFF-049（会话 #45 → 下一会话）

日期：2026-11-30  基线：git main @ `53ec559`（T57 已由监工提交）+ 本会话 T58 未提交改动
本会话：T58（Icons 页复核）完成并手动验收；**M10 1/4**。

## 一句话状态

**T58（Icons 页）done**：用 Qt 探针 `DDciIcon::pixmap` 取真值，推翻旧实现的缩放滤波
（Lanczos → **Qt 面积平均**）、补上 **DCI 默认调色板**（`dciPalettle`，修好符号图标
「白底白图」）、证伪「XDG SVG 染色」并改为忠实 raw 渲染。DCI 12 图标 32px 截图 vs Qt
meanΔ **0.33 亮 / 0.28 暗**（旧 4.3）；符号 8 图标 24px **0.12 / 0.10**；palette 4 角色
合成 DCI **逐像素 0 差**；SVG 14 图标 ≤0.8。cargo test **341 绿**、oracle Icons 亮/暗
重截、TSV pass、click_tour Icons ok。下一任务：**T59 SizeMode**。

## 本会话完成（T58 Icons 页复核）

### 真值（探针 `tools/probe/t58_icons.cpp` + dump `icons/examples/t58_dump.rs`）

1. **Qt 6.8 `QImage::scaled(SmoothTransformation)` = 面积平均**（Imlib2 盒式核），
   288px DCI 层 → 32px 的合成 meanΔ：面积 **0.39** / Hamming 1.29 / Lanczos 3.57 /
   双线性 2.56。与 T54 的「ScaledContents = Hamming」不矛盾：那是 **QPixmap::scaled**
   在 golden 场景下的结论，本机 `DDciIcon::pixmap` 实测就是面积平均（webp reader
   ScaledSize 不支持 → 解码后 `QImage::scaled`）。**逐像素 diff 是判滤波器的唯一依据**。
2. **DCI 默认调色板**（`DDciIconEngine::dciPalettle()`）恒传
   `(windowText, window, highlight, highlightedText)`（构造序：第 3=highlight、
   第 4=highlightForeground）。符号 DCI（network-*/keyboard-symbolic）是 role-0 白色
   蒙版 → 不传 palette 时浅色底上完全不可见。`DtkIcon` 现默认派生，显式 `.palette()` 优先。
3. **XDG SVG 本机不染色**：`XdgIconLoader::followColorScheme=false`。证据：
   `DIconTheme::findQIcon("search")` 与 `QIcon::fromTheme("search")` 输出相同（raw
   #536076），亮/暗都如此；`go-down` 经 DIconTheme 命中的是 **dtkgui 内置 12px 图标**
   （WindowText 70%），不是 bloom SVG；golden `DFileDialog` 工具条图标墨迹同为 #536076。
   旧 `rasterize_svg` 用 usvg `style_sheet` 追加颜色，被 SVG 内嵌 `<style>` 覆盖 →
   从未生效（恰好与 raw 真值一致）。现默认 raw；`.color()` 显式换色时按 C++ 算法
   **整段替换** `<style id="current-color-scheme">`（#rrggbb+alpha，只含
   Text/NeutralText/Highlight）。
4. DCI 节点匹配用**逻辑** iconSize（不是 ×dpr）；新增 `IconSet::try_match_node` 返回
   节点尺寸，画布 `round((iconSize+2×maxPaddings)×pixmapScale×dpr)`；每层先
   KeepAspectRatio 缩放再居中合成。

### 实现改动

- `icons/src/render.rs`：`resize_rgba` 重写（面积平均/双线性、两遍可分离、预乘 alpha）；
  `rasterize_svg` 改为 ColorScheme **替换**语义（新增 `replace_color_scheme`、
  `hex_css_rgba`）；+6 个单测。
- `icons/src/layout.rs`：新增 `try_match_node`（`try_match` 委托它）；+1 单测。
- `icons/src/lookup.rs`：DCI 默认调色板、逻辑尺寸匹配、画布/paddings、逐层缩放
  （`composite_layers_scaled`）；SVG raw 默认 + `.color()` 显式换色。
- `gallery/src/main.rs`：Icons 页新增「DCI 符号图标」行；SVG 行固定 14 名单
  （deterministic）；palette 演示扩 4 角色（颜色放对应 `DciIconPalette` 槽位）。
- `icons/examples/t58_dump.rs`：本地 DCI/SVG 渲染 dump（对齐探针用）。
- `tools/probe/t58_icons.cpp`：DCI × 亮暗 × dpr1/2、合成 4 角色 DCI、符号 DCI、XDG SVG。
- `tools/regression-pages.tsv` / `tools/regression-known-issues.md`（T58 小节）/
  `.relay/PLAN.md`（T58 决策 + 当前焦点）；`tools/regression-shots/{,dark/}Icons.png` 重截。

### 验收证据（本会话实测）

- DCI（12 图标 32px，截图 vs `DDciIcon::pixmap`，整像素对齐）：meanΔ **0.327（亮）/
  0.275（暗）**，每图标 max ≤2.5/255，>12 像素 0（旧 Lanczos avg 4.29）。
- 符号 DCI（8 图标 24px，默认调色板）：**0.123 / 0.104**。
- XDG SVG（14 图标 24px，vs `QIcon(file)` raw）：亮 ≤0.81、暗 ≤0.44。
- 合成 4 角色 DCI（roles.dci，32px，4 色带）：Qt vs Rust **逐像素 0 差**。
- `cargo test --workspace` **341 绿**（18+25+20+278）。
- `bash tools/oracle.sh --gallery --pages Icons` 与 `--dark` 重截
  `tools/regression-shots/{,dark/}Icons.png`。
- `bash tools/click_tour.sh --page Icons` → ok（0 崩/0 早退）。
- `task done T58`（手动验收，未跑 `task verify`——沿用 T57 的 600s 假超时惯例）。

## 环境/方法教训（增量）

- **扫描图层名要区分 root 级 dsg 图标**：bloom 目录 1756 个图层无 palette 绑定，
  但 `/usr/share/dsg/icons/*.dci`（network-*/fcitx-*）是 role-0 白色蒙版；`find_dci_icon_file`
  的无主题回退会把它们找出来。
- **`QIcon::pixmap` 尺寸/调色板探针必看**：`pm.size()` 会因 maxPaddings 大于请求尺寸；
  本页节点 96/24、padding 0，画布=请求尺寸。
- **Qt 6.8 webp reader 不支持 ScaledSize**（`supportsOption(ScaledSize)=false`）→
  DCI 层总是整图解码后 `QImage::scaled`。
- **`-color` 类 API 的语义**：DTK 的 followColorScheme 是全局开关（本机 false）；
  不要把「看起来合理」的染色当默认，回归 golden 会一眼戳穿（golden 工具条 #536076）。
- 页面布局：多加一行/两行会让 725 固定视口截掉底部演示；本次用 7 列/行 + gap 10 收进一屏
  （若下一任务再扩内容，先估算高度——`h(725)` + `overflow_y_scroll`，oracle 截图只拍首屏）。

## 并发现场（下一会话必读）

- HEAD = `53ec559`（T57 已提交）；本会话改动**未提交**（icons/gallery/probe/docs/截图）。
  提交前先 `git log -1` + `git status`，避免覆盖并行会话。
- `/tmp/t58/` 有全部证据（`q58b-light/`、`q58b-dark/`、`out58d/`、`rust58b/`、
  `icons5-*.png`），重跑 `t58_icons` + `t58_dump` + gallery 截图可重建。
- `task verify` 仍可能假超时（600s 上限），手动跑 verify 命令串再 `task done`。

## 下一步精确动作（M10 → T59 SizeMode）

1. 读账本下一任务（`relay.js task list` 应显示 T59 SizeMode doing/todo），按
   T58/T56/T57 SOP：探针取真值 → 实现 → diff → 四件套验收 → `task done`。
2. T59 关注：紧凑模式贯穿真值表（frame radius 6/8、button 24/36、switch 24×20/30×24 等
   全表）+ HiDPI 读数。探针可复用 `t28_sizemode`（如有）或新写；注意本会话刚改的
   `DtkIcon` 默认调色板/缩放滤波会影响页面里所有 DCI 图标，**截图基线已刷新**。
3. T59 之后 T60 LCDNumber（目标 meanΔ≤1.0、>40 像素≤10）、T61 全量收尾
   （oracle --all 16/16、README/known-issues、深色刷新、交接）。

## 风险与阻塞

- GUI 独占：oracle/click_tour/实机点击不要并行；截屏前 `pkill -x gallery` + 指针移开
  （否则 hover 单元格进入截图）。
- 文本光栅化差异（swash vs Qt）仍是 Out of scope；图标（DCI/SVG）残差现在 ≤1 级，
  可视为已消解。
- 若下一任务动 `icons` crate，注意 `resize_rgba` 已无 Lanczos 语义；别把菜单静态图的
  `resize_hamming`（gallery 内 T54 专用）与它混用。

## 上下文指针

- 真值/证据：`/tmp/t58/`（见上）；探针 `tools/probe/t58_icons.cpp`；dump 例
  `icons/examples/t58_dump.rs`。
- 回归：`tools/regression-shots/{,dark/}Icons.png`、`tools/regression-pages.tsv` Icons 行、
  `tools/regression-known-issues.md` T58 小节、PLAN「T58 决策」。
- 账本：T58 done；T59/T60/T61 见 `.relay/plan.json`。
