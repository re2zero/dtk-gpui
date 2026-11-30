# HANDOFF-038（会话 #34 / runner-lane1-round8 → 下一会话）
日期：2026-11-29  基线：git main @ `f51f07e`（T48 与 T45 已在 `bc2cc17`/`7b5aa08` 提交）
本会话提交：T47 代码/探针/回归图 + 本交接（见 `git log`）

## 一句话状态
**T47（ImageViewer）done，M8 六页全部完成**（ListView/ScrollBar/Tree/TabBar/ImageViewer/
RubberBand）。**下一可用任务：T49（ToolTip，账本 todo 未认领）**，其后 T49→T61 顺序接力。
T47 走的是**手动验收**：`relay.js task verify` 有插件 bug（见下），四件套已逐条本地跑过。

## 本会话完成（T47）
- **探针** `tools/probe/t47_imageviewer.cpp`：collections imageviewerexample 1:1 布局
  （main margins 8/spacing 20、按钮 QVBoxLayout margins 0 spacing 0、viewer 550×350
  `setImage(DArrowRectangle.png)`+`fitToWidget()`）；输出按钮 geometry/sizeHint、viewer/
  viewport/sceneRect/viewportTransform、pixmap item `transformationMode`；grab：
  `view-fit` / `view-wheel240`（单事件 240）/ `view-wheel120x2`（两事件 120，**与实机
  xdotool 两次滚轮等价**）/ `view-normal` / `view-rot90` / `view-rot180`；内置
  「定点最近邻」期望图对比（`grab vs 定点最近邻(真值)` = mean 0.10、>12 0 px）。
- **实机取证** `tools/probe/t47_live.sh`：gallery 交互态（xdotool 滚轮/按钮/拖拽 + scrot
  视口 550×350）：`live-wheel240`（锚点 (400,120)）与 `view-wheel120x2` **逐像素 0 差**；
  `live-rot90/rot180` vs 探针 grab mean 0.867/1.505（旋转采样相位）；`live-reset`
  回 fit **0 差**；`live-crop-drag/applied` 证明裁剪流程（保缩放）无崩溃。
- **真值（PLAN「T47 决策」全文）**：
  ① **Qt 采样是最近邻**（不是平滑）：`DGraphicsPixmapItem` 在 `m11<1` 时
  `QPixmap::transformed(ts, FastTransformation)` 预缩放整图（fit 550×318）再整数平移
  处 1:1 绘制；上采样/旋转走 painter 最近邻。
  ② 采样下标照 raster `fetchTransformed` 定点：`fdx=int(inv*65536)`、
  `fx0=int(inv*0.5*65536)`、`px=(fx0+x*fdx)>>16`（朝零截断；12870/12870 样本命中）。
  ③ 显示原点整数吸附：居中分支 `floor(view/2(整数除) − img/2)`、滚动分支 `qRound`。
  ④ C++ 怪癖：fit 等缩放早退不复位平移；autoFit 判定用原图（裁剪后仍原图）；
  endCrop 保持缩放；resetCrop 保留旋转。
  ⑤ 滚轮：gpui X11 一格 = `Lines(3)`，旧 120°/行 → 3 倍过冲；改 1 行=40°（一格 120° →
  1.2^0.5），锚点取整 + 基于吸附矩形换算。
  ⑥ 按钮列 108×36 净距 16、文案照 collections（第 4 个也叫「顺时针旋转」实连逆时针）、
  初始 fitToWidget。
- **实现**：`widgets/src/imageviewer.rs`（`resize_nearest` 定点最近邻 + 旋转/尺寸缓存、
  `snap_origin`、`zoom_pan_from_rect`、`lines_to_angle`、状态流怪癖、render 每帧
  `set_viewport_dpr` + `ensure_scaled_image`）；`gallery/src/main.rs`（按钮列；
  初始 fitToWidget）；`tools/regression-pages.tsv`（T47 注记）。
- **验收证据**：`cargo test --workspace` **322 绿**（16+19+20+267；新增 5 单测）；
  `oracle.sh --gallery --pages ImageViewer`（亮/暗）重截；TSV pass；
  `click_tour.sh --page ImageViewer` ok；fit 亮/暗视口区域 vs golden **mean 0.000**；
  证据 `/tmp/probe/out47/`（探针 亮/暗 + live 目录）。HiDPI `--scale 2`  sanity 通过
  （图像按设备像素 1:1）。

## 重要发现：relay 验收超时是插件 bug
`session-relay 0.11.0` 的 `scripts/relay_core/plan.js`：`MAX_VERIFY_TIMEOUT = 600`
（语义秒）被直接传给 Node `spawnSync({timeout})`（毫秒）→ **所有 shell 验收命令
在 600ms 被杀**，报「验收超时（>600s）」（`relay_task_verify` 与 `relay.js task verify`
两条路径都复现；T47 账本里 attempts=4 的 timeout 即此）。绕过：任务完成时用
`relay.js task done <T#>`（手动验收）+ 在 findings/交接里写四件套证据；或给插件打补丁
`timeout * 1000`。**不要**把这个 timeout 当成真超时去重跑/降级验收。

## 探针/环境教训（增量）
- 反解 Qt 采样一定要用**唯一像素匹配**（源图平滑，3×3 邻域里同色多解会骗人；
  用多行多列 12870 个唯一样本拟合公式，一次定准定点相位）。QImage::scaled 的
  Fast/Smooth 对照不足以定相位（Qt 走 raster painter 定点，不是 QImage 的函数）。
- 断言实机滚轮态时先看 gpui 后端 Lines 语义（X11 一格=3 行）；xdotool 两次 click
  是**两个事件**，Qt 单事件 240 与两事件 120 的结果**不同**（整数 centerOn 舍入：
  dy=-6 vs -11）——对照要用同事件拆分方式的 grab。
- 截图/滚动轮询下 `scrot -a` 的客户区原点用 `xdotool getwindowgeometry --shell`
  的 X/Y（本机 (71,78)），ImageViewer 视口在页面 (345,136)（按钮列改宽后）。

## 下一步精确动作（T49 ToolTip，M9 首个任务）
1. `relay.js task claim T49`（当前 todo 未认领）→ 读 PLAN「DArrowRectangle/DToolTip 规格」
   （T20 决策有完整真值：四向箭头 12×8/16×16、圆角箭头 40×24、radius 3、margin 5、
   1px rgba(0,0,0,25)、阴影 blur20 offset(0,5) α.1；DToolTip = DTipLabel 13px TextTips 60%、
   sizeHint 文本宽+FrameRadius、2s 延迟）。
2. 探针 `tools/probe/t49_tooltip.cpp`：DArrowRectangle 四向 × 圆角箭头 × 亮暗
   （active_grab 模式）；DToolTip 用 Qt::ToolTip 窗口 grab（平台圆角/阴影由合成器给，
   只能取内容区）。
3. gallery ToolTip 页逐像素（现页有 hover 2s + 常显样例）；注意阴影是分层 stroke
   近似（T20 决策），diff 以非阴影区为主口径。
4. 验收四件套 + `relay.js task done T49`（verify 命令因插件 bug 会假超时）。

## 风险与阻塞
- 会话 #31 已交接（HANDOFF-037）但账本 display 仍 active；其最后提交 `bc2cc17`
  （T48）。若再动 `gallery/src/main.rs` 先 `git log -1` + `git status` 核对。
- `.relay/work/T47/` 已被任务 cleanup 规则覆盖（`rm -rf`），本会话证据在
  `/tmp/probe/out47/`（未入库，可重跑两个探针/脚本重建）。

## 上下文指针
- T47：`widgets/src/imageviewer.rs`（文件头有完整真值注释）、`gallery/src/main.rs:build_imageviewer_page`、
  `tools/probe/{t47_imageviewer.cpp,t47_live.sh}`、`tools/regression-shots/{,dark/}ImageViewer.png`、
  PLAN「T47 决策」。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、`tools/click_tour.sh`、
  `tools/oracle.sh`。
