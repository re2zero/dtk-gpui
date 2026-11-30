以下差异均为**已知且有意**的简化（逐任务决策与证据见 `.relay/PLAN.md`「决策与死路」），
不影响控件级验收（几何、颜色、圆角、间距、状态、图标主题行为）。

### 通用（GPUI 平台边界）

- **文本光栅化**：GPUI 与 Qt 的字形、字宽、行内基线不同；按项目约定不做像素级文本一致要求。
  T35 标定：gpui（swash）无 hinting+gamma，Regular 笔画比 Qt 细一档（细字茎呈均匀中灰，
  统计上是「硬边」但观感是细弱）→ 全局映射为 Noto Sans CJK SC **Medium**（500，系统需
  `fonts-noto-cjk-extra` 的用户级安装；Bold 过冲、Normal 过细，/tmp 8x 对比定稿）。
  Qt 的 RGB subpixel 彩边仍无法复刻（swash 仅灰度 AA），属渲染器边界。
- **元素外阴影/模糊**：Qt 的窗口阴影由合成器/DXcb 绘制，gpui 元素只能自绘 → 统一用
  `BoxShadow` 或多层描边近似（窗口壳、浮动消息、菜单、对话框预览、水波投影）。
- **无 transform**：消息滑入/滑出用「宽高 0↔目标 + opacity」近似；`DTickEffect` 用 left/top 位移
  复刻两份快照滚动。
- **无 sizeHint**：Qt 依赖布局测量得到的高度必须由调用方显式给出（抽屉内容高、About 右列 193、
  License 卡固定高、FileDialog 预览缩放等）。
- **滚动容器**：gpui 的 `overflow_y_scroll` 在 auto 交叉轴高度下不产生可滚动区域，必须显式高度
  （`h(725/726)` + `min_h_0`）。T34 已把所有页根统一为「显式 725 + `min_h_0` + `overflow_y_scroll`」
  （Widget/Menu 页保留自己的 absolute 滚动层，Message 根显式 725），内容超过一屏时可达底部；
  证据 `tools/regression-shots/extra/Edit-scroll-{top,bottom}.png`（Edit 页内容 746 > 725，
  修复前最后 21px 不可达）。组件级对照不受影响。
- **渐变着色器 sRGB bug（T40）**：gpui-pre-wgpu 对 `linear_gradient` 端点在
  `prepare_background` 先 `linear_to_srgba`（HSL→RGB 结果已是 sRGB，却再编码一次），
  着色器 mix 后又 `srgba_to_linear`，净效果 = decode(mix(encode(c0),encode(c1),t))，
  中段显著偏暗（红条 0→77 中点 G=18，Qt 真值 39）；实色（Solid）管线正常。需要与 Qt
  逐像素一致的渐变必须自绘（ProgressBar 用逐列实色），仅观感用途可继续用 `linear_gradient`。
- **Python/Qt 文本测量**：按钮最小宽、菜单项宽等由 GPUI 文本测量决定，个别标签比 Qt 略宽/略窄。

- **DFrame / DHorizontalLine / DVerticalLine（T14/T42）**：按 `tools/probe/t42_layout.cpp`
  亮/暗真值重写。T42 更正两处旧结论：①直角变体（`frameRounded(false)`）**不填 Base**，
  只有 1px WindowText 70% 描边（QCommonStyle PE_Frame `qDrawPlainRect`，light 75 on
  #F8F8F8 / dark 189 on #252525），旧实现画成「Base 白卡 + FrameBorder」；②`NoFrame`
  连填充都没有（CE_ShapedFrame 整个不绘制）。圆角分支 = `drawRoundedRect(rect 内缩 0.5,
  半径 8/6)`：Base 填充 + 1px FrameBorder 描同一条路径，直边像素底衬 = 50% 填充 +
  50% 父底（light 240 / dark 59），不是「α12 直接叠父底」。残差（均 <12 阈值）：
  直边 239 vs 240（1 级，wgpu 混合取整）、角部 2–4 级（Slug vs Qt 扫描线 AA，
  >12 像素 0/36000，meanΔ 0.03 亮 / 0.01 暗）；直角变体逐像素 0 差；DH/VLine 224 vs 223、
  58 vs 59（1 级）。quirk 不复制：Qt 里 `setBackgroundRole(DPalette::NoType)` 的圆角
  DFrame 仍会填白（QPainter 缺省背景刷是白），本实现 `no_background()` 即不填。

### 图标（T5–T9）

- DCI 包内匹配按 dtkgui `ddciicon.cpp` 的权重（mode+2 / theme+1，theme 不跨亮暗回退）；
  节点 lower_bound 用**逻辑 iconSize**（T58 实测，不是 iconSize×dpr），节点内层 ratio 取
  `ceil(dpr)` 以上的首个既有层，画布 = `round((iconSize+2×maxPaddings)×pixmapScale×dpr)`；
  XDG 兜底取 bloom SVG，不做 `@2x` 变体链。缩放滤波 = Qt `SmoothTransformation` 语义
  （面积平均/双线性，T58）。
- XDG SVG 默认**不染色**：本机 DTK 6.7.47 `XdgIconLoader::followColorScheme=false`，
  `rasterize_svg` 原样渲染（T58 探针证 `DIconTheme::findQIcon` 与 `QIcon::fromTheme` 同为
  内嵌 #536076）；显式 `.color()` 才替换 `<style id="current-color-scheme">`。
- 动图 DCI 支持逐帧，但 gallery 的静态陈列页只展示首帧。

### 控件族（按任务）

- **ProgressBar（T13/T40）**：T40 起 DProgressBar/DColoredProgressBar 按 C++ chameleon 真值：
  文本 500×40 / 无文本 500×16 / 彩色 500×35，圆角 h/2，槽 ObviousBackground（禁用派生
  rgba(148,148,148,25)）；有文本填充右端直边、无文本右端圆帽；文本切换点=填充右缘，
  默认左对齐（QProgressBar AlignLeft）。**渐变不能用 gpui `linear_gradient`**（见通用
  「渐变着色器 sRGB bug」）→ canvas 逐列实色 + 圆帽 16×16 子采样覆盖率。残差：①文本栅格化
  （彩色条文本 300–400 超阈像素，gpui 亚像素彩色 fringes vs Qt 灰度 AA，属渲染器边界）；
  ②圆帽 AA 每色 30–40 px（子采样覆盖率量化 vs Qt 扫描线，多为 1–3 灰度级过阈）；
  ③阈值色渐变尾色 = adjustColor(L+30)，与 Qt 一致，无需特判。
- **DSpinner / DIndeterminateProgressbar（T13/T41）**：按 dtk6widget 探针
  `tools/probe/t41_spinner.cpp` 校准（菊 16/32/48、条 300×35，亮/暗）。菊的 27 圆改用
  **填充路径**（四次三次贝塞尔，k=0.5522848，与 QPainterPath::addEllipse 同构）绘制：
  gpui 的 `paint_quad` 会把 bounds 吸附到设备像素，而拖尾圆全在分数坐标上（16px 尺寸的圆
  直径仅 4.4px）→ 吸附后圆心抖动、圆变方块；路径走 Slug 解析覆盖率（子像素）。残差：
  Slug vs Qt 扫描线 AA 的边界像素差（meanΔ 0.47–0.71，>12 阈值像素 1–29/256–2304，maxΔ≤35）。
  不确定进度条：轨道 = 前景 10% + 内侧 1px 半覆盖描边（Qt 1px 笔居中、外半被裁）；滑块描边用
  「内环 + 外环各 0.4 α」复刻居中笔（`paint_quad` 无法画半像素边界，吸附后两条 1px 环等价
  探针 x=74/75 各 0.4）；**光斑本机不绘制**（DConfig `enableDtkAnimations=false`，探针五个
  spot 位置逐像素相同）；`spot(true)` 分支为动画开启路径，逐列实色（绕开渐变着色器 bug），
  无本机 oracle 可对照。条残差：圆角弧线的 quad SDF AA vs Qt 扫描线（>12 阈值 94–98 px/10500，
  集中在四角，meanΔ 0.23–0.25）。
- **DListView / DStyledItemDelegate / DBounceAnimation（T15/T43）**：按
  `tools/probe/t43_listview.cpp`（亮/暗，三背景型 × normal/hover/选中 × 首中末行）
  与同构参考图 `tools/probe/t43_gallery_ref.cpp` 逐像素校准：
  行 204×40，**背景带 30 高**（initStyleOption 把 rect 底边减 itemSpacing 10）+ 底部
  10px 行距；普通 ItemBackground（light #00000007 / dark #FFFFFF0C），hover brush 实测
  light #191919 α31（合成 #DDDDDD）/ dark #E5E5E5 α36（#404040）；选中 Highlight
  （light #1F6EE7 / dark #024CCA）恒 30 高全圆角（PE_PanelItemViewItem，与 ClipCorner
  位置无关）+ HighlightedText。ClipCorner 分段圆角（首上/中直/末下），Rounded 每行全圆角；
  Rounded 的 hover 顶边再内缩 1px（dstyle.cpp L1108），用双层 opacity 实现（gpui hover
  样式不触发重排，top/h 改了不生效）。文本 t9 = 12pt/16px、行高 24、x = margins.left+9、
  墨迹 y=8；NoBackground 的 margins 为 0。残差：文字光栅化（非文字区 maxΔ11、>12 像素 0；
  文字区为 swash 灰度 AA vs Qt subpixel 的既定边界）。已知简化：ClipCorner 在构造后从
  Rounded 切换时 Qt 仍保留 spacing 10（CHANGELOG「prevent itemSpacing override」已回退的
  quirk），本实现统一 10；160 高视口静态图不画滚动条（DTK slim scrollbar 仅滚动/悬停出现，
  归 T44）；DBounceAnimation 不随 DListView 自动安装，本库 ListView 主动启用，已按源码补
  100ms 起播延迟与 deltaSum/16 的 int 截断。
- **Slider（T12/T28/T39）**：T39 起 Slider 页用自绘 `widgets::Slider`（不再用 gpui-kit Slider）：
  虚线槽 2on/1off、柄 20×24（垂直 24×20）、尖角刻度柄、左右 16px 图标。Qt 真值（探针 t39）：
  水平槽行 14..17、垂直槽列 13..16（Qt 垂直少 1px 取整）、刻度 x=floor(14+k(W-28)/(n-1))、
  图标圆 #455A64 r7 + 白 8×2/2×8。**交互是简化版**：Qt 点击槽 = PageStep 跳变，本实现为
  按下/拖拽绝对定位（click_tour 已覆盖拖拽无 panic）。ScrollBar 条带固定 16
  （collections/探针实测）；T59 另测得 QStyle `PM_ScrollBarExtent` 为 20/16——那是
  未显式设定时的默认 sizeHint 指标，本库/页面均显式 16，未按模式切换。
- **DCheckBox 勾选图标（T39）**：Qt 非动画路径 `QIcon::fromTheme("checked")` 是 20×20 的 DCI
  栅格图标，按 18×18 SmoothPixmapTransform 平滑缩放绘制 → 盒体约 17×17、四边有 1–2px 柔边、
  对勾尾部越出盒顶。我们用矢量 path 近似（17×17 半径 5 + 1.6px 白/黑勾）：结构/位置一致，
  软边差异使勾选区 meanΔ≈18（其余选择器 3–7）。不嵌入主题 PNG（许可 + widgets 无资源依赖）。
- **DSwitchButton 柄宽 25 vs 30（T39）**：PM 度量是 30×24，但静态绘制路径
  `PE_SwitchButtonHandle` 用轨道宽/2 = **25×24**（本机 HasAnimations=0）；30 宽只出现在
  DCI 动画路径，本地不触发。task 文案的「30×24」按静态真值落在 25×24。
- **选择器禁用态 alpha（T39）**：Qt 的 Disabled 组 WindowText 在未选复选/单选描边上实测的
  合成结果（复选双描边 60、单选圆环 α120、dark 42）与 `blend(color,window)` 的常规派生不同
  （alpha 累积），按探针像素回填常量，见 `checkbox_border_color()` 注释。
- **DFloatingButton（T28）**：按 dtk6 探针取 42/54 外框（内容 36/48）；早期实现 36/24 偏小，已修正。
  T37 重校：阴影色 α 0.2（Qt drawShadow 为 3r×3r 小底 blur 后九宫格拉伸，全 α blur 会强 ~5 倍；
  widget_diff 31%→2.3%）。
- **按钮 bevel 描边（T37→T5 已闭合）**：Qt qDrawShadePanel 1px 顶/底 shade 已复刻——
  gpui inset box-shadow（blur 1 + spread 1 + offset ±0.5px，α light 0.05/0.055、dark 0.13/0.10，
  实测定标 light 顶 218/底 216 vs 真值 219/216、dark 顶 90 逐位/底 Δ4）。
- **DButtonBox（T37）**：真身 = 整盒一次 CE_PushButtonBevel（连续底色）+ 段内 rounded(radius)
  叠层；段宽 35/34/35（iconSize 12+4+2×10 − 框边距 1/2）、文本段 51/50/51（近似 50）。
  图标段与 DIconButton 不同：**BoxButton 图标 12，IconButton 图标 16**。
- **DIconButton panel（T37）**：CircleButton 分支圆 = adjusted(3,3,-3,-3) 的 30×30（此前画满
  36），图标 16 居中于 36 不随圆内缩。
- **HSL 整数管线（T37）**：`get_hsl` 色相 = `floor(deg + 0.005)`（Qt qRound(deg×100)/100 整除），
  非 `round(deg/360×359)`（>181° 会偏 1°）；无彩色 H = −1。`adjustColor` 全链与 Qt 真身
  逐位一致（t37_hsl 探针：accent+10L = (53,125,233)）。
- **输入面板（T38→T5 已闭合）**：Qt 未聚焦 LineEdit = Button 填充无边框（gpui-kit 内核 bg 走
  theme.background=Window，用静态 `.bg()` refine 覆盖）；聚焦描边 = 2px
  adjustColor(Highlight,−10L)。T5：gpui-component ring 为外扩 3px/宽 3px/α0.5 halo（常量
  私有不可调），ring 色提为 α0.9 近似 2px 实边观感；自绘编辑族（edits.rs）保持真 2px 实边。侧钮（眼钮/文件钮）外置兄弟元素 + 10px 透明缝（Qt 结构 = 填充 270+缝 10+钮 40，
  suffix 机制做不出缝）；suggest 渐变 + 圆角 8。
- **DSpinBox（T2 已消解）**：旧实现用 gpui-kit NumberInput（左减右加、无自定义数值读写），
  T2 起自绘：编辑区 + 右侧两个独立圆角方钮（普通 38×38 / 紧凑 32×32，间隙 13/10），
  caret 折线与步进读写按 t63 真值。残余仅 caret 抗锯齿相位（>12 阈值 70 px/11400，
  见文末 T2 节）。
- **DSearchEdit（T4 已消解）**：旧实现图标常驻 x=10、空闲不居中、图标 16。T4 起按 t65：
  空闲组（20 图标 + 6 间距 + 文本 advance + 12 尾距）整体居中（视觉左偏 6）；聚焦
  200ms OutCubic 滑到 x=10，末段交叉淡入 action 图标 x=3 / 文本左缘 30；清除钮按
  内置 `button_edit-clear` 30px SVG 缩放 20px 绘制（点击 = 清文本 + 退出编辑态）。
  残余：聚焦 ring 宽度差（T5 在册）+ 占位 CJK 字形 bearing/字宽 1–2px（文本光栅化边界）。
- **DTextEdit（T38）**：未聚焦底 = Button（非 Base 白），高度显式 96；auto-grow 内核承担。
- **About/License（T26）**：固定尺寸顶窗，不随尺寸模式缩放；About 的致谢链接用「前/链接/后」三段
  inline flex 近似富文本锚点（不支持文本内换行排版）；License 列表文本不省略（Qt 会 elide）。
- **FileDialog（T27）**：dtkwidget 的 DFileDialog 是 QFileDialog 薄封装，视觉按 collections
  `DFileDialog_1/_2.png` 复刻；「最近访问」无历史后端 → 映射 HOME；过滤器下拉无 popup（点击轮换）；
  列表/详情视图为补充实现（collections 截图只有图标视图）；橡皮筋框选不做。
- **Window（T25）**：标题栏拖拽移动窗口不做（gpui 元素内模拟无意义）；菜单子菜单只画箭头不展开；
  侧边栏模糊底用 Button 色平替；窗口阴影用 BoxShadow 近似。
- **RubberBand（T31/T48）**：collections 的 Qt 示例页带 292 宽描述栏 + DFrame（2064 窗口可容纳
  550 图），gallery 内容区仅 799 宽 → 沿用 gallery 统一的「标题 + 说明」页头，静态图与交互等价；
  T48 探针实证描边 = 几何矩形 1px 主轮廓（Highlight α0.28：light=本机 accent `#1F6EE7`、
  dark=调色板 `#024CCA`）+ 内缩 1px 同色 α0.10 余晖轮廓，gpui 以双嵌套路径 +0.5px 对齐复刻，
  实机拖拽亮/暗逐像素 Δ≤1（主线 AA 舍入 ±1/255）；w=1 重合边单绘、无内线；
  静态图里的淡蓝框是 PNG 内容，不是控件。
- **Widget（T56/T32 修正）**：DCalendarWidget 是 `QCalendarWidget` 的 typedef
  （`dwidgetstype.h`，dtkwidget 无实现）。T56 用 `tools/probe/t56_widget.cpp`（Qt6.8 +
  chameleon 运行时）取真值：把日历固定成 golden 的 **392×337** 后与 golden 13-Widget
  **0 像素差**。据此推翻 T32 的四处结论：控件宽 **392**（7×56，不是 391/55.86——那是按字心
  测量列距的误差）；月/年按钮 **18px Normal**（DFontSizeManager T5，不是 16px Bold）；
  周末色 = 运行时 accent `palette().highlight()`（light #1F6EE7 / dark #024CCA，非 Qt::red），
  非本月 = **Disabled Text**（alpha 71，不是 PlaceholderText）；年按钮点击 = **原位
  QSpinBox**（108×40，行编辑 81 + 27 按钮列，2px ring #1662D4/#0246B4，选中块 36×24 @(13,8)），
  不是弹层。其余真值：导航 58（margins 9、prev/next 36×40 autoRaise、hover=Button∓10L 内缩
  1px、press=#A3ABC3/#30385F + accent 字）、周标题 40（周末 accent、底部 2px
  FrameBorder×0.05 内缩 9）、5×40+末行 39 日期行、选中/今日圆 = 行高−2（38/37）@cell+(9,1)、
  日期 16px、月菜单 QMenu 162×400 锚在按钮 bottomLeft+1。逐像素对探针：日历亮 meanΔ0.78 /
  暗 0.77（gt12≈4k，几乎全是 16/18px 文本的 subpixel-AA 差异；亮度通道与 oracle 重截
  逐像素 0 差）、hover 1.27 / press 0.73、年编辑框 3.45（含角部 2 级 AA 与文本光栅化）。
  已知简化：年编辑时点击页面空白不提交（无 QMenu 式鼠标抓取；Enter/Esc/点其它控件会提交）；
  月菜单面板用 TitlebarMenu 的不透明 Window 色近似 Qt 的 window α0.3 + 背景模糊（亮 3 级/
  暗 1 级差，T54 起既有）；Qt 侧另有 DTableWidget/DMPRISControl 两个示例 golden 首屏不可见，
  仍属范围外。
- **LCDNumber（T33/T60）**：DLCDNumber 是 `QLCDNumber` 的 typedef；七段按 Qt
  `QLCDNumberPrivate::drawSegment` 的 **Filled 样式**复刻（前景填充多边形 + `QPalette::Light`
  `#E6E6E6` / `QPalette::Dark` `#E3E3E3` 1px 浮雕，painter 整体 +0.5px 对齐像素中心；golden
  实测字内是实心前景而非「空心段」）。尺寸/段厚/步进照 Qt 整数公式（82×64、2 位 → segLen 26、
  段厚 5、步进 31、偏移 (12,6)）。**T60 斜边 AA**：Qt 的 1px 浮雕线是 **cosmetic 笔**
  （`QPen` 默认 width 0 → `fast_pen`），走 `QCosmeticStroker::drawLineAA`——DDA 每列把
  恰好 1.0 覆盖率分摊到相邻两像素（45° 斜边 = 0.5/0.5），不是几何 1px 面积。gpui 的
  `paint_path`（Slug 面积覆盖）给出 0.35/0.7/0.35 的三像素带 → 斜边 33 个 >40 差值
  （golden meanΔ1.7）。T60 改为 **CPU 光栅位图**（`gallery/src/lcd_raster.rs`：填充 = 逐像素
  多边形裁剪面积；浮雕 = 逐边 `drawLine`，`drawLineAA` 16.16 定点 DDA + SquareCap + 1/256
  覆盖率移植；`img()` 1:1 贴图并按参数缓存）：82×64 对 Qt 探针/golden **亮 meanΔ0.015/max2、
  暗 0.009/max1，>4 = 0、>40 = 0**（探针 `tools/probe/t60_lcdnumber.cpp` 三形态 Filled/Flat/
  Outline + `t60_lines.cpp` 单线标定逐像素 0 差）。Qt 示例的 DFrame 固定高 630，QVBoxLayout
  把多出的 72px 分给单元格（golden 实测 LCD→图间距 53 而非代码里的 spacing 30）；gallery
  按示例代码的 spacing 30 排布，页面级垂直偏移与 Qt 的 frame 余量不同。未实现：小数点/冒号
  （Qt 段 7/8/9）与 smallDecimalPoint 布局（示例未使用）。
- **Menu（T30/T54）**：collections 的四张菜单卡与 DMenu.png 是 Qt 官方静态资源（原图拷入
  `gallery/assets/`，按 menuexample.cpp 固定尺寸 IgnoreAspectRatio 拉伸）。T54 标定出 Qt
  `QLabel::setScaledContents` / `QPixmap::scaled(Smooth)` 的重采样核 = **Hamming 窗 sinc**
  （`sinc(x)·(0.54+0.46cos πx)`，support=缩放比、逐轴归一化），源图先按页面底色合成再重采样；
  四卡亮/暗与 Qt grab 逐像素差 mean 0.38–3.14 / max≤19 / 超阈(12) 0–31 px（≤0.04%），
  DMenu.png 550×373 同口径 max 17。右键菜单用 `TitlebarMenu` 复刻 DTK QMenu（T54 重标定：
  radius 12、1px 8% 边框、项高 32 / 高亮内缩 6 圆角 6、分隔线 2px light 黑10% / dark 白5%、
  文本 x=32 y=item+3、面板宽 max(162, 文本+60[子菜单+12])、子菜单箭头墨迹 4×9）；hover 高亮
  #1F6EE7/#024CCA 与 Qt grab 逐像素同值。**平台边界**：Qt 的 8% 边框其实是 DXcb 平台阴影内缘
  （在窗口内容外 1px），gpui 元素内用 1px 内描边近似（位置差 ~1px）；面板底色 Qt 是 window
  α0.3 叠窗口模糊底，元素内用不透明 Window 色（均匀页面底色上同值）。子菜单不展开（只画
  箭头，同 T25）；弹出菜单是页内 absolute 面板而非独立 top-level 窗口，越界时回拉进内容区
  （Qt 是屏幕内收）；静态截图只覆盖首屏（DMenu.png 需滚动；交互证据
  extra/Menu-{hover,popup}.png）。
- **DTickEffect（T23）**：`playing(false)` 回到初始相位（Qt pause 保留当前相位）。
- **DCrumbEdit（T24）**：双击标签并入编辑缓冲的位置做了简化（Qt 插回原位置）；12 组渐变用确定性
  轮转替代 Qt 随机。
- **DWaterProgress（T23）**：水波用编译期采样的折线常量表 + 下半椭圆闭包，等价 Qt 圆形遮罩；
  投影用 gpui `BoxShadow` blur 4 校准（Qt blurRadius 12）。
- **DFileDialog/About 预览缩放**：gallery 内按 0.72/0.75/0.8 缩放展示，native 尺寸由组件 API
  直接支持（元素本身不能被父级缩放）。
- **TabBar（T46）**：真值 `t46_tabbar.cpp`（活动窗口 grab：DTabBar 4 标签 + closable/
  movable/addButton，亮/暗 × 选中 0/2/hover，bar 767×40 @(16,16)）。**字号 = 16px**
  （应用默认 12pt，QFontInfo 实测；T18 按 DTK T6=14px 实现是错的，标签整体窄 6px）→
  标签宽 108/100/220/132 与 Qt 逐值一致。文本区 = 绘制矩形内 [8(+图标 14+4), 宽−7)
  （DTabBar::paintEvent 强制 `rightButtonSize = QSize()`，关闭钮不占文本区；右端 −7
  复刻 drawItemText 的 +1px 位移）；图标盒 14 @ paint-local (7,9)（label 矩形整型中心
  −7，比绘制矩形居中高 1px），图标用自身配色（Qt 直接 drawPixmap，不 SourceIn）。
  **关闭钮仅当前标签显示**（`updateCloseButtonVisible` 只 setVisible(i==current)，
  hover 不算——T18 的「选中/hover」有误）。选中标签文字右端按 chameleon 公式渐变淡出
  （stop=(tr.right−22−text_x−5)/tw，先到 α100 再透明；gpui 双停靠渐变拆两段、用
  Highlight 底色覆层等效）。添加钮 = 36×36 @ (tabs_end+10, 2)、圆角 8 的
  Light→Dark 渐变 + 1px FrameBorder（hover/press 不变色）、加号 12×12 约 1.3px 笔
  α.6。flash 填**命中矩形**（tab.rect 36 高、方角，不是绘制矩形）。
  **残差**：① 文本栅格化（gallery 全局 T35 MEDIUM 字重 + swash vs Qt hinting）；
  ② 关闭钮圆为 div（paint_quad 设备像素吸附，比 Qt 的 AA 圆偏 0.5px）、X 为矢量近似
  （5×5 vs DCI 光栅：最深 #536076 vs 合成 (123,133,150)、位置 ±1px）；③ 标签图标
  资源不同（gallery `DtkIcon::from_theme` 走 DCI vs 探针 `QIcon::fromTheme` 的 hicolor
  图标）。逐格对齐 diff（bar 裁剪 767×40）：背景 0、添加钮 mean 0.6（亮）/0.7（暗），
  其余差异集中在文字（CJK 区 mean 17–21、Latin 5）与图标内容。
- **ScrollBar（T44/T3）**：`widgets::ScrollBar`/`ScrollArea` 按 **QScrollBar + DStyle/chameleon**
  真值重写（旧 dtkdeclarative QML 版 padding2/把手4/hover12 已弃用）。残差仅手柄圆端 AA：
  16×220 条带逐状态 diff 亮 0.34–0.54%、暗 0.23–0.34%（maxΔ≤22，超阈像素集中在圆端
  2–3 行，gpui 路径抗锯齿 vs Qt 扫描线圆帽）。**横向条（T3/t64）**：本机 Qt6 插件
  6.7.47 的 `SC_ScrollBarSlider` 几何正确（320 宽条 range 880/page 320 → subrect
  85×16，位置 0/118/235），但 `CE_ScrollBarSlider` 绘制误用竖直线程——实测只画
  中点到右缘的半长、cross 轴 12px（50% 占比 220×16 → ink x=[53..107] y=[1..14]）。
  无可靠运行时 golden，实现按 6.7.52 源码横向分支镜像（贴底 2px、厚度=条带高/2、
  沿轴两端内缩 2、圆角=厚/2）；ScrollBar 页新增 220×16 横向三态陈列，已被 oracle
  亮暗截图覆盖。几何闭包与竖向共用，`horizontal_handle_rect_mirrors_cross_axis`
  锁死 50%/20%/中点/满槽直值。
  transient 渐隐按源码 450ms+1500ms 线性还原（本机 `enableDtkAnimations=false` 不影响
  该样式动画，由 `DScrollbarStyleAnimation` 直接驱动）。

### 页面层（gallery）

- gallery 窗口固定 1000×760；Qt collections golden 为 2064×828@1x。对照按控件逐项进行，
  不做整页像素 diff（窗口宽高与页面组合不同）。
- 补充页（Icons/Tree/TabBar/Message/Drawer/Effects/Edits/FileDialog/SizeMode）没有 Qt collections
  对应页，按 `.relay/PLAN.md`「关键规格速查」+ 任务内 oracle 实测核对。
- 尺寸模式紧凑态不是 golden 基准（golden 均为普通模式）；紧凑/深色覆盖见
  `tools/regression-shots/dark/` 与 T28 的 `/tmp/t28/*.png` 历史证据。

### T45（Tree 页，2026-11-29）

- 树分支箭头（›/⌄）与表头排序箭头（⌃/⌄）为 1px 折线：gpui 路径 AA/斜接 vs Qt 线条 AA，
  逐支残差 20–30px（tol12）；文字区沿用 swash vs Qt subpixel 既定边界。
  （收尾实测几何：分支 › 路径半幅 2×3 → 墨迹 5×8、⌄ 4×2 → 墨迹 10×6；表头箭头盒
  12×12 右距 8，盒内折线半幅 5×3。）
- **Qt 绘制 quirk（不复刻）**：`QTreeView` 选中当前项后，**紧随其后的那一行**的展开
  箭头不绘制（实测：选中「安吉」→「工作」的 ⌄ 消失；选中「群」→「好友」的 ⌄ 消失；
  清选择/清 current/强重绘/深色均复现，与 focus 无关）。本实现保持正确渲染
  （被选中行不影响邻行指示器），参考图该 12px 差异按 quirk 排除。
- GroupBox 内按钮残差 177/747px（亮/暗）：T37 按钮为「绘制矩形内缩 1px」无描边行，
  Qt DPushButton 直绘带 1px 上下边框行——属 T37 按钮族既定边界，非 GroupBox 问题。
- gallery 表头双指示器陈列（Up+Down 同时）在 Qt QHeaderView 模型中不可表达
  （单一指示器），参考图用 `--sort2` 分段对照；页面交互语义保留。
- 收尾逐区实测（亮/暗，tol12）：树 280×322 **行带空白 0 px、右侧空白 0 px**、
  分支列 101/96 px、文本区 5.7%/7.6%；表头分段（sec0/1/3 用 SortUp 参考、sec2 用
  `--sort2`）meanΔ 0.65–2.15 全为文本；GroupBox/BGV/BGH 残差仅文本 + 按钮边界。
- **GroupBox 自然高 = 116**（Qt sizeHint 直读：contents 25 + 按钮 80 + 底距 10 = 115，
  末尾多 1 行；frame y=12 h=104）——页面行 2/3 的纵向位置依赖它；实现有标题时底距 +1。
  该 1px 未补时整棵树下移/上移 1px（曾误把探针镜像坐标改成 +1 掩盖，最终以 Qt
  `sizeHint` 为准修正组件）。

### T55（Window 页，2026-11-30）

- **探针深色 frameBorder 伪影（重要）**：`t55_window.cpp --dark` 里 `DPaletteHelper::palette()`
  缓存了浅色调色板，DTitlebar 背景用 Qt 深色 Base（40）但 ExampTitlebar 的 1px 边框仍按浅色
  黑 5% 画 → `bar1.png` 顶行 38。**真实 collections 切深色后实测顶行为 61**（白 10% over
  #282828；判别式 `40+0.098×215=61`），与 dtkgui 静态表 dark FrameBorder 白 α25/255 一致。
  深色四杆对照请用实机 collections 深色截图（本次证据 `/tmp/golden-window-dark.png`），
  不要用探针深色 bar*.png 的边框行。
- **探针 demo 侧边栏体 229 不是 DTK 真值**：`t55_window.cpp` 自建了 `side` QWidget 并把
  Window 角色设为 229；DTK 的 `DMainWindow::setSidebarWidget` 背景是 `DBlurEffectWidget`
  （BehindWindowBlend + AutoColor + maskAlpha 229），无模糊合成器时 `getMaskColor` 直接回退
  纯色 **#D2D2D2 / #202020**（`dblureffectwidget.cpp`），与标题栏条带同源。gallery 侧栏体
  与标题栏条带都按 D2 渲染。
- **bar2 残差构成**（vs 真值 meanΔ 8.7，亮/暗一致）：①背景 scrim（`background.png` 是纯黑
  α≤0.30 的叠层）合成在 gallery 页面 #F8F8F8 上，collections 页底是 #FFFFFF → 整条 ~7 级
  均匀偏移（非控件误差）；②movie-logo.svg 由 resvg 栅格化，Qt 由 QSvgRenderer → 图标环 AA
  残差；③字幕 1px 墨迹列级差（swash vs Qt hinting）。字幕本身必须 **Regular 16px**
  （应用默认字重，不是标题的 Medium）且左区 325=530−200−5 处截断——按 Medium 画会累计 +18px
  并与菜单钮重叠（曾实测）。
- **标题栏阴影渐变 ±1 dither**：DShadowLine 20 行渐变的黑 α 从 .03/.10 线性到 0；gpui
  `linear_gradient` 为防 banding 做抖动，逐行在两条相邻整数间交替（亮 239/242 → 248、
  暗 33/34 → 37），与 Qt 的单调量化差 ±1，属渲染器边界。
- **暗色 hover/press 实机截图未重拍**：桌面前台窗口（ZCode）抢占输入焦点后，`xdotool`
  的移动/按下不再送达 gallery（`on_hover` 不触发）；亮态 hover/press 已逐像素 0 差，
  暗态颜色由同一公式（10% 白叠层 → #3D3D3D、字形 white70% over 叠层 → #C4C4C4、press
  #024CCA）与 `window_button_background` 单测覆盖。
- **窗口壳阴影**是 `BoxShadow` 近似 KWin 合成器阴影（radius 20 / offset (0,4) /
  active .6、inactive .35），未做逐像素：真实阴影形状随窗口栈/壁纸变化；24px 透明边距内
  已按探针 alpha 反演剖面拟合。标题栏圆角 18（独立 ExampTitlebar 字面量）与顶窗壳 12
  （`windowRadius()` 运行时值）不是同一个量，勿混用。

### T57（FileDialog 页，2026-11-30）

- **DDE 实机对话框不可作真值**：本机 dde-file-manager 6.6.6 的 DBus 文件对话框是新版 UI
  （960×540、标签页/快捷访问），与 collections golden 的旧版 1074×658 完全不同 →
  T57 仍以 `DFileDialog_1/_2.png` 为唯一真值（探针 `tools/probe/t57_filedialog.cpp` 只能
  打开实机对话框，看不到旧版 UI）。
- **图标美术差异（已知近似）**：本机 bloom 主题的 `user-home` 已改版（白色房子），golden 的
  home 钮是旧版插画（蓝色文件夹 + 白色相纸条 + 白奖章）→ 工具条 home 改为手绘近似
  （渐变底 + canvas 白条/奖章）；侧栏 11 个线性图标按 golden 重绘（胶片/双音符/下载横线+V/
  实心房子…）。卡片里的 128px 文件夹图标仍取主题 SVG，golden 用的是旧版文件夹插画 →
  内容区 diff 主要是数据/素材差异，不是几何差异。
- **字体栅格化**：16px CJK 文本墨迹高度比 golden 多 1–2px（swash 无 hinting vs Qt 下采样），
  但 bbox 左缘已对齐（标签墨迹 x14、名称框文字 x98、标题 x498）；标题宽度比 golden 窄 3px。
- **侧栏行距 42.25**：由胶囊 104..146.5 与分隔线 442 实测（非整数 42）；0.72 预览下
  `fd_px` 取整会把行高压回 42 → item 高度用裸 `px` 保留小数，配合 2px 组间分隔槽。
- 页脚计数行底色 golden ≈ #FDFDFD、其余 #FCFCFC；实现整块 #FCFCFC（差 1 级，肉眼不可辨）。
- golden 是透明背景 + 合成器窗口阴影的截图；组件本身不含窗口外阴影（与 Window 页同口径）。
- `tools/oracle.sh` 的 gallery 截图超时从 25s 提到 90s：深色 FileDialog 首次栅格化 29 个
  128px 文件夹 SVG 实测 ~29s，25s 会误判失败。

### T58（Icons 页，2026-11-30）

- **DCI 缩放滤波 = 面积平均（Imlib2 盒式），不是 Lanczos/Hamming**：Qt 6.8
  `QImage::scaled(SmoothTransformation)` 把 288px DCI 层缩到 32px 的实测等价物是**面积平均**
  （合成后 meanΔ 0.39；同图 Lanczos 3.57 / Hamming 1.29 / 双线性 2.56）。`resize_rgba`
  改为两遍可分离面积平均（缩小）/双线性（放大）、预乘 alpha 累加。gallery 12 个 DCI 图标
  32px vs `DDciIcon::pixmap` 截图 meanΔ **0.33（亮）/0.28（暗）**（旧实现 ~4.3）；
  2x（64px）0.27。探针 `tools/probe/t58_icons.cpp` + dump `icons/examples/t58_dump.rs`。
- **DDciIconEngine 默认调色板**：Qt 渲染 DCI 总是传 `dciPalettle()`——Foreground=windowText、
  Background=window、Highlight=highlight、HighlightForeground=highlightedText。符号图标
  （network-*/keyboard-symbolic）的图层是 role-0 **白色蒙版**，不传 palette 会「白底白图」。
  `DtkIcon` 现默认派生该调色板（显式 `.palette()` 优先）；符号行 8 图标 24px vs Qt
  meanΔ 0.12（亮）/0.10（暗）。
- **XDG SVG 不染色（本机真值）**：DTK 6.7.47 的 `XdgIconLoader::followColorScheme=false`
  （探针：`DIconTheme::findQIcon("search")` 与 `QIcon::fromTheme` 输出相同，亮/暗都是内嵌
  #536076；golden `DFileDialog` 工具条图标墨迹同样是 #536076）。`rasterize_svg` 默认原样
  渲染；只有显式 `.color()` 才按 DTK 的机制**替换** `<style id="current-color-scheme">`
  内容（#RRGGBBAA，仅 Text/NeutralText/Highlight）——旧实现用 usvg `style_sheet` 追加，
  会被 SVG 内嵌 `<style>` 覆盖而完全无效。SVG 行 14 图标 24px vs `QIcon(file)` meanΔ
  ≤0.8（亮）/≤0.44（暗）。
- **DCI 匹配用逻辑尺寸**：`DDciIcon::pixmap(dpr, iconSize)` 的节点 lower_bound 用**逻辑**
  iconSize（不是 iconSize×dpr）；本页节点均为 96/24，dpr=1 下单无差别，但 HiDPI 多尺寸
  DCI 会选错节点。新增 `IconSet::try_match_node` 返回节点 iconSize，画布按
  `round((iconSize + 2×maxPaddings) × pixmapScale × dpr)`。
- **页面变更**：新增「DCI 符号图标（palette Foreground 自动绑 windowText）」行；XDG SVG
  改为 **14 个固定名单**（旧实现 read_dir 扫描顺序不稳定，回归截图会漂移）；palette 演示
  扩到 4 角色——每个角色的颜色必须放进 `DciIconPalette` 对应槽位，否则 `color_for` 取不到
  色、白色蒙版在浅底上不可见。合成 4 角色 DCI（roles.dci）Qt vs Rust **逐像素 0 差**。
- 证据：`/tmp/t58/{q58b-light,q58b-dark,out58d,rust58b,icons5-*.png}`（未入库，重跑探针/
  dump/截图可重建）；oracle 亮暗重截 `tools/regression-shots/{,dark/}Icons.png`。

### T59（SizeMode 页，2026-11-30）

- **`PM_ButtonMinimizedSize` 24/36 是“最小高”，不是控件实际高度**（推翻 T28 的
  “按钮/输入框高”表述）：探针实测 QPushButton 高 **36/28**（`max(最小高, 行高24+4)`，
  横向 padding 14/12）、QLineEdit/DLineEdit **36/30**（行高+6）、DIconButton **36/28**
  （icon 16 + 12）、DSpinBox **40/34**（行编辑+4）、QProgressBar 有文字 **40/36** /
  无文字 **16/12**、DSlider 行高 **32/28**（`PM_SliderControlThickness + 8`）。
  gallery 旧实现把 PM 值直接当高度 → 紧凑模式按钮/输入/图标钮全是 24、进度条不变 40，
  本任务已按探针修正（正规模式值与旧基线完全一致，其余页截图不受影响）。
- **发行版 Qt 补丁也改 `QCommonStyle` 指标**（`.reference` 源码看不到这些分支，真值以
  二进制探针为准）：`PM_TabBarTabHSpace/VSpace` **16/12**；`PM_MenuButtonIndicator`
  普通模式是 **12**（旧表按注释写 14，错）；`PM_MenuVMargin` 恒 **8**（源码
  `PM_TopLevelWindowRadius`=18 分支在 6.7.47 未生效）。
- **紧凑模式控件尺寸真值**（16px Source Han Sans、行高 24）：QPushButton 48×28 vs 52×36
  （“OK”）、DLineEdit 152×30/36、DSwitchButton 48×28/58×32、DTitlebar 40/50、
  DTabBar 条高 32/40 + 标签宽基数 46/50、DMenu 180×114/188×114（项高恒 32、宽增量
  52/60）、DDialog 按钮 28/36 + 竖线 20/30、DFloatingMessage 卡 184×42/207×58
  （布局 spacing 5→2）。
- **页面改版**：左表 “PM 指标（随模式切换）” 16 行（含 T59 新发现的 TabSpace/MenuIndicator）、
  右表 “控件 sizeHint” 10 行（探针值），样例行随模式实时变化并在下方标注当前尺寸，
  切换器上移，固定值单独一段；当前模式整列高亮（去掉会撑破页宽的“当前值”列）。
- **HiDPI 复核**：`QT_SCALE_FACTOR=1.5` 下逻辑 100×50 控件 grab 为 150×75，1px 逻辑线占
  2 物理行（`round(1×1.5)`，对齐 1.333 逻辑 px）；2x 为 200×100 / 2 行；DCI
  `pixmap(dpr, 16)` = 20/24/32 @dpr 1.25/1.5/2（`round`）。页面读数与真值一致。
- **已知残留（不阻塞验收）**：
  - ~~DFloatingMessage 紧凑卡高 gallery 公式得 46、Qt 实测 42~~：**T1 已消解**（t62 探针：
    紧凑布局边距 6、间距 2、动作按钮 88×28；旧公式误用普通值 8/5 且缺 `max(2r)`，
    现紧凑临时 218×42、常驻 474×46 与 Qt 一致）。
  - 扁平 DIconButton：Qt `sizeHint` = iconSize（16），gallery 保留透明盒 36/28（既有
    布局简化；可见图标本身居中，像素不受影响）。
  - DToolButton 紧凑 24（探针）/ gallery 固定 39 高（T37 文本态真值），未分模式。
  - DButtonBox 段宽按“两字 CJK advance 32”常量推导（段内边距 10/8），非通用文本测量。
- 探针 `tools/probe/t59_sizemode.cpp`：两模式 DStyle/QStyle pixelMetric 全表（65 项）+
  22 个控件 sizeHint + DDialog/DFloatingMessage 子控件几何 + HiDPI 三档读数。
  证据 `/tmp/t59b/`、`/tmp/t59f/`（未入库，重跑探针可重建）；oracle 亮暗重截
  `tools/regression-shots/{,dark/}SizeMode.png`；cargo test **344 绿**。

### T61（全量收尾，2026-11-30）

- **本轮验收口径**：`bash tools/oracle.sh --all` 重截 Qt `collections` 16 页 golden +
  gallery 25 页，`regression-report.md` 记录 **16 通过 / 0 占位 / 0 缺失**、25/25 截图非空；
  `cargo test --workspace` **347 全绿**（widgets 281 / icons 25 / theme 20 / gallery 21）；
  深色 `tools/regression-shots/dark/` 补齐为 **25 页全套**（新增 Slider/Spinner/
  ProgressBar/Edits 四页，其余页同轮重截复核）。
- **本轮已消解（从已知差异中关闭）**：
  - LCDNumber 斜边 AA：旧口径 meanΔ1.7、>40 差值 33 px → **0.015/0，>4 与 >40 均 0**
    （T60 CPU 光栅位图：cosmetic 笔 DDA 覆盖率）；
  - Icons 的 DCI 缩放滤波（Lanczos ~4.3 → 面积平均 **0.33/0.28**）、默认调色板与
    XDG 染色误读（T58；本机 `followColorScheme=false`）；
  - SizeMode 把 `PM_ButtonMinimizedSize` 当控件高（T59：实际按钮 36/28、输入 36/30、
    进度 40/36、滑条 32/28 等 max(最小高, 内容) 公式）；
  - FileDialog 五处旧几何（无边框 / 卡片 198×197.5 / 页脚 143 / 侧栏行高 42.25 /
    滑杆 143×29）（T57）；
  - Window 标题栏字形缩放（面积平均）、hover/press 叠层、顶窗圆角 12 vs 18（T55）；
    Widget 日历 392×337 / 18px Normal / 年号原位 QSpinBox（T56）；
    TabBar 字号 14→16（T46）；ScrollBar 从 QML 版改为 QStyle/chameleon 真值（T44）。
- **仍在册的平台/简化边界**（不随本轮消解）：文本光栅化（swash vs Qt hinting/subpixel，
  含 CJK 墨迹 1–2px 差）、合成器窗口阴影/背景模糊（BoxShadow 或不透明色近似）、
  子菜单只画箭头不展开、FileDialog 过滤器无 popup、
  Menu/窗口 8% 边框内描边比 DXcb 平台阴影位置差 ~1px。
- **复截确定性抽查**（新截图 vs 提交基线，tol12）：ProgressBar/Icons/Widget/LCDNumber/
  SizeMode 超阈 0 px（Widget/LCDNumber/Icons 逐像素 maxΔ0）；ImageViewer 9 级、Spinner/
  Layout 仅右下角 1 px；Button/Window/Dialog/ToolTip/Message 的差异集中在 DCI 图标
  （T58 palette）与页面底行；Edits/FileDialog/ListView 的差异来自 T38/T57/T58 已改页面
  （输入面板、真实目录内容、图标着色）；ScrollBar/Tree/RubberBand/Menu/TabBar 的
  130–190 px 全部位于截图底行 y≥743（窗口底边伪影），无整页错位/错页。
- **深色复截核验**：`dark/` 25/25 非空且 1000×760，meanL 40–100（亮色 211–245）→
  暗色主题全部生效；与旧深色基线对照：Message/Widget/Icons/LCDNumber/SizeMode/Dialog
  超阈 0，Tree 差 13462 px 全为文本/分支箭头的亚像素相位（旧基线疑似由陈旧二进制拍摄，
  以本轮当前源码重截为准），FileDialog 2377 px 为真实目录内容变化，其余页 ≤664 px
  （T58 图标着色 + 底边伪影）。目视抽查 Slider/ProgressBar/FileDialog 正常。

### T1（紧凑 FloatingMessage 高度校准，2026-11-30）

- **真值探针** `tools/probe/t62_message_mode.cpp`（DTK 6.7.47 二进制、本机 X11、
  800×400 宿主，同进程 Normal→Compact 各建一套消息）：紧凑模式的 QHBoxLayout 不是
  普通值的固定表——`PM_Layout*Margin` **6**（普通 8）、`PM_LayoutHorizontalSpacing`
  **2**（普通 5）、QPushButton("重新载入") sizeHint **88×28**（advance 64 + 2×12；
  高 `max(PM_ButtonMinimizedSize 24, 行高 24+4)`，普通 92×36）。icon 20 / close 20 /
  阴影边距 3 / radius 余量 18 两类模式一致。
- **卡高公式**（CT_FloatingWidget）：`阴影边距×2 + max(2×radius, 2×边距 + max(icon,
  行高, 动作按钮, 关闭钮))`。普通临时 241×58、常驻 519×64（T51 不变）；紧凑临时
  **218×42**（内容 12+24 = 36 = 2×radius 恰好触底）、紧凑常驻 **474×46**
  （行高 28 = 按钮高，内容 12+28 = 40）。旧实现 padding/spacing 恒用普通值且缺
  `max(2r)` → 紧凑临时算成 46，即 known-issues 记录的 4px 差。
- **改动**：`widgets/src/floating.rs` 新增 `message_padding_for` / `message_spacing_for`
  （紧凑 6/2）、`message_action_width_for(mode, text)`、动作按钮高改
  `push_button_height`（28/36）、`message_height_for` 补 `max(2×radius)`；渲染侧
  间距/边距随模式取值。
- **验收证据**：gallery `--page Message --compact` 卡实测 474×46（Qt t62 grab 同值）；
  结构对照（按 2× 放大并排）图标 20@x9、按钮 x342..438 / Qt 343..438、关闭钮 20、
  行内按钮高 28 全部对齐；普通页截图与本任务前逐像素 **0 差**；`cargo test --workspace`
  **348 绿**（新增 1 条 t62 直值测试）；`oracle.sh --gallery --pages Message` +
  `click_tour.sh --page Message` 通过。
- **未纳入**：按钮 bevel 顶/底 1px 深色描边仍为 T5 的在册项（紧凑卡截图按钮上下边
  229 vs Qt 220，属按钮本体而非消息布局）。

### T2（DSpinBox stepper 重排，2026-11-30）

- **真值探针** `tools/probe/t63_spinbox.cpp`（DTK 6.7.47 二进制 + 本机 X11，
  同进程 Normal/Compact 各建 DSpinBox，320 宽；打印 style class、lineEdit 几何、
  `subControlRect(CC_SpinBox)`、调色板与字体指标，并 grab 亮暗三态）。
  运行时 style = `chameleon`（meta `Dtk::Widget::DStyle`）——`.reference` 的
  dstyle.cpp 没有 CC_SpinBox 分支，真值一律以探针读数为准：
  - 普通 320×40：编辑 `SC_SpinBoxEditField` (0,0,223,39)、上钮 (235,0,37,37)、
    下钮 (282,0,37,37)；视觉方钮 38×38 @x234/282，间隙 13/10，控件底 2px 留空。
  - 紧凑 320×34：编辑 235 宽、上钮 (247,0,31,31)、下钮 (288,0,31,31)；
    视觉方钮 32×32，间隙仍 13/10。
  - 方钮面板 = `PE_PanelButtonBevel`（raised）：垂直渐变 `QPalette::Light→Dark`
    （亮 #E6E6E6→#E3E3E3、暗 #484848→#414141）+ 1px `FrameBorder`
    （亮黑 12% / 暗白 25%）+ PM_FrameRadius 8/6。caret = DStyle
    `drawArrowElement` 两条 1px 斜线（WindowText 70%），V 半宽 5/4、高 = 半宽；
    非 go-up XDG 图标（颜色为中性灰，且几何与原 12px 内置图标不符）。
- **实现**：`widgets/src/inputs.rs` 新增 `SpinBox`（RenderOnce）替换 gpui-kit
  `NumberInput`：编辑区 `flex_1`（320 宽时 221/233）+ 两个自绘 `SpinStepButton`；
  点击直接读 `InputState::value()` → `SpinBoxLogic` → `set_value()`（数值读写公开、
  截断/不回绕）。新增 `spin_button_size_for` / `spin_edit_width` /
  `spin_caret_half_width_for` / `spin_step_text` 及两条直值测试
  （`spin_layout_matches_t63_oracle`、`spin_step_text_matches_qspinbox`）。
  `DAlertControl` 的 spin 目标高同步改为 40/34（原先按行编辑 36/30，浮层会盖住
  控件底 4px），告警底色只改编辑区（Qt 改内部 DLineEdit 的 Button 角色，钮不变）。
- **验收证据**：gallery Edit 页 320 宽实测编辑区 221 + 间隙 13/10 + 方钮 38/32
  与 t63 逐列一致（仅 x=0 左边多 1px 填充，Qt 面板内缩 1px）；结构区（除演示文字）
  对 Qt grab 亮 meanΔ **0.55** / 暗 **0.52**、>12 仅 caret 抗锯齿 70 px/11400
  （maxΔ 156 在尖点）；紧凑 320×34 同结构（meanΔ 0.44）。点击上钮实测文本
  0→1、下钮 2 次 1→0（截断），数值读写闭环。
- **残留（不阻塞）**：caret 由 gpui 路径栅格化（Slug）在 1px 斜线上呈 2px 硬边，
  Qt DDA 为 1px 核 + 两侧 0.7/0.2 灰阶——视觉 1:1 下不可辨，仅逐像素统计可测；
  方钮渐变有 ±1 级 dither（gpui `linear_gradient`），Qt 为平带。

### T3（横向 ScrollBar golden 校准，2026-11-30）

- **真值探针** `tools/probe/t64_scrollbar_h.cpp`（DTK 6.7.47 二进制 + 本机 X11）：
  把「几何」与「绘制」分开读，结论明确：
  - **subControlRect 正确**：真实 QScrollArea 横向条 320×16 / range 880 / page 320
    → `SC_ScrollBarSlider` = (0,0,85×16)@value0、(118,0,85×16)@mid、
    (235,0,85×16)@max（`page×trough/(range+page)` 整数管线）；220×16 探针画布
    50%/20%/100% → 110/44/220 宽。与竖向共用同一公式。
  - **本地绘制是 bug**：`CE_ScrollBarSlider` 的横向分支走了竖直线程——220×16
    50% hover 的墨迹 x=[53..107]（几何右缘 107 正确，但左缘是几何中点 53）、
    cross 轴 y=[1..14]（12px，而竖向 hover 是 8px）。即「右半长 + 竖条厚度」，
    与 6.7.52 源码横向分支不符，**本机横向无可信像素 golden**。
- **实现**：`widgets::ScrollBar` 横向路径保持 6.7.52 源码镜像——`handle_rect()`
  与竖向共用 `handle_length`/`handle_offset`（沿轴内缩 2），cross 轴
  `strip−2−thickness`（贴底 2px），厚度 normal 6 / hover·pressed 8，圆角 = 厚/2。
  新增 `horizontal_handle_rect_mirrors_cross_axis` 直值测试（50% → (2,6,106,8) /
  (2,8,106,6)、20% → 40、中点 → x=90、满槽 → w=216）。
- **页面/验收**：ScrollBar 页右侧新增「横向条（220×16）」三态陈列（normal / hover /
  pressed），进入 oracle 亮暗 golden（`tools/regression-shots/{,dark/}ScrollBar.png`
  重截）；`cargo test --workspace` **351 绿**；`click_tour.sh --page ScrollBar` ok。
- **残留（不阻塞）**：横向条没有本机 Qt 像素对照（插件 bug），仅以 subControlRect
  几何 + 6.7.52 源码分支为准；圆端 AA 与竖向同源（gpui 路径 AA vs Qt 扫描线）。

### T4（DSearchEdit 空闲居中 / 聚焦动画 / 前缀图标 20，2026-11-30）

- **真值探针** `tools/probe/t65_searchedit.cpp`（DTK 6.7.47 二进制 + 本机 X11，
  同进程 Normal/Compact、空闲/聚焦/文本三态、亮暗；打印 iconWidget/DIconButton/QLabel
  几何、字体指标、action 可见性、PM_LineEditIconSize，并 grab 四态）。
  本机 `HasAnimations=0`（DConfig），Qt 的 `_q_toEditMode` 走无动画分支，但空闲/终点
  像素仍是真值：
  - 320×36 空闲：`iconWidget` **90×24 @x125**（占位「Search」advance 51）或
    **70×24 @x125**（「搜索」advance 32）= 20 图标 + 6 间距 + 文本 + **12 尾距**
    （`addSpacing(12/dpr)`）整体居中 → 视觉内容比控件中心左偏 6；图标 20@(0,2)、
    label 24 行高、颜色 WindowText 70%（WindowText α178）。
  - 紧凑 320×30：`iconWidget` 70×24 @(125,3)，图标/文本同尺寸（y 居中）。
  - 聚焦（空文本）：action 图标 20px 盒 **x=3**、y=(H−22)/2=7（紧凑 4），字形墨迹
    x=5..21 / y=9..25（紧凑 6..22）；lineEdit 文本左缘 **30**（caret x=30/31）、
    占位字形 x=33..61，颜色 PlaceholderText 40%；无文本时清除钮 26×22 @右距 3，
    白圆 14 + X #838C9C（暗：渐变圆 #7A7A7A→#626262 + #C0C6D4 X）。
  - 图标真身是 **dtkgui 内置 `search_indicator_20px.svg`**（translate(2,2)、环外 R6.6/
    内 R5.4、柄 1.2），不是 bloom XDG `search`（后者 20px 盒内墨迹只有 12px）。
- **实现**（`widgets/src/inputs.rs`）：`SearchEdit`（RenderOnce）+ `search_edit(id, state,
  placeholder)`。空闲用绝对定位 `left(0.5W) + ml(-G/2)`（`G = 20+6+advance+12`，
  advance 由 `measure_text_width` 后 **ceil** 到 Qt 整数字宽）；聚焦用
  `with_animation(200ms)` + 手算 OutCubic，`x(p)=start(1−p)+10p` 写成
  `left=relative(0.5(1−p)) + ml(−G/2(1−p)+10p)`（父宽未知也能精确落位）；末 35%
  交叉淡入交付态（action 图标 + 占位文本），`App::reduce_motion` 时 gpui 自动取终点。
  Input 的 `pl(30)` 只在编辑态生效；清除钮取代 gpui-kit `cleanable`，点击
  `clean + window.blur` 复刻 `_q_clearFocus`。内置 SVG 以 WindowText 着色后按
  dpr 光栅化并缓存（`search_indicator_svg` / `search_indicator_image` /
  `search_clear_image`）；清除钮用 dtkgui `edit-clear_30px.svg` 亮暗两版。
  新增 3 条直值测试：布局（G/x、紧凑 y、action 盒高 22）、聚焦动画公式
  （p=0/0.5/1、交叉淡化）、内置图标光栅化墨迹 bbox(2,2,18,18)。
- **验收证据**：对 t65 Qt grab（320×36，同占位「搜索」）——
  空闲亮 meanΔ **0.431** / 暗 **0.526** / 紧凑 **0.514**，三态墨迹 runs 逐列相同
  （127..143 图标、152..181 文本）；聚焦图标字形 meanΔ **1.87**（>12 仅 23/380）、
  编辑态清除钮区 meanΔ **2.39**（墨迹 x302..305 与 Qt 相同）；聚焦 ring 与占位字形
  的差异分别归 T5 在册项与文本光栅化。60fps x11grab 逐帧实测动画：图标组
  x=127→103→80→62→47→36→…→10，末段 action 图标/占位淡入；实机清除钮点击后
  回到空闲居中（墨迹 127..143/152..181、无 focus ring）。
  `cargo test --workspace` **353 绿**；`oracle.sh --gallery --pages Edit`（亮暗）
  重截 golden；`click_tour.sh --page Edit` ok。探针/取证脚本：
  `tools/probe/t65_searchedit.cpp`、`t4_live.sh`、`t4_anim.sh`。
- **残留（不阻塞）**：①聚焦 ring 仍是 gpui 1px 实边 + 外圈 halo（Qt 2px 实边，
  T5 在册）；②占位「搜索」字形 bearing/字宽比 Qt 少 1–2px、`abc` 字宽差 ~5px
  （swash vs Qt 字体光栅化，属通用边界）；③清除钮的 hover/press 三态图（active/
  selected SVG）未启用，只画 normal。
