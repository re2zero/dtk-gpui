# HANDOFF-048（会话 #44 → 下一会话）
日期：2026-11-30  基线：git main @ `219d729` + 工作树中的 T55/T56 旧改动 + 本会话 T57 改动（**均未提交**）
本会话：T57（FileDialog）完成并手动验收；**M9 9/9 完成**。

## 一句话状态
**T57（FileDialog 页）done**：用 `gallery --scale 1.3888889`（0.72 预览 × dpr ≈ 1.0 物理）
与 golden `DFileDialog_2` 1074×658 裁剪逐像素对齐 4 轮。推翻 T27 五处：无边框、卡片
198×197.5/r21/间距 23.7·23.8/边距 23.6、页脚 143/197（标题行 53）、侧栏行距 42.25/列表顶 62、
滑杆 143×29 右 18/点距 3.5/手柄 23×29 圆角矩形（并且修掉「手柄从未画出」的 CubicTo bug）。
cargo test **335 绿**、oracle FileDialog 亮/暗重截、TSV pass、click_tour ok。下一里程碑：**M10**
（Icons/SizeMode/LCDNumber + 全量回归 + 文档）。⚠️ 工作树含 T55/T56 未提交改动 + 本会话
T57（widgets/src/filedialog.rs、gallery 文案、oracle.sh、TSV/known-issues/PLAN、探针/截图）。

## 本会话完成（T57 FileDialog 页）
### 测量方法（可复用）
- **1x 对齐技巧**：golden 是 1074×658 的 1:1 截图；gallery 里 FileDialog 是 0.72 预览 →
  用 `./target/debug/gallery --page FileDialog --scale 1.3888889 --screenshot …` 把 0.72×dpr
  还原到物理 1.0，得到 1389×1056 截图；dialog body 恰好落在 (293,327) 1074×658（检测方法：
  footer #FCFCFC 在行 900 的 248→252 跳变；top = col1000 的 248→253 跳变）。**未改 gallery 代码**。
- 子像素测量：coverage>0.5 轮廓、逐行 runs、圆/角拟合（Python+PIL+numpy，脚本即席）。
- 证据：`/tmp/t57/run2/{gbody.png,obody4.png,light4.png,dark3.png,zoom-*.png}`、探针
  `tools/probe/t57_filedialog.cpp`（另见 `tools/probe/build.sh`）。

### 推翻/修正 T27 结论（PLAN「DFileDialog 规格」已重写，known-issues T57 已记录）
1. **窗口无可见边框**：golden 边缘只是白色圆角面与投影的抗锯齿（T27 的「1px 9% 前景边框」
   是误读）。旧实现的 border_1 还把全部内容内缩 1px（toolbar 59 行 / 胶囊 105 vs 104）。
2. **卡片 198×197.5、圆角 21、水平间距 23.7、垂直 23.8、边距 23.6**（旧 197.5×194/r12/
   24·29/24）。注意 `file_grid_columns` 在 24 边距下四列公式 floor 成 **3 列**，golden 是 4 列。
3. **页脚 143**（1+35+53+42+12；有格式行 197，顶 461）、标题行 **53**、底距 12（旧 141.5/52/11.5）；
   名称/格式行 y=604（无格式行）/550+604（有格式行），按钮列 x=909 w=154 不变。
4. **侧栏行距 42.25、列表顶 62**（分隔线实测 442、胶囊 104..146.5 反推；旧 42/60）、
   文本色 **#414D68**（旧 #536076）、组间分隔是 **2px 布局槽**（x=6 w=151，4% 前景），
   不是 1px 绝对覆盖线。
5. **滑杆 143×29、右距 18、点距 3.5、蓝/灰分界 0.517、手柄 23×29 圆角矩形 r10**（旧
   136×18/右 24）。两个实现级 bug：①`paint_slider` 的设计常量没有按预览缩放 → 物理点距
   4.67、手柄宽 32；②`paint` 闭包对 `PathCmd::CubicTo` 直接忽略 → 手柄（圆）从未画出。
   另：工具栏图标中心 y 29→28.5、图标 20 盒；列表图标是 **4 条线**（旧 3 条）、详情是
   「空心圆角框 + 两行小方块+线」（旧三行）、网格四块 6×6 缝 2；close 墨迹 14×14。
6. 文本对齐：页脚标签去掉 −2px 补偿（墨迹回到 x14）；名称框容器去掉 `pl(16)`（Input 自带
   内距，文字墨迹从 114 → 98 与 golden 一致）；清除钮右距 7。
7. 侧栏 11 个线性图标按 golden 重绘（实心房子开拱门 / 窗口式桌面 / 12 宽文档 / 胶片 /
   双八分音符 / 下载横线+V / 三竖线垃圾桶…），home 工具条钮按旧版 bloom 插画手绘近似
   （蓝渐变文件夹 + 白色相纸条红上缘 + 白奖章）——本机 bloom `user-home` 已改版成白房子。

### 实现（本会话改动）
- `widgets/src/filedialog.rs`（+540/−254）：常量表、字形 `glyph_paths`、`paint_slider`
  （按 bounds/143 折算 k）、新增 `paint_home_badge`、去掉 border、侧栏 pb(2)/42.25 裸 px、
  页脚文本/输入框对齐、单测全部更新（metrics/filter/scale/grid/sidebar 命中）。
- `gallery/src/main.rs`：页描述文字更新（198×197.5/42.25/143·197）。
- `tools/oracle.sh`：gallery 截图超时 25s→**90s**（深色 FileDialog 首栅格化 29 个 128px SVG
  实测 28.7–29.1s；25s 会误判失败）。
- `tools/regression-pages.tsv`：FileDialog 行改写为 T57 全量注记（pass）。
- `tools/regression-known-issues.md`：新增 T57 小节（DDE 实机 UI 不同、图标素材、字体、
  42.25 预览取整、计数行 1 级色差、oracle 超时）。
- `tools/probe/t57_filedialog.cpp`：QFileDialog 探针（证明本机 DDE 对话框是新版 960×540）。

### 验收证据（本会话实测）
- 1x 对齐（body 1074×658）：**全 body meanΔ 12.54**；工具条 **2.30**、侧栏 **7.90**、
  页脚 **4.38**、内容区 19.83（真实目录 29 项/旧版文件夹素材差异，非几何）；count 3.30 /
  title 2.83 / name 4.74 / format 6.03。残差全部是字体栅格化（swash vs Qt 下采样）与图标 AA。
- `cargo test --workspace` **335 绿**（18+19+20+278）。
- `bash tools/oracle.sh --gallery --pages FileDialog`（亮）与 `--dark`（深色 90s 超时生效）
  重截 `tools/regression-shots/{,dark/}FileDialog.png`；TSV `FileDialog|extra|pass|`。
- `bash tools/click_tour.sh --page FileDialog` → ok（崩溃 0/提前退出 0/跳过 0）。
- `task verify T57` 触发 600s 上限（HANDOFF-038 的已知假超时；四条命令手动跑完共 ~50s：
  test 0.8s + oracle 5.3s + grep + click_tour 41.5s）→ 已 `task done T57` 手动验收。

## 环境/方法教训（增量）
- **oracle.sh 的 25s 截图超时**对重页面（深色 FileDialog）不够：深色要首次栅格化 29 个
  128px 文件夹 SVG（~29s）。已改 90s；以后新增重页面先直接 `--screenshot` 计时。
- 0.72 预览 + dpr 1.389 下，`fd_px` 的整数取整会吃掉 0.25px 级设计值（侧栏 42.25→42）；
  需要小数几何时用裸 `px()`（本会话 item 高度/分隔槽）。
- 组件截图比较时 body 偏移要按「248→252/253」颜色跳变检测，不要硬编码上一次的 (293,327)。
- golden 是透明背景 + 合成器阴影的 PNG；组件本身不含窗口外阴影（与 Window 页同口径）。

## 并发现场（下一会话必读）
- HEAD 仍是 `219d729`；工作树含 T55/T56 旧未提交改动（window.rs/lib.rs/截图/探针）+
  T57（见上）。提交前先 `git log -1` + `git status` 核对，避免覆盖。
- 本会话未 commit（沿用接力链「链上会话只写工作树、监工补提」的惯例）。
- `task verify` 仍可能假超时（600s 上限），直接手动跑 verify 命令串再 `task done`。

## 下一步精确动作（M10）
1. 读 `.relay/PLAN.md` M10 与账本中下一个可执行任务（`relay.js status` / `next_task`），
   当前 M9 已 9/9，M10 = Icons/SizeMode/LCDNumber + 全量回归 + 深色 + README/known-issues。
2. 按 T56/T57 SOP：探针取真值 → 实现 → 1x/探针 diff → 四件套验收（cargo test、oracle 亮暗、
   TSV、click_tour）→ `task done`。
3. M10 全部完成后：oracle.sh --all 16/16、README/known-issues 更新、PLAN 勾选 M10；
   若计划全部完成再写 `<!-- RELAY:EXIT -->` 并把 state.json 置 done。

## 风险与阻塞
- GUI 独占：oracle/click_tour/实机点击不要并行；截屏前 `pkill -x gallery` + 指针移开。
- 文本光栅化差异（swash vs Qt）无法逐像素消除（项目 Out of scope）；验收以结构对齐/
  亮度通道/meanΔ 量化。
- 图标素材差异（本机 bloom 新版 vs golden 旧版：home/视图图标/文件夹大图标）只能手绘近似
  或接受差异，已在 known-issues 记录。

## 上下文指针
- T57 真值/对比：`/tmp/t57/run2/`（gbody/obody4/light4/dark3/zoom-*）、golden
  `.reference/dtkwidget/examples/collections/images/example/DFileDialog_1.png|_2.png`；
  1x 截屏命令 `gallery --page FileDialog --scale 1.3888889 --screenshot …`。
- 探针与工具链：`tools/probe/{t57_filedialog.cpp,probe_lib.h,build.sh}`、`tools/oracle.sh`、
  `tools/click_tour.sh`。
- 回归证据：`tools/regression-shots/{,dark/}FileDialog.png`、`tools/regression-pages.tsv`
  FileDialog 行、`tools/regression-known-issues.md` T57 小节、PLAN「DFileDialog 规格」。
