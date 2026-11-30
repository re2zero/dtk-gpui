<!-- RELAY:EXIT -->
# 项目计划：dtk-gpui（第二轮：逐控件 1:1 校准）

<!-- 本文件是接力的「计划层」真相源：里程碑完成就勾选，决策与死路只追加不删改。
     全部完成或终止时：在文件顶部另起一行写入「退出标记」——HTML 注释内写 RELAY:EXIT。
     第一轮（M0–M5，T1–T34）已完整归档：.relay/archive/2026-11-29-plan/ -->

## 目标与范围

**一句话目标**（用户反馈 2026-11-29）：对第一轮产出的组件库做**逐控件 1:1 校准**——
① 消除锯齿感（当前渲染不如 Qt 原版平滑）；② 清零 gallery 交互崩溃（点击部分控件 panic）；
③ **每个控件一个单独实施任务**，逐页与 Qt 真值仔细对比修复，确保所有控件使用符合预期。

**逐控件校准方法论（每个控件任务的统一 SOP）**：
1. **C++ oracle 取真值**：g++ probe（`pkg-config --cflags --libs dtk6widget`）+ `grab()`
   抓该控件各状态（normal/hover/press/disabled/focus × 亮/暗）逐像素规格
   （几何/圆角/边框/配色/渐变/AA 过渡带）；没实现的边缘态也要 probe；
2. **截当前实现**：`gallery --page <Page> [--dark] --screenshot`；
3. **逐像素 diff**：几何/配色/锯齿/交互态逐项定位差异（可复用 T34 的差分+平移搜索手法）；
4. **修复**：注意 gpui 陷阱——1px 描边 +0.5px 半像素对齐、BoxShadow blur 标定、
   交互态用 flags.rs（use_keyed_state 事件回调 panic）、事件坐标是窗口坐标；
5. **验收**：该页 TSV 保持 pass + `cargo test --workspace` 绿 + click_tour 该页不崩。

**Out of scope（沿用第一轮，完整清单见 tools/regression-known-issues.md 与归档 PLAN）**：
- 文本光栅化像素级一致（gpui/Qt 字形引擎不同）；Qt 文本 elide/富文本内换行
- Wayland 专属效果；废弃类；菜单子菜单展开（仅画箭头）等第一轮已知简化
- 第一轮已定死的 quirk（accent #1F6EE7 硬编码、LCDNumber 布局 30 等）不翻案，
  除非本轮像素对比发现第一轮结论有误

## 里程碑

- [x] M6 全局渲染质量与稳定性（锯齿修复 + 崩溃清零） —— 验收：tools/edge_metrics.py --report --fail 通过（阈值按 golden 基线标定后固化）；tools/click_tour.sh --all 退出码 0 且无 panic
- [x] M7 基础控件 1:1 校准（Button/Edit/Slider/ProgressBar/Spinner/Layout） —— 验收：六页各任务 verify 通过（oracle 重截 + TSV pass + cargo test 绿 + click_tour 不崩）
- [x] M8 视图与导航 1:1 校准（ListView/ScrollBar/Tree/TabBar/ImageViewer/RubberBand） —— 验收：六页各任务 verify 通过
- [x] M9 浮层反馈与对话框 1:1 校准（ToolTip/Dialog/Message/Drawer/Effects/Menu/Window/Widget/FileDialog） —— 验收：九页各任务 verify 通过
- [x] M10 图标/模式复核与全量收尾（Icons/SizeMode/LCDNumber + 全量回归 + 深色 + 文档） —— 验收：oracle.sh --all 16/16 通过、0 占位 0 缺失；cargo test --workspace 全绿；README/regression-known-issues 更新；深色截图刷新
## 当前焦点
- **最新状态（会话 #48 / 2026-11-30）**：**M10 完成（4/4）**——T58 Icons + T59 SizeMode +
  T60 LCDNumber + T61 全量收尾；**第二轮（T35–T61）全部完成，计划收尾**。
  T61 交接见 `.relay/journal/HANDOFF-052.md`。
- **T61 全量收尾**：`tools/oracle.sh --all` 重截 Qt 16 golden + gallery 25 页，报告
  **16 通过 / 0 占位 / 0 缺失**、25/25 截图非空；`cargo test --workspace` **347 绿**；
  深色 `tools/regression-shots/dark/` 25 页全套重截（补齐 Slider/Spinner/ProgressBar/Edits）；
  README/regression-known-issues 收口（M6–M10 里程碑、T58–T60 真值、关闭已消解条目）。
  复截确定性抽查：ProgressBar/Icons/Widget/LCDNumber/SizeMode 与基线逐像素 0 差；
  其余差异仅来自本轮已改页面（Edits/FileDialog/ListView/T58 图标着色）与窗口底边伪影。
- **M6 完成**：T35（提交 ecdb93a）+ T36（提交 90f312a/55ffd99）+ T37（增强巡检 25/25
  零 panic 已确认收口）。
  - T37（提交见 git log）：Button 页 8 变体逐控件校准——accent 覆盖层、get_hsl 色相 bug、
    按钮边距 14、盒 104×36（35/34/35、图标 12）、panel 圆 30×30、浮动阴影 α0.2；
    探针工具链扩至 t37_{buttons,brush,hsl,box,metrics}（决策详见「决策与死路」T37）。
  - T38（提交见 git log）：Edit 页七控件校准——输入面板 Button 填充/聚焦 ring/侧钮外置/
    spin 40/TextEdit 底色；探针方法学三坑（激活+事件泵、clearFocus、多顶层 hide 链）
    固化进 t38_edits.cpp 的 active_grab（后续任务直接复用）。
  - T39（提交见 git log）：Slider 页逐控件校准——DSwitchButton 三态**零像素差**；
    DCheckBox 16 双 1px 描边（Qt 1px AA 双倍的实测覆盖）+ 18 checked DCI 图标近似；
    DRadioButton 16 圆环（含禁用 α）；DSlider 自绘虚线槽/圆角+尖角柄/7 刻度/左右图标/
    垂直（水平图标 meanΔ 1.19、刻度 0.56、垂直 0.02）；探针 `t39_slider.cpp`（复用
    active_grab）。修复三个几何 bug：图标行程区偏移 32→16、垂直 area 宽高互换、
    虚线相位 `p` 起点（from_left 段曾完全不画）。
  - T42（提交见 git log）：Layout 页逐控件校准——DFrame 三变体重写（圆角 = Base
    填充 + 1px FrameBorder 描同一条内缩 0.5px 的圆角路径；直角 = **无底** + 1px
    WindowText；NoFrame 不绘制），DH/VLine = **3px 槽 + 1px 线居中**（旧实现是 1px
    div）；探针 `t42_layout.cpp`（隔离 CE_ShapedFrame 三态 + 亮/暗）。diff：圆角
    meanΔ 0.03/max4/超阈 0（亮）、0.01/max7（暗），直角逐像素 0，线 max1；cargo test
    314 绿；oracle Layout 重截；TSV pass；click_tour ok。**M7 完成**。
  - T43（提交见 git log）：ListView 页逐控件校准——行背景带 30+行距 10、ClipCorner
    分段/Rounded 全圆角/NoBackground 无底、hover brush 实测 #191919α31 / #E5E5E5α36、
    选中恒全圆角 Highlight、文本 t9 16px（x=19/y=8）、DBounceAnimation 补 100ms 延迟
    + int 截断；探针 `t43_listview.cpp` + 同构参考 `t43_gallery_ref.cpp`。diff（亮/暗，
    非文字区）meanΔ≤0.007、maxΔ11、>12 像素 0；hover 抓图 Rounded y+1/h29、Clip h30；
    cargo test 314 绿；oracle ListView 亮/暗重截；TSV pass；click_tour ok。**M8 进行中**。
  - T44（提交见 git log）：ScrollBar 页逐控件校准——**真值来源冲突已判**：DScrollBar 只是
    QScrollBar typedef，观感来自 DStyle/chameleon（非 dtkdeclarative QML 版）；条带 16、
    手柄 normal 6 / hover·pressed 8（r=厚/2）、沿长内缩 2、min 36、轨道透明、浅黑 α0.5/0.7/0.6、
    深白 α0.2/0.5/0.4 + 内外 1px 描边；transient 静止/仅悬停不绘、valueChanged 后 450ms
    保持 + 1500ms 线性渐隐；探针 `t44_scrollbar.cpp`。16×220 逐状态 diff 亮 0.34–0.54% /
    深 0.23–0.34%（maxΔ≤22，仅圆端 AA）；cargo test 316 绿；oracle ScrollBar 亮/暗重截；
    TSV pass；click_tour ok。
  - T46（提交见 git log）：TabBar 页逐控件校准——探针 `t46_tabbar.cpp`（活动窗口 grab）：
    **字号 16px**（推翻 T18 的 14px，标签宽 108/100/220/132 与 Qt 同值）、文本区
    [8(+图标 18), 宽−7)（rightButtonSize 被清空 → 关闭钮不占文本）、图标 14@(7,9) 原生色、
    **关闭钮仅当前标签**（hover 不算）+ 选中文字右端渐变淡出（底色覆层两段近似）、
    添加钮 36×36 Light→Dark 渐变 + 1px FrameBorder（hover/press 不变色）、flash 填命中
    矩形。对齐 diff：背景 0、添加钮 mean 0.6/0.7，残差=文本栅格化（T35 MEDIUM）+ 关闭钮
    quad 吸附 0.5px。**T45（Tree）已完成**（`7b5aa08` + 收尾对账 `de2cd3c`；真值见
    「T45 决策」⑥，含 Qt「选中行吃掉下一行展开箭头」quirk 不复刻的结论）；
    下一可用任务 **T47（ImageViewer）**（账本里 T48 已被 runner 认领 doing），
    其后按账本 T47→T61 顺序接力；
    每任务走 PLAN「逐控件校准方法论」SOP，工具链已备
    （tools/probe/ + tools/widget_diff.py + tools/click_tour.sh）。注意：探针环境 Qt 主题
    图标 search 之外常缺（list/grid/caret-up 0×0），探针取真值要用真实存在的图标
    （search/icon 等）。T40 新增教训：gpui 渐变着色器有色彩空间 bug（见 T40 决策），
    凡逐像素渐变真值不要直接信 `linear_gradient`。T41 新增教训：**`paint_quad` 会吸附
    设备像素**（window.rs `snap_bounds`）——分数坐标/亚像素几何（小圆、0.5px 描边）必须用
    `paint_path`（Slug 覆盖率）或不吸附的 canvas 方案；本机 `enableDtkAnimations=false`，
    所有 DTK 动画开启分支都拿不到本机 oracle（DFloatingWidget/不确定条光斑等）。
    T43 新增教训：**gpui 的 hover/group_hover 样式不触发重排**（改 top/h 无效，需用
    双层 opacity 切换）；探针别用 DVariantListModel（所有 role 返回同一 QVariant）。
  - T47（提交见 git log）：ImageViewer 页逐控件校准——探针 `t47_imageviewer.cpp`
    （collections 同构布局 + 两事件滚轮 + 旋转态）：**Qt 采样是最近邻**
    （DGraphicsPixmapItem 在 m11<1 时 `QPixmap::transformed(ts, Fast)` 预缩放整图再
    1:1 绘制、transformationMode=Fast；上采样/旋转走 painter 最近邻）；采样下标照
    raster `fetchTransformed` 的 65536 定点（fdx=int(inv*65536)、fx0=int(inv*0.5*65536)、
    px=(fx0+x*fdx)>>16，对 grab 12870/12870 唯一样本命中）；显示原点整数吸附
    （图片小于视口 floor(indent)、大于视口 qRound）；fitToWidget 等缩放早退不复位平移、
    autoFit 判定用原图尺寸、endCrop 保持缩放、resetCrop 保留旋转；滚轮一格 =
    gpui `Lines(3)` = 120°（旧按 120/行过冲 3 倍）→ 1.2^0.5、锚点取整且基于吸附矩形。
    验收：fit 亮/暗与 golden 视口区**逐像素 0 差**、实机两格滚轮 vs Qt 两事件 grab 0 差、
    旋转 90/180 mean 0.87/1.51（旋转采样相位）、复位 0 差；cargo test 322 绿；
    oracle ImageViewer 亮/暗重截；TSV pass；click_tour ok。**M8 完成**（六页全 done）。
  - T49（提交见 git log）：ToolTip 页逐控件校准——collections 的两个 DArrowRectangle 都是
    **FloatWidget**（QGraphicsDropShadowEffect）；**1px 描边是半覆盖**（Qt 笔居中于路径，
    有效 α13；旧 25 → 边界 220 vs oracle 235）；**阴影是高斯**（blur 20 → σ≈5、边缘
    α≈12、~8px 衰减；旧 16 层合计 24 → 深一倍/扩散 25px），改按正态 CDF 标定分层；
    **DToolTip 屏上是 QTipLabel**（应用字体 16px 而非 T7、宽=advance+6、高=行高24+4、
    悬停 2s、卡片顶=按钮底+9）。验收：描边环+阴影 diff 四向 meanΔ0.63–0.97、音乐泡
    0.87 亮/0.30 暗、卡片边带 0.32–0.40；cargo test 322 绿；oracle ToolTip 亮/暗重截；
    TSV pass；click_tour ok。**M9 进行中**（1/9）。
  - T50（提交见 git log）：Dialog 页逐控件校准——探针 `t50_dialog.cpp`（plain/icon/kinds/input
    四对话框 × 亮暗；activate+250ms 事件泵、隐藏 DBlurEffectWidget 后 render 到 Window 预填图）
    + `t50_about.cpp`（DAboutDialog / DLicenseDialog 列表→clicked 详情）+ 实机 `t50_live.sh`
    （滚动取证；指针必须放页面左边距，否则会滚到 About 右列内层 scroll）。**关键真值**：
    ① **字号整体 +2**：DFontSizeManager 基准表 {40,30,24,20,16,14,13,12,11,10,8} + (app 16px−14)
      → T4=22/T5=18/T6=16/T8=14/T10=12（旧实现按 16/14/20/12/10）。DDialog 标题行 27、正文 24；
      About 标题/产品名 18（标题行 27、产品名行 26）、tips 12/行 18、正文 14/行 21；
      License 名称 22 Bold/行 32、版本版权 16 DemiBold/行 24、正文 16/行 24、列表行文本 16。
    ② **按钮高 36**（DIALOG::BUTTON_HEIGHT=28 在 ddialog.cpp 中未被引用——任务标题的 28 假设
      不成立）；Normal QPushButton 36 高（1px bevel+渐变沿用 T37 结论不复刻，masked 残差 0%）、
      Warning 文本 #FF5736、Recommend 取 Active accent #1F6EE7 渐变——三态色与 oracle 一致；
      **两字 CJK 按钮文本插 U+00A0**（`DDialog::insertButton` 的 QChar::Nbsp → 「取 消」「授 权」）。
    ③ **关闭钮 X 墨迹 10×10**：DCI window_close；12px 画布端点内缩 0.75→**1.6** + 1.2 笔宽
      （旧墨迹 12×12），bbox 350..359/20..29 与 Qt 同，端角 AA 196/188 vs 161/190、核心 75 vs 80。
    ④ **DInputDialog**：DDialog + 10 间距 + DLineEdit 36 + 取消/确定（Normal，Confirm 默认）；
      有文本时 Qt 清除钮常驻（QLineEditIconButton 26×22：白圆 14 + 8×8 X #838C9C）→ 在
      InputDialog 内叠加/点击清空（gpui-kit Input cleanable 仅悬停显示且无白圆底，不符）。
    ⑤ About/License 预览：0.75 卡 405×218、0.8 卡 720×640；License 列表行 0.8 后高 32、文本左 16、
      row0/row1 底色 241/234 与 oracle 相同；详情 0.8 与原生×0.8 逐带对齐（名称 ink y 66..84 vs
      66..84、各行 ±1–3px）；About 原生右列 Version/6.0.19/Homepage/链接/Description 逐带对齐。
    验收：cargo test **322 绿**；oracle Dialog 亮/暗重截；TSV pass；click_tour ok；
    masked diff（遮文本/图标）restore 1.05%、input 2.70%（按钮=探针无中文翻译 Cancel/Confirm）、
    About 8.55%（残差=文本栅格化+logo AA）；**M9 2/9**。
  - T51（提交见 git log）：Message 页逐控件校准——探针 `tools/probe/t51_message.cpp`
    （临时/常驻 × 亮暗：几何 + 子控件 dump + 6px 阴影环四向剖面 + 关闭钮 32×32 像素矩阵；
    `--anim` 无法开启：`setAttribute(HasAnimations, true)` 被 DConfig 只读拒绝）。
    **关键真值**：① Qt 的 DDrawUtils 阴影内部再 ×0.3 + 大半径模糊 → 6px 边距里可见环
    峰值仅 **α4/255**（light 自控件边 248,247,246,245,244,244；dark 37,37,37,37,36,36；
    顶边 Δ1）——旧实现 α0.25 直画峰值 Δ29（重 7 倍）；改 `FLOATING_SHADOW_ALPHA=0.034`
    后左右带 246,246,245,245,244,244 / dark 36,36（maxΔ2）。② **radius 余量 18 归动作
    按钮**（DPushButton sizeHint 92 → 拉伸 110，文本保持 304）；无按钮归文本（临时
    160→178）——旧实现恒给文本 → 卡片 511 宽（比 Qt 窄 8）且行溢出 8px；常驻 519×64 =
    6+8+30+5+304+5+110+5+32+8+6、临时 241×58。③ 关闭钮照
    `window-close_round_30px.svg`：light 白圆 r11.5 + 1px 黑5% 描边（白区 24×24）+
    1px 阴影环；dark 黑8% r11 + r10.5 **竖向渐变 #7A7A7A→#626262** + 1px 白3%；X 是
    填充路径（墨迹 8×8、核心覆盖 0.94）；旧版 flat #6E6E6E/白区 22/X 核心 169。
    ④ 动画分支间距：布局 spacing 恒 5，icon→label = addSpacing(10)+5 = **15**
    （`spacing.cpp` 实测 Fusion 6→16，DTK 5→15），其余 5；宽度只 +10。
    验收：`cargo test --workspace` **324 绿**（+2 测试）；oracle Message 亮/暗重截；
    TSV pass；click_tour ok；遮文字/图标/按钮文字/关闭钮后仅剩窗口底行 519px（页面边缘
    伪影），其余 **0 px 超阈 maxΔ4**；实机点按临时/堆叠消息：卡片 129/193/161 宽与公式
    一致、新在上旧在下、逐条居中。**M9 3/9**。
  - T52（提交见 git log）：Drawer 页逐控件校准——DHeaderLine 30/38 墨迹位置逐像素一致；
    DDrawer 分隔线 3px 槽/10% 前景、边框圆角非文本区 0 px 超阈；**两个 header 变体的
    setFixedWidth(整卡宽) quirk**（右内容 +2px，DRAWER_HEADER_BLEED）；**箭头 = dtkgui
    内置 go-up/go-down_12px.svg 原生 12px 折线**（miter 轮廓自绘，墨迹 12×7，XDG bloom
    24px 版只有 9×5）；底分隔线 setExpandedSeparatorVisible(true) 即时 show() quirk；
    动画 400ms InQuad 探针实测；组互斥实机验证。cargo test 328 绿；oracle Drawer 亮/暗
    重截；TSV pass；click_tour ok。**M9 4/9**（下一可用 T53 Effects）。
  - T53（提交见 git log）：Effects 页逐控件校准——探针 `tools/probe/t53_effects.cpp`
    （圆环三态 × 亮暗含笔帽判定 `t53_arc_cap`、水波 150/120/100 手摆 33ms 定时器到
    91/183/273 tick、跑马灯 t0/每 250ms 采样；`t53_icon_dump` 证内置 SVG 非等比拉伸、
    `t53_water_phase` 判首 tick clamp）。**关键真值**：① QPen 默认 **SquareCap**——前景/
    背景两弧在共享端点各外伸 lw/2，重叠出暗带（旧 Flat 实现 = `[flat]` 输出）；圆环
    QRect setWidth/Height 缩 w−2(lw−1)、setTop/Left 保持 right/bottom → 100/lw3
    span [2,96]（中心 49、半径 47）。② 水波渐变是**预乘**色（Qt y20 = (53,40,254)）；
    改为 canvas 不透明预乘 2px 横带后消除「圆角 div AA + 路径 AA」边环；气泡 x 用源码
    字面量 **3.14**（非 PI）、reset 为 `>value→0`（非取模）；文字盒照 QRect 整数
    moveCenter/moveLeft（60% 68×88@(33,32)、99% 54×70@(27,26)、100 60×52@(21,25)；
    value==100 无 %）。③ DTickEffect 每帧 qRound 整数吸附 + 副副本落后 len；新增
    `content_length()`（Qt 长度 = 内容 widget 自然宽，可超视口——MPRIS 长标题；旧按
    视口宽会让两份副本重叠重影）。验收：遮文字 meanΔ 亮 圆 0.851/0.443/0.294、水
    1.723/1.322/1.463；暗 0.639/0.309/0.211、1.378/0.945/1.023（>12 全为环/波面 ±1px
    AA）；实机 tick 两帧平移 35px 且重叠区逐像素 0 差；cargo test 329 绿；oracle
    Effects 亮/暗重截；TSV pass；click_tour ok。**M9 5/9**。
  - T54（提交见 git log）：Menu 页逐控件校准——探针 `tools/probe/t54_menu.cpp`（亮暗两轮：
    QMenu 几何/字体 advance/actionGeometry/文本墨迹/hover 填充与圆角矩阵/箭头灰度矩阵/
    分隔线行/面板边框与阴影剖面/红白底半透明测试/QLabel ScaledContents 对比/描边 path grab）。
    **关键真值**：① 面板 188×308 = 上下 padding 8×2 + 9 项×32 + 2 线×2；宽 =
    `max(162, 文本 + 60)`（子菜单项 +12；最长「以管理员身份打开」advance 128 → 188）；
    radius **12**、1px 8% 边框画在客户区外（light 230/252、dark 51/37）；面板 =
    window α0.3 叠窗口模糊底（白底合成 252、红底 (252,74,74)）。② 文本 16px 纯黑/纯白
    （BrightText），笔位 = 面板左缘 +32（墨迹 33），`textRect y+3` 高 24；hover 高亮块
    176×32 r6、Highlight + HighlightedText；分隔线 2px、左右缩 6（10% 黑 / 暗 5% 白）。
    ③ 子菜单箭头 = SP_ArrowEnter → SP_ArrowForward → **go-next 主题图标**（不是
    drawArrowRight 折线）：icon 盒 9×11 at 项右 −16..−8、项顶 +10（整数 center 语义），
    墨迹 **4×9** 在盒内 x3..6/y0..8。④ 四卡静态图：Qt QLabel ScaledContents =
    QPixmap::scaled(SmoothTransformation) = **Hamming 窗 sinc**（support=1×scale、
    归一化；预乘/先合成等价），必须先合成到页底再缩放，否则透明黑渗色。实现：
    `TitlebarMenu::render` 用 `menu_width_for_items` + `measure_text_width`（与绘制同字体
    TAB_FONT_FAMILY）定宽；item 改 items_start + 文本 mt3（`MENU_TEXT_TOP`）、
    `MENU_TEXT_INSET` 27→26；箭头 canvas 按 go-next 墨迹重绘（盒顶 +10、path
    (3.8,0.5)-(6.2,4.5)-(3.8,8.5) @1.2px）。实机复测：面板边框 (625/812)×(444/751)=
    188×308、item0/4 墨迹 (33,16..110,31)/(34,144..158,159) 与 Qt **逐像素同位**、
    hover 块 (6,72 176×32)、分隔线行 644/710、箭头墨迹 4×9；暗色面板 37/边框 54/
    分隔线 48/highlight #024CCA。四卡静态图 opaque 区 vs golden meanΔ 0.32。cargo test
    **330 绿**；oracle Menu 亮/暗重截；TSV pass；click_tour ok。**M9 6/9**
    （下一可用 T55 Window）。
  - T40（提交见 git log）：ProgressBar 页逐控件校准——500×40/无文本 500×16、槽
    ObviousBackground（禁用派生）、**逐列实色 sRGB 渐变**（绕开 gpui-pre-wgpu 渐变
    着色器端点双重编码 bug）、有文本右直边/无文本右圆帽、文本切换点=填充右缘、
    默认左对齐；亮色 meanΔ t0 1.03/t45 1.94/t62 0.24/t100 1.42/禁用 0.62，彩色四色
    3.3–3.8（残差=文本栅格化 + 圆帽 AA 少量）；探针 `t40_progressbar.cpp`。
  - T41（提交见 git log）：Spinner 页逐控件校准——真值探针 `t41_spinner.cpp`
    （DSpinner 16/32/48 连续帧 + 冻结帧；DIndeterminateProgressbar 300×35 停 timer/
    animation 后手摆 slider/spot 至确定位置，亮暗两轮）。关键发现与落地：
    ① **本机 `enableDtkAnimations=false`**（DConfig 默认 false，探针
    `animations=0`）→ 不确定条**不画光斑**（s75 五个 spot 位置逐像素相同），
    实现改为默认无光斑、`spot(true)` 保留动画开启分支；
    ② 菊连续帧相位差**恰 14°/30ms**，27 圆模型（ir=r/4×1.1、orbit=r-ir、10° 拖尾、
    120° 组距、整数 alpha 255/76/38/25/12/10/7/5/2）拟合 mean|Δα| 0.022；
    ③ **gpui `paint_quad` 会吸附设备像素**（window.rs `snap_bounds`）→ 分数坐标的
    拖尾小圆被量化成方块/抖动；菊改用**填充路径**（四次三次贝塞尔，与 Qt addEllipse
    同构）+ Slug 解析覆盖率，逐像素差 meanΔ 亮 0.71/0.59/0.47、暗 0.71/0.51/0.47；
    ④ 不确定条描边：轨道 1px 笔居中于边界、外半被控件裁掉 → 内侧 1px **半覆盖**
    （α/2）；滑块笔跨边界 → 内环+外环各 0.5 覆盖（吸附后等价探针 x=74/75 各 0.4），
    300×35 亮暗条 diff meanΔ 0.25/0.23（残差=四角弧线 SDF AA vs Qt 扫描线）；
    ⑤ 光斑终点 = `rect().right()` = **w-1**（原 w 偏 1px）；gallery `--screenshot`
    冻结相位（菊 14°=Qt 首 tick、滑块 x=75）保证回归截图可复现。
    验收：cargo test 313 全绿；oracle Spinner 重截；TSV pass；click_tour Spinner ok。

  - T55（提交见 git log）：Window 页逐控件校准——探针 `t55_window.cpp`（四杆 + hover/press
    ×4 钮 + 实时 DMainWindow + 阴影剖面 + QMenu 几何，亮暗两轮；工单里的「18 圆角」按
    运行时 `windowRadius()` 修正为 **12**，独立 ExampTitlebar 才是 18）。关键真值：
    ① 三键字形 = DCI 3x 图层经 Qt `SmoothTransformation` 缩放 = **整数比面积平均**（3×3
    盒式平均逐像素吻合；GPU 双线性不对），CPU 预缩放后 1:1 贴图；
    ② hover = 10% 前景叠 Base（亮 #E6E6E6 / 暗 #3D3D3D，整 50×50，顶/底行再叠标题栏
    1px 边框 → 219/59），press 在该底色上把字形改画 Highlight（亮 #1F6EE7 / 暗 #024CCA）；
    实机亮态 hover/press 与探针 **meanΔ 0 / max 0–1**；
    ③ 图标槽 42（x=10+32）、侧栏钮 48（x=47..95）、左区间距 5；三键 50×50 右缘贴齐；
    ④ bar2 字幕是应用默认字重 Regular 16px（全局 Medium 会让字宽累计 +18px），
    `addWidget(AlignLeft)` 的左区被钳在 325=530−200−5，QLabel 不换行、越界截断；
    ⑤ 顶窗壳：1px 8% 边框**画在内容之上**（不挤布局）、DShadowLine 是 **黑色** α .03/.10
    渐变（SVG 无 fill；暗色不是白叠层）、侧边栏分隔线在 x=199（DVerticalLine 是侧栏最后一列）、
    菜单 popup 在标题栏底 −1（y=49）；⑥ 探针深色 frameBorder 是 DPaletteHelper 缓存伪影
    （38），实机 collections 深色 = 61，以实机深色截图为准（known-issues T55）。
    验收实测：四杆 vs 真值亮/暗 bar1/3/4 meanΔ 0.3、bar2 8.7（背景叠色 + SVG 图标 +
    文本光栅化边界）；cargo test **333 绿**；oracle Window 亮/暗重截；TSV pass；
    click_tour Window ok。
- **T56（Widget 页，2026-11-30）**：探针 `tools/probe/t56_widget.cpp` 把 QCalendarWidget 固定成
  golden 的 **392×337** 后与 golden **0 像素差**，据此重写页面自绘（推翻 T32 的 391/55.86、
  16px Bold、年弹层三结论；非本月是 Disabled Text 不是 PlaceholderText）。逐像素对探针：
  日历亮 **meanΔ0.78** / 暗 **0.77**（gt12≈4k，均为 16/18px 文本 subpixel-AA 差异；亮度通道
  与 oracle 重截逐像素 0 差）、导航 hover 1.27 / press 0.73（底色/字色逐像素一致）、年编辑框
  3.45。交互实测：月菜单 162×400（暗 meanΔ3.0，面板色是 T54 已知窗口色近似）、年编辑器
  聚焦/全选/输入/↑↓/Enter/Esc、翻月/选日/外点关闭。cargo test **335 绿**；oracle Widget
  亮/暗重截；TSV pass；click_tour Widget ok。**M9 8/9**（下一可用 T57 FileDialog）。
- **T57（FileDialog 页，2026-11-30）**：golden 逐像素重校（1x dpr 技巧，不引入窗口阴影/内容数据差异）。
  推翻 T27 五处：①**无边框**（9% 边框是误读，内缩内容 1px）；②卡片 197.5×194/圆角 12/间距 24·29
  → **198×197.5/圆角 21/23.7·23.8/边距 23.6**（24 边距下四列公式只剩 3 列，golden 是 4 列）；
  ③页脚 141.5/标题行 52/底距 11.5 → **143/53/12**（有格式行 197，顶 461）；④侧栏 42 行高/列表顶 60
  → **42.25/62**（分隔线 442、胶囊 104..146.5），文本色 #536076→**#414D68**，组间分隔是 2px 布局
  槽不是 1px 覆盖线；⑤滑杆 136×18 右 24 → **143×29 右 18、点距 3.5、ratio 0.517、手柄 23×29 圆角矩形**
  （旧实现未按预览缩放 → 物理点距 4.67/手柄宽 32；paint 闭包丢弃 CubicTo 导致手柄从未画出）。
  另：工具条图标 20 盒中心 y28.5 + 列表 4 线/详情「空心框+两行」/网格四块 6×6；侧栏 11 图标按
  golden 重绘（实心房/胶片/双音符/下载横线+V/三竖线垃圾桶）；home 钮手绘旧版 bloom 插画近似；
  名称框去掉容器 16px 内垫（文字墨迹 98 对齐）、清除钮右距 7、页脚标签去掉 -2 补偿（墨迹 14）。
  1x diff 4 轮：全 body mean 12.54（内容区 19.8 = 真实目录数据/图标素材差异）；工具条 2.30、
  侧栏 7.90、页脚 4.38（残差均为字体栅格化/图标 AA）。实机 DDE 文件对话框是新版 UI（960×540）
  → 不可作真值，仍以 collections 截图为准（known-issues T57）。cargo test **335 绿**；oracle
  FileDialog 亮/暗重截（oracle.sh 截图超时 25s→90s，深色首栅格化 29 个 128px SVG 实测 29s）；
  TSV pass；click_tour FileDialog ok。**M9 9/9 完成**。
- **T58（Icons 页，2026-11-30）**：探针 `tools/probe/t58_icons.cpp`（12 个 bloom DCI × 亮/暗
  × 1x/2x、合成 4 角色 DCI、8 个符号 DCI、14 个 XDG SVG 文件）+ dump 例
  `icons/examples/t58_dump.rs`。**关键真值**：① **DCI 缩放 = 面积平均**（Qt 6.8
  `QImage::scaled(SmoothTransformation)` 对 288→32 实测 ≡ Imlib2 盒式核：面积 0.39 /
  Hamming 1.29 / Lanczos 3.57 / 双线性 2.56 meanΔ）→ `resize_rgba` 改两遍可分离面积平均
  （缩小）/双线性（放大）、预乘 alpha；旧 Lanczos 4.3 → **0.33（亮）/0.28（暗）**，
  2x 0.27。② **DCI 默认 palette = dciPalettle()**（FG=windowText/BG=window/HL=highlight/
  HFG=highlightedText）；符号 DCI 是 role-0 白色蒙版，不传 palette 白底白图 →
  `DtkIcon` 默认派生，显式 `.palette()` 优先；符号行 24px meanΔ 0.12/0.10。③ **XDG SVG
  不染色**：DTK 6.7.47 `XdgIconLoader::followColorScheme=false`（`DIconTheme::findQIcon`
  与 `QIcon::fromTheme` 同为内嵌 #536076，亮/暗一样；golden 工具条图标亦 #536076）→
  `rasterize_svg` 默认原样；显式 `.color()` 才按 DTK 机制**替换** `<style
  id="current-color-scheme">` 内容（#RRGGBBAA、仅 Text/NeutralText/Highlight），旧
  usvg style_sheet 追加被内嵌 style 覆盖而完全无效。④ 节点匹配用**逻辑** iconSize（不是
  ×dpr），新增 `IconSet::try_match_node` 返回节点尺寸，画布 =
  round((iconSize+2×maxPaddings)×pixmapScale×dpr)；层先缩放再合成。⑤ 页面：新增符号行、
  SVG 改 14 固定名单（旧 read_dir 扫描顺序不稳）、palette 演示扩 4 角色（颜色须放进对应
  `DciIconPalette` 槽位）；合成 4 角色 DCI Qt vs Rust **逐像素 0 差**。验收：cargo test
  **341 绿**；oracle Icons 亮/暗重截；TSV pass；click_tour Icons ok。**M10 1/4**。
- **T59（SizeMode 页，2026-11-30）**：探针 `tools/probe/t59_sizemode.cpp`（两模式
  DStyle/QStyle pixelMetric 全表 65 项 + 22 控件 sizeHint + DDialog/DFloatingMessage 子控件 +
  HiDPI 1.25/1.5/2 读数）。**关键真值**：① `PM_ButtonMinimizedSize` 24/36 是**最小高**，
  实际 QPushButton 36/28（行高+4、横向 padding 14/12）、QLineEdit 36/30（行高+6）、
  DIconButton 36/28（icon+12）、DSpinBox 40/34、QProgressBar 40/36（无文本 16/12）、
  DSlider 行高 32/28、DSwitchButton 58×32/48×28、DTabBar 40/32（标签宽基数 50/46）、
  DMenu 188×114/180×114、DTitlebar 50/40、DDialog 按钮 36/28 + 竖线 30/20、
  DFloatingMessage 207×58/184×42。② 发行版 Qt 补丁还改 QCommonStyle：
  `PM_TabBarTabH/VSpace` 16/12、`PM_MenuButtonIndicator` 普通 **12**（旧表 14 错）、
  `PM_MenuVMargin` 恒 8（源码 18 分支未生效）。③ HiDPI 实测：dpr1.5 逻辑 100×50 →
  grab 150×75、1px 线 → 2 物理行（round）、DCI 16px → 20/24/32 @1.25/1.5/2。
  落地：`sizemode.rs` 真值表补全（固定值 + 控件级公式）；gallery 修正紧凑按钮/输入/
  图标钮/档位/进度/滑条/标签条/菜单宽；SizeMode 页改双表（PM 指标 16 行 + 控件 sizeHint
  10 行）+ 样例实时标注 + 切换器上移。验收：cargo test **344 绿**；oracle SizeMode
  亮/暗重截；TSV pass；click_tour ok；实机点按普通↔紧凑，样例 36→28/30→36 等即时切换。
  **M10 2/4**。
- **T60（LCDNumber 页，2026-11-30）**：探针 `tools/probe/t60_lcdnumber.cpp`（Filled/Flat/
  Outline × 亮暗）+ `t60_lines.cpp`（单线标定）。**关键真值**：Qt 的 1px 浮雕线是 cosmetic 笔
  （QPen width 0 → `fast_pen`，AA 也走 `QCosmeticStroker::drawLineAA`）：16.16 DDA 每列/行
  把恰好 1.0 覆盖率按 1/256 分摊到相邻两像素（45°=0.5/0.5），首末列按 alphaStart/End 缩放、
  方帽外伸 0.5px；gpui Slug 的面积覆盖给 0.35/0.7/0.35 三像素带 → 斜边 33 px >40（meanΔ1.7）。
  落地 `gallery/src/lcd_raster.rs`：填充=逐像素 Sutherland–Hodgman 裁剪面积、浮雕=逐边
  `drawLineAA` 移植（`(x+0.5)×scale`、1px 笔恒为设备像素）、RGBA 位图 + `img()` 1:1 与
  参数缓存。验收：82×64 对 Qt 探针 **亮 meanΔ0.015/max2、暗 0.009/max1，>4/>40 均 0**
  （golden LCD 区域同样 0.0154/max2）；LCD 外页面像素 0 变化；cargo test **347 绿**；
  oracle LCDNumber 亮/暗重截；TSV pass；click_tour ok。**M10 3/4**。
- **T61（全量回归收尾，2026-11-30）**：`bash tools/oracle.sh --all` 重截 Qt `collections`
  16 页 golden + gallery 25 页并重生成 `regression-report.md`：**16 通过 / 0 占位 / 0 缺失**，
  25/25 截图非空、进程退出码全 0。`cargo test --workspace` **347 全绿**
  （widgets 281 / icons 25 / theme 20 / gallery 21）。深色全套：
  `tools/regression-shots/dark/` 由 21 页补齐为 **25 页**（新增 Slider/Spinner/ProgressBar/
  Edits），其余页重截与历史基线对照。文档：README 补 M6–M10 里程碑、测试数（347）、
  T58 图标语义（XDG 默认不染色、DCI 面积平均滤波、逻辑 iconSize 匹配）；known-issues
  更正图标小节、ScrollBar 条带口径，并新增 T61 收口清单（本轮已消解/仍在册边界）。
  复截确定性抽查（新图 vs HEAD 基线）：ProgressBar/Icons/Widget/LCDNumber/SizeMode/
  ImageViewer 超阈 ≤9 px 或 0；Button/Window/Dialog 的差异集中于图标（T58 palette）；
  Edits/FileDialog/ListView 差异来自 T38/T57/T58 已改页面；ScrollBar/Tree/RubberBand/
  Menu/TabBar 的 ~130–190 px 全在截图底行 y≥743（窗口底边伪影），无整页错位/错页。
  **M10 4/4，第二轮计划完成**。

## 关键规格速查（实现时直接对照，勿重新调查）

- **调色板真值**：`.reference/dtkgui/src/kernel/dguiapplicationhelper.cpp` L793–867 四张表（light_qpalette/dark_qpalette/light_dpalette/dark_dpalette）。关键值：Window `#f8f8f8`/`#252525`、Base `white`/`#282828`、Button `#e5e5e5`/`#444444`、Highlight `#0081ff`/`#024CCA`、HighlightedText `white`/`#F1F6FF`、Text `rgba(0,0,0,.70)`/`rgba(255,255,255,.70)`、TextWarning `#FF5736`/`#E43F2E`、ItemBackground `rgba(0,0,0,.03)`/`rgba(255,255,255,.05)`、TextTips `rgba(*,*,*,.60)`、FrameBorder `rgba(0,0,0,.05)`/`rgba(255,255,255,.1)`、PlaceholderText `rgba(85,85,85,.4)`/`rgba(192,198,212,.4)`、ObviousBackground `rgba(*,*,*,.1)`。派生规则：Disabled=blendColor(原色, window×alphaF) light .6/dark .7；Inactive light .4/dark .6；toColorType 亮度阈值 `Y=0.299R+0.587G+0.114B`，`round(Y*255)>191` → Light。adjustColor：HSL/RGB/Alpha 各 ±100，正向 `(max-base)*inc/100+base`，负向 `base*(1+inc/100)`。
- **像素规格**：`.reference/dtkwidget/src/widgets/dstyle.cpp:1645-1725`。PM_FrameRadius 6/8（紧凑/普通）、PM_TopLevelWindowRadius 18、PM_ContentsMargins/Spacing 10、PM_FocusBorderWidth 2、Switch 轨道 24×20/30×24、PM_ButtonMinimizedSize 24/36、ToolTip 宽 300、FloatingWidget ShadowRadius 4/8。对话框：DEFAULT_WIDTH 380、BORDER_RADIUS 4、BUTTON_HEIGHT 28（dialog_constants.h）；BUTTON_HEIGHT 22（dconstants.h）。字号 DFontSizeManager T1–T11（dstyleoption.h:165；基准表 {40,30,24,20,16,14,13,12,11,10,8} + 应用字体−14，本机 +2 → T4=22/T5=18/T6=16/T8=14/T10=12——T50 实测）。
- **DCI 格式**：容器在 `~/work/repo/dde/dtkcore/src/dci/ddcifile.cpp`（magic `"DCI"`3B+0 填充、version 1B、fileCount 3B LE 小端、每节点 72B=type1+name63(0 填充)+size8 LE；symlink data=目标路径；目录内子节点按名排序）。包内布局与匹配在 `.reference/dtkgui/src/util/ddciicon.cpp`：`/<size>/<mode.theme>/<scale>/<layer>.webp`，mode∈normal/disabled/hover/pressed，theme∈light/dark，层名属性链 prior→format[.alpha8]→[Np]→palette(role 或 role_h_s_l_r_g_b_a 8 段)；匹配权重 mode+2/theme+1，mode 可回退 normal，**theme 不跨亮暗回退**；HiDPI 取 `imagePixelRatio>=ceil(dpr)` 层否则最大层。palette 4 角色 Foreground/Background/HighlightForeground/Highlight（ddciiconpalette.h），SourceIn 着色 + adjustColor 层微调。动图 DDciIconPlayer 逐帧。
- **图标查找链**：`.reference/dtkgui/src/util/dicontheme.cpp` L230–315。路径序 `$XDG_DATA_HOME/dsg/icons` → `$DSG_DATA_DIRS`（空则 `/usr/share/dsg`）+`/icons` → 应用内资源；名字降级 `组/name.dci`→`name.dci`（无组）→无主题→built-in 兜底。引擎优先级 DCI→builtin→XDG→原生；XDG SVG 对 `.ColorScheme-Text/.ColorScheme-Highlight` 注入调色板样式表。
- **gpui-kit 扩展点**：ThemeRegistry JSON 热重载（`apply_config`）；`AssetSource::load(path)` + `Icon::default().data(bytes)` 字节直喂；单色 SVG 自动染色（alpha mask）；多色图走 `img()`。Ely-GPUI-Components（`.reference/ely-gpui-components`）与 gpui-kit 同 gpui-pre 快照可同窗共存，palette 36 角色 + 73 token 的组织方式值得参考。
- **视觉基准**：Qt 原版截图 `.reference/dtk-collections.png`；oracle 工作流已验证：`wmctrl -l` 定位窗口 → `xdotool windowactivate --sync` → `scrot -a X,Y,W,H`。
- **DArrowRectangle/DToolTip 规格**（T20 C++ 源码 + oracle）：DArrowRectangle 默认 radius 3、margin 5、箭头 Top/Bottom 12×8、Left/Right 16×16（构造按方向改）、圆角箭头样式 40×24（`setRadiusArrowStyleEnable`）、1px 描边 rgba(0,0,0,25)、阴影 blur 20 offset(0,5) rgba(0,0,0,.1)。FloatWindow+DXcb（默认构造）几何 = 内容 + 2×margin + 箭头（oracle：内容 89×24→99×42 Bottom、62×24→88×34 Left、圆角 101×24→111×58），内容偏移 = margin +（箭头侧 arrow_height），body 即控件矩形；路径四向：Left/Right 只圆远离箭头的两角（箭头侧方角 + 三角尖点，base ±arrow_width/2），Top/Bottom 四角圆 + 箭头 notch，radius clamp 到 h/2−arrow_height；圆角箭头为三段三次贝塞尔（控制点 corner±arrow_h、arrow_w/4.5，两侧小圆角）。DToolTip = DTipLabel（无箭头、无边框）：T7=13px、TextTips 60%、居中、sizeHint = 文本宽 + PM_FrameRadius（8/6）、高 = 行高；屏上是 Qt::ToolTip 窗口（窗口底色 = Window 角色、平台圆角 8 + 阴影），约 2s 延迟出现。gpui 实现用阴影预留边距 25（blur+offset）容纳 path 描边分层阴影。
- **DFloatingWidget/DFloatingMessage/DMessageManager 规格**（T21 C++ + oracle）：DFloatingWidget 圆角 18（PM_TopLevelWindowRadius）、阴影 radius 8/4、offset (0,4)/(0,2)、rgba(0,0,0,.25)、阴影边距 (r+off)/2 = 6/3、body 为 QPalette::Window；CT_FloatingWidget = 内容 + 2×margins（宽再 `max(2r, content+r)`）。发行版 `ENABLE_ANIMATIONS=0`（DConfig enableDtkAnimations）时无 1px 描边、间距 5、贴父底；动画开启时描边 light 黑 12%/dark 白 10%、icon-label 追加 10px、内容底 = 父底 −50、400ms OutCubic 从父底中心 0×0 放大（源码为快照缩放）。DFloatingMessage：icon 30×30、QLabel 默认字体 16px/行高 24/Text 70%、动作按钮高 36（DPushButton）、关闭钮 32（window-close_round：白/深灰圆 r≈11.5 + 7px X #536076/#C0C6D4）；消息宽 = icon + 文本 + 18（radius 余量）+ 动作/关闭 + 间距 + 16 padding + 12 margins，高 = 最大子项 + 16 + 12（oracle 临时 201×58 @9pt、常驻 519×64 @16px）。DMessageManager：左右 margin 20、水平居中、BottomToTop（旧在下新在上，首条 y 最大）、Transient 快捷接口上限 3、定时器 4000ms、Resident 无定时器。
- **DDrawer/DHeaderLine/DSwitchLineExpand 规格**（T22 C++ + oracle）：DHeaderLine（DBaseLine）高 30（无内容控件）/38（`setContent` 后），左标题边距 10、右内容边距 14，标题 16px / 行高 24 / WindowText 70%（oracle 480 宽：label y=0 h=30/38，switch y=3）。DDrawer = DFrame（Base 底、1px FrameBorder、radius 8/6）+ header + DHorizontalLine 3px + ContentBox + 底部分隔线（默认随展开显示）：总高 = 2×border + header + 3 + (展开?内容:0) + (展开&&底分隔?3:0)；oracle 30+68 → 106，折叠 35，SwitchLine 38+36 → 82，ArrowLine 30+36 → 74。分隔线 3px（线在中间行），颜色 10% 前景（light #E5E5E5 on white / dark #3E3E3E on #282828）。DSwitchButton sizeHint 58×32（可见轨道 50×24 + 四周 4px focusRect），header 38 中 y=3、右边距 14（槽右缘 = 宽−14）。ArrowHeaderLine：DIconButton 12×12（go-down 收起 / go-up 展开），y=9（header 30）、右边距 14。展开动画 400ms `QEasingCurve::InQuad`（t²），ContentBox 高度 0↔内容高；`D_DTK_DISABLE_ANIMATIONS` 或不可见时直接切高度。DDrawerGroup：QMap<int,DDrawer>，addExpand 自动 id=max+1，onExpandChanged 收起其余已展开的抽屉，checkedMap 只记录最近展开（折叠不清空、移除不清理）。
- **DTabBar/DImageViewer 规格**（T18 oracle 实测）：条高 40、命中高 36（top=2）、绘制矩形左右内缩 6/上下 1（高 34）、圆角 8/6；宽=文本+50（无 close）/+60（closable）/图标再 +14+10；关闭槽 22×22 右距 3、仅选中/hover 显示、17px 圆；添加钮 36×36 加号 12；mask/flash `rgba(0,0,255,125)`，flash 500ms×3 圈（1→0,0→1,1→0）；插入位=指针在 tab 中心左→该下标否则+1，拖拽阈值 10。DImageViewer：scale 0.02–20、fit=min(vw/iw,vh/ih)、autoFit 判定 `width>=vw || height>vh`、滚轮 `1.2^(delta/240)` 锚点不动、±90° 换宽高、裁剪后旋转归 0、默认视口 550×350。
- **DCrumbEdit/DKeySequenceEdit/DIpv4LineEdit 规格**（T24 C++ + oracle，12pt=16px）：PE_PanelLineEdit 未聚焦 = Button 底（light #E5E5E5 / dark #444444）、无描边、radius 6/8；聚焦 = 2px Highlight 描边且内容不位移。DCrumbEdit：面板内边距 = radius/2+PM_FrameMargins(1)+2 = 6/7；QTextDocument margin 4 + 对象 LeftMargin 4/TopMargin 2 → 标签视觉原点 (15,13)；无 tag 胶囊视觉 text+2r−2 × fmH+2（26 高），有 tag = text+fmH+r−2 × fmH−2（22 高），圆点直径 fmH−4=20 位于 x+2、文字紧贴圆点右、右内缩 r；12 组竖向渐变（#ff7130→#db071d 等，Qt 随机、实现确定性轮转）；白字 16px/行高 24；回车按 splitter（默认 ","）切分、simplified、按文本去重；双击标签并入编辑缓冲、失焦自动 makeCrumb。DKeySequenceEdit：只读 QLineEdit + 右对齐 DKeyWidget；提示「Enter a new shortcut」13px TextTips；DKeyLabel 高 = 24 行高 + 2 边框 = 26、chip 间距 5、右缘距控件 8；浅底白 / 深底 #6D6D6D（失活向 Window 混 60%）、1px FrameBorder、底部 1px rgba(0,0,0,20)；文案替换 PgUp→PageUp/PgDown→PageDown/Return→Enter/Meta→Super；修饰键顺序 Meta/Super→Ctrl→Alt→Shift（Qt6 `Meta+Ctrl+A`）；最多 4 键。DIpv4LineEdit：外层 LineEdit（Button 底）+ 内嵌 DFrame（同色、NoFrame 不可见，内缩 radius/2）；四段等宽 74/74/75/74 + 5px 点、文字 16px Text 居中、无焦点蓝框（子段 noFocusRect）；段校验 `^(2[0-4]\d|25[0-5]|[01]?\d\d?)?$`（空/0–255，1–3 位）；全局光标 = 段前各计 len+1；段尾追加溢出自动跳下一空段；左/右跨段、句点/空格跳段、段首退格跳上一段末。
- **DMainWindow/DTitlebar/窗口壳规格**（T25 C++ + oracle light/dark 2064×828 @1x）：DTitlebar 高 50（紧凑 40，DConfig titlebarHeight 0<v≤100 覆盖）；Base 底；左图标 32（紧凑 24）居中于 48 槽（oracle 原点 (10,9)），侧边栏钮 48×48（DCI window_sidebar 14×12），中央标题 16px/行高 24/Text 70%，中央区按 updateCenterArea 整条居中（两侧内缩 = 对侧宽−本侧宽）；右侧每钮 50×50 右缘贴齐（菜单/最小化/最大化→restore/关闭，全屏在 max 后插 quit-full）。字形 = DCI window_* 内嵌 3x webp 图层（150×150 画布、SourceIn 按前景色着色），墨迹 1x：菜单 12×11、最小化 12×1、最大化 12×9、恢复 13×11、关闭 10×10、quit-full 12×12、sidebar 14×12。hover/press = 10% 前景叠层（oracle light #E5E5E5 / dark #3E3E3E），press 字形 Highlight。标题栏阴影 = DShadowLine 20px 渐变（SVG 峰 .03/.10，合成实测 light α.055 / dark α.12）；标题栏分隔线 1px 10% 前景（默认隐藏）。窗口壳：PM_TopLevelWindowRadius 18、1px 边框（亮度反转 alpha .08 → light 黑 8%/dark 白 8%）、阴影 radius 20 / offset (0,4) / normal α.35 / active α.60、四周 24px 客户端阴影边距；最大化圆角+阴影消失（边距保留），全屏连边距也归 0。全屏自动隐藏：标题栏高 0，鼠标 y<2 恢复、y>标题栏高收起（eventFilter HoverMove）。QMenu：Window 底、radius 8、1px 8% 前景边框、面板上下 padding 8、项高 32、项左右内缩 6、文本 16px 纯黑/纯白（oracle 实测非 70%）、文本左 27 右 23、hover Highlight + HighlightedText、分隔线 2px 10% 前景（宽同项）、子菜单箭头 4×9、阴影 blur 18 offset(0,2) α.10；面板出现在菜单钮左侧（右缘≈窗口右缘−7）。
- **DAboutDialog/DLicenseDialog 规格**（T26 C++ + oracle）：DAboutDialog 固定 540×290，DTitlebar 50（仅关闭钮），DDialog 标题 T5 Medium α.9 居中在标题栏下；内容左右/底 10；主体 HBox = 左列 stretch 2 / 20 / 右列 stretch 3（oracle 520 内容宽 → 200/300）。左列（上 10）：logo 128 被压到 106 高槽位、间隔 8、产品名 T5 Medium 居中 max 50 高、16、公司 logo、3、弹簧。右列可滚动（滚动条 hidden、wheel 生效）：Version(T10 Thin=10px/行高 15) / 版本(T8=12/18) / Features 链 + 9 / Homepage / 链接(T8 rgba(0,129,255,.9)) / 10 / Description + 280 宽换行文本 / 10 / Acknowledgements + 280 宽 / 10 / License + 280 宽（非空才显示）。**quirk**：两个 QScrollArea 被传入默认构造 QPalette（只把 Window 设透明），列内 QLabel 的 WindowText 变不透明黑/白（实测合成纯黑/纯白），不是 DPalette 70%；标题 α.9、产品名/正文 BrightText。红点 DRedPointLabel 10×10、左上 4×4 #FF0000 + 5% 黑描边。DLicenseDialog 固定 900×800：DTitlebar 50（透明底、无菜单、标题居中、左距 10）+ 标题栏与内容 5px（QLayout spacing）→ 内容 745；列表页 DListView 行高 40、文本左 20、行背景 ItemBackground 3% + 奇数行叠 AlternateBase（light 7/255、dark 12/255）、行圆角 8、右缘 10 的 12×12 槽内 5×10 chevron；详情页 QScrollArea 边距 20：名称 T4=20 Bold 行高 29、16、DHorizontalLine 3px 槽（1px ObviousBackground 居中）、16、版本/版权 T6=14 DemiBold 行高 20、40、正文 T6=14 行高 20；返回钮 DIconButton 36×36 at (10,7)、Button 底 radius 8、6×10 chevron。DLicenseInfo = JSON 数组（name/version/copyright/license 四字符串）+ 正文 `<search>/<license>.txt` → `/usr/share/spdx-license/<license>.txt`。
- **DFileDialog 规格**（T27 初测 + **T57 逐像素重校** collections `DFileDialog_1/_2.png`，1x 对齐：gallery `--scale 1.3888889` 让 0.72 预览回到物理 1.0，body 1074×658 与 golden 裁剪 (21,22) 同尺寸；截图 1116×702 另含 21px 合成阴影）：**窗口** 1074×658、圆角 18、**无可见边框**（golden 边缘只是白色圆角面与投影的抗锯齿；T27 的「1px 9% 前景边框」是误读，且会把内容整体内缩 1px）。**工具条** 58（#FDFDFD，下方 20px DShadowLine 渐变，峰值 α≈.024）：home 钮 36×36@(12,11) 旧版 bloom 插画（蓝渐变文件夹 + 白色相纸条红上缘 + 白奖章，墨迹 34×36）、返回/前进胶囊 86×42@(68,8) #E5E5E5 竖向渐变（chevron 中心 88/133，19×16 描边 1.6）、右侧图标中心 808/874.5/916.5/970/1045（y 28.5，墨迹：搜索 17×16 / 网格 14×14 四块 6×6 缝 2 / 列表 4 条线 14×13 / 详情「空心框+两行 12×13」/ 关闭 13×14；当前视图 Highlight 蓝）。**侧栏** 163.5 白底：11 项（最近访问/主文件夹/桌面/文档/图片/视频/音乐/下载/回收站/SnapDrop/计算机）行高 **42.25**、列表顶 62（分隔线实测 442；行距 42.25 由胶囊 104..146.5 与分隔线 442 反推）、选中胶囊 153×42.25 左 4 圆角 10 Highlight 白字、图标盒 22 左 16（中心 27）/ 文本左 48 16px **#414D68**；回收站与 SnapDrop 后各 2px 布局分隔槽（4% 前景，x=6 w=151）。**内容区** #F8F8F8 可滚动：卡片 **198×197.5 圆角 21** 白底（暗 #2D2D2D）、水平间距 **23.7** / 垂直 **23.8**、边距 **23.6**（24 会把四列挤成 3 列）、128 图标、标签 **14px**（不是 16）、文本盒顶 152（卡内绝对）；列表/详情行高 40。**页脚** #FCFCFC：顶线 1px、计数行 35（12px 居中 + 右距 18 的 **143×29** 点线滑杆：1.5×6 竖条、周期 **3.5**、蓝/灰分界 **0.517**、手柄 **23×29 圆角矩形 r10** #0081FF + 向下淡蓝光晕；预览缩放必须按 bounds/143 折算，否则物理点距 4.67/手柄宽 32）、标题行 **53**（20px Bold 居中）、名称行 42（标签左 13.5 宽 69 16px 墨迹 x14；编辑框 #E8E8E8 圆角 8、文字左缘 98（输入框自带内距，容器勿再加 16）、白底 26 清除圆钮右距 **7**；取消 151×42 渐变按钮、保存 154×42 渐变 #23B5FF→#0098FF 白字；按钮列 x=909 w=154）；有格式行时（_2）：名称/格式框加宽至 x=82.5 w=812.5、取消在名称行 / 保存在格式行（y=550/604）、格式行 y=604（圆角 8、右缘 14 的 down chevron）、页脚 **197**（143+12+42）。文本 #414D68（暗 #C0C6D4）、分隔线 4% 前景；标题近黑/白。
- **DCircleProgress/DWaterProgress/DTickEffect 规格**（T23 C++ + oracle）：DWaterProgress 最小 100×100；波层贴图 500% 宽×110% 高（SVG 383×115，浅 front #01C4FF/back #007DFF，深 #0172FF/#0031A7）；33ms 定时，front 左移 40%/s（越过 −4w 回 w）、back 右移 60%/s（越过 5w 回 0），公倍周期 25s；水面 y=(100−value−10)%×h；渐变圆 #1F08FF→#50FFF7 α.28；气泡 3 个 size 7/8/11、xSpeed −1.8/1.2/0.8、ySpeed 0.6/1.0/1.6，25×ySpeed %/s 上浮、sin 横摆 ±18·xSpeed+50、白 30%、仅 value>30；文本白色 value==100→35%h 居中、否则 40%h（数字框左 22.5%w 宽 max(文本,45%w)、% 字号减半）+ 椭圆遮罩；投影 rgba(1,153,248,.25) offset(0,6) blur12。DCircleProgress 默认 value 40、lineWidth 3、chunk cyan、bg darkCyan；圆环几何按 QRect setWidth/setHeight/setTop/setLeft 怪癖：lw3/100 → 路径 span [2,96]（中心 49 半径 47）、lw8/150 → [7,136]（中心 71.5 半径 64.5），非正方形为椭圆；弧 12 点顺时针 value%，背景弧 12 点逆时针补足；点击发 clicked。DTickEffect 内容快照画两份（p 与 p−size），时长 int(len/fixPixel)×1000ms（默认 30px/s），四方向（LTR/RTL/TTB/BTT），play/stop/pause/resume。

- **DRubberBand（T31 C++ + oracle 差分）**：`DRubberBand` 是 QRubberBand typedef；collections
  示例布局 = stretch + `DRubberBand.png` 550×356（`setFixedSize` + `ScaledContents`）+ 底部 30；
  交互 = press 记录原点并 show、move `setGeometry(QRect(origin,pos).normalized())`、release hide。
  QRect 宽高含右下端点（跨度+1）。oracle 实测 QRubberBand 绘制**只有 1px 描边、无填充**；
  描边色 = 调色板 Highlight（本机 accent `#1F6EE7`）×30% 不透明度（像素回归 (30,109,229)、
  α≈0.28）。静态图中的淡蓝框/勾选标记属于截图内容，不是控件。
- **DCalendarWidget（T56 探针实测；QCalendarWidget typedef，Qt 6.8 + chameleon）**：控件
  **392×337** = 7 列 ×56 + 导航 58 + 周标题 40 + 5×40 + 末行 39（`tools/probe/t56_widget.cpp`
  固定 392×337 后与 golden 13-Widget **0 像素差**）。导航 margins 9：prev/next **36×40**
  autoRaise（hover 底 = Button∓10L → light #CECECE / dark #565656，**内缩 1px + 圆角 8**；
  press 底 = #A3ABC3 / #30385F、字形 accent；图标 16×16 盒 @(10,12)、45° 折线 1.5px、墨迹
  x13..21 / y12..27）。月/年按钮 = TextOnly+PopupDelay：18px **Normal**（T5，不是 Bold）、
  文字 advance + 4 + 18×18 指示器（墨迹 12×7、盒内 x2..12 / y6..12）整组居中（组左 127 @
  「十一月」）；年按钮指示器比公式右 2px（探针实测）。周标题 40（16px，周一..周五 Text α178、
  周六/日 accent；底部 2px FrameBorder×0.05：light #F3F3F3 / dark #323232，左右内缩 9 →
  373 宽）。日期 16px 居中；本月 Text、非本月 **Disabled Text**（α71）、周末 accent；
  选中/今日 = 行高−2 的实心圆（38/37px，cell+(9,1)，文字 HighlightedText）。月按钮 =
  QMenu 162×400 锚在按钮 bottomLeft+1（面板纯色是 T54 已知近似）；年按钮点击 = 原位
  QSpinBox 108×40（行编辑 81 + 27 按钮列、2px ring adjustColor(Highlight,−10L)
  #1662D4/#0246B4、选中块 36×24 @(13,8)、文本 16px/24、分隔线 y=20、上下折线 1.5px、
  上半 +1 / 下半 −1）。初始日期 2026-11-29；首列周一，6×7 网格含前后月补位。
  页面 = White DFrame 面板 + 日历 + 50 + `DCalendarWidget.png` 550×406（ScaledContents）。
- **QLCDNumber（T33 Qt5 源码 + golden 实测；QLCDNumber typedef）**：示例 = 82×64、
  `setDecMode()` + `setDigitCount(2)` + `display("08")` + `setFrameShape(NoFrame)`；无边框、
  透明底（页面白底透出）。默认 **Filled 段样式**（`fill=1, shadow=1`）：段 = 前景
  `WindowText`（0.7 黑 → #4D4D4D 合成）填充多边形，外加 `QPalette::Light` #E6E6E6 /
  `Dark` #E3E3E3 的 1px 浮雕折线（同一顶点序列，按 LIGHT/DARK 切换 pen），painter 整体
  `translate(0.5,0.5)`。几何（`drawString` 整数除法，digitSpace=1）：`segLen=min(w*5/(n*6+1),
  h*5/12)`、段厚 `segLen/5`、步进 `segLen*6/5`、`xOffset=(w-n*adv+segLen/5)/2`、
  `yOffset=(h-segLen*2)/2`；82×64/2 位 → segLen 26 / 厚 5 / 步进 31 / 偏移 (12,6)，数字占
  26×54（含浮雕），两位间隔 6px。段号 0 上横、1 左上、2 右上、3 中横、4 左下、5 右下、6 下横；
  段 3 有 `width & 1` 修正（奇数厚内缘 y=l+w/2+1、x 7..18）。数字表：0={0,1,2,4,5,6}、
  8=全部、1={2,5}…（Qt getSegments，含 A-F/-/h/H/L/o/P/r/u/U/Y）。布局 = LCD + **30** +
  `DLCDNumber.png` 568×444（源图 1136×888 @2x 带 alpha，ScaledContents）+ 20；两项水平居中。
  **T60 补充（浮雕笔迹）**：1px 浮雕是 cosmetic 笔（QPen width 0）→ `QCosmeticStroker::drawLineAA`
  （DDA，每列/行 1.0 覆盖率按 1/256 分摊到相邻两像素；45° = 0.5/0.5；方帽端点外伸 0.5px），
  不是几何 1px 面积描边；gpui 侧须用 CPU 光栅（`gallery/src/lcd_raster.rs`）而非 `paint_path`。

- **新一轮已知重点（用户反馈 2026-11-29）**：
  - ① 整体渲染有**锯齿感**（vs Qt 平滑）：候选源——1px 描边整数坐标跨 3 行 AA（+0.5px
    修复法已两次验证：T31 RubberBand、T33 LCDNumber）、div border/quad 圆角、静态图
    ScaledContents 非整数缩放采样（如 DLCDNumber.png 568/1136=0.5 精确、DMenu.png 拉伸
    比例未知需检查）、BoxShadow 硬边界、文本渲染。**先量化再修**（edge_metrics）。
  - ② gallery 点击部分控件**崩溃**：`use_keyed_state` 事件回调 panic 已修一轮（T25，
    flags.rs 方案），仍有其他 panic；扫描手法 = xdotool 点击巡检 + `RUST_BACKTRACE=1`。
  - ③ 本机 accent = `#1F6EE7`（Qt 平台主题 Highlight 实测，T31/T32 已硬编码并记 known-issues）。

## 决策与死路（追加式）

- 2026-11-30 **T61 决策**（全量回归收尾：光/暗 25 页复截、报告口径、基线差异判读）：
  ① **两条独立管线**：`oracle.sh --all` 只做 Qt golden + gallery 亮色 + `--report`；
  深色必须另跑 `oracle.sh --gallery --dark --pages "<25 页>"`（脚本无 --all --dark 组合）。
  ② **取证顺序**：先 `cargo build -p gallery`（避免陈旧二进制，T52 踩过）→
  `cargo test --workspace`（347）→ `oracle.sh --all` → 深色 25 页 → 截图与 HEAD 基线逐像素
  对照 + 目视抽查。GUI 步骤全部后台串行，禁止并行。
  ③ **截图确定性已复核**：ProgressBar/Icons/Widget/LCDNumber/SizeMode 复截与基线 0 px；
  但深色 `dark/Tree.png` 旧基线差 13462 px 且全部是文本/箭头亚像素相位（背景与行几何
  完全一致）——**判为旧基线由陈旧二进制所拍**（同一时刻亮色 Tree 与基线仅差底边 131 px），
  以当前源码重截为新基线；今后提交前若发现「仅文字相位不同」先查二进制时间戳。
  ④ **基线差异归因口径**（写入 known-issues T61）：图标区差异 → T58 palette；输入/对话框
  整块 → T38/T50；内容区 → FileDialog 真实目录；底行 y≥743 → 窗口底边伪影；其余应 0。
  ⑤ 文档收口：README 补 M6–M10 与 347 测试计数、更正 XDG 染色与 HiDPI 语义；
  known-issues 更正图标小节/ScrollBar 条带口径，新增 T61「已消解/仍在册」清单。
  ⑥ 完成后计划级收尾：`relay.js task done T61` → `relay.js handoff` → `relay.js complete`
  + PLAN 顶部 `<!-- RELAY:EXIT -->`。
- 2026-11-30 **T60 决策**（LCDNumber 斜边 AA：Qt cosmetic 笔的 DDA 覆盖率模型 /
  改用 CPU 光栅位图）：
  探针 `tools/probe/t60_lcdnumber.cpp`（QLCDNumber 82×64「08」× Filled/Flat/Outline × 亮暗，
  父容器白底 grab）+ `tools/probe/t60_lines.cpp`（四条独立 45°/缓斜线，逐像素标定笔迹）。
  ① **Qt 的 1px 浮雕线不是几何 1px 描边**：`QPen(QColor)` 默认 **width 0 = cosmetic**，
     `QRasterPaintEngine::ensurePen` 里 `fast_pen = cosmetic && penWidth<=1` 在 **AA 开启时也成立**
     （注释「cosmetic 1-width pens, using midpoint drawlines」）→ 走
     `QCosmeticStroker::drawLineAA`，不是 `QRasterizer::rasterizeLine`。算法本质是 16.16 定点
     DDA：**每列（水平主导）或每行（竖直主导）把恰好 1.0 的覆盖率按 y/x 的 1/256 小数分摊到
     相邻两像素**（45° 线 = 两像素各约 0.5），首/末像素再按 `alphaStart/alphaEnd`（该列被
     线覆盖的 26.6 宽度）缩放；SquareCap 把端点外伸 0.5px 并把相位减半拍。实测单线模型与
     Qt grab **逐像素 0 差**（`t60_cosmetic.py` 与 Rust 单测）。
  ② **gpui 矢量路径不可用于此**：`paint_path`（Slug）按真实几何面积给 45° 斜边
     0.35/0.7/0.35 的三像素带，而 Qt 是 0.5/0.5 两像素带 → 斜边 33 个像素差 >40（golden
     meanΔ1.7）。显式 SquareCap/BevelJoin 只能改端点，改不了中段覆盖率。
  ③ **落地：CPU 光栅 + 位图**（`gallery/src/lcd_raster.rs`）：逐段「填充 → 逐条浮雕边」，
     填充 = 每像素对多边形做 Sutherland–Hodgman 裁剪 + 鞋带面积（等价 QRasterizer 的 256 级
     面积覆盖，含 Qt 的 `translate(0.5,0.5)` → 设备坐标 `(x+0.5)×scale`）；浮雕 = 每条
     `LINETO` 单独 `drawLine`（Qt shadow 分支就是逐边 drawLine，方帽两端），移植 `drawLineAA`
     的 16.16 定点 DDA/1-256 覆盖率；前景 `WindowText` 带 0.7 alpha、浮雕 Light/Dark 不透明，
     按 Qt 顺序 source-over。结果 `image::RgbaImage` → `img()` 1:1（按文案/尺寸/scale/四色哈希
     缓存 RenderImage，避免每帧重传贴图）。
  ④ **验收**：82×64 对 Qt 探针 **亮 meanΔ0.015 / max2、暗 0.009 / max1，>4 = 0、>40 = 0**；
     对 golden 14-LCDNumber 的 LCD 区域同样 meanΔ0.0154 / max2（旧口径 meanΔ1.7、>40 33）；
     页内 LCD 以外像素 0 变化（仅数字区 263 px 改变）；cargo test **347 绿**（+3：光栅单测、
     整幅真值采样、原有几何）；oracle LCDNumber 亮/暗重截；TSV pass；click_tour ok。
  ⑤ **探针坑**：Flat 段样式不带 `translate(0.5,0.5)`（Qt 只在 `shadow` 时平移）——拿 Flat
     对照时必须自己补偿半像素；两枚 QLCDNumber 叠在同一父容器上 grab 会二次合成半透明前景
     （0.302×已有值 → 23/46/69 假色），必须先 `hide()` 前一枚。证据 `/tmp/t60/`（未入库，
     重跑两个探针可重建）。
- 2026-11-30 **T59 决策**（SizeMode 页：pixelMetric 二进制真值 / 最小高 vs 实际控件高 /
  发行版 Qt 的 QCommonStyle 模式分支 / HiDPI 读数）：
  探针 `tools/probe/t59_sizemode.cpp`（Normal/Compact 各一轮：DStyle 自定义 + 覆写 QStyle
  指标 65 项、22 个控件 sizeHint + grab、DDialog/DFloatingMessage 子控件几何、DCI dpr 读数；
  另以 `QT_SCALE_FACTOR=1.5/2` 各跑一轮）。逐项真值与落地：
  ① **`PM_ButtonMinimizedSize` = 最小高，不是控件高**。QPushButton 高 =
  `max(最小高, 行高+4)`（16px 字体行高 24 → 普通 36 / 紧凑 **28**），宽 = 文本 advance +
  2×padding（14/12）；QLineEdit/DLineEdit = `max(最小高, 行高+6)` → 36/30；DIconButton =
  `max(最小高, iconSize+12)` → 36/28（icon 16）；DSpinBox = 行编辑+4（40/34）；
  QProgressBar 有文本 = `PM_SliderControlThickness+16`（40/36）、无文本 = 厚度−8（16/12）；
  DSlider 行高 = 厚度+8（32/28）。字体放大到 24px 时最小高失效（39/41 两模式同值），
  证明这是 max 公式而非固定表。旧 gallery 把 PM 值直接当高度：紧凑按钮/输入 24、图标钮
  24、进度条恒 40，全部偏小，已按公式修正（普通模式值与旧基线一致）。
  ② **发行版 Qt 的 QCommonStyle 也有模式分支**：`PM_TabBarTabHSpace/VSpace` 16/12、
  `PM_MenuButtonIndicator` 普通 **12**（DStyle 源码注释暗示 QCommonStyle 默认 14，实测
  Qt 6.8 为 12）、`PM_MenuVMargin` 恒 **8**（`.reference` 源码里
  `PM_TopLevelWindowRadius=18` 的分支在 6.7.47 未生效）。**结论：.reference 源码与
  发行版二进制不一致时以探针为准**，不能只读源码。
  ③ **控件级尺寸随模式整体降档**：DSwitchButton 58×32/48×28（轨道+8）、DTabBar 条高
  40/32（标签宽基数 50/46）、DMenu 188×114/180×114（项高恒 32、宽 extra 60/52）、
  DTitlebar 50/40、DDialog 按钮 36/28 + 竖线 30/20、DFloatingMessage 卡 207×58/184×42
  （layout spacing 5/2）、DButtonBox 段内边距 10/8。`sizemode.rs` 新增
  `push_button_height`/`line_edit_height`/`icon_button_size`/`spin_box_height`/
  `progress_bar_height`/`slider_row_height`/`switch_button_size`/`tab_width_base`/
  `menu_width_extra`/`button_box_segment_padding` 与全部固定值（FrameMargins 1、
  Shadow 0/0/1、Indicator 16、TickmarkOffset 14、ScrollBarSliderMin 36、LineEditIcon
  20/3、图标族 14/16/24/24/32/16、ButtonMargin 8、MenuBar 6/10/6、MenuVMargin 8、
  TabBarBase 1/Overlap 0 等），并贯穿到 buttons/inputs/progress/selectors/tabbar/window。
  ④ **HiDPI 读数复核**：`QT_SCALE_FACTOR=1.5` → 逻辑 100×50 控件 grab 150×75；逻辑 1px
  线在 y=0.5 画出后占 **2 物理行**（=round(1×1.5)，对齐 1.333 逻辑 px，与 `snap_to_device`
  / `device_pixels` 输出一致）；2x → 200×100 / 2 行。DCI `pixmap(dpr,16)` = 16/20/24/32
  @dpr 1/1.25/1.5/2（round），层比例 ceil(dpr)。页面 HiDPI 行读数与真值逐项一致。
  ⑤ 页面改版：左表 PM 指标（16 行，含新发现 TabSpace/MenuIndicator）、右表控件 sizeHint
  （10 行探针值）、样例下方标注当前尺寸、切换器上移、当前列整列高亮、固定值单独一段；
  去掉会撑破页宽的“当前值”列（3 列双表）。
  验收：cargo test **344 绿**（+3 单测：tab/menu 指标、控件级高度公式、TabBar 紧凑几何）；
  oracle SizeMode 亮/暗重截；TSV pass；click_tour ok；实机点按普通↔紧凑往返无 panic、
  样例与表格即时切换。残差（known-issues T59）：紧凑消息卡高 46 vs Qt 42、扁平图标钮
  透明盒、ToolButton 未分模式、ButtonBox 段宽按两字 CJK 常量。证据 `/tmp/t59b/`、
  `/tmp/t59f/`（未入库，重跑探针可重建）。
## 决策与死路（追加式）

- 2026-11-30 **T58 决策**（Icons 页：DCI 缩放滤波/默认调色板/XDG 不染色的实测真值）：
  探针 `tools/probe/t58_icons.cpp`（`DDciIcon::pixmap` 12 图标 × 亮/暗 × dpr1/2 +
  合成 4 角色 DCI + 8 符号 DCI + 14 XDG SVG 文件）+ dump `icons/examples/t58_dump.rs`。
  逐项真值与落地：
  ① **Qt 6.8 SmoothTransformation = 面积平均**（Imlib2 盒式，不是 sinc）：288px DCI 层 →
  32px 的合成 meanΔ 面积 0.39 / Hamming 1.29 / Lanczos 3.57 / 双线性 2.56。`resize_rgba`
  按 Qt `qimagescale.cpp` 语义重写：缩小 = 面积平均（含边缘分数覆盖）、放大 = 双线性、
  两遍可分离、预乘 alpha（避免透明像素渗色）。gallery 12 图标截图 vs Qt pixmap
  **0.33 亮 / 0.28 暗**（旧 Lanczos 4.3、>12 像素 ~100–220/1024）；2x 0.27。
  ② **DCI 默认调色板**：`DDciIconEngine::dciPalettle()` 恒传
  `(windowText, window, highlight, highlightedText)`（构造参数序：第 3=highlight、
  第 4=highlightForeground）。符号 DCI 图层是 role-0 白色蒙版 → 不传 palette 白底白图；
  `DtkIcon` 改为默认派生（显式 `.palette()` 优先），符号行 8 图标 vs Qt 0.12/0.10。
  ③ **XDG SVG 本机不染色**：`XdgIconLoader::followColorScheme=false`（探针证据：
  `DIconTheme::findQIcon("search")` == `QIcon::fromTheme`（raw #536076），亮/暗同色；
  go-down 命中的是 dtkgui 内置 12px 图标（WindowText 70%），不是 bloom SVG；
  golden DFileDialog 工具条图标墨迹也是 #536076）。`rasterize_svg` 默认原样；
  显式 `.color()` 才按 C++ 的算法**整段替换** `<style id="current-color-scheme">` 内容
  （`rgba()` = #rrggbb + alpha 十六进制；仅 Text/NeutralText/Highlight）。旧实现用
  usvg `style_sheet` 追加 → 被内嵌 `<style>` 覆盖，从未生效（输出恰好与 raw 真值一致）。
  SVG 行 vs Qt `QIcon(file)` meanΔ ≤0.8（亮）/≤0.44（暗）。
  ④ **节点匹配用逻辑尺寸**：`DDciIcon::pixmap(dpr, iconSize)` 的 lower_bound 用 iconSize
  （不是 ×dpr）；`IconSet::try_match_node` 返回节点 iconSize，画布 =
  round((iconSize+2×maxPaddings)×pixmapScale×dpr)，每层先按 KeepAspectRatio 缩放再居中
  合成（旧实现先原生合成再一次缩放，多层 DCI 会偏）。本页单层/无 padding，像素上只体现
  在滤波；多尺寸 DCI 的 HiDPI 选节点失真已修。
  ⑤ 页面：新增「DCI 符号图标（自动 windowText）」行；SVG 行改 **14 固定名单**（旧
  read_dir 扫描顺序不稳定→回归截图漂移）；palette 演示扩 4 角色——颜色必须放进角色对应
  的 `DciIconPalette` 槽位（旧代码恒填 foreground，其余角色取不到色→白蒙版不可见）。
  合成 4 角色 DCI（roles.dci）Qt vs Rust **逐像素 0 差**。
  验收：cargo test **341 绿**（+6 单测：面积平均/预乘 alpha/放大双线性/ColorScheme 替换/
  4 角色映射/节点尺寸匹配）；oracle Icons 亮/暗重截；TSV pass；click_tour Icons ok。
  证据 `/tmp/t58/{q58b-light,q58b-dark,out58d,rust58b,icons5-*}`（未入库，重跑探针可重建）。
- 2026-11-30 **T56 决策**（Widget 页 DCalendarWidget 全量重校准）：**探针即真值**——先用
  `tools/probe/t56_widget.cpp` 把 QCalendarWidget 固定成 golden 的 392×337 复现（与 golden
  0 像素差），再按探针输出重写页面自绘；T32 的「391 宽 / 55.86 列距 / 月年 16px Bold /
  年按钮弹层 / 非本月 PlaceholderText」全部证伪（正确值见上方速查表）。实现要点：
  ① 字体度量差异——Qt Source Han Sans 18px 的字形左留白比 gpui 的 Noto CJK 多 3px，nav 文本
  统一 `.pl(3)` 补偿，否则整组左移 3px；"2026" 的 advance 40.4 > 40px 盒会折行 →
  `.whitespace_nowrap()`。② 按钮 hover/press 底色按 chameleon `label.rect.adjust(fw,..)` 画在
  **内缩 1px** 的圆角矩形里（否则角部差 ~18/255）。③ 日期末行高 39 → 文本 top 用
  `floor((row_h−24)/2)`（40→8、39→7），否则末行低 1px。④ 年编辑器不是弹层而是原位
  QSpinBox；Dismiss 层只在月菜单启用，年编辑时点其它控件先 commit、点空白不提交（无 QMenu
  式鼠标抓取，已知简化）。⑤ 月弹层复用 `TitlebarMenu`（162×400），点击外部只关菜单
  （QMenu grab 语义）。验收对探针：亮 meanΔ0.78 / 暗 0.77、hover 1.27 / press 0.73、年编辑
  3.45；cargo test 335 绿、oracle 亮暗重截、TSV pass、click_tour ok。
- 2026-11-29 **T53 决策**（Effects 页：SquareCap 暗带 / QRect 环几何 / 预乘渐变 /
  气泡与文字整数语义 / DTickEffect 整数吸附与内容长度）：
  探针 `tools/probe/t53_effects.cpp`（DCircleProgress 默认/点击/粗线 × 亮暗 + 环/射线
  剖面 + 标签 QRect/字体；DWaterProgress 150/120/100 手摆 33ms 定时器到指定 tick 后冻结，
  输出文字 QRect/字体/气泡中心/阴影剖面；DTickEffect 洋红条内容 t0 + 每 250ms 采样）+
  辅助 `t53_arc_cap.cpp`（QPen 默认帽）、`t53_icon_dump.cpp`（内置 SVG 缩放）、
  `t53_water_phase.cpp`（构造宽 640/首 tick）。逐项真值与落地：
  ① **圆环笔帽是 SquareCap**（Qt 默认）：`drawArc(90°, −percent·16·360)` 与背景
     `drawArc(90°, +16·360+splitPos)` 在前端点重叠，方帽沿切线各伸 lw/2 → 出现宽 lw 的
     暗带；`t53_arc_cap` 的 square/round/flat 三图对比证明 flat 少了这条带。实现
     `push_ring` 两端补方帽（沿椭圆切线外伸 lw/2，内外半径同步），并在共享端点处
     先画前景后画背景复刻叠色顺序。
  ② **QRect 收缩语义**：`setWidth(w−(lw−1)·2)`、`setHeight` 同值；`setTop`/`setLeft`
     保持 right/bottom（QRect 语义）→ 100/lw3：span [2,96]、中心 (49,49)、半径 47；
     120/lw6、100/lw8 同公式。残留 = Qt QStroker 轮廓比理想偏移内缩 ~0.1px 的 AA 边
     （meanΔ 圆默认 0.851/暗 0.639，>12 全部集中在环两侧，max≤82）。
  ③ **水波渐变 = 预乘插值**：#1F08FF α1 → #50FFF7 α0.28，Qt 直接画预乘色
     （y=20/150 实测 (53,40,254)）。gpui 的 sRGB 直画 + 圆角 div AA 与路径 AA 叠加会在
     圆边形成亮环 → 改 `paint_water_gradient`：canvas 内按 2px 横带画**不透明预乘合成色**
     （底色取 Window），边环消失、水色 meanΔ 降到 1.3–1.7。
  ④ **气泡**：`yOffset += 25/(1000/33)·ySpeed` 每 tick，`> value` 时**直接清零**（不是
     取模，溢出量丢弃）；`xOffset = qSin(y/100·2·**3.14**)·18·xSpeed+50`（源码字面量
     3.14，非 M_PI）；`addEllipse(x·w/100, (100−y)·h/100, size·w/100, size·h/100)`
     是左/上语义 → 绘制中心 = 左上 + size/2。实现按 tick 数求 reset 周期后取余，
     避免浮点累计误差（2.046s×1000/33 = 61.999… 用 round 归 tick）。
  ⑤ **文字盒**：数字 `h·40/100`（100 时 `h·35/100`）字号、QFontMetrics 行高/上伸/下伸；
     数字盒 `num_w=max(int(.45w), advance)`、`num_left=trunc(.225w)`、
     `num_top=h/2−(box_h−1)/2`；百分号盒 `left=num_left+num_w−1`、
     `top=num_bottom−descent_diff−box_h`、宽 `int(.2w)+1`；value==100 只画数字
     （盒居中）。实测盒：60% 68×88@(33,32)、99% 54×70@(27,26)、100 60×52@(21,25)。
     实现按这些整数公式摆放文本层（残差 = T35 字形边界）。
  ⑥ **DTickEffect**：动画值 QPoint 每帧 **qRound** 吸附（分数位移会让快照文本重采样发虚）；
     主副本 0→±len、副副本落后 len；时长 `int(len/fixPixel)·1000`。Qt 的 len 是**内容
     widget 自然宽高**（MPRIS 长标题常超视口）——旧实现用视口宽，内容超宽时两份副本
     重叠重影。新增 `TickEffect::content_length()`（缺省仍=视口长），gallery 按
     `measure_text_width` 设真实内容长；实机两帧（间隔 ~1.17s）文本平移 35px 且重叠区
     **逐像素 0 差**，接缝无重叠。
  ⑦ **波形相位不追**：`t53_water_phase` 证构造宽 640、首 tick clamp 存在，但把 probe
     91 tick 与 gallery 冻结 3003ms 的波面逐列比对得 shot−probe 均值 **−0.027±0.68px**
     → 观测不到系统相位差，不实现 clamp quirk。
  验收证据：SSD 对齐后遮文字 meanΔ（亮/暗）——圆默认 0.851/0.639、点击 0.443/0.309、
  粗线 0.294/0.211；水 150 1.723/1.378、120 1.322/0.945、100 1.463/1.023；>12 像素
  全为环 AA/波面 ±1px/气泡 AA。截图两次逐像素 **0 差**（`SCREENSHOT_MODE` 水 3003/
  6039/9009ms、tick phase 0.4 冻结可复现）。`cargo test --workspace` **329 绿**；
  oracle Effects 亮/暗重截；TSV pass；click_tour ok。证据 `/tmp/probe/out53*` +
  `/tmp/probe/{effects-t53d,dm-*}`（未入库，重跑探针可重建）。**环境坑**：探针用
  `head` 截断 stdout 会 SIGPIPE 杀掉后半段（暗色图缺 thick/tick），重定向到日志文件
  重跑；探针取色必须用主题 palette（暗色 Highlight #024cca，硬编码 #1F6EE7 会造成
  假差异）。

- 2026-11-29 **T54 决策**（Menu 页：QMenu 面板/项/箭头真值、go-next 图标、ScaledContents
  Hamming 采样、描边半像素）：
  探针 `tools/probe/t54_menu.cpp`（`--dark` 两轮；输出几何/字体 advance/actionGeometry/
  文本墨迹/hover 填充矩阵/箭头灰度矩阵/分隔线/面板边框与阴影剖面/红白底半透明测试/
  QLabel ScaledContents 对比/描边 path 屏幕 grab）。逐项真值与落地：
  ① **面板 = QWidget 几何 188×308**（`CT_MenuItem` 宽 = 文本 + 60，`qMax(162,…)`，
     子菜单 +12；高 = 2×8 + 9×32 + 2×2）；**radius 12**、1px 8% 边框由 DXcb 画在
     客户区外（探针：light 230/252、dark 51/37）；面板 = `window α0.3` 叠窗口模糊底
     （白底 252、红底 (252,74,74)）。gpui 不能模糊背后内容 → `menu_panel_color` 用
     不透明 Window 色近似（均匀 248 页底上等价，见 T25 决策）。
  ② **文本**：BrightText 纯黑/纯白、16px；笔位 = 面板左缘 + realMargins(32)（墨迹 33）；
     `textRect y+3` 高 24（`Menu_ItemHTextMargin=3`、`Menu_ItemVTextMargin=4`）；旧实现
     `items_center`（y+4）+ inset 27（x 33）整体偏 1px。改 `items_start` + 文本
     `mt(MENU_TEXT_TOP=3)` + `MENU_TEXT_INSET=26` 后 item0/4 墨迹与 Qt 逐像素同位。
  ③ **hover/分隔线**：高亮块 = 项 rect 左右缩 6 → 176×32、r6、Highlight；hover 文字
     HighlightedText；分隔线 2px 同缩 6，light `QColor(0,0,0,25.5)` / dark 白 5%。
  ④ **子菜单箭头不是 drawArrowRight**：`SP_ArrowEnter` → `SP_ArrowForward` →
     `QIcon::fromTheme("go-next")`（DTK 标准图标），盒子由 `rectArrow` 定位：x =
     项右 −16..−8、y = 项中线 ±5（QRect 整数 center → 项顶 +10..+20）；图标墨迹 **4×9**
     在盒内 x3..6/y0..8（45° 双线，盒底留 2 行空）。gpui 用 1.2px 折线
     (3.8,0.5)-(6.2,4.5)-(3.8,8.5) 复刻墨迹 bbox（AA 分布与主题 PNG 图标 ±1px，
     已记 known-issues）。箭头盒必须整数对齐（旧 `items_center` 半像素 10.5 → 发虚）。
  ⑤ **菜单宽度**：旧 render 靠内容自然宽（176×32 高亮块 → 170 宽），漏接
     `menu_width_for_items`；现在 render 内用 `measure_text_width`（TAB_FONT_FAMILY，
     与绘制同源）按公式定宽，`menu_width_for_items` 改收 `FnMut`。188 与 Qt 一致，
     其余页面交互菜单同为 Qt 语义（静态截图不含打开的菜单，无回归）。
  ⑥ **四卡静态图采样**：Qt `QLabel::setScaledContents` 走
     `QPixmap::scaled(SmoothTransformation)` = Hamming 窗 sinc（support = 1×scale，
     权重归一化）；预乘与「先合成再缩放」等价。旧管线直接缩放 RGBA（透明黑渗色）+
     Lanczos → 发暗；gallery 新增 `resize_hamming`（f64 累加、合成到主题页底 248/37）
     后 opaque 区 vs golden meanΔ 0.32（剩余 ~2 只来自透明边距合成的页底色差 248 vs 255）。
  ⑦ **描边动画**：`QPropertyAnimation` 1000ms 线性 255→0 再 0→255（2s 三角）；探针
     grab 证 1px 折线精确覆盖 x=76 列/y=236 行（无 AA）→ gpui path 需 +0.5 半像素；
     文本 `drawText(QPoint(370,218))` 16px → 墨迹 (371,204)-(496,219)，gallery 用
     left 370/top 199/line-height 24 复现。交互限制：gpui 指针离开 OS 窗口不触发
     hover-out（Qt Leave 会），满 alpha 静态态需在窗口内移出 pane 触发；弹层打开时
     描边隐藏（与 Qt clicked 后 inter 状态一致）。
  验收：实机弹层亮/暗全部量测（见「当前焦点」T54）；四卡 oracle 亮/暗重截；TSV pass；
  cargo test 330 绿；click_tour ok。探针证据 `/tmp/probe/out54{,d}*`（未入库，重跑
  `t54_menu` 可重建）。

- 2026-11-29 **T52 决策**（Drawer 页：DHeaderLine 度量 / 两个 header 变体的 2px 右移 quirk /
  dtkgui 内置箭头图标 / 底分隔线 show() quirk / InQuad / 互斥组）：
  探针 `tools/probe/t52_drawer.cpp`（767 宽与 gallery 同构：header30/38、DDrawer 折叠/展开、
  DSwitchLineExpand / DArrowLineDrawer 展开/折叠 × 亮暗；输出子控件几何/字体/分隔线行/边框
  剖面/标题墨迹 bbox/箭头像素矩阵；`--anim` 采样 400ms 高度曲线）+ 实机 `t52_live.sh`
  （默认 / 折叠 / 展开三态 × 亮暗，组互斥另拍）。逐项真值与落地：
  ① **标题墨迹位置**：DHeaderLine 的标题 QLabel 被 QHBoxLayout 拉满 header 整高（30/38），
     文字 VCenter → 墨迹 card-local (10,8)-(235,24) / (10,12)-(299,28)；gpui 用 24 行高盒
     + items_center 得同位置，header 样例区（亮暗）**0 px 超阈 maxΔ0**。分隔线 3px 槽、线在
     中间行（card-local 31..33、行 32）、色 #E5E5E5 / #3E3E3E、横向铺满内容宽 1..765。
  ② **header setFixedWidth(整卡宽) quirk**：DSwitchLineExpand / DArrowLineDrawer 的
     resizeEvent 把 header 设成 drawer 宽 767（内容区 765）→ 右内容整体右移 2px：开关轨道
     x 700..749（自定义 header 里是 698..747）、箭头按钮 742..753。新增
     `DRAWER_HEADER_BLEED=2` + `HeaderLine::bleed_right()`（负右外边距 + 父级 stretch，
     宽 765+2）；旧实现开关/箭头整体偏左 2px。**注意**：`.w_full()` 会压掉负外边距的
     伸展（先写错一次：宽度仍是 765、内容没动），bleed 分支必须省略 `w_full()`。
  ③ **箭头图标 = dtkgui 内置 12px SVG**（`texts/go-up_12px.svg`：12×12 折线
     (1,8.5)-(6,3.5)-(11,8.5)、stroke-width 1.2、miter、butt cap；go-down 关于 y=6 镜像）：
     Qt 的 DBuiltinIconEngine 按**原生 12px** 画进 12×12 DIconButton（iconSize 16 不参与缩放），
     墨迹 12 列×7 行、臂合成 115（light）/158（dark）、WindowText 70% 着色。本机 XDG 无
     go-up 的 DCI/内置副本（只有 bloom `actions/24/go-up.svg`，缩到 12 得 9×5 细线）→ 按内置
     几何 `PathBuilder::fill` 自绘描边轮廓（6 点多边形；miter 尖 y=2.65；lyon 的
     `PathBuilder::stroke` 是 bevel 轮廓、尖端少一行，故不用 stroke）；墨迹 12×7 与 Qt 同位，
     残差 4 px（臂 AA 104 vs Qt 115/244 的扫描线分布、尖端 0.06 覆盖被 Slug 舍去）。
  ④ **底分隔线 quirk**：`setExpandedSeparatorVisible(true)` 在 Qt 里立即
     `m_bottom_separator->show()`——折叠态也显示，直到下一次 setExpand（expandChange）才
     回到跟随展开态。新增 `DrawerState::expanded_separator_forced` +
     `drawer_bottom_separator_visible()`；默认语义（折叠 35 / 展开 106）不变，单测覆盖。
  ⑤ **动画**：探针采样内容盒高度 0→36 共 400ms，t=289ms 时 h=18（0.50）与 t²=0.522 吻合
     → InQuad 确认；实现 `ease_in_quad` + 400ms 不变。
  ⑥ **DDrawerGroup**：探针与实机一致——expand B 收起 A、checkedId 跟随；collapse 后
     checkedId 保留（quirk）；实机点组 B 后 A 卡片 82→43、A 开关蓝色 532 px→0、B 反之、
     caption 变「组 B」。
  验收证据：遮标题/内容文本/开关/箭头后**非文本区全部 0 px 超阈（maxΔ7）**——header30/38、
  drawer 折叠/展开、switchline 折叠/展开、arrow 折叠/展开 × 亮暗；开关区亮 1 px/暗 0 px
  （maxΔ13 圆角 AA）、箭头区 4 px（maxΔ32）；`cargo test --workspace` **328 绿**（+4 单测：
  内置箭头几何/底分隔线 quirk/强制态清除/2px bleed）；oracle Drawer 亮/暗重截；TSV pass；
  click_tour Drawer ok。证据 `.relay/work/T52/{ours,live,live-dark}/` + `/tmp/probe/out52*/`
  （未入库，重跑探针可重建）。**环境坑**：本会话发现 19:49 的 gallery 二进制与源码不同步
  （switchline 初始展开态丢失），重新编译后才与源码一致——渲染结果与源码矛盾时先强制重建。

- 2026-11-29 **T51 决策**（Message 页：DFloatingWidget 阴影/radius 余量归属/关闭钮/动画间距）：
  探针 `tools/probe/t51_message.cpp`（DWidget 父窗口 600×400 + DMessageManager 发送临时/常驻，
  X11 活动窗口 + 250ms 事件泵；输出 `/tmp/probe/out51/q{,d}/`）+ 实机 `t51_live.sh`
  （点「临时消息」/「连续发送 3 条」后 scrot）。逐项真值与落地：
  ① **阴影可见环比源码 α 小一个数量级**：`DDrawUtils::drawShadow` 内部 `dropShadow`
     先 `setOpacity(0.3)` 再 8px 模糊、且 body 只占阴影矩形中央 → 控件 6px 边距里能看到
     的只是模糊尾巴：light 自控件边 248,247,246,245,244,244（峰值 α4）、dark 37→36、
     顶边（offset 0,4 反向）只有 1 级。gpui BoxShadow 直接按 α 画、没有内部衰减，旧
     α0.25 → 环峰值 Δ29（肉眼「黑圈」重 7 倍）。改 **FLOATING_SHADOW_ALPHA = 0.034**
     （=0.25×4/29）；标定后左右带 246,246,245,245,244,244、dark 36,36，底边因 offset 4
     略强 1–2 级（Qt 实测同样 pattern）。**结论：凡 DDrawUtils 阴影都要按「可见环峰值」
     反推 gpui α，不能照抄 QColor α。**
  ② **CT_FloatingWidget 的 radius 余量 18 归属可伸展项**：有动作按钮时给按钮
     （QPushButton sizePolicy Minimum 抢在 QLabel Preferred 之前）→ DPushButton
     sizeHint 92 被拉伸到 110、文本保持 304；无按钮时给文本（临时 QLabel 160→178）。
     旧实现无条件加在文本上：卡片宽 511（Qt 519）、行需要 491 而内容只有 483 → 按钮
     18px 窄、整体右移 24px。新增 `message_radius_extra_allocation()` 与
     `message_width_for(mode, label_width, action_width, has_close, icon_gap)`；
     动作按钮外包 `div().w(action_width)` + `PushButton::stretch()` 精确 110。
  ③ **关闭钮照 dtkgui 内置 SVG**（`src/util/icons/icons/{light,dark}/window-close_round_30px.svg`，
     30 画布 ×32/30）：light = 白圆 r11.5 + 1px 黑5% 描边（白区直径 24，外缘 25.6）+
     圆外 1px 阴影环（composite-out 后 241 on 248）；dark = 黑8% 圆 r11（渐变圆外露 0.5px）
     + r10.5 **竖向渐变 #7A7A7A→#626262**（顶 123 → 底 99）+ 1px 白3% 描边。X 是
     **填充路径**（30 画布内宽 6.7、约 1.05px 粗、圆头），32px 下墨迹 8×8、核心覆盖
     0.94（#5D697E / #C0C6D4 混白）——用 `PathBuilder::stroke(1.05)` + Round cap 复刻，
     核心 83 vs 93、AA 213 vs 206（唯一残差：SVG 圆角端点的 4 个角像素 204 vs 174）。
     旧版 flat #6E6E6E、白区 22（1px border 内缩）、X 核心 169（细 1.2 描边）。
  ④ **动画分支间距**：`QHBoxLayout` spacing 恒 5（DTK 主题；offscreen Fusion 是 6），
     动画开启的 `addSpacing(10)` 只与单侧 spacing 相加 → icon→label = **15**，其余 5
     （旧实现把三处间距都设成 10）；宽度增量只有 +10（534 常驻）。`spacing.cpp` 实测
     `addSpacing(10)` 在 spacing 6 下得 16（不是 22：布局只计一次 spacing）。
  ⑤ 堆叠/贴底：`QBoxLayout::BottomToTop` + `addWidget(..., 0, Qt::AlignHCenter)` →
     item0 在底、新增在上；内容容器宽 = 最宽消息 + 40、居中，故每条卡片视觉上都在父级
     正中（与 gpui flex_col items_center 等价）。实机三条 129/193/161 宽与公式一致。
  验收证据：`cargo test --workspace` **324 绿**（新增 `message_radius_extra_goes_to_action_else_text`、
  `floating_shadow_alpha_is_calibrated`，改写 3 个宽度/间距测试）；oracle Message 亮/暗重截；
  TSV pass；click_tour ok；对齐 diff（卡片 519×64，遮文本/图标/按钮文字/关闭钮）**0 px 超阈
  maxΔ4**（唯一例外 = 窗口最底行 519px：页面边缘/窗口底边伪影，非卡片）；文本区为 T35 swash vs Qt hinting
  既定边界；图标残差 118px = 探针 SP_MessageBoxWarning vs gallery 主题 DCI dialog-warning。
  证据 `/tmp/probe/out51/{q,qd,live/}`（未入库，重跑探针可重建）。

- 2026-11-29 **T49 决策**（ToolTip 页：DArrowRectangle 四向/圆角箭头的 1px 描边与高斯阴影、
  DToolTip 实际是 QTipLabel）：探针 `tools/probe/t49_tooltip.cpp`（FloatWidget 四向 +
  圆角箭头 90×40/300×300 + 亮暗 + `QToolTip::showText` 抓真实 QTipLabel；输出
  `/tmp/probe/out49/`）+ 实机 `tools/probe/t49_live.sh`（collections 悬停 2s 截图）。
  ① **FloatWidget 不是 FloatWindow**：collections 两个样例都是
  `DArrowRectangle(ArrowBottom, FloatWidget, this)`；几何真值 = body = 内容 + 2×margin
  + 箭头（Bottom 箭头 24 高时 body = 内容 + 10 + 24；widget 另含 blur 25 边距），
  content 距 body 边 = margin 5。箭头视觉凸出只有 `arrowHeight/4`（贝塞尔中点
  = cy − ah/4，实测 music 体底边 757、尖端 773.5）。
  ② **1px 描边=半覆盖**：Qt 的笔居中于路径边界 → 相邻两像素各 50% 覆盖（边界
  像素实测 235 = 248−13、其外 244）；gpui 的 1px 描边在整数边界只染满一列 →
  旧实现边界 220（比 oracle 深 15 级）。改有效 alpha **13**（`ARROW_BORDER_ALPHA_
  EFFECTIVE`），body/箭头/卡片统一。
  ③ **阴影是高斯不是宽描边**：QGraphicsDropShadowEffect blur 20/offset(0,5)/α25
  实测 σ≈blur/4≈5、边缘可见 α≈11-12（合成 244/255）、~8px 衰减；旧 16 层等 α
  （合计 24）→ 边缘 231、扩散 25px，深一倍。改按正态 CDF 标定分层：
  第 k 层半宽 k·blur/16、α_k = A·[Φ(d_k/σ)−Φ(d_{k−1}/σ)]（A=25），合计 ≈11。
  ④ **DToolTip 屏上是 QTipLabel**（`setToolTip` → `QToolTip::showText`；DTipLabel
  类本身只绑 T7）：应用字体 **16px**（非 T7=13；本机 12pt=16px，T7=13+差2=15 只适用
  DTipLabel 类）、TextTips 60%、宽 = advance + 6（margin 1+PM 1 + indent 1 + extra 1）、
  高 = fontMetrics().height()（24）+ 4 = 28；圆角 8/6、1px 描边、平台阴影由 dxcb 画
  （边缘 α≈7、~7px）。卡片改为 canvas 自绘（底/描边/阴影），字号 16、行高 24、
  内边距 3/2；tooltip_size() = (advance+6, line+4)。
  ⑤ **hover 位置**：实机卡片顶 = 按钮底 + 9（Qt 放光标下方 23px）→ HoverToolTip
  偏移 4 → 9。
  **验收证据**：描边环+阴影（遮内部文本）逐像素——四向 meanΔ 0.63–0.97
  （>12 像素 0–109/11.8k）、圆角音乐泡 0.87 亮 / 0.30 暗、300×300 卡片边带
  0.32–0.40（旧实现四向 mean 4.6/19%）；实机 gallery 悬停 2s 卡片 86×28 与 Qt
  86×28 同值；`cargo test --workspace` **322 绿**（新增/改写 3 个单测）；
  oracle ToolTip 亮/暗重截；TSV pass；click_tour ToolTip ok；
  证据 `/tmp/probe/out49/{arrows,arrows-dark,arrows-tip,arrows-qtip-*,live/}`。
  残差：箭头尖/贝塞尔 bump 的 AA（Slug vs Qt 扫描线）+ 文本栅格化（T35 边界）。

- 2026-11-29 **T47 决策**（ImageViewer 页：DImageViewer 采样/几何/滚轮/裁剪）：
  探针 `tools/probe/t47_imageviewer.cpp`（collections imageviewerexample 1:1 布局：
  main margins 8 + spacing 20、按钮 QVBoxLayout margins 0/spacing 0、viewer 550×350；
  滚轮单事件 240 / 两事件 120、旋转 0/90/180、image() 输出）+ 实机取证脚本
  `tools/probe/t47_live.sh`（xdotool 滚轮/按钮/拖拽 + scrot 视口 550×350）。
  ① **采样真值 = 最近邻**（推翻「Qt 平滑、我们去锯齿」的直觉）：DGraphicsPixmapItem
  在 `transform.m11()<1` 时用 `QPixmap::transformed(ts, FastTransformation)` 把整图
  预缩放到设备像素（尺寸 = qRound(场景×m11)，fit 550×318）、再 `resetTransform()`
  在整数平移处 1:1 绘制；scale≥1 与旋转态由 painter 最近邻采样。gpui GPU 双线性的
  原实现 diff mean 5.53 / 10.9% 超阈；改 **CPU 最近邻预缩放**后与 grab **逐像素 0 差**。
  ② **采样相位照 Qt raster 定点**：`fdx=(int)(inv*65536)`、`fx0=(int)(inv*0.5*65536)`、
  `px=(fx0+x*fdx)>>16`（inv=src/dst；int 朝零截断）。用「floor((x+0.5)*inv)」仍会
  在 2.4% 列左偏 1px（定点截断累计）；按定点式对 grab 反解 12870 个唯一 (dx,dy)→
  (sx,sy) 样本 12870 命中，fit 550×318 对比 mean|Δ|0.10、>12=0。
  ③ **平移整数化**：QGraphicsView 的 scene→view 平移落在整数逻辑像素。两条路径：
  图片小于视口时 `leftIndent = maxSize/2(整数除) − (0+img)/2` 再 `qint64(-indent)`
  截断（fit 550×350 理想 15.79 → 15；551×351 的 15.5 → 15）；大于视口时
  `centerOn` → `qRound`（fit→0.5789 时 −79.8 → −80、−11.45 → −11）。
  ④ **C++ 状态怪癖**（照抄）：`fitToWidget`/`fitNormalSize` 在目标缩放与当前
  qFuzzyCompare 相等时只改 fitFlag、**不复位平移**；`autoFitImage` 用**原始
  contentImage**（裁剪后仍是原图）判定、fit 值用 sceneRect；`endCropImage` 不调
  autoFit（**保持当前缩放**）；`resetCropImage` **保留旋转**（示例的「复位」=
  resetRotateAngle + resetCropImage）。
  ⑤ **滚轮角度换算**：gpui X11 一格滚轮 = `ScrollDelta::Lines(3)`（gpui-fast-linux
  `SCROLL_LINES=3`），旧实现 1 行=120° → 两格 1.2^3（实机截图确认放大 1.7 倍）；
  改 **1 行 = 40°**（一格 120° → 1.2^0.5，与 QWheelEvent angleDelta 一致）。锚点
  取整（Qt `event->position().toPoint()`）并基于**吸附后**的显示矩形换算
  （否则居中态亚像素 y 让逐次滚轮累积漂移）。
  ⑥ **按钮列**：collections 用 QVBoxLayout(margins 0, spacing 0) 但 DStyle 布局把
  可用高度按 8 槽分配 → golden 实测按钮 108×36、净距 16、与 viewer 顶对齐；
  文案照示例（含第 4 个按钮也写「顺时针旋转」实连 rotateCounterclockwise 的 bug）。
  ⑦ **验收**：`cargo test --workspace` **322 绿**（新增 5 个单测：最近邻定点相位/
  原点吸附/早退平移/autoFit 原始尺寸/行→角度）；oracle ImageViewer 亮/暗重截；
  TSV pass；click_tour ok；证据 `.relay/work/T47/` + `/tmp/probe/out47/`。
  残差：旋转态采样相位（Qt 旋转矩阵定点链 vs 先旋转后缩放）mean 0.87/1.51（≈1%
  像素，仅旋转瞬态）、按钮文本栅格化（T37 既定边界）。
- 2026-11-29 **T46 决策**（TabBar 页：DTabBar 4 标签 closable/movable/addButton 逐控件校准）：
  探针 `tools/probe/t46_tabbar.cpp`（**必须活动窗口 grab**——T38 教训：失焦 palette 走
  Inactive 组，实测文本 α.4→#8D、Button 236；激活后 WindowText α.7→#484848、
  Button 229 与 gallery 一致；4 标签与 gallery 页 1:1，bar 767×40 @(16,16)，选中 0 /
  选中 2 / hover 1 × 亮暗）。
  ① **字号 16px**（QFontInfo：Source Han Sans SC 12pt / pixelSize 16 / 行高 24 / ascent 19）；
  推翻 T18 的「DTK T6=14px」——DTabBar 不绑 DFontSizeManager，用应用默认字体。标签宽
  随之 108/100/220/132（带图标 +14+10）与 oracle 逐值一致（旧实现全部窄 6px）。
  ② **文本布局**：chameleon CE_TabBarTab 先把 tab 矩形左右各内缩 5（TabBar_TabMargin/2）
  再减 PM_FrameMargins 1 得绘制矩形；文本区 = 绘制矩形内 [8, 宽−7)（PM_TabBarTabHSpace/2=8，
  右端 −7 复刻 drawItemText 的 `adjusted(1,0,0,0)`）。**DTabBar::paintEvent 强制
  `rightButtonSize = QSize()`** → 关闭钮不占文本区（T18 猜的 −26px 预留不存在）。
  有图标时图标盒 14（PM_SmallIconSize）在 paint-local (7,9)（label 矩形整型中心 35−7=28
  → local 9，比绘制矩形居中高 1px），文本左移 18（14+4）；图标**不做 SourceIn 着色**
  （Qt 直接 drawPixmap，DCI folder 是彩色图标）。
  ③ **关闭钮仅当前标签**：DTabBar::updateCloseButtonVisible 只 `setVisible(i == current)`，
  chameleon 的 visible_close_button 也只看 selected —— **hover 不显示**（T18 规格
  「选中/hover」有误；`tab_close_visible` 与单测已改）。X 实测 4–5px、最深合成
  (123,133,150)（= #536076 × 0.77 覆盖）；圆 17px @22 槽、槽右缘 = 绘制矩形右缘内缩 3。
  ④ **选中标签文字渐变淡出**（T18 未实现）：chameleon selected 分支在文字靠近关闭钮时把
  WindowText 换成水平渐变——`stop = (tr.right − 22 − text_x − 5) / text_width`，
  [0, stop−5/w] 不透明、stop 处 α100/255、文本右缘透明。gpui 的 `linear_gradient`
  只有两个停靠点 → 拆成两段**底色（Highlight）渐变覆层**（文字 α 衰减 ≡ 底色按比例
  叠加，背景纯色时精确等效）。实测淡出曲线与 oracle 逐列吻合（x63 亮度 719 vs 688、
  x77 380 vs 386）。
  ⑤ **添加钮**：DIconButton → chameleon PE_PanelButtonCommand = **36×36**（旧实现 34）
  圆角 8 的 **Light→Dark 竖向渐变**（亮 #E6E6E6→#E3E3E3、暗 #484848→#414141）
  + 1px FrameBorder（边缘像素 218/86）；**hover/press 不改底色**（旧实现 flat Button
  + hover 变色是错的）。加号 = DCI button_add 12×12、约 1.3px 笔、前景 α.6
  （臂 133、交点 95）；位置 (tabs_end+10, 2)。
  ⑥ **flash 填命中矩形**（`p.fillRect(tab.rect)`：36 高、方角、含左右 6px 边距），
  旧实现画在绘制矩形内且被圆角裁切 → 移到独立层；遮罩同理，并去掉 bar 级 rounded
  （Qt 条本身无圆角无底绘制）。
  ⑦ 验收：对齐裁剪（gallery (217,178) vs 探针 (16,16)，767×40）亮 meanΔ 5.4 / 暗 5.4；
  非文字区 tab 背景 0、添加钮 mean 0.6/0.7、条边缘 0.05；文本区残差 = T35 MEDIUM 字重
  + swash vs Qt hinting（已知边界）；关闭钮残差 = quad 设备像素吸附 0.5px + X 矢量近似
  （5×5 vs DCI 光栅）。`cargo test -p widgets` 全绿（T45 并行完成后复跑）、
  `oracle.sh --gallery [--dark] --pages TabBar` 重截、TSV pass、`click_tour.sh --page
  TabBar` ok；实机 hover（无关闭钮）/模拟拖入 flash 截图 `.relay/work/T46/live/`。

- 2026-11-29 **T44 决策**（ScrollBar 页：DScrollBar = QScrollBar，真值来自 Dtk
  DStyle/chameleon，推翻原 QML 版实现）：探针 `tools/probe/t44_scrollbar.cpp`
  （度量 + 真实 QScrollArea 几何 + 16×220 条带 × 占比 50/20/100 × normal/hover/sunken
  × 亮暗；`activeSubControls=SC_ScrollBarSlider` 强制态，否则 CC_ScrollBar 会清掉
  MouseOver/Sunken 使合成态与 normal 相同；输出 `/tmp/probe/out44{,d}/`）。
  **真值来源判定**：`/usr/include/dtk6/DWidget/DScrollBar` 只是 `#include <QScrollBar>`
  typedef；CE_ScrollBarSlider 实现在 dde-qt6integration
  `styleplugins/chameleon/chameleonstyle.cpp`（`apt-get source` 取 6.7.52 对照）。
  故任务文案「手柄 2px/hover 4px、圆角 4」与旧 QML 版（padding2/把手4/hover12）均非
  真值，按 QScrollBar/DStyle 像素实测固化：
  ① **度量**：CT_ScrollBar 条带宽 **16**；手柄 normal **6** / hover·pressed **8**；
  矩形 `setWidth(w/2)` 后 `!(state & MouseOver)` 再 −2；圆角 = 厚/2（**3/4**）；
  `adjust(0,spacing,0,-spacing)`（PM_FocusBorderSpacing=2）→ 沿长度两端内缩 2；
  min **36**（PM_ScrollBarSliderMin）；贴右/底 2；轨道**全透明**。
  ② **配色**：fill light 黑 α0.5/0.7/0.6、dark 白 α0.2/0.5/0.4
  （normal/hover/pressed）；内描边 1px（light 黑 / dark 白 α0.1）、外描边 1px
  （light 白 / dark 黑 α0.1）。
  ③ **transient**：SH_ScrollBar_Transient=1；静止与仅悬停都不绘；valueChanged 触发
  `DScrollbarStyleAnimation`：450ms 保持 + 1500ms 线性渐隐（总 1950ms）；显现期间
  悬停保持不透明，动画结束后即使悬停也隐藏。
  ④ **1px 描边**：Qt 笔居中于边界 → 相邻两列各 50% 覆盖；gpui `stroke(1px)` 整数边界
  只染满一列 → 用两条 offset 半 α（0.05）描边模拟（`half_ring`），亮色 diff 由 6–12%
  降到 0.4–0.5%。
  **实现**：`widgets/src/scrollbar.rs` 重写（Qt 整数几何
  `len=page*trough/(range+page)`、`start=round(off/range*(trough−len))`）；
  `ScrollArea` 状态机（reveal_epoch + 16ms tick；拖拽 1:1、空白翻页）；gallery
  `build_scrollbar_page` 改 live ScrollArea + 五条陈列（normal/hover50/hover20/hover100/
  pressed），`cx.observe(&scroll_state)` 让动画 tick 能重绘。
  **验收证据**：16×220 逐状态 diff 亮 **0.34–0.54%**（maxΔ≤22）、暗 **0.23–0.34%**
  （maxΔ≤17），残差仅圆端 AA；实机交互（滚轮/悬停/拖拽/渐隐）截图
  `.relay/work/T44/live2/`；cargo test 316 绿；oracle ScrollBar 亮/暗重截；TSV pass；
  click_tour ok。
- 2026-11-29 **T48 决策**（RubberBand 页：QRubberBand 描边半像素复核）：
  探针 `tools/probe/t48_rubberband.cpp`（受控背景 F8F8F8/252525 + collections
  两点构造 `QRect(QPoint(100,80),QPoint(399,229)).normalized()` + 四边/角点逐像素
  dump + `--thin` 退化矩形，输出 `/tmp/probe/out48/`）。真值：
  ① QRubberBand = **1px 描边、无填充**（T31 结论复核成立）；主轮廓恰在
  setGeometry 边线上（两点构造含端点 → 指针端点即描边线，gallery 跨度不 +1、
  描边画 x..x+w 的映射与 Qt 1:1）。
  ② **双轮廓**：内侧 1px 另有同色余晖轮廓，α 主 0.28 + 内 0.10（受控背景合成
  回归 light (187,209,243)/(226,234,246)、dark (26,48,82)/(33,41,53)）。
  ③ 源色 = **QPalette::Highlight**：light = 本机 accent `#1F6EE7`、
  **dark = 调色板表 `#024CCA`（非 accent）**——推翻 T31「恒 accent」单色假设。
  ④ 退化矩形（w=1、1×1）重合边**单次绘制**（α 不叠加）、**无内线**。
  ⑤ 角点 = 两轮廓各自直角，无特殊混合。
  实现：gallery 双嵌套 stroke 路径（+0.5px 半像素对齐）+ `rubberband_inner`
  （跨度 <2 不画内线）+ dark 分流（`Gallery.dark` 字段，render 时写入）；
  `rubberband_stroke/glow` 改 α 71/255 与 26/255；文案与测试更新。
  **验收证据**：实机 xdotool 拖拽亮/暗描边逐像素 Δ≤1、余晖通道精确等值
  （light (188,210,243)/(226,234,246)、dark (27,48,83)/(33,41,54)）；
  `cargo test --workspace` 全绿；oracle RubberBand 亮/暗重截；TSV pass；
  click_tour ok；证据 `extra/RubberBand-{drag,after,-dark}.png`。
  **已知简化**：横向条按同一规则镜像；Qt 6.7.47 运行库横向滚动条有 DStyle 绘制 bug，
  不以其观感为准（以 6.7.52 源码 + 竖向实测为准）。
- 2026-11-29 **T45 决策**（Tree 页：DTreeView/DHeaderView/DGroupBox/DBackgroundGroup）：
  探针 `tools/probe/t45_tree.cpp`（属性打印 + 三态 grab + 表头强制态对照，输出
  `/tmp/probe/out45/{light,dark}/`）；同构参考 `tools/probe/t45_tree_ref.cpp`
  （gallery Tree 页四控件 1:1，QHeaderView 单指示器 → `--sort2` 分两次抓）。
  逐像素实测推翻/固化：
  ① **枚举序**：BackgroundType = No(0)/Clip(1)/Rounded(2)（旧注释序错）；
  委托默认 RoundedBackground、margins (10,8,10,8)。
  ② **DTreeView**：行高 40、缩进 20/级；行带 = visualRect（x=(depth+1)*20，
  非 depth*20——Qt visualRect 含本层缩进，分支格在其前 depth*20 处）圆角 8
  相邻无间隙；normal = ItemBackground 合成 Base（light F8F8F8/dark 323232）；
  hover = generatedBrush（E3E3E3/#424242）**顶边内缩 1px**（dstyle L1108）；
  选中 = **全行宽含缩进区、直角** Highlight（有焦点 Active 组 1F6EE7/#024CCA，
  无焦点 Inactive 组 75A5ED/#173466——viewOptions 把 State_Active 绑 hasFocus）；
  文本 16px，**pen_x = row.x + row.w/2 + 10**（PM_ContentsSpacing；空图标
  decorationAlignment=HCenter 布局副作用），垂直居中；分支指示 QCommonStyle
  PE_IndicatorBranch：**无折叠线**，仅箭头 ›(7×10)/⌄(9×4) 居中于 20×40 格；
  树自带 1px 边框（palette Dark：E3E3E3/#414141），须隐藏 header（探针 show-all
  会 re-show 表头 → v2 教训）。
  ③ **DHeaderView**：自然段高 **32**（非 36）；段底 light=Base 白 / **dark #202020**
  （非 Base 282828）；hover/pressed **无底色变化**；分隔线 1px（E5E5E5/#333333）
  y6..25（高 20）、底线 1px y31 只铺段宽总和；文本 16px **居中**（带箭头段在
  「段宽-25」标签区内居中）；排序箭头 12×11 右距 8、垂直居中，**不反画：
  SortUp→⌃ / SortDown→⌄**（dstyle PE_IndicatorHeaderArrow 反画注释在
  QCommonStyle CE_HeaderLabel 实绘路径未生效——SortUp/SortDown 双 grab 实证，
  推翻旧「反画」真值）；QHeaderView 只支持**单一**指示器（gallery 双指示器
  陈列与 Qt 模型不兼容，参考图用 --sort2 分段对照）。
  ④ **DGroupBox**：背景 = ItemBackground 合成 Window（light F1F1F1/dark 2F2F2F，
  radius 8 **无描边**）；y = label.height/2 = 12（label 行高 24）；标签 x=10、
  16px windowText；内容顶 = label.height+1 = 25。
  ⑤ **DBackgroundGroup**：语义修正——layout contentsMargins = itemMargins →
  **子项内缩 margins、背景恰好铺满容器**（旧实现子项全宽、背景外溢 8px）；
  项间 spacing = margins 相邻和 + 5/2 → 相邻背景净距 5/2；bg = Base。
  **实现**：`widgets/src/treeview.rs` 重写三控件渲染 + 常量；`lib.rs` 再导出更新
  （删 BRANCH_SIZE/HEADER_SECTION_PADDING/GROUPBOX_LABEL_SPACING）；gallery
  树页文案更新。
  **验收证据**：非文字残差（tol12）——groupv/grouph/表头 sec2-3 **0 px**（亮暗），
  tree 94/84 px（4 支分支箭头 1px AA）、hdr-sec0 30 px（排序箭头 AA）、
  groupbox 177/747 px（T37 按钮绘制内缩 1px vs Qt 直绘边框行，属按钮族既定
  边界）；`cargo test --workspace` 320 绿；oracle Tree 亮/暗重截；TSV pass；
  click_tour ok。
  ⑥ **收尾复核（runner-lane1-round7 独立复测；上面几处旧值以最终代码为准）**：
  分支箭头 chameleon 折线实测 **› 路径半幅 2×3（墨迹 5×8）/ ⌄ 4×2（墨迹 10×6）**
  （旧记 7×10/9×4 是含 AA 的外包盒；按外包盒画会偏大且斜接外扩 1px）；
  表头 SE_HeaderLabel = rect 内缩 **PM_HeaderMargin=4**、有箭头再减 **24**
  → 标签中心 w/2−12（旧记「段宽−25」）；排序箭头盒 **12×12**、盒顶 (32−12)/2−0.5=9.5、
  折线半幅 5×3（旧记 12×11）；树文本 **pen_x = 内容矩形中心 + 10 − 1**——
  空图标 `pixmapRect` 是零宽矩形，`right()=center−1` 后取 `setLeft(right+spacing)`
  （探针 pen depth0=158/depth1=168；旧记 +10 会整列右偏 1px）；
  树视口须铺 **Base 底**（分支格白条与行间缺口，light #FFF/dark #282828）；
  **GroupBox 自然高 116**（Qt sizeHint 直读：contents 25+按钮 80+底距 10=115，
  末尾多 1 行；frame y=12 h=104）→ 有标题时底距 +1；页面行 2/3 的纵向位置依赖它
  （缺这 1px 整棵树/表头上移 1px；曾以改探针镜像坐标 +1 掩盖，最终按 sizeHint 修组件）。
  **Qt quirk（不复刻）**：QTreeView 选中当前项后，紧随其后那一行的展开箭头不绘制
  （选中「安吉」→「工作」⌄ 消失；选中「群」→「好友」⌄ 消失；清选择/清 current/
  强重绘/暗色均复现，与 focus 无关），参考图该 12px 差异按 quirk 排除。
  最终逐区（亮/暗，tol12）：树 280×322 行带空白 **0 px**、右侧空白 **0 px**、
  分支列 101/96 px、文本区 5.7%/7.6%；表头分段（sec0/1/3 用 SortUp 参考、
  sec2 用 `--sort2`）meanΔ 0.65/1.59/1.94/0.65 与 1.24/1.85/2.15/0.81，全为文本；
  `cargo test --workspace` **317 绿**（15+19+20+263；旧记 320 有误）；
  oracle Tree 亮/暗重截（深色图按最终二进制刷新）；TSV pass；click_tour ok。

- 2026-11-29 **T43 决策**（ListView 页：DStyledItemDelegate 三背景型 + DBounceAnimation）：
  探针 `tools/probe/t43_listview.cpp`（三型 × 亮暗 × normal/选中首中末/hover 首中末 +
  委托 margins/font 真值 + DBounceAnimation 采样）、同构参考图
  `tools/probe/t43_gallery_ref.cpp`（三列 204×340、选中第 2 行，与 gallery 页 1:1）。
  **探针坑**：① `DVariantListModel::data` 对所有 role 返回同一 QVariant（dlistview.cpp
  L34 `Q_UNUSED(role)`）→ 用 addItems 会让 BackgroundRole/ForegroundRole 变成字符串，
  渲染黑底白字；真值/业务必须用 QStandardItemModel（或 QVariantMap 承载多 role）。
  ② DListView 默认 itemSize=-1x-1，不 setItemSize 时 visualRect 高 -1（空视图）。
  ③ 合成 hover 事件要发到 viewport（QHoverEvent HoverEnter/HoverMove）。
  **真值（T43 固化，已写入 listview.rs 文件头）**：
  ① **背景带几何**：row 204×40；dstyleditemdelegate.cpp L1362 initStyleOption 把
  `option->rect` 底边减 itemSpacing(10) → 实际绘制 rect 204×**30**，即行顶部 30px
  背景带 + 底部 10px 行距（visualRect 仍是 40）。DListView 构造默认 RoundedBackground
  → setItemSpacing(10)；ClipCorner 在构造后切换仍保留 10（CHANGELOG 回退的 quirk）。
  ② **普通/hover**：PE_ItemBackground 用 ItemBackground（light #00000007 /
  dark #FFFFFF0C）；hover generatedBrush 实测 brush light **#191919 α31** /
  dark **#E5E5E5 α36**（本机 dtkgui 的 adjustColorValue 负增量把 L=0 抬到 10%，
  与 reference 公式不一致，按像素真值固化，已写入 item_background_hover 注释）。
  Rounded（directions=0）hover 时 dstyle.cpp L1108 把 rect 顶部内缩 1px（30→29，y+1），
  ClipCorner（Vertical）不缩；分段圆角 Beginning 上 / Middle 直 / End 下。
  ③ **选中**：delegate 跳过 PE_ItemBackground，由 PE_PanelItemViewItem 画 Highlight
  （light #1F6EE7 / dark #024CCA）——**恒全圆角 204×30**（与背景型/位置无关），
  文本 HighlightedText（light #FFFFFF / dark #F1F6FF）。
  ④ **文本**：DFontSizeManager t9 = 12pt = 16px（ascent 19/descent 5/行高 24）；
  option.rect 减 margins 后 viewItemLayout 给 textRect.x = margins.left + 9
  （空图标 right()+PM_ContentsSpacing），QTextLayout 行高 24 在内容 rect 内 VCenter，
  墨迹 bbox x=19、y=8..23（NoBackground margins=0 → x=9）。gallery 侧 gpui 字墨迹
  左/上各偏移 1/4px，文本盒取 left=margins.left+8、top 由 30 带居中（实测 0 即对齐）。
  ⑤ **DBounceAnimation**：eventFilter 装在 scroll area（不是 viewport），只累计
  **pixelDelta**；bounceBack 先 `QTimer::singleShot(100)` 再 100ms InQuart 去程、
  1000ms 回程，位移 `deltaSum/16` **C++ int 截断**。本实现补 100ms 延迟阶段、
  bounce_delta 改 trunc；DListView 不自动安装该动画（探针 findChildren=0），
  gallery 的 ListView 主动启用属演示语义。
  **实现**：listview.rs 行 = 40 高容器 + 绝对定位 30 高背景带 + 文本层；hover 用
  **双层 opacity**（基础带 hover 时 opacity 0、hover 带 opacity 1；hover 带按
  Rounded 型 y+1/h29）——gpui 的 hover/group_hover 样式不触发重排，直接改 top/h 无效
  （实测仍 30 高）。背景型为 NoBackground 时无带（hover 也不画），仅选中带。
  **gallery 页**：三列改 **204 宽**（原 280 会溢出窗口且与 Qt itemSize 不符）、列容器
  w(204) 让长 caption 换行不再撑宽列距；截图链路在 `capture_and_exit` 里把指针移到
  屏幕右下角（xdotool getdisplaygeometry），否则列表 hover 会被随机光标染色。
  **验收证据**：亮/暗 gallery 与 Qt 参考图逐像素（非文字区 meanΔ 0.005–0.007、maxΔ 11、
  >12 像素 0；文字区为 swash vs Qt subpixel 既定边界）；hover 交互抓图 Rounded
  y257..285 h29 / Clip y256..285 h30、色 #DDDDDD；`cargo test --workspace` 314 绿；
  click_tour ListView ok；回归图 `tools/regression-shots/{,dark/}ListView.png` 已重截。

- 2026-11-29 **T42 决策**（Layout 页：DFrame 三变体 + DHorizontalLine/DVerticalLine）：
  探针 `tools/probe/t42_layout.cpp`（DFrame 圆角/直角/NoFrame/NoType 四变体 × 亮暗
  + 线 20/3/sizeHint 高 + **隔离 CE_ShapedFrame 手绘**（自定义 palette Base=绿 /
  WindowText=蓝 / 笔=品红）+ 纯 QFrame 对照；输出 `/tmp/probe/out42{,d}.png`）。
  ① **圆角分支真值**：`drawRoundedRect(rect.adjusted(0.5,0.5,-0.5,-0.5), PM_FrameRadius)`
  —— 先用 **painter 背景刷**（DFrame 设的 Base 刷）填，再用 **painter 现有笔**
  （DFrame 设的 FrameBorder 1px）描同一条路径。1px 笔跨 0.5px 边界 → 直边像素底衬 =
  「50% 填充 + 50% 父底」：light 240（父底 #F8F8F8）/ 243（父底白）、dark 59（父底
  #252525）；内部 Base #FFFFFF / #282828。**不要**按「α12 直接叠父底」算（得 236/43，
  旧实现即此）。隔离实验证明笔色被沿用（品红边）、填色不取 palette Base（palette Base
  设绿仍填白）——填的是 painter 背景刷。
  ② **直角分支（frameRounded(false)）真相翻转**：QCommonStyle `PE_Frame` →
  `qDrawPlainRect(rect, WindowText 70%, 1)`——**无填充**、1px WindowText（light 75 on
  #F8F8F8 / dark 189）。旧实现画成「Base 白卡 + FrameBorder」，是错的。
  ③ **NoFrame（setFrameStyle(QFrame::NoFrame)）**：CE_ShapedFrame 整个不绘制——连
  Base 填充都没有（探针内部 = 父底 248/37）。`border(false)` 照此实现。
  ④ **NoType quirk 不复制**：`setBackgroundRole(DPalette::NoType)` 的圆角 DFrame 仍
  填白（QPainter 缺省背景刷是白），Qt 里无法表达「只描边不填底」；本实现保留
  `no_background()` 的真实语义（不填）。
  ⑤ **DHorizontalLine/DVerticalLine**：QFrame HLine/VLine，sizeHint = **3px 槽**，
  1px 线画在 `rect.height()/2`（= 槽中间行 1）；线色 10% 前景（light 223 on 248 /
  dark 59 on 37 = ObviousBackground，非 WindowText 70%）。旧实现是 1px 厚 div（无槽），
  `HorizontalLine::new` 高度 1→3（ToolTip 页图标卡随之 +2px，已重截）；新增
  `.slot()` 与 `line_offset_in_slot(slot, thickness) = floor((slot-thickness)/2)`。
  ⑥ **实现**：`Frame` 改为 canvas + `PathBuilder`（fill 与 stroke 两条同几何圆角路径，
  `rounded_rect_into` 与 `QPainterPath::addRoundedRect` 同构、半径 clamp 半短边）——
  不能用 div `border_1`（border 画在满覆盖的 bg 上，直边恒 243，且直角没有 WindowText
  分支）；`frame_paint_spec(p, rounded, border, background)` 产出 (fill, stroke) 规格
  便于测试。gallery Layout 页重写：300×120 校准卡（圆角/直角/NoFrame）+ 620 宽横线 +
  28 高竖线 + `PM_ContentsMargins/Spacing = 10` 演示卡（新增常量 `CONTENTS_MARGINS/
  CONTENTS_SPACING`）。
  ⑦ 验收：widget_diff 圆角 meanΔ 0.03/max4/超阈 0（亮）、0.01/max7（暗），直角
  逐像素 **0 差**，线 max1（224 vs 223 / 58 vs 59 取整）；`cargo test --workspace` 314
  全绿（新增 `dialogs_frame_paint_spec_matches_qt_variants`）；oracle Layout 重截；
  TSV pass；click_tour Layout ok；edge_metrics Layout 0.0026 < golden 0.0145。
  残差：直边 1 级（wgpu 混合取整）、角部 2–4 级（Slug vs Qt 扫描线 AA），已记
  known-issues。

- 2026-11-29 **T41 决策**（Spinner 页：DSpinner 16/32/48 + DIndeterminateProgressbar
  300×35 滑块 150/200px/s）：
  探针 `tools/probe/t41_spinner.cpp`（菊：真实 timer 连续抓 10 帧 + stop 后冻结帧；
  条：`findChildren<QWidget*>` 找到 slider(150)/spot(200) 子控件，停 timer/animation 后
  逐格 move 到确定位置抓 15 组；亮暗两轮 → `/tmp/probe/out41{,d}/`）。
  ① **本机动画关闭**：`DGuiApplicationHelper::testAttribute(HasAnimations)` = 0
  （`/usr/share/dsg/configs/org.deepin.dtk.preference.json` `enableDtkAnimations`
  默认 false）→ `ENABLE_ANIMATIONS=0`，不确定条 paintEvent 在画光斑前 return。
  探针 s75 五个 spot 位置逐像素相同（maxdiff 0）→ 实现默认无光斑；`spot(true)` 保留
  动画开启分支（无本机 oracle，逐列实色 + 端帽列裁切，见代码注释）。
  ② **菊真值**：连续帧拟合相位差恰 14°/30ms（f0=14°、f1=28°…）；27 圆模型
  （ir = r/4×1.1、orbit = r-ir、拖尾 10°/档、组距 120°、alpha 整数
  255/76/38/25/12/10/7/5/2）对 Qt 帧 mean|Δα| 0.022 → 公式与相位方向全部确认
  （y 向下 → 角度增大顺时针）。
  ③ **gpui 四元 quad 吸附设备像素**：`Window::paint_quad` 调 `snap_bounds`
  （gpui-pre-0.3.14 window.rs:5112/3692）→ 分数坐标 quad 被四舍五入。16px 菊的拖尾圆
  直径 4.4px、圆心全在分数坐标 → quad 版圆心抖动、圆变方块（首版截图肉眼可见）。
  改用**填充路径**（`PathBuilder` 四次三次贝塞尔，k=0.5522848，与
  `QPainterPath::addEllipse` 同构）+ `paint_path`（Slug 解析覆盖率，子像素 AA）。
  逐像素（同相位 14°、同背景 248/37）：亮 meanΔ 16/32/48 = 0.71/0.59/0.47，
  暗 0.71/0.51/0.47；超阈（>12）1–29 px / 256–2304（残差 = Slug vs Qt 扫描线 AA）。
  ④ **不确定条描边几何**：Qt 1px 笔居中于路径——轨道外半被控件矩形裁掉 → 边缘行
  只叠 50% 覆盖（light 224→213、dark 58→69）；滑块笔跨边界 → 内外像素各 0.4 α
  （探针 light x=74=(142,169,209)/x=75=(27,101,214)，dark x=74=(30,74,145)/
  x=75=(2,83,217)）。quad 吸附后无法画半像素 → 轨道用内侧 1px **半 α** 环，
  滑块用「内环+外环」各半 α（叠加后与探针逐值一致）。
  ⑤ **光斑终点** `QPropertyAnimation` end = `rect().right()` = **w-1**（原实现 w，
  偏 1px）；块 border dark = adjustColor(L+10) = #025AE8、light = #1457BC α0.8。
  ⑥ **确定性截图**：gallery `--screenshot` 置 SCREENSHOT_MODE → 菊冻结 14°、
  条冻结 phase 0.25（x=75，与探针同相位）；交互模式仍动画（两帧 diff 验证）。
  验收：cargo test 313 全绿；oracle Spinner 重截；TSV pass；click_tour Spinner ok。

- 2026-11-29 **T40 决策**（ProgressBar 页：DProgressBar 四态/禁用/DColoredProgressBar 四色）：
  探针 `tools/probe/t40_progressbar.cpp`（500×40 文本条 0/45/100、500×16 无文本 62、
  禁用 70×2、彩色 500×35 四值 ×9 阈值；亮暗两轮）。真值与落地：
  ① **尺寸**：文本态 500×40（QProgressBar::sizeHint 99×40）、无文本 500×16；圆角 = h/2
  （40→20、16→8、35→17.5）。
  ② **槽** = ObviousBackground；禁用 = Disabled 组派生 rgba(148,148,148,25)（blendColor
  保留 substrate alpha，合成 #EFEFEF），暗色 rgba(255,255,255,25)。无文本条槽色相同。
  ③ **填充形状两支**（chameleon CE_ProgressBarContents）：有文本 = pill ∩ fillRect
  （右端直边，100% 时两端圆角）；**无文本 = drawRoundedRect(fillRect,h/2) 再被 pill 裁切
  → 右端也是圆帽**（62% 实测右缘 x=304→309→304 的曲边；原实现按直边做，t62 diff 0.75%）。
  ④ **gpui-pre-wgpu 渐变着色器 bug**：prepare_background 对 sRGB 端点先
  `linear_to_srgba`（双重编码），mix 后又 `srgba_to_linear`，实色管线正常而渐变中段严重
  偏暗（红条 0→77 中点 G=18，Qt 真值 39；形状为 decode(mix(encode(c0),encode(c1),t))），
  两停靠点无法表达 → ProgressBar 改为 canvas **逐像素列铺实色**（列中心取 sRGB 线性插值，
  圆帽/半列按 8×8→16×16 子采样覆盖率逐像素铺）。红条 1.4k→0.4k 超阈。
  ⑤ **文本切换点 = 填充右缘**：SE_ProgressBarLabel 子矩形=(8,8,w-16,h-16)；
  drawWidth = val*(labelW + 2*PM_FrameRadius) = val*((w-16)+16) = val*w（原公式用 w+16
  → 白字多出 2r·val，t45 文本区大偏）。
  ⑥ **文本默认左对齐**：QProgressBar 默认 AlignLeft（collections 彩色条未设 AlignCenter
  → 文本贴 x=8 白色），新增 `align_center()`；gallery 四个文本条显式居中。
  ⑦ 禁用条无 opacity（QML 才用 .4），文本/填充均取 Disabled 组角色。
  验收：cargo test 全绿（新增 `progress_fill_shape_matches_chameleon_paths`）；oracle
  ProgressBar 重截；click_tour ProgressBar ok；暗色同链路（t0 0.98/t45 1.99/t62 0.24/
  t100 1.68/禁用 0.37，彩色 2.2–2.4）。残差：文本栅格化（gpui 亚像素彩色 fringes vs Qt
  灰度 AA）+ 圆帽 AA 每色约 30–40 px。
- 2026-11-29 **T39 决策**（Slider 页：DSwitchButton/DCheckBox/DRadioButton/DSlider）：
  探针 `tools/probe/t39_slider.cpp`（DSlider 水平 0/50/100/禁用/图标、垂直、7 刻度校准；
  开关/复选/单选全状态；亮暗两轮，active_grab 复用 T38 模式）。真值与落地：
  ① **开关静态路径柄宽 = 轨道/2 = 25×24**（PM 30×24 只用于 sizeHint/DCI 动画路径），
  58×32 外框 = 50×24 + 4px focus 预留；三态（关/开/禁用）与 Qt 逐像素零差。
  ② **复选未选边框是 2px 视觉**：`drawBorder(WindowText,1,2)` 的 1px 笔在设备像素边界
  对称 50% 覆盖，实测左右两列各 α≈0.83；用内外两条 1px 圆角描边复现（light α147/147、
  disabled α60、dark α147/103、dark-disabled α42/22，全部由探针反推）。
  ③ **复选勾选 = 主题 `checked` DCI 图标**（20×20 蒙版按 18×18 平滑缩放，盒体 17×17
  半径 5、对勾越出盒顶），矢量近似（1.6px 勾，white α225/black α240）——软边是已知残差。
  ④ 单选环：选中 16 实心 + 8 白/黑孔；未选 1px WindowText 圆环（r7）；禁用环 α120/dark42
  （Disabled 组 alpha 累积与 Qt 不一致，按像素回填）。
  ⑤ DSlider：虚线 2on/1off 相位**左段锚 a、右段锚 b**（原实现 `p=b` 起步导致 from_left
  段永不绘制 → 垂直槽全丢，是本次最大 bug）；水平槽行 14..17、垂直列 13..16（Qt 垂直
  少 1px）；垂直 area 必须 `.w(32).h(length)`（原 w/h 未互换）；图标行程区起点 = 1 个
  图标宽 16（原误用 2×16，图标滑条柄整体偏 16px）。刻度 x=floor(14+k(W-28)/(n-1))。
  验收：cargo test 全绿；oracle Slider 重截；click_tour Slider ok（拖拽/键盘）；暗色同
  链路复验（开关 0 差、滑条 0.43–0.65）。
- 2026-11-29 **T38 决策**（Edit 页七控件）：探针 `t38_edits.cpp` 六控件×{normal,focus,
  disabled,alert}×亮暗。**三个探针方法学坑**（复用价值高）：①失焦窗口 palette 走 Inactive
  组（dark Button 68→49、light 229→236，与实现差整级）→ 探针必须 activateWindow + 250ms
  事件泵；②show 后初始焦点自动落在控件上，normal 态要 clearFocus（否则误带聚焦框）；
  ③同进程多顶层连续 activateWindow 被 X11 焦点抢占防护拒绝 → 抓下一个前 hide 上一个。
  修复：输入填充 Button（gpui-kit 内核 bg=theme.background 即 Window——静态 refine 覆盖）；
  未聚焦无描边（input.border token = Button 色隐形常驻，内容不位移）；聚焦 ring =
  adjustColor(Highlight,−10L)（light (22,98,212)/dark (2,70,180)，1px 实边+外圈 halo，
  Qt 2px 记入）；侧钮外置（填充 270+缝 10+钮 40，suggest 渐变+圆角 8）；spin 高 40、
  TextEdit 底 Button/显式 96。**残差**：演示文案不同（探针占位文本 vs gallery 文案）、
  图标内容差（visibility vs Qt 眼钮、folder-open vs Qt 省略号）、spin stepper 布局
  （NumberInput 内核限制）、search 空闲居中动画——line 掩文后残差 16px≈结构完美。
- 2026-11-29 **T37 决策**（Button 页逐控件校准，8 变体 × 亮暗 × 4 态）：
  - **真值链**：`tools/probe/t37_{buttons,brush,hsl,box,metrics}.cpp` + widget_diff。
    **运行时 accent**：light Highlight = `#1F6EE7`（dtkgui 表 #0081FF 只是兜底，deepin
    DConfig accent 覆盖）→ palette.rs accent 覆盖层在 Disabled/Inactive 派生之前（Qt 同序）。
  - **adjustColor 全链与 Qt 真身逐位一致**（t37_hsl：accent+10L = (53,125,233)）。修
    `get_hsl` 色相换算 bug：Qt 整数管线 = `qRound(deg×100)` 存 16 位定点 → 整除 100 读回
    ≡ `floor(deg+0.005)`，我们原来 `round(deg/360×359)` 在色相 >181° 偏 1°（如 335°→334）；
    无彩色 H=−1。教训：**测试断言的 (50,123,233) 是 PNG 渐变顶行的合成样本**（圆角/描边下
    采样），不是 adjustColor 真值——中间值断言要对准算子层，渲染层归 widget_diff。
  - **按钮度量**（t37_metrics）：sizeHint 92×36 = CJK advance **64**（12pt=16px 四字整宽）
    + 2×**14**；原先按「紧致墨宽 62+2×15」推——advance 是布局宽度不是墨宽，实渲染 94。
  - **DButtonBox**（t37_box + 源码）：真身 = **整盒一次 CE_PushButtonBevel**（连续底色，探针
    失焦伪影 #ECECEC = Inactive 组）+ 段内 rounded(radius) 叠层；段宽 = 内容 36 − 框边距
    （首/尾 −1、中 −2）⇒ 图标段 **35/34/35**、文本段 51/50/51；**BoxButton 图标 12**、
    IconButton 图标 16（两族不同）。探针里 list/grid/caret-up 图标在 Qt 主题 **缺失**
    （actualSize 0×0）→ sizeHint 走 "XXXX" 回退分支得 48×50——首跑 118×50 真值是缺图
    伪影，同图标真值 = 104×36。
  - **DIconButton panel**：CircleButton 分支圆 = `adjusted(3,3,-3,-3)` **30×30**（此前画满
    36），图标 16 居中于 36 不随圆内缩。
  - **浮动钮阴影**：Qt drawShadow = 3r×3r 小底 blur 再九宫格拉伸，圆外 1-2px 有效 α≈0.09；
    全 α BoxShadow blur 5 强 ~5 倍 → 色压 α0.2，widget_diff 31%→2.3%。
  - **探针方法学**：grab 垫白底 → 暗色透明四角=白色伪影（差分时遮罩圆外）；失焦窗口
    palette 走 Inactive 组（正焦真值按表值）；GUI 探针与截图互斥串行。
  - **残余差异**（记录不动）：文本栅格化（swash vs hinting，已知）；bevel 1px 顶/底描边
    Δ10–13 刚超 tol 12，视觉不可见暂不加（圆角直描边会出毛刺）。Button 页 diff：push
    17.2%（全部=文本区 491/569）、suggest 14.7%、warning 18.6%、disabled 12.4%（非文本 0）
    、cmdlink 16.6%、floating 2.3%/4.6%、盒段 2/3 非图标区 **0**、panel 圆内=图标内容差
    （gallery 用 grid/探针用 search，按 golden 应用为准）。
- 2026-11-29 **T35 决策**：锯齿感两个根因都不是「无 AA」——①**文本笔画重量不足**：
  gpui(swash) 无 hinting+gamma，细字茎（<1px 宽）渲染成均匀中灰列，观感细弱发硬；
  Qt 是 hinting+gamma+RGB subpixel。修复 = 系统补装 Noto Sans CJK SC Medium
  （`apt-get download fonts-noto-cjk-extra` + `~/.local/share/fonts`，免 root），
  gallery 根 `font_weight(MEDIUM)` 级联（Normal 过细/Bold 过冲，8x 对比定稿；
  `DTK_T35_WEIGHT` 可覆盖）。②**GPU 无 mipmap 降采样锯齿**：DCI 图标层（CMakeSetup
  只有 96px 层）显示 32px、静态图（dmenu 卡 448→182=2.46:1 等 7 张）2~2.5:1 直接
  GPU 双线性采样 → 楼梯。修复 = CPU Lanczos3 预缩放到显示尺寸×dpr（Qt
  QIcon::pixmap/setScaledContents 的 SmoothTransformation 等价）：icons 新增
  `resize_rgba`（DCI/PNG 图标路径），gallery 新增 `load_scaled_picture`（7 张静态图）。
  量化工具 `tools/edge_metrics.py`（强跳变 d>60 带宽==1 记硬边，ours vs golden 硬边率
  对比）：修复后 14/16 页低于 golden（ScrollBar Δ+0.0140 = 文本细字茎残留、Window
  +0.0016），MARGIN 固化 0.05。教训：全局统计口径（硬边率/平均过渡宽）两边都「不输
  golden」时锯齿感仍存在——先 8x 放大目视找差异类别，再回头造口径。
- 2026-11-28 初始化计划。
- 2026-11-28 **命名约定（用户指示）**：项目根已叫 dtk-gpui，crate 目录与包名去掉 `dtk-` 前缀 → `theme/`、`icons/`、`widgets/`、`gallery/` + 根 facade（包名 dtk-gpui，src/lib.rs re-export）。原方案的 `dtk-core` 拆除：Rust 包名 `core` 与内建 core crate 冲突（E0659 歧义）——DCI 容器解析并入 `icons`（仅图标使用），颜色算法并入 `theme`。
- 2026-11-28 **架构分层**：行为层继承 gpui-kit 0.11.0（不 fork），外观层 DTK 化。双层取色：gpui-kit ThemeRegistry JSON 承载可映射角色（让 gpui-kit 自带组件也呈 DTK 观感）+ 自有 `DtkPalette: Global` 承载 DPalette 11 个扩展角色。控件实现三分法：A=gpui-kit 组件+DTK 主题覆盖；B=gpui base 原语拼装；C=纯自研 custom element。
- 2026-11-28 **图标**：运行时读系统图标（不打包进二进制），三级链 dsg DCI → built-in → XDG bloom SVG；解析结果全局缓存。webp 解码用 image crate（含动图帧），alpha8 为裸灰度缓冲。
- 2026-11-28 **验收方法**：1:1 不靠目测——tools/oracle.sh 启动 Qt collections 截 golden 图，gallery 每页提供 `--page <name> --screenshot <file>` 离屏截图参数，逐页对照检查单（颜色值/圆角/间距/字号/状态/图标）。像素级文本一致明确不作为验收标准。
- 2026-11-28 **环境事实**：deepin rolling，X11（:0），Vulkan OK（GTX 1650S+AMD 核显），Noto Sans CJK SC 在位，Rust 1.99.1，scrot/wmctrl/xdotool 可用。sudo 需密码（不可交互输入）→ 系统包一律 `apt-get download` + `dpkg-deb -x`（已用此法拿到 collections 二进制）。
- 2026-11-29 **T18 决策**：TabBar 用绝对定位标签 + canvas 画关闭 X/加号/圆角，父级统一接管鼠标事件（标签子元素不各自绑事件）；关闭钮坐标必须用 tab 局部坐标（曾把 bar 坐标传给子元素 left 导致 px>0 的标签关闭钮被裁）。flash 用 `with_animation` + 纯函数 `flash_opacity` 三段波形，mask/flash 共用 `rgba(0,0,255,125)`。DImageViewer 状态放 `ImageViewerState`，rebuild 用 `image::imageops::rotate*` + `icons::render::to_gpui_frame` 重建 `RenderImage`；`join_all` 不引入，裁剪/缩放均按显示方向换算。
- 2026-11-29 **T20 决策**：DArrowRectangle 采用 FloatWindow+DXcb（默认构造）几何，body = 元素内容 + margin + 箭头，四周另留 25px 透明边距画阴影（gpui content mask 会裁掉元素外的阴影，DTK 的窗口合成阴影无法照搬）；阴影用 16 层渐宽 stroke（alpha 1/2 交替，累计 ≈0.094）逼近 20px 高斯，避免 box_shadow 的矩形边界漏到箭头缺口。DToolTip 不做箭头（DTipLabel 本体无箭头），按平台最终视觉给圆角 8 + 轻阴影 + Window 底色，尺寸公式照 sizeHint；悬停 2s 用 Entity<ToolTipState> + spawn timer（token 作废旧定时器），HoverToolTip 负责 target+hover+absolute 定位。gallery 页需要 `.h(px(726.))` 显式高度才能滚动（gpui 滚动容器在 auto 交叉轴高度下不产生可滚动区域，`flex_1`/`h_full` 都不行）。
- 2026-11-29 **T21 决策**：DMessageManager 以 Entity<MessageManagerState> 承载消息栈（MessageSpec: 类型/图标/文本/动作标签/时长），发送/关闭用自由函数（Entity + App，仿 alert）；Transient 定时器 `cx.spawn` + 到时 begin_close（动画开则标 leaving，400ms 后移除）。布局用「绝对全页 overlay + flex_col justify_end + 逐条居中」；因 gpui 无 transform，滑入/滑出用宽高 0↔目标 + opacity 近似 DTK 的快照缩放（中心/底边不动）。DMessageManager 的 par 语义映射为「父级 relative、overlay inset 0」，页面根不放 padding（Qt 按 par->rect() 贴底）。gallery 侧边栏增至 20 项后超出 726：给 sidebar 显式 `.h(px(725.))` + `.id()`（gpui 的 overflow_y_scroll 只在 `Stateful<Div>` 上）+ 各项 `flex_shrink_0` 才滚动。PushButton 增加 `font_size()`（消息动作按钮用 QLabel 同款 16px；DTK 的 DPushButton 用应用默认字体）。
- 2026-11-29 **T22 决策**：gpui 无 sizeHint（Qt ContentBox 高度来自 DVBoxWidget 测量）→ `Drawer` 的内容高度必须显式 `content_height`；省略时展开自然高/折叠 0、不做动画。动画用 `with_animation` + 动画代次（epoch）作 key：初次渲染 epoch=0 直接落位（对齐 Qt 不可见时 setExpand 直接切高度），之后每次切换 epoch+1 从 0→1（收起用 1−t）；InQuad = `t²`。HeaderLine 把标题区设为 `flex_1` 承接点击（开关/箭头作为右内容独立绑定，点击不冒泡到标题区，避免一次点击切换两次）。DSwitchButton 槽按 sizeHint 58×32 居中（可见轨道 50×24 + 4px focusRect）。DrawerGroup 以 `Entity<DrawerGroupState>` 持有成员：observe 展开事件后用 `cx.defer` 收起其他抽屉（避免观察者重入），add_expand 时若抽屉已展开则补记 checked（Qt 信号在 connect 前已发出、checkedMap 漏记的 quirk）。分隔线独立用 10% 前景色而非 FrameBorder（oracle light #E5E5E5 vs FrameBorder 5% 的 #F2），边框用 `Palette::frame_border()`。DArrowLineDrawer 一并实现（任务标题未列，但属同族且 DSwitchLineExpand 的姊妹控件）。
- 2026-11-29 **gpui-pre 0.3.14 迁移**：`canvas` prepaint 闭包 3 参 `(bounds, window, cx)`、paint 4 参；`.occlude()`（非 `occlude_mouse`）；`rgba()` 返回 `Rgba` 需 `.into()`；事件处理器里的 `&mut App` 用 `App::notify(EntityId)`，`Entity::update` 闭包内用 `cx.notify()`；读 Entity 状态用 `entity.read(cx).method()`；edition 2024 下 `gen` 是保留字。另：canvas 绘制用 PathBuilder+Path 时坐标是绝对坐标（见记忆 gpui-kit-api-gotchas）。
- 2026-11-29 **T24 决策**：三个编辑族都按 oracle 的「Button 底、无描边」面板实现（不是 gpui-kit Input 的 Base 白底；聚焦才画 2px Highlight 并同步减 padding 保持内容不位移）。DCrumbEdit 用自定义 flex-wrap 胶囊 + 尾部单光标替代 QTextDocument/QTextObjectInterface：渐变/圆点/尺寸按 `crumb_intrinsic_size` 与 `crumb_visual_size` 复刻 drawObject 的 new_rect 内缩（oracle 原点 15,13），回车按 splitter 切分并去重，双击把标签并入缓冲（Qt 是插回原位置，已知简化），失焦 `on_blur → commit` 对齐 focusOutEvent；确定性渐变轮转替代 Qt 随机。DKeySequenceEdit 的录制态语义照 Qt 的 fastMode 反转：显示提示=等待按键、显示键标签=按键不录制，点击回到提示态；外部「录制」按钮走 `key_sequence_start_recording`；键名/修饰键文案用 Qt6 oracle 校准（Meta 在最前）。DIpv4LineEdit 用 `[String;4]` + `global_cursor/set_global_cursor` 复刻 Qt 的跨段光标算术，数字溢出跳下一空段、段首退格只跨段不删字；内层 DFrame 与外层同色（NoFrame）故视觉是一整块灰底，整体不画焦点框（DTK 子段 noFocusRect 的实测结果）。oracle 分两轮：offscreen 平台会把深色面板算成 #E5E5E5，必须跑 X11 才是 #444444（重要教训）。
- 2026-11-29 **T23 决策**：水波不用 SVG 栅格化/圆角裁切——`.reference` 是 gitignore 的，且 gpui 的圆形 clip 对 PaintedPath 不可依赖；改为把 `water_front.svg` 顶边三次曲线在编译期采样成 767 点常量表（0.5 单位步长），运行时逐列求「水面折线 ∩ 椭圆」再 `arc_to` 下半椭圆闭合，等价 Qt 的圆形遮罩且无裁剪依赖。波动用闭式相位（front `w−(0.4wt mod 5w)`、back `0.6wt mod 5w`、气泡 `(25·ySpeed·t) mod value`），周期 25s；状态放 `Entity<WaterProgressState>` + 33ms `cx.spawn` 循环（epoch 防旧循环），默认相位冻结 `.with_elapsed_ms()` 供可复现截图。渐变/水色：gpui 渐变插值与 Qt 肉眼一致（实测逐像素对照）；投影用 `BoxShadow` blur 4（Qt blurRadius 12 的 gpui 等价校准：底边浓度 ≈0.92、约 15px 衰减）。圆环直接复刻 Qt 的 QRect 收缩怪癖（`circle_progress_geometry` 返回椭圆中心/半径，非正方形即椭圆），扇区用外弧→内弧反向的填充路径（平头端），chunk 从 −90°（12 点）顺时针、背景逆时针补足。跑马灯按 Qt 的两副本语义实现为 `Fn() -> AnyElement` 内容构造器 + 两个 `with_animation`（只改 left/top），时长 `int(len/30)*1000ms`；限制：内容须无状态/无 ElementId（两份副本会撞 id），`playing(false)` 回到初始相位（Qt pause 保留当前相位，已知简化）。
- 2026-11-29 **T25 决策**：hover/press 状态改用 `widgets/src/flags.rs` 的 gpui Global 键控表——gpui-pre 的 `Window::use_keyed_state` 会在事件回调里断言 `current_view()`（仅 layout/prepaint/paint 可用）而 panic；`set_flag` 用 `window.refresh()` 触发重绘，`buttons.rs` 的 DIconButton hover 一并迁移（修掉 hover 任何图标按钮打崩 gallery 的隐患）。窗口三键字形内嵌 DCI 3x webp 图层（`widgets/assets/window/*.webp`，150×150 画布），SourceIn 着色后按 (glyph,color) 缓存 `Arc<RenderImage>`。DTitlebar 中央区按 updateCenterArea 的「整条居中 + 两侧按对侧宽内缩」实现；窗口壳阴影用 `BoxShadow` 近似 DXcb 合成阴影（元素外阴影必须自画 → 24px 透明边距），最大化只去圆角/阴影、保留边距，全屏连边距也去；全屏自动隐藏用顶部 2px hover 条 + 标题栏下方 hide-zone 模拟 eventFilter（隐藏态 hide-zone 从 y=2 起，避免同一次 mousemove 收起刚展开的标题栏）。标题栏菜单是页面内 absolute 面板（不是独立 popup），空白区加点击 dismiss 层并 `stop_propagation`；子菜单只画箭头不展开（已知简化）。标题栏样式区 1/3/4 不设 title（golden 实测空标题），2 号透明栏用 collections 的 movie 背景资源（`gallery/assets/movie-background.png`）+ 左自定义 caption。gallery 截图 `_exit` 跳过 libc atexit（部分页面的图形资源在 `exit()` 静态析构阶段 SIGSEGV），保证 `--screenshot` 退出码 0。已知简化：标题栏拖拽移动窗口不做（gpui 元素内模拟无意义）、窗口阴影是 BoxShadow 近似、侧边栏模糊底用 Button 色平替、菜单子菜单不展开。
- 2026-11-29 **T26 决策**：两个对话框都实现为**无状态卡面 + 回调**（与 `Dialog` 同用法）：About 的关闭/链接、License 的列表选择/返回/关闭全部由调用方驱动，`LicensePage::{List,Detail(usize)}` 对应 QStackedLayout 两页；`LicenseDialog` 的 `scale` 只服务于 gallery 预览（native 1.0；gallery 0.8 放进 1000-wide 窗口），调用方需把产品图标按同比例缩小（元素无法被组件缩放；变体 0.75 传 96）。About 右列/许可详情/列表均用 `overflow_y_scroll`（滚动条隐藏，wheel 生效），容器需**显式高度**（About 右列 193、License 卡片固定高）——gallery 的 Dialog 页根也改为显式 `.h(px(725.))`，否则 flex_1 页面不产生滚动（既有 T21 结论在本页复现；其余页面 T29 统一处理）。About 列内文本按 oracle quirk 用不透明 BrightText（QScrollArea 默认 palette 的副作用），tip 用 Thin；链接色写死 rgba(0,129,255,.9)；`setLicenseEnabled` 的富文本锚点用「前/链接/后」三段 inline flex 近似（gpui 无 rich text，已知简化）；公司 logo 缺省隐藏。License 行交替底色 = ItemBackground 恒叠 + 奇数行 AlternateBase 叠层（两层 div，避免预合成破坏 alpha）；行文字/chevron 用 WindowText 70%。DLicenseInfo 直接 serde_json 解析（错误分 Io/Json/NotArray/NotObject/NotString），license 正文查找先 search_path 后 `/usr/share/spdx-license`，首个可读文件即返回（空文件也算，与 C++ 一致）。oracle 分两轮走 X11（浅/深），DAboutDialog 的 80% 模糊底按项目约定后置，卡面用 Window 底色；gallery 用 obvious_background 背板衬出卡面。已知简化：About 的致谢链接不支持真正的文本内换行排版；license 列表文本不省略（Qt 会 elide）。
- 2026-11-29 **T32 决策**（**已被 T56 推翻，保留供追溯**）：Widget 页 = **golden 逐像素实测 + 页面内自绘**（DCalendarWidget 是
  QCalendarWidget typedef，.reference 无实现源码）。先纠正尺寸预估：控件宽 391（不是 510）——
  用周标题/日期列文字中心实测列距 55.83，且表头分隔线宽 373 佐证；导航 58 由「导航文字中心到
  周标题中心 49、行高 40」联立解出。**字体权重**：Qt 月/年按钮 `setFont(bold)`，gpui regular
  渲染的「十一月」只有 41px ink，必须 `FontWeight::BOLD`（45px）才接近 golden 的 48-50px 与
  整组位置（±1.5px）。**配色优先级**照 `QCalendarModel::formatForCell`：非本月的
  `setForeground(Disabled Text)` 覆盖周末色 → Dec 5/6（周六日但非本月）是灰不是蓝；Qt 6.8
  的周末色取 accent（#1F6EE7 = 本机系统 accent，非 Qt::red、也非调色板 Highlight #0081FF），
  与 T31 一样硬编码并记 known-issues。**交互语义**照 Qt：点日期只改 currentIndex 不换月；
  ◀/▶ 与月/年选择走 updateCurrentPage，选中日期随月/年裁切（31→30/28）。月按钮的 QMenu、
  年按钮的 QSpinBox 统一用 `TitlebarMenu` 列表（年份 ±5，Qt 的年份输入框不支持 → 简化）。
  页面结构复用 T30 的「relative 根 + absolute 滚动层 + canvas 记录根/日历原点」：弹层是页内
  absolute 面板、随滚动重新锚定，点层外关闭；日历放进白色 DFrame 感面板（base 底 + 8 圆角 +
  FrameBorder）+ 50 + 静态图。初始日期固定 2026-11-29（与 golden 同日，不读系统时钟）。
- 2026-11-29 **T29 决策**：回归管线收敛为「Qt golden + gallery 截图 + 人工结论表 → 报告」：
  `tools/oracle.sh --all` 一次跑完（Qt 16 页 + gallery 25 页，~1m50s），逐页结论维护在
  `tools/regression-pages.tsv`（脚本只采集证据/汇总，不臆造视觉判断），已知差异维护在
  `tools/regression-known-issues.md`。**Qt 基准侧两个坑**：①collections 必须
  `setsid --fork` 启动——留在 shell 作业表里的后台子进程会让脚本收尾时一直等它退出
  （实测 5 分钟不返回，需手工 kill）；②侧边栏点击坐标不能目测：用 16 张 golden 的蓝色
  选中条实测「行高 40、首行中心 70」，旧值 38.7 在第 15 行偏差一行（15-ImageViewer 被截成
  LCDNumber），golden 已按新标定全部重截。**回归发现的真实缺口**：collections 的
  Menu/RubberBand/Widget/LCDNumber 四页根本没有对应任务，gallery 一直是占位页；
  按 `dwidgetstype.h` 它们只是 QMenu/QCalendarWidget/QLCDNumber/QRubberBand 的 typedef，
  示例页 = 真实 Qt 控件 + 官方静态截图（资源在 `examples/collections/images/example/`），
  因此拆成 T30–T33（各页独立，可直接拷图）。M5 在 T30–T34 完成前不勾选、不写 RELAY:EXIT。
  gallery 页滚动未在 T29 统一重构（组件级对照不依赖整页滚动），登记 T34。
- 2026-11-29 **T28 决策**：尺寸模式收敛为**单一真值表** `widgets/src/sizemode.rs`（对应 `DSizeModeHelper::element` + `DStyle::pixelMetric`），各控件族原散落的 `*_for(mode)` 全部改为委托它，避免双份常量漂移；全局当前模式仍在 `theme::state::DtkTheme`（`DGuiApplicationHelper` 单例语义），`SizeMode::from_env_value` 按 C++ `toInt` 语义只认 "1"=Compact。`theme_json` 的 `radius` token 随模式 8→6（必须是整数 usize，浮点会让 gpui-kit `ThemeConfig` 解析失败）；`set_size_mode` 必须重新 `apply` 主题 JSON，否则 gpui-kit 自带 Input/Menu 不会变圆角。**关键 quirk**：gpui-kit `Input` 有同名固有 `h()`（只对多行生效），`Input::new().h(px(24.))` 对单行无效 → 用 `gpui::Styled::h` 才能把 DTK 的 24/36 覆盖到默认 32；此修复让普通模式输入框从 32 回归 DTK 的 36。DFloatingButton 用本机 dtk6 探针实测（`/tmp/t28/qt/probe.cpp`）：normal sizeHint 54×54（内容 48+3px 阴影边）、compact 42×42（内容 36）；DIconButton 36/24，flat 12 恒定；据此改为 42/54 外框 + 36/48 内容圆。QML FlowStyle 派生的 ProgressBar/ScrollBar 无 sizeMode（dtkdeclarative 未接该逻辑），保持固定 8/4 等值；gpui-kit Slider 柄形仍是圆点（仅行高/柄厚取值切换），均记为已知边界。HiDPI：gpui-pre 的 X11 后端只认 `GPUI_X11_SCALE_FACTOR`（不认 winit 的 `WINIT_X11_SCALE_FACTOR`），gallery `--scale` 据此设置并在 1.5x/2x 实测；预览缩放（About 0.75/FileDialog 0.72）改为四舍五入 `preview_px`，DCI 图标仍按 `round(逻辑×dpr)` / 层 `ceil(dpr)`。截图链路：`capture_and_exit` 增加 `wmctrl -b add,above` + 激活，避免被宿主全屏窗口遮挡（T27 教训固化）。
- 2026-11-29 **T27 决策**：dtkwidget 的 `dfiledialog.cpp` 只是 QFileDialog 的薄包装（仅设 `_dtk_widget_custom_combobox_list` / `_dtk_widget_custom_lineedit_list` / `_dtk_widget_filedialog_mixed_selection` 属性），可见界面由 DDE 平台主题绘制 → 视觉真值只能取 collections 的 `DFileDialog_1/_2.png` 逐像素测量（规格见上「DFileDialog 规格」）。实现为**纯函数模型层 + 无状态元素 + 回调**：`file_dialog_metrics(scale, has_filters)` 统一产出编辑框/取消/保存矩形与过滤器按钮矩形，gallery 侧径与 native 完全同源；`FileSidebarKey` 枚举承载 11 项（默认路径 + 分隔线位置），`scan_directory/sort_file_entries` 真实读盘（目录在前、隐藏项按 `show_hidden` 过滤），`FileFilter::parse` 无 `*`/`?` 的模式直接丢弃（空模式表 = 匹配全部，因此「所有文件」天然全过），`filter_entry_indices` 永远保留目录。侧栏/工具条字形不能用 DCI（collections 无对应图标）→ `glyph_paths` 手绘 20×20 design box 矢量（chevron/home/搜索/网格/列表/详情/关闭/清除），canvas + PathBuilder 描边。XDG 目录解析读 `~/.config/user-dirs.dirs`（`XDG_DESKTOP_DIR="$HOME/桌面"`）优先，英文目录存在则用之，否则中文名兜底；「最近访问」无历史后端，映射到 HOME（已知简化）。过滤器行按 `_2` 布局：名称/格式编辑框加宽至 812.5、取消/保存改为右列 x=909 上下堆叠（无格式行时才是并排）；过滤器下拉无 popup，gallery 点击循环切换（已知简化）。列表/详情视图为补充实现（collections 截图只有图标视图；行高 40 与 DListView 规格对齐），橡皮筋框选不做。gallery 页用 0.72 缩放（1074-wide 放不进 1000 窗口；元素整体 scale + 各常数同乘，DCI 图标由 `DtkIcon::size` 同比例缩小），初始态对齐 `_2`（有过滤器、文件名 deepin_V20.jpg、过滤器「所有文件」）。截图陷阱：scrot 抓全屏时 gallery 会被 ZCode 窗口遮挡 → 先 `wmctrl -i -r <id> -b add,above` 提到置顶再 scrot，鼠标停在 (5,5) 避免 hover 态。
- 2026-11-29 **T30 决策**：Menu 页 = **官方静态资源 + 复刻交互**：四张菜单卡与 DMenu.png 直接拷贝 collections 原图（`gallery/assets/`，按 `setFixedSize` + `ScaledContents` 拉伸），三卡用 `items_end + justify_evenly` 复刻 Qt `HBoxLayout` 对固定宽项的均分（golden 实测首尾也有 ~248px 间距，不是靠左排列）。描边动画映射为 `with_animation`：Qt 是 QPropertyAnimation 每 1000ms 255→0、finished 后反向 0→255（无限往返），gpui 用 2000ms `repeat` + 三角波 `opacity` 在 2s 内完成一个完整周期；只在 hovered 时挂动画（离开/关闭菜单恢复满 alpha，初始不画——与 paintRegion 的首次绘制时序一致）。**点/悬停状态放 Gallery 字段**，坐标换算靠两个 canvas prepaint 记录 image/root 的 window 原点（gpui 的 `MouseDownEvent.position` 是窗口坐标、不是屏幕坐标；曾按屏幕坐标算导致右键落在区域外）。右键菜单复用 `TitlebarMenu`（DTK QMenu 观感，9 项+2 分隔线+3 子菜单箭头），弹层做成内容区 absolute 面板：菜单外点击用全屏透明层关闭（第一下只关菜单，与 QMenu popup 一致），越界按估算尺寸回拉进内容区（Qt 是屏幕内收）；子菜单只画箭头（同 T25 简化）。报告生成脚本的 §2/§4 改为 TSV 状态驱动，避免占位页清单硬编码在 oracle.sh 内（T31–T33 完成时只需改 TSV）。
- 2026-11-29 **T31 决策**：RubberBand 页 = **官方静态图 + 交互等价**。Qt 示例页的 292 宽描述栏 +
  DFrame 在 gallery 1000 宽窗口（内容区 799）放不下 → 沿用 gallery 统一的「标题 + 说明」页头，
  示例区用 `stretch + 550×356 图 + 底部 30` 复刻 Qt 的垂直布局。运行时框选按 Qt 语义：
  press 记录起点并显示、move 更新 `QRect(origin,pos).normalized()`、release 隐藏，
  `on_mouse_up_out` 兜底拖出区域释放；原点是 canvas prepaint 记录的示例区窗口原点
  （gpui 事件是窗口坐标）。**绘制真值用 oracle 差分取**：拖拽中 vs 释放后内部全等 →
  QRubberBand 无填充，仅 1px 描边；描边像素回归 = 本机 accent #1F6EE7 × 30% 不透明度
  （QPalette Highlight 在 DTK 平台主题下是本机 accent，不是调色板表的 #0081FF；本页按 oracle
  硬编码，T32 的周末/今日蓝同样面临该选择）。gpui 的 1px stroke 在对齐整数坐标时跨 3 行
  抗锯齿（拟合 α 只有 0.15）→ 路径坐标统一 +0.5px，得到清晰单行 0.30α（oracle 为单行 0.28α +
  内侧 0.10α 余晖，已知差异记录在 regression-known-issues.md）。静态图里的蓝框是 PNG 内容。
  **编译坑**：`on_mouse_down/up` 闭包必须把参数全部标注类型（`&mut gpui_kit::Window` /
  `&mut gpui_kit::App`），否则报「implementation of Fn is not general enough」；同一处理器注册
  到 `on_mouse_up` 与 `on_mouse_up_out` 时闭包不 Copy，用捕获 `WeakEntity` 的工厂闭包生成两份。
- 2026-11-29 **T33 决策**：LCDNumber 页 = **Qt 源码逐行移植 + golden 像素校验**。DLCDNumber 是
  `QLCDNumber` typedef，Qt5 源码在 `~/work/repo/dde/dde-tray-loader/qtbase-opensource-src-5.15.8/
  src/widgets/widgets/qlcdnumber.cpp`（Qt 6.8 绘制算法相同）。**推翻旧 handoff 的「细描边空心段」**：
  默认是 **Filled 段样式**（`fill && shadow`）——先用前景色填充段多边形，再用 `QPalette::Light`
  (#E6E6E6) / `Dark` (#E3E3E3) 画同一组顶点的 1px 浮雕折线；`shadow` 时 painter 整体
  `translate(0.5,0.5)`，因此浮雕线是清晰的单行像素。几何全是整数除法：`segLen = min(w*5/(n*(5+ds)+ds),
  h*5/12)`、段厚 `segLen/5`、步进 `segLen*(5+ds)/5`、`xOffset=(w-n*adv+segLen/5)/2`、
  `yOffset=(h-segLen*2)/2`；中横段有 `width & 1` 修正分支。82×64/2 位 → (26,5,31,12,6)，与 golden
  八字段逐像素对齐（mean Δ1.7/255）。gpui 用 canvas + `PathBuilder::fill/stroke` 按段序「先填充后浮雕」
  绘制，坐标 +0.5px 对齐像素中心（同 T31 的 1px 行教训）。资源 1136×888 @2x 带 alpha，按
  `ObjectFit::Fill` 显示 568×444。页面 spacing 用示例代码的 30（Qt DFrame 固定 630 多出的 72px
  被布局分掉，golden 实测 LCD→图 53 → 记 known-issues）。
- 2026-11-29 **T34 决策**：页面滚动统一为 **`flex_1()` + `h(px(725.))` + `min_h_0` +
  `overflow_y_scroll()`**。gpui 的 scroll 容器在 auto 交叉轴高度下不产生可滚动区域（T20/T26 结论），
  必须显式高度；但**高度与宽度缺一不可**：只给 `h(725)`（删掉 `flex_1`）会让页根在主轴上缩成内容宽
  → TabBar 页整条偏 1px（用「新截图 vs HEAD 逐像素差分 + 横向平移搜索」定位：dx=1 时差分为 0）。
  因此行内页面根保留 `flex_1` 管宽度、显式 `h(725)` 管高度。Widget/Menu 的根仍用
  `.absolute()` + 内层滚动层（它们的弹层坐标依赖 h_full）；Message 根补 h(725)（消息层贴底）。
  验证时不要依赖整页 wheel 变化判断「有没有滚动」：ListView/Tree/ScrollBar/ImageViewer 等页面的
  内层控件会吃掉 wheel（ImageViewer 是缩放）；Edit 页内容 746 > 725 是唯一可稳定复现的溢出样本
  （修复前最后 21px 不可达）。回归证据：其余 23 页截图与 T33 基线逐像素一致（ListView 旧基线
  带一行 hover 背景、Spinner 是动画相位；页根 726→725 只在底部留 22×1px 差值）。
- 2026-11-29 **第二轮启动决策**：第一轮账本（T1–T34，M0–M5）已归档 `.relay/archive/2026-11-29-plan/`；
  本轮按用户要求「每个控件一个单独实施任务」拆 T35–T61（M6 全局修复 2 + 逐控件 24 页 + 收尾 1），
  每任务统一走「C++ oracle 真值 → gallery 截图 → 逐像素 diff → 修复 → verify」SOP（见上方法论）。
  GUI 截图/巡检类验收命令**互斥执行**（GUI 独占），verify 命令串行 `&&` 连接保证不并行。

- 2026-11-30 **T55 决策**：Window 页真值以 `tools/probe/t55_window.cpp` 为准（复现 collections
  四杆 + 实时 DMainWindow + QMenu）。① **圆角两个量**：顶窗壳运行时 `windowRadius()`=**12**
  （推翻 T25 的 18；18 只是 `PM_TopLevelWindowRadius` style metric），collections 的独立
  ExampTitlebar 是**字面量 18**——`WINDOW_RADIUS` 与 `TITLEBAR_FRAME_RADIUS` 分开，勿混用。
  ② **字形缩放**：DCI 3x 图层经 Qt `QImage::scaled(SmoothTransformation)` = 整数比**面积平均**
  （3×3 盒式平均与 golden 矩阵逐像素一致；GPU 双线性 100/233 的角/芯值明显不对）→ 实现用
  预乘两遍面积重采样 `resize_area` 后按尺寸缓存贴图，不再用 `ObjectFit` 缩放。
  ③ **hover/press**：hover = 10% 前景叠 Base（亮 #E6E6E6/暗 #3D3D3D），press 保持该底色、
  字形改画 Highlight（亮 #1F6EE7/暗 #024CCA）——探针日志里的 "press center=E6E6E6" 是采样点
  落在字形空隙，看 PNG 才清楚（press 整钮蓝 vs 单字形蓝两种解读都出现过，以 PNG 为准）。
  ④ **左区自适应**：Qt `addWidget(QLabel(AlignLeft))` 的左区被布局钳到 `530−200−5=325`，
  QLabel 不换行、超界直接截断 → 左自定义控件槽按声明宽 `overflow_hidden` 裁剪，bar2 字幕用
  Regular 16px（全局 Medium 会累计 +18px 与菜单钮重叠）。⑤ **阴影**：`titlebar_shadow_20px.svg`
  只有 stop-opacity、无 fill（SVG 默认黑）→ 暗色也是**黑** α.10（37→33），不是白叠层；
  gpui 渐变会 ±1 抖动。⑥ **边框**：1px 8% 画在内容之上（`rect().adjusted(0,0,-1,-1)` 不挤
  布局），标题栏边框 canvas 用 radius−0.5 的内缩路径；内容裁剪由 `overflow_hidden` 完成
  （gpui-fast 0.1.19 的圆角 clip 正常，早前「裁剪失效」是对页面底色的误读）。
  ⑦ **探针深色伪影**：`DPaletteHelper` 缓存浅色 → dark bar 边框 38；实机 collections 深色
  顶行 61（白 10%），以实机深色截图判别（known-issues T55）。⑧ 侧栏条带/侧栏体回退色
  #D2D2D2/#202020（`DBlurEffectWidget::getMaskColor` 无模糊分支）；探针 demo 的侧栏 229 是
  探针自设 palette，不是 DTK 真值。

## 接力索引
- 会话账本：`.relay/state.json`（第一轮 25 会话 + 本轮）
- 交接文档：`.relay/journal/HANDOFF-*.md`（以最新为准；第一轮 HANDOFF-001..023 在 journal 与归档各一份）
- 参考源码：`.reference/{dtkwidget,dtkgui,dtkdeclarative,ely-gpui-components}` + `.reference/dtk6widget-examples-extract/`（Qt collections 二进制）+ `~/work/repo/dde/dtkcore`（DCI 容器）+ `~/work/repo/dde/dde-tray-loader/qtbase-opensource-src-5.15.8/`（QLCDNumber 等 Qt 控件源码）
- 约定：`.relay/` 建议纳入版本库（团队接力）；个人项目可自行 gitignore。
