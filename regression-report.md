# dtk-gpui 全量回归报告

> 本报告由 `tools/oracle.sh --all` 自动生成；逐页结论在 `tools/regression-pages.tsv`
> （人工核对后维护），已知差异在 `tools/regression-known-issues.md`。
>
> 最近生成：2026-11-30 04:55:28 CST · 生成时 HEAD：`13a943d` · gallery 截图尺寸：1000×760

## 1. 方法与基准

| 项 | 值 |
|---|---|
| 视觉基准 | 本机 dtkwidget 6.7 官方 `collections` 示例（`.reference/dtk6widget-examples-extract`） |
| 基准采集 | `tools/oracle.sh --golden`：wmctrl 定位 → xdotool 点侧边栏（行高 40、首行 y=70，T29 实测修正）→ scrot 截 2064×828（@1x） |
| 待测实现 | `gallery`（本项目）：`--page <Page> --screenshot <png>` 自截图，窗口 1000×760 |
| 对照检查单 | 几何/间距、配色（DPalette 真值）、圆角、字号/行高、控件状态、图标主题行为 |
| 不做像素级要求 | Qt/GPUI 文本光栅化不同，字宽/行内基线允许差异（项目验收约定） |

## 2. 结论摘要

- **Qt collections 16 页**：**16 页通过**，**0 页仍为占位**，
  **0 页证据缺失**。
- **9 个补充页**（Icons/Tree/TabBar/Message/Drawer/Effects/Edits/FileDialog/SizeMode）：
  全部通过（无 Qt collections 对应页，按 PLAN 规格速查表核对）。
- 渲染失败：**0**（25/25 页截图非空；截图进程退出码全 0）。

## 3. Qt collections 16 页对照明细

| 页面 | Qt golden | gallery 截图 | 结论 | 备注 |
|---|---|---|---|---|
| Button | tools/golden/00-Button.png（2064×828） | tools/regression-shots/Button.png（1000×760） | ✅ 通过 | T37 校准：按钮 92×36（advance 64+2×14）、盒 104×36 段 35/34/35 图标 12、panel 圆 30×30 图标 16、浮动阴影 α0.2；widget_diff 剩余=文本栅格化+1px bevel 描边（已知）；探针 t37_buttons/t37_brush/t37_hsl/t37_box/t37_metrics |
| Edit | tools/golden/01-Edit.png（2064×828） | tools/regression-shots/Edit.png（1000×760） | ✅ 通过 | T38 校准：输入填充 Button（原透明+描边）、聚焦 ring=adjustL(Highlight,-10)、侧钮外置（缝10+suggest渐变+圆角8）、spin 高 40、TextEdit 底 Button/高 96；残差=演示文案/图标内容差+spin stepper 布局（内核限制，known-issues） |
| Slider | tools/golden/02-Slider.png（2064×828） | tools/regression-shots/Slider.png（1000×760） | ✅ 通过 | T39 校准：开关 58×32（轨 50×24、柄 25×24）三态零像素差；复选 16 双 1px 描边/勾选 18 图标、单选 16 圆环；DSlider 虚线槽 2on1off/柄 20×24（垂直 24×20）/7 刻度/左右图标——水平图标 1.19、刻度 0.56、垂直 0.02 meanΔ；残差=checked 图标栅格柔边（known-issues）+ 文本栅格化 |
| Menu | tools/golden/03-Menu.png（2064×828） | tools/regression-shots/Menu.png（1000×760） | ✅ 通过 | T54 校准：四卡静态图（182×400/182×391/162×211/350×113 底对齐等距，源图 Hamming 窗 sinc 预缩放 + 合成到页底，非透明区 vs golden meanΔ 0.32）+ DMenu.png 550×373；悬停 1s（2s 三角）描边渐隐循环，path 半像素对齐后描边行/列与探针逐像素一致、文本墨迹 (371,204)-(496,219)；右键 QMenu：面板 188×308=文本 128+60、radius 12、1px 8% 边框（248→229 / 37→54）、项高 32、高亮块 176×32 r6 Highlight(#1F6EE7/#024CCA)、白字墨迹 x33..110 与 Qt 完全一致、分隔线 2px@6/10%黑（暗 5% 白）、子菜单箭头墨迹 4×9（盒 9×11 @项右-16..-8、项顶+10） |
| ListView | tools/golden/04-ListView.png（2064×828） | tools/regression-shots/ListView.png（1000×760） | ✅ 通过 | 三列 204 宽清单；行高 40、背景带 30+行距 10、文本 t9 16px；ClipCorner 分段/Rounded 全圆角/NoBackground 无底、hover #DD、选中恒全圆角 Highlight 均按 t43 探针逐像素（亮/暗非文字 maxΔ11、>12 像素 0） |
| Window | tools/golden/05-Window.png（2064×828） | tools/regression-shots/Window.png（1000×760） | ✅ 通过 | T55 逐控件校准：标题栏 50（紧凑 40）、图标槽 10+32（x=10..42）/侧栏钮 48（x=47..95）/间距 5；三键字形 DCI 3x 面积平均（菜单12×11/最小12×1/最大12×9/关闭10×10），hover=10% 前景（亮#E6E6E6/暗#3D3D3D 整 50×50）、press 叠层上字形 Highlight（#1F6EE7/#024CCA），hover/press 亮态逐像素 meanΔ0；bar2 字幕 Regular 16px、左区 325=530−200−5 内截断（QLabel 不换行）、子级裁切圆角 18；窗口壳运行时圆角 12（推翻 T25 的 18）、1px 8% 边框覆盖内容不占布局、DShadowLine 黑 .03/.10（20 行，暗色非白叠层）、侧边栏分隔线 x=199、菜单 top=49；四杆 vs 真值亮暗 meanΔ 0.3（bar1/3/4）/8.7（bar2 背景叠色+SVG 图标光栅化）；探针 t55_window.cpp |
| ToolTip | tools/golden/06-ToolTip.png（2064×828） | tools/regression-shots/ToolTip.png（1000×760） | ✅ 通过 | T49 校准：DArrowRectangle=FloatWidget+QGraphicsDropShadowEffect（blur20/offset(0,5)/α25），body=内容+2×margin+箭头（Top/Bottom 12×8、Left/Right 16×16、圆角箭头 40×24 三段贝塞尔）；1px 描边 rgba(0,0,0,25) 居中路径=半覆盖（有效 α13，旧 25 → 深 15 级）；阴影标定 σ=blur/4、边缘 α≈12、~8px 衰减（旧 16 层合计 24 → 深一倍/扩散 25px）；DToolTip 屏上是 QTipLabel：应用字体 16px（非 T7=13）+TextTips 60%、宽=advance+6、高=行高24+4、圆角 8/6（实测悬停 2s）；diff：四向描边环+阴影 meanΔ0.63–0.97（>12 像素 0–109/11.8k）、音乐泡 0.87 亮/0.30 暗、300×300 卡边带 0.32–0.40；探针 t49_tooltip.cpp + 实机 t49_live.sh |
| Spinner | tools/golden/07-Spinner.png（2064×828） | tools/regression-shots/Spinner.png（1000×760） | ✅ 通过 | 16/32/48 三尺寸 + 不定进度 300×35（滑块 150，200px/s；本机 DConfig enableDtkAnimations=false → 无光斑）；--screenshot 冻结相位（菊 14°、滑块 x=75）可复现；oracle diff 菊 meanΔ 16/32/48 = 0.71/0.59/0.47（亮）、0.71/0.51/0.47（暗），条 0.25/0.23 |
| Dialog | tools/golden/08-Dialog.png（2064×828） | tools/regression-shots/Dialog.png（1000×760） | ✅ 通过 | T50 校准：DDialog 380 宽/标题栏 50/关闭钮 X 墨迹 10×10（12px 画布内缩 1.6、AA 对齐）；字号纠正 T5=18/T6=16（旧 16/14，标题行 27/正文 24）；按钮实测 36 高（DIALOG::BUTTON_HEIGHT=28 未被 ddialog.cpp 引用）、Normal/Warning/Recommend 色序（#FF5736 文本与 #1F6EE7 渐变一致）、两字 CJK 文本插 U+00A0（取 消/授 权）；DInputDialog 有文本时 QLineEditIconButton 26×22（白圆 14+X #838C9C）；About 字号纠正 T5=18/T10=12/T8=14、License T4=22/T6=16/正文 16、行高 32/24，0.75/0.8 预览按 preview_px 等比；masked diff 结构残差 restore 1.05%（亮）/input 2.70%（按钮=探针无中文翻译的 Cancel/Confirm）、About/License 与原生/0.8 缩放几何逐带对齐；探针 t50_dialog.cpp + t50_about.cpp + t50_live.sh |
| ProgressBar | tools/golden/09-ProgressBar.png（2064×828） | tools/regression-shots/ProgressBar.png（1000×760） | ✅ 通过 | T40 逐控件：500×40（无文本 500×16）；槽 ObviousBackground（禁用派生 rgba(148,148,148,25)）；填充逐列实色 sRGB 渐变（gpui-pre-wgpu 渐变着色器端点双重编码→中段偏暗，绕开着色器）；有文本 pill∩fillRect（右直边、100% 两端圆），无文本 drawRoundedRect(fillRect,h/2)（右端圆帽）；文本切换点=填充右缘（label 内缩 8 → val*(w-16+16)），默认左对齐（QProgressBar AlignLeft，collections 彩色条即左对齐）；亮色 meanΔ t0 1.03/t45 1.94/t62 0.24/t100 1.42/禁用 0.62，彩色四色 3.3–3.8（残差为文本栅格化 + 圆帽 AA 小量）；暗色同量级 |
| Layout | tools/golden/10-Layout.png（2064×828） | tools/regression-shots/Layout.png（1000×760） | ✅ 通过 | T42 逐控件：DFrame 圆角=Base 填充 + 1px FrameBorder 描边（路径内缩 0.5px，直边 light 240/dark 59、角部 AA 同形）、直角=无底 + 1px WindowText（light 75/dark 189）、NoFrame 不绘制；DH/VLine=3px 槽 + 1px 线居中（ObviousBackground 10%，light 223/dark 59）；PM_ContentsMargins/Spacing=10 演示；widget_diff 圆角 meanΔ0.03/max4/超阈 0、直角 meanΔ0/max0、线 max1（亮暗两轮）；探针 t42_layout.cpp |
| ScrollBar | tools/golden/11-ScrollBar.png（2064×828） | tools/regression-shots/ScrollBar.png（1000×760） | ✅ 通过 | T44 校准：DScrollBar=QScrollBar（Dtk DStyle/chameleon，非 QML 版）：条带 16、手柄 normal 6 / hover·pressed 8（圆角=厚/2）、沿长度两端内缩 2、min 36、轨道全透明；浅 黑 α0.5/0.7/0.6、深 白 α0.2/0.5/0.4 + 内外 1px 描边；transient 静止/仅悬停不绘、滚动显现保持 450ms+1500ms 线性渐隐；t44 探针 16×220 逐状态 diff 亮 0.34–0.54% / 深 0.23–0.34%（maxΔ≤22，仅圆端 AA） |
| RubberBand | tools/golden/12-RubberBand.png（2064×828） | tools/regression-shots/RubberBand.png（1000×760） | ✅ 通过 | T48 校准：1px Highlight 描边 α0.28 + 内侧 1px 余晖 α0.10（light accent/dark #024CCA）、描边=指针端点、w=1 单绘无内线；证据 extra/RubberBand-{drag,after,-dark}.png |
| Widget | tools/golden/13-Widget.png（2064×828） | tools/regression-shots/Widget.png（1000×760） | ✅ 通过 | DCalendarWidget 392×337（7×56；T56 探针固定后与 golden 13-Widget 0 像素差）：导航 58（prev/next 36×40 autoRaise，hover #CECECE/#565656、press #A3ABC3/#30385F + accent 字，底色内缩 1px；月/年 18px Normal，advance+4+18 指示器整组居中）、周标题 40（周一开头、周末 accent、底部 2px 分隔线内缩 9=373 宽）、5×40+末行 39 日期格（16px；本月 Text、非本月 Disabled Text、周末 accent；选中/今日 38/37px 实心圆 @cell+(9,1)）、月名弹 QMenu 162×400、年号原位 QSpinBox 108×40（ring #1662D4、选中块 36×24、上半+1/下半−1）；+50 + 550×406 静态图；逐像素对探针：日历亮 meanΔ0.78 / 暗 0.77、hover 1.27 / press 0.73、年编辑 3.45；oracle 截图与命令行截图亮度逐像素 0 差；交互证据 extra/Widget-{month-popup,menu-dark,year-edit,year-edit-dark,hover-prev,press-prev,next,day}.png |
| LCDNumber | tools/golden/14-LCDNumber.png（2064×828） | tools/regression-shots/LCDNumber.png（1000×760） | ✅ 通过 | QLCDNumber 82×64（Dec、2 位、显示 08、NoFrame）：Filled 段样式 = 前景 #4D4D4D 填充 + QPalette Light/Dark 1px 浮雕（golden 实测字内非空心）；七段几何照 Qt 整数公式（segLen 26/段厚 5/步进 31/偏移 12,6）。T60 改 CPU 光栅位图（填充=逐像素面积裁剪、浮雕=QCosmeticStroker::drawLineAA 逐边 DDA 移植，方帽 1px）：82×64 对 Qt 探针/golden 亮 meanΔ0.015/max2、暗 0.009/max1，>40 像素 0（旧 Slug 路径 33）；+30 + DLCDNumber.png 568×444（2x 源图 alpha 合成） |
| ImageViewer | tools/golden/15-ImageViewer.png（2064×828） | tools/regression-shots/ImageViewer.png（1000×760） | ✅ 通过 | T47 校准：Qt 采样是**最近邻**（DGraphicsPixmapItem scale<1 时 QPixmap::transformed(Fast) 预缩放 + 1:1 绘制，transformationMode=Fast；上采样/旋转走 painter 最近邻）→ 实现改 CPU 最近邻预缩放，逐像素照抄 raster fetchTransformed 的 65536 定点（fdx=int(inv*65536)、fx0=int(inv*0.5*65536)、px=(fx0+x*fdx)>>16），按设备像素尺寸缓存；视口 550×350 Base 底；显示原点整数吸附（居中 floor / 滚动 qRound，Qt scrollbar int 平移）；fitToWidget 在缩放相等时只改 flag 不复位平移（C++ 早退怪癖）、autoFit 判定用原始尺寸（裁剪后仍用 contentImage）、endCrop 保持当前缩放、reset_crop 保留旋转；滚轮一格 = gpui Lines(3) = 120 角度 → 1.2^0.5（旧按 120/行 放大 3 倍），锚点取整 + 吸附矩形；按钮列 108×36 gap16、文案照 collections（第 4 个也叫「顺时针旋转」、实连逆时针），初始 fitToWidget。证据：fit 亮/暗与 golden 视口区域**逐像素 0 差**（mean 0.000）；实机两格滚轮 vs Qt 两事件 grab 0 差、旋转 90/180 mean 0.87/1.51（旋转采样相位）、复位回 fit 0 差；探针 tools/probe/{t47_imageviewer.cpp,t47_live.sh} |

## 4. 占位页缺口（后续任务）

| 页面 | collections 实际内容 | 现状 | 后续 |
|---|---|---|---|
| — | 无 | — | — |

> collections 的 `dwidgetstype.h` 把 DMenu/DCalendarWidget/DLCDNumber/DRubberBand
> 定义为 QMenu/QCalendarWidget/QLCDNumber/QRubberBand 的 typedef；示例页由
> 「真实 Qt 控件 + 静态截图」组成，复刻成本主要在静态资源与轻量控件（详见 T30–T33）。

## 5. 补充页（EXTRA_PAGES）

| 页面 | gallery 截图 | 结论 | 备注 |
|---|---|---|---|
| Icons | tools/regression-shots/Icons.png（1000×760） | ✅ 通过 | T58 复核：DCI 12 图标 32px vs DDciIcon::pixmap 截图 meanΔ 0.33（亮）/0.28（暗）（缩放改 Qt 面积平均滤波，旧 Lanczos ~4.3）；DtkIcon 默认按 dciPalettle 派生调色板（符号行 8 图标 24px meanΔ 0.12/0.10，role-0 白蒙版不再白底白图）；palette 4 角色合成 DCI 逐像素 0 差；XDG SVG 14 固定名单原色渲染（本机 followColorScheme=false，meanΔ≤0.8），显式 .color() 才替换 ColorScheme style；探针 t58_icons.cpp + icons/examples/t58_dump.rs |
| Tree | tools/regression-shots/Tree.png（1000×760） | ✅ 通过 | T45 校准：行带=(depth+1)*20 圆角8（hover 顶缩1px、选中全行直角 1F6EE7/#024CCA）、视口 Base 底（#FFF/#282828）、文本居中+10−1、分支箭头 ›墨迹5×8/⌄10×6；表头段高 32、dark 段底 #202020、分隔 E5E5E5/#333333 y6 h20、底线铺段宽、箭头 12×12 右距8 不反画（--sort2 分段对照）；GroupBox 底=ItemBackground⊗Window（#F1F1F1/#2F2F2F）自然高 116、label x10 h24；BackgroundGroup 子项内缩 margins；收尾：树行带/右侧空白 0 px、表头四段 meanΔ0.65–2.15 全文本、GroupBox 残差=文本+按钮边框（T37 边界）+Qt 邻行箭头 quirk（known-issues） |
| TabBar | tools/regression-shots/TabBar.png（1000×760） | ✅ 通过 | T46 校准：16px 字体（宽 108/100/220/132 与 Qt 同值）、文本区 [8(+图标), -7)、图标 14@(7,9)、关闭钮仅当前标签+文字右端渐变淡出、添加钮 36 渐变+1px 边框、flash 填命中矩形；对齐 diff 背景 0/添加钮 0.6，残差=文字栅格化+关闭钮 AA 0.5px（known-issues） |
| Message | tools/regression-shots/Message.png（1000×760） | ✅ 通过 | T51 校准：Qt DDrawUtils 阴影在控件 6px 边距里可见环峰值仅 α4/255（light 248,247,246,245,244,244；dark 37..36；旧 α0.25 直画峰值 Δ29）→ FLOATING_SHADOW_ALPHA=0.034；radius 余量 18 归动作按钮（DPushButton 92→110、文本保持 304），无按钮时归文本（临时 160→178）：常驻 519×64/临时 241×58 与探针逐边一致（文字墨迹 x50..344、按钮 x699..808 y710..745 全等）；关闭钮按 window-close_round_30px.svg：白圆 r11.5+1px 黑5% 描边（白区 24×24）、dark 渐变 #7A7A7A→#626262+白3% 描边、X 填充路径（核心 0.94）；动画分支 icon→label 间距 15（addSpacing10+spacing5）、底距 50、1px 描边（本机 DConfig 关闭无法取 oracle）；对齐 diff 遮文字/图标后 0 px 超阈（maxΔ4）、文本区为 swash 既定边界 |
| Drawer | tools/regression-shots/Drawer.png（1000×760） | ✅ 通过 | T52 校准：DHeaderLine 30/38·标题 16px/行高24/左10 与 oracle 墨迹逐像素一致（x=10,y=8/12）；DDrawer 分隔线 3px 槽内 1px 线（light #E5E5E5/dark #3E3E3E，行 31..33、横向铺满内容宽）与边框/圆角非文本区 0 px 超阈（maxΔ7，亮暗）；**DSwitchLineExpand/DArrowLineDrawer::resizeEvent 把 header setFixedWidth(整卡宽)** → 右内容比自定义 header 右移 2px（开关轨道 700..749、箭头按钮 742..753），新增 DRAWER_HEADER_BLEED=2 复刻（旧实现整体偏左 2px）；**箭头 = dtkgui 内置 go-up/go-down_12px.svg**（12×12 折线 (1,8.5)-(6,3.5)-(11,8.5)、stroke 1.2、miter、WindowText70%）：XDG 只有 bloom 24px 版（缩到 12 得 9×5 细线）→ 按内置几何 PathBuilder::fill 自绘，墨迹 12×7 与 Qt 同位（残差 4 px = Slug vs QSvgRenderer AA）；开关槽 58×32/轨道 50×24 位置逐像素（亮 0/暗 0 超阈）；底分隔线补 setExpandedSeparatorVisible(true) 的即时 show() quirk；展开动画 400ms InQuad 探针实测 t=289ms→h18/36=0.5（t²=0.52）；组互斥实机验证（点 B → A 收起/开关互斥/caption 变组 B）；cargo test 328 绿 |
| Effects | tools/regression-shots/Effects.png（1000×760） | ✅ 通过 | T53 校准：**DCircleProgress**：QRect 怪癖 setWidth/setHeight 缩 w−2(lw−1)、setTop/setLeft 保持 right/bottom → span [2,96]（100/lw3 中心 49、半径 47；120/lw6 与 100/lw8 同理），QPen 默认 **SquareCap**（共享端点两弧各外伸 lw/2 → 暗带；t53_arc_cap 证 flat/round≠真值，探针按 SquareCap 复刻）；前景 12 点顺时针、背景逆时针补余；点击 +10 实机验证。**DWaterProgress**：贴图 500%w×110%h 非等比拉伸；front/back 速度 40%/60%、`static_cast<int>` 向零截断；水面 y=(100−value−10)×h/100 整数除（98/99 → −8）；气泡 `>value` 直接清零（非取模）+ x=sin(y/100·2·**3.14**)·18·xSpeed+50 + addEllipse 左/上语义（中心=+size/2）；文字盒按 Qt 整数 moveCenter/moveLeft（60% 68×88@(33,32)、99% 54×70@(27,26)、100 60×52@(21,25)、value=100 无 %）；渐变改 canvas 预乘不透明 2px 带（Qt y20 实测 (53,40,254)）消除圆角 div 双 AA 边环；投影 QGraphicsDropShadowEffect blur 12 → gpui blur 4。**DTickEffect**：QPoint 每帧 qRound 整数吸附、副副本落后 len、时长 int(len/30)×1000ms；新增 `content_length()`（内容自然长可超视口，MPRIS 长标题场景），gallery 两帧实测平移 35px 且重叠区逐像素 0 差、接缝不重叠。验收（tools/probe/t53_effects.cpp，SSD 对齐，遮文字）：亮 meanΔ 圆 0.851/0.443/0.294（>12 452/196/69=环 AA）、水 150/120/100 1.723/1.322/1.463（>12=波面 ±1px 与气泡 AA）；暗 0.639/0.309/0.211、1.378/0.945/1.023；截图两次逐像素 0 差；cargo test 329 绿 |
| Edits | tools/regression-shots/Edits.png（1000×760） | ✅ 通过 | DCrumbEdit 渐变标签、DKeySequenceEdit 录制、DIpv4LineEdit 四段 |
| FileDialog | tools/regression-shots/FileDialog.png（1000×760） | ✅ 通过 | T57 逐像素重校（1x dpr=1.389 对齐 DFileDialog_2，残差集中在真实目录数据/字体栅格化）：**无可见边框**（旧 9% 前景边框把内容整体内缩 1px，已删）；卡片 198×197.5 圆角 21、间距 23.7/23.8、边距 23.6（旧 197.5×194/r12/24/29/24，24 边距会把四列挤成 3 列）；侧栏行高 **42.25**、列表顶 62（分隔线实测 442）、图标盒 22 左 16、11 个字形按 golden 重绘（实心房子/胶片/双音符/下载横线+V/三竖线垃圾桶…）；页脚 143（有格式行 197，标题行 53、底距 12），滑杆 143×29 右 18 ratio **0.517**、点距 3.5（旧实现未按预览缩放 → 物理点距 4.67、手柄宽 32；且 CubicTo 被丢弃手柄不画）、手柄=23×29 圆角矩形；清除钮右距 7、名称框文字左缘 98（去掉输入框外多垫的 16px）；工具栏图标 20 盒中心 y28.5、列表 4 线/详情「框+两行」（旧 3 线/三行）；home 钮手绘旧版 bloom 插画近似（本机主题已改版）。真实目录/11 项/三视图/三模式（0.72 预览） |
| SizeMode | tools/regression-shots/SizeMode.png（1000×760） | ✅ 通过 | PM 指标全表 + 控件 sizeHint 对照（T59 探针复核：MenuButtonIndicator 12/8、TabSpace 16/12、按钮 36/28、输入 36/30、进度 40/36）+ HiDPI 读数 |

## 6. 已知差异与简化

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
- **按钮 bevel 描边（T37）**：Qt CE_PushButtonBevel 有 1px 顶/底 shade 描边（顶 219/底 216，
  内部 230），我们为平涂 229/68——Δ10–13 刚超 tol 12，视觉不可见，暂不加描边（圆角直边
  描边会在四角出毛刺）。
- **DButtonBox（T37）**：真身 = 整盒一次 CE_PushButtonBevel（连续底色）+ 段内 rounded(radius)
  叠层；段宽 35/34/35（iconSize 12+4+2×10 − 框边距 1/2）、文本段 51/50/51（近似 50）。
  图标段与 DIconButton 不同：**BoxButton 图标 12，IconButton 图标 16**。
- **DIconButton panel（T37）**：CircleButton 分支圆 = adjusted(3,3,-3,-3) 的 30×30（此前画满
  36），图标 16 居中于 36 不随圆内缩。
- **HSL 整数管线（T37）**：`get_hsl` 色相 = `floor(deg + 0.005)`（Qt qRound(deg×100)/100 整除），
  非 `round(deg/360×359)`（>181° 会偏 1°）；无彩色 H = −1。`adjustColor` 全链与 Qt 真身
  逐位一致（t37_hsl 探针：accent+10L = (53,125,233)）。
- **输入面板（T38）**：Qt 未聚焦 LineEdit = Button 填充无边框（gpui-kit 内核 bg 走
  theme.background=Window，用静态 `.bg()` refine 覆盖）；聚焦描边 = 2px
  adjustColor(Highlight,−10L)（ring token 承载，1px 实边 + 外圈淡 halo，Qt 是 2px 实边——
  宽度差 1 记入）。侧钮（眼钮/文件钮）外置兄弟元素 + 10px 透明缝（Qt 结构 = 填充 270+缝 10+钮 40，
  suffix 机制做不出缝）；suggest 渐变 + 圆角 8。
- **DSpinBox（T38）**：Qt = 高 40 + 编辑区 221 + 右侧两个独立 38×38 圆角方钮（间隙 13/10，
  caret 图标）；gpui-kit NumberInput 的 stepper 布局内置不可重排、数值读写无公开 API——
  仅对齐高度/底色/聚焦，按钮排布留待上游或 fork。
- **DSearchEdit（T28 边界）**：前缀图标仍为 16（`PM_LineEditIconSize=20` 常量未接入）；
  空闲态图标+文本居中动画仍缺（图标常驻 x=10）。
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
- **ScrollBar（T44）**：`widgets::ScrollBar`/`ScrollArea` 按 **QScrollBar + DStyle/chameleon**
  真值重写（旧 dtkdeclarative QML 版 padding2/把手4/hover12 已弃用）。残差仅手柄圆端 AA：
  16×220 条带逐状态 diff 亮 0.34–0.54%、暗 0.23–0.34%（maxΔ≤22，超阈像素集中在圆端
  2–3 行，gpui 路径抗锯齿 vs Qt 扫描线圆帽）。**横向条**未做逐像素 diff——本机 Qt6 插件
  6.7.47 的横向 CE_ScrollBarSlider 误用竖直线程（右半宽贴右），无可靠运行时 golden；
  实现按 6.7.52 源码横向分支镜像（贴底 2px、厚度=条带高/2），页面仅展示竖向。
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
  - DFloatingMessage 紧凑卡高 gallery 公式得 46、Qt 实测 42：Qt 的 label 用紧致 bbox
    （`fontMetrics().size({}, text)`），gallery 用行高 24；该控件不在本页，T51 的普通态
    已逐像素校准，紧凑态留待后续。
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
  子菜单只画箭头不展开、FileDialog 过滤器无 popup、横向滚动条无运行时 golden、
  紧凑 DFloatingMessage 卡高 46 vs Qt 42、DSpinBox stepper 布局受 gpui-kit 内核限制、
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

## 7. 复现

```bash
cargo build -p gallery
bash tools/oracle.sh --all     # Qt 16 golden + gallery 25 页 + 本报告
bash tools/oracle.sh --gallery --pages "Button Edit"   # 只补截指定页
bash tools/oracle.sh --page Window                     # 只补截 Qt 单页
```

截图位置：Qt 基准 `tools/golden/`，gallery 实现 `tools/regression-shots/`，
深色补充图 `tools/regression-shots/dark/`。
