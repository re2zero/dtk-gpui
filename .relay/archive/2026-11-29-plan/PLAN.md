# 项目计划：dtk-gpui

<!-- RELAY:EXIT -->

<!-- 本文件是接力的「计划层」真相源：里程碑完成就勾选，决策与死路只追加不删改。
     全部完成或终止时：在文件顶部另起一行写入「退出标记」——HTML 注释内写 RELAY:EXIT。 -->

## 目标与范围

**一句话目标**：用 Rust + gpui-kit（0.11.0，crates.io，pin gpui-pre）1:1 复刻 DTK6（dtkwidget 6.7）的全部可见控件、图标机制与主题系统，产出「可复用组件库 + 复刻 Qt `collections` 示例的 gallery」，gallery 与 Qt 原版逐页截图对照作为验收基准。

**Out of scope（明确不做）**：
- 不迁移 QStyle/QSS 机制（改为逐控件提取绘制规格：尺寸/圆角/配色/状态机）
- 不追求 Qt 文本光栅化像素级一致（验收标准：几何、颜色、形状、状态、图标主题行为一致）
- 废弃类不复刻：DSegmentedControl、DImageButton、DToast、DBaseExpand、DExpandGroup、DSimpleListView、DThemeManager、DApplicationHelper（已废弃）
- DPrintPreviewDialog、DSettingsDialog（依赖 dtkcore DSettings JSON）→ P2 按需，不阻塞主线
- Wayland 专属效果（behind-window blur、treeland 外观协议）后置；先以本机 X11 会话为准
- Qt typedef 别名类（DTableView/DTreeView 等无独立实现的）不单独实现，靠委托/样式层覆盖

## 里程碑

- [x] M0 骨架与主题管线 —— 验收：cargo check --workspace 通过；gallery 壳可运行、浅/深色切换生效；首页截图与 Qt collections 对照通过
- [x] M1 图标子系统（DCI + 三级查找链） —— 验收：DCI 解析单测对照 dtkcore 行为通过；Icon::from_theme 渲染系统 bloom 图标（含亮暗两态）；gallery 图标矩阵页截图对照
- [x] M2 P0 基础控件（约 20 个） —— 验收：gallery Button/Edit/Slider/Spinner/ProgressBar 页截图对照通过
- [x] M3 列表与视图 —— 验收：gallery ListView/ScrollBar/Widget 页截图对照通过
- [x] M4 反馈与特效 —— 验收：gallery ToolTip/Dialog/Window 页对照通过
- [x] M5 应用层与收尾 —— 验收：16 页全回归对照通过 + README/使用文档
## 当前焦点
- **M5 完成**：T30–T33 补齐回归发现的 4 个占位页，T34 统一页面滚动。
  `bash tools/oracle.sh --all` 报告 **16 通过 / 0 占位 / 0 缺失**（25/25 页截图非空），
  `cargo test --workspace` **307** 绿（gallery 15 / icons 19 / theme 20 / widgets 253），
  README 已更新（M5 ✅、16/16、测试计数）。全部里程碑完成 → 已写 RELAY:EXIT。
- T34（页面滚动统一）已完成并 verify（本地 VERIFY_OK：`cargo build -p gallery` +
  `--page Dialog --screenshot` 非空）：
  - 所有页根统一 **`flex_1()`（撑满宽度）+ `h(px(725.))`（显式高度）+ `min_h_0` +
    `overflow_y_scroll`**；Message 根补 h(725)，Widget/Menu 保留 absolute 内层滚动。
  - **只给 h(725) 而删掉 flex_1 会让页根缩成内容宽**（TabBar 整条偏 1px，逐像素
    差分定位）→ 两者都要：flex_1 管行内宽度、h(725) 管交叉轴高度。
  - 验证：Edit 页内容 746 > 725（修复前最后 21px 滚不到）；wheel 滚动后内容上移
    70911 px（证据 `tools/regression-shots/extra/Edit-scroll-{top,bottom}.png`）。
    oracle 重跑后其余 23 页截图与旧基线逐像素一致（ListView 旧基线带一行 hover、
    Spinner 是动画相位，均为良性差异；页根高度 726→725 只在底部留 22×1px 差异）。
- T33（LCDNumber 页）已完成并 verify（本地 VERIFY_OK：`cargo build -p gallery` +
  `--page LCDNumber --screenshot` 非空；gallery 15 单测；全仓 **307** 绿）：
  - `gallery/assets/dlcdnumber.png`（collections 原图 1136×888 @2x，显示 568×444，
    `ObjectFit::Fill`；PNG 带 alpha，golden 是 alpha 合成在白底上）。
  - **七段 = Qt Filled 样式**（golden 实测推翻 old handoff「空心段」判断）：
    `QLCDNumberPrivate::drawSegment` 前景填充多边形 + `QPalette::Light` `#E6E6E6` /
    `Dark` `#E3E3E3` 1px 浮雕线，painter 整体 `translate(0.5,0.5)` 对齐像素中心。
  - 几何照 Qt 整数公式（`drawString`）：82×64/2 位 → segLen 26、段厚 5、步进 31、
    偏移 (12,6)；八字段区域与 golden **逐像素对齐**（mean Δ1.7/255，>40 的 33/3477
    集中在斜边抗锯齿）。
  - 4 个单测（metrics / getSegments 段表 / 段多边形含 `width&1` 分支 / 浮雕 Light/Dark
    run）；页面 = 82×64 LCD + 30 + 568×444 图 + 20（Qt 代码 spacing 30；Qt 的 DFrame
    固定高 630 多出的 72px 由布局分掉 → golden LCD→图实测 53，记 known-issues）。
- T32（Widget 页）已完成并 verify（本地 VERIFY_OK：`cargo build -p gallery` +
  `--page Widget --screenshot` 非空；gallery 11 单测；全仓 **303** 绿；代码提交 `687a8ea`）：
  - `gallery/assets/dcalendarwidget.png`（collections 原图 1140×852，显示 550×406，
    `ObjectFit::Fill`）。
  - **golden 实测规格（推翻 handoff-020 的 510 宽预估）**：DCalendarWidget 控件宽
    **391**（7 列 ×55.86，列中心 1116.5..1451.5）、导航条 **58**、周标题行 **40**、
    日期行 **40**、今日圆点直径 **38**；周标题底部 2px `#F3F3F3` 分隔线左右内缩 9
    （FrameBorder 叠白底）。日期文本 `#4D4D4D`（Text 70%）、非本月 `#B8B8B8`
    （Disabled Text/PlaceholderText）、周末与选中 accent **#1F6EE7**。
  - 导航：◀/▶ 为 8×14、3px 描边的「<」「>」（中心距控件边 25.4）；标题组
    「十一月 ⌄ 2026 ⌄」居中、16px **bold**（Qt `QCalToolButton` setFont(bold)；
    regular 时字宽不足，bold 后整组与 golden 对齐到 ±1.5px），年月下箭头 11×6、2px 描边。
  - 交互：◀/▶ 换月并按 `QDate::addMonths` 裁 31 日、选中日期同步；月名/年号点开
    `TitlebarMenu` 列表（Qt 是 QMenu/QSpinBox → 记 known-issues，年 ±5 年）；点日期
    只改选中不换月（`QCalendarView::mousePressEvent`）；点层外关闭弹层。
  - 布局：白色 DFrame 感面板（base 底 + 8 圆角 + FrameBorder）+ 日历 + 50 + 550×406 图；
    页根用 T30 的 `relative + absolute 滚动层 + 画布记录原点` 结构，弹层锚点随滚动更新。
  - 单测 6 个（周一开头网格 / 2026-11 首末行 / 闰年 2 月 / 年月加减与日期裁切 /
    配色优先级 / 月名周名）；回归：TSV Widget→pass，报告 **15 通过 / 1 占位 / 0 缺失**；
    交互证据 `tools/regression-shots/extra/Widget-{next,month-popup,year-popup,day}.png`。
- T31（RubberBand 页）已完成并 verify（本地跑验收命令 VERIFY_OK；gallery 3 单测；
  全仓 **297** 绿；代码提交 `b3d99fa`）：
  - `gallery/assets/drubberband.png`（collections 原图 1140×786，显示 550×356，
    `ObjectFit::Fill`）；页面 = 标题/说明 + 示例区（stretch + 图 + 底部 30）。
  - 交互：按下记录起点并显示，拖动按 `QRect(origin,pos).normalized()` 更新，
    释放隐藏；`on_mouse_up_out` 覆盖拖出示例区释放；canvas prepaint 记录示例区
    窗口原点，鼠标窗口坐标减原点得局部坐标（T30 同款）。
  - **X11 oracle 差分实测**：拖拽中 vs 释放后，矩形内部 42336 像素全等 →
    QRubberBand 只有 1px 描边、**无填充**；描边像素回归 color≈(30,109,229)
    =本机 accent #1F6EE7、α≈0.28（按 30% 不透明度绘制）。1px 描边需 +0.5px
    半像素偏移，否则跨 3 行 α≈0.15 糊成软线。
  - 回归：TSV RubberBand→pass；报告 14 通过 / 2 占位 / 0 缺失；交互证据
    `tools/regression-shots/extra/RubberBand-{drag,after}.png`。
- T30（Menu 页）已完成并 verify（`cargo build -p gallery` +
  `--page Menu --screenshot` 非空；gallery 2 单测；全仓 294 绿）：
  - `gallery/assets/dmenu-{picture-1..4,dmenu}.png`（collections 官方原图）；
    四卡 182×400 / 182×391 / 162×211 / 350×113 底部对齐、`justify_evenly`
    复刻 Qt `HBoxLayout` 对固定宽项的均分（实测 golden 首尾也有 248px 间距）；
    DMenu.png 550×373。
  - 悬停描边：`with_animation(2s repeat)` + 三角波（前 1s 255→0、后 1s 0→255）
    画 `QColor(15,207,255)` 折线 (76,236)→(278,236)→(278,136)→(537,136)→
    (537,345)→(76,345) + (370,218) 文本「右键点击空白区域」；离开/菜单关闭
    恢复满 alpha（paintRegion 语义）；初始不画（对齐 golden 无描边）。
  - 右键命中区 `QRect(278,136,259,100) ∪ QRect(76,236,461,109)`；弹出
    `TitlebarMenu`（9 项 + 2 分隔线 + 3 子菜单箭头），点项/点外关闭；弹层在
    内容区 absolute 定位（canvas prepaint 记录 image/root 原点），越界回拉；
    子菜单只画箭头（同 T25）。
  - 回归：TSV Menu→pass；`oracle.sh --report` 的 §2/§4 改为 TSV 状态驱动
    （不再硬编码占位页），报告 13 通过 / 3 占位 / 0 缺失。
  - 交互证据 `tools/regression-shots/extra/Menu-{hover,popup}.png`（悬停帧由
    6 帧连拍取 alpha 最大者；实测 alpha 0.84→0.2 衰减，动画往返生效）。
- T29（全量回归 + 文档）已完成并 verify（`bash tools/oracle.sh --all` 通过，
  1m50s；25/25 截图非空；报告 `regression-report.md` 已提交，代码提交 `691264a`）：
  - `tools/oracle.sh` 重构：`--all`（Qt 16 golden + gallery 25 页 + 报告）、
    `--golden`/`--gallery [--dark|--pages]`/`--report`/`--page`/`--check`。
  - **修掉收尾挂死**：collections 改用 `setsid --fork` 启动 + `pkill -x collections`
    （后台子进程留在作业表里会让脚本等到进程退出，T29 实测 `--all` 5 分钟不返回）。
  - **侧边栏标定修正**：选中条实测行高 **40**、首行中心 **y=70**（旧 38.7 到第 15 行
    偏移一行，导致 15-ImageViewer 曾截成 LCDNumber）；16 页 golden 已全部重截。
  - 结论：**16 页 12 通过 / 4 占位 / 0 缺失**；9 个补充页全通过；按钮 36px、
    输入框 36px（golden 实测 36，T28 修正生效）等关键指标已量化。
  - `README.md`：构建/测试、gallery 参数表、组件库接线、**图标查找链 + DCI/palette/
    HiDPI 用法**、组件清单、oracle 回归方法、已知差异摘要。
  - `tools/regression-pages.tsv`（25 页人工结论）+ `tools/regression-known-issues.md`
    （平台边界/控件族简化）；证据 `tools/golden/16` + `tools/regression-shots/25`。
- T28（SizeMode + HiDPI）已完成并 verify（8 单测 `cargo test -p widgets sizemode`；
  widgets **253** passed；全仓 **292** = widgets 253 + icons 19 + theme 20；代码提交
  `6fde473`）：
  - 新增 `widgets/src/sizemode.rs`：`DSizeModeHelper::element` 等价自由函数 + DStyle
    `pixelMetric` 全表（frame radius 6/8、button min 24/36、switch 24×20/30×24、
    floating shadow 4/8+2/4+3/6、layout margin/spacing 6/8+2/5、slider 16×20/20×24、
    icon button 12/20、floating button 42/54、lineedit 图标 18/24+侧钮 28/40、
    titlebar 40/50+图标 24/32、dialog 竖线 20/30、key label 18/24、message 20/30+
    20/32+24/36）+ 与模式无关的固定值（18/10/2/300 等）+ HiDPI 辅助
    （`snap_to_device`/`device_pixels`/`icon_pixel_size`/`icon_layer_ratio`/
    `preview_px`）。
  - `theme`：`SizeMode::frame_radius/from_env_value/from_env`、
    `DtkTheme::init_with_size_mode`（`D_DTK_SIZEMODE=1` 初始化紧凑）、
    `set_size_mode` 重新应用 theme_json（radius token 6/8，影响 gpui-kit Input/Menu）。
  - 贯穿修复：floating 消息宽高/图标/关闭/动作按钮按模式；tooltip 渲染圆角 6/8；
    DLineEdit 右侧图标 18/24（并修正 `Input` 固有 `h()` 只作用于多行、必须用
    `Styled::h` 才能把 DTK 的 24/36 覆盖到 gpui-kit 默认 32）；DKeyLabel
    `max(最小高, 26)`；DFloatingButton 42/54（DTK probe 实测 sizeHint）；
    titlebar 图标 24/32；slider 行高/柄厚 20/24；alert/floating/dialog/switch/
    treeview 全部收敛到 sizemode 单一真值。
  - gallery：`--compact`、`--scale <dpr>`（设 `GPUI_X11_SCALE_FACTOR`，1.5x/2x 实测）、
    `--screenshot` 自动 `wmctrl -b add,above` 置顶；新增 **SizeMode 页**
    （普通/紧凑 ButtonBox 实时切换 + 指标对照表 + HiDPI 读数 + 样例）。
  - 已知边界：QML FlowStyle 派生的 ProgressBar/ScrollBar 不随尺寸模式
    （dtkdeclarative 无 sizeMode）；gpui-kit Slider 的柄仍是圆点（仅行高切换）；
    DSearchEdit 前缀图标仍 16（`PM_LineEditIconSize=20` 常量，未在 T28 改动）；
    About/FileDialog 是固定尺寸顶窗，不随模式。
- T27（DFileDialog）已完成并 verify（22 单测；全 crate 244 passed；全仓
  280 = widgets 244 + icons 19 + theme 17；代码提交 1087448）：
  `widgets/src/filedialog.rs`（约 2600 行，含 22 单测）+ `widgets/src/lib.rs`
  导出；gallery 新增 FileDialog 页（第 24 项，0.72 预览 773×474）：真实
  HOME/Desktop 目录、侧栏 11 项、返回/前进历史、图标/列表/详情三视图、
  格式过滤轮换、文件名 Input + 清除、保存/打开/选择目录三模式、双击文件夹
  进入 / 双击文件接受、取消/关闭/重开，浅深交互实测通过。**发现**：dtkwidget
  的 DFileDialog 只是 QFileDialog 薄封装（可见 UI 由 DDE 平台主题渲染），
  视觉按 collections DFileDialog_1/_2.png 复刻；_2 的格式行布局是按钮右侧
  上下堆叠；截图时 gallery 被全屏 ZCode 遮挡需 `wmctrl -b add,above`。
- T26（DAboutDialog/DLicenseDialog）已完成并 verify（15 单测；全 crate
  222 passed；全仓 258 = widgets 222 + icons 19 + theme 17）：
  `widgets/src/about.rs`（1841 行）+ `widgets/src/lib.rs` 导出 + serde_json；
  gallery Dialog 页新增 DAboutDialog（540×290，浅/深）、变体（Features 链接/
  红点/setLicenseEnabled 致谢链接，0.75 预览）、DLicenseDialog（900×800，
  gallery 0.8 预览，列表/详情/返回/关闭/重开实测）。**发现**：gallery 多数
  页面的 `overflow_y_scroll` 因 auto 高度不生效（flex_1 也不行），Dialog 页
  已改为显式 `.h(px(725.))`；T29 全回归前需统一处理其余页面（见 findings）。
- T25（DMainWindow/DTitlebar + 窗口壳）已完成并 verify（22 单测；全 crate
  207 passed；全仓 243 = widgets 207 + icons 19 + theme 17）：
  `widgets/src/window.rs` + `widgets/src/flags.rs`；gallery Window 页（Qt
  collections 第 5 页）实现：实时 DMainWindow（标题栏图标/侧边栏钮/中央标题/
  菜单/三键、侧边栏导航、内容区）、18px 圆角窗口壳 + 客户端阴影、QMenu
  下拉、最大化/还原/关闭/重开、全屏自动隐藏标题栏（顶部 2px 唤出）、双击
  标题栏最大化、四种 DTitleBar 样式（1/3/4 空标题，2 透明栏 + movie 背景），
  浅/深截图与 golden 05-Window 对照、菜单 hover/点击、三键 hover/press、
  最大化/还原/关闭/重开、全屏隐藏/唤出/退出全屏、侧边栏与分隔线开关实测通过。
- T23（进度特效族）已完成并 verify（18 单测；全 crate 160 passed；全仓 196）：
  `widgets/src/effects.rs`；gallery 新增 Effects 页（第 22 项）：DCircleProgress
  三态（默认 cyan/darkCyan、点击 +10%、lineWidth 8 双标签）、DWaterProgress
  三态（运行 60%、冻结相位 99%、100%）、DTickEffect（360×32，播放/暂停、
  四向切换），浅/深截图与点击圆环、水波 +10、停止水波、跑马灯位移实测通过。
- T22（抽屉族）已完成并 verify（16 单测；全 crate 142 passed）：
  `widgets/src/drawer.rs`；gallery 新增 Drawer 页（DHeaderLine 两态 / 自定义
  header DDrawer / DSwitchLineExpand / DArrowLineDrawer / DDrawerGroup 互斥），
  浅/深截图与展开（mid 帧裁切动画）/收起、标题与开关点击、组互斥实测通过。
- T21（DFloatingWidget/DFloatingMessage/DMessageManager）已完成并 verify
  （15 单测；全 crate 126 passed）：`widgets/src/floating.rs`；gallery 新增
  Message 页（常驻样例 + 两个示例按钮 + 堆叠演示 + 滑入动画开关），浅/深
  截图与临时消息 4s 自毁、堆叠顺序、动画滑入/滑出、关闭钮交互实测通过。
- T20（DArrowRectangle + DToolTip）已完成并 verify：`widgets/src/tooltip.rs`
  （16 单测），gallery ToolTip 页（DToolTip 悬停 2s / 常显样例 / 四向箭头 /
  圆角箭头「深度音乐」/「图标列表」大卡片），浅/深实测与滚动、悬停交互通过；
  Qt 原版基准 `tools/golden/06-ToolTip.png` 已入库。
- T18（DTabBar + DImageViewer）已提交 `e5ab2cb`：18 单测（9 tabbar + 9
  imageviewer），gallery 新增 TabBar 页与 ImageViewer 页（558 尺寸 550×350），
  浅/深截图与 Qt golden 对照、交互实测（选中/关闭/添加/拖动重排/拖入闪烁/
  拖入遮罩、旋转/滚轮缩放/裁剪/复位）均通过。
- 任务账本：plan.json T1–T29；**共享文件（widgets/src/lib.rs、gallery/src/main.rs）
  提交时务必只暂存本任务 hunk**（`git hash-object -w` + `git update-index --cacheinfo`
  暂存裁剪版，工作区不动）。runner 持有 .relay/chain.lock 时 CLI verify 会超时，
  先本地跑测试再用 MCP `relay_task_verify`/`task set … done`（本会话 T18 即如此）。

## 关键规格速查（实现时直接对照，勿重新调查）

- **调色板真值**：`.reference/dtkgui/src/kernel/dguiapplicationhelper.cpp` L793–867 四张表（light_qpalette/dark_qpalette/light_dpalette/dark_dpalette）。关键值：Window `#f8f8f8`/`#252525`、Base `white`/`#282828`、Button `#e5e5e5`/`#444444`、Highlight `#0081ff`/`#024CCA`、HighlightedText `white`/`#F1F6FF`、Text `rgba(0,0,0,.70)`/`rgba(255,255,255,.70)`、TextWarning `#FF5736`/`#E43F2E`、ItemBackground `rgba(0,0,0,.03)`/`rgba(255,255,255,.05)`、TextTips `rgba(*,*,*,.60)`、FrameBorder `rgba(0,0,0,.05)`/`rgba(255,255,255,.1)`、PlaceholderText `rgba(85,85,85,.4)`/`rgba(192,198,212,.4)`、ObviousBackground `rgba(*,*,*,.1)`。派生规则：Disabled=blendColor(原色, window×alphaF) light .6/dark .7；Inactive light .4/dark .6；toColorType 亮度阈值 `Y=0.299R+0.587G+0.114B`，`round(Y*255)>191` → Light。adjustColor：HSL/RGB/Alpha 各 ±100，正向 `(max-base)*inc/100+base`，负向 `base*(1+inc/100)`。
- **像素规格**：`.reference/dtkwidget/src/widgets/dstyle.cpp:1645-1725`。PM_FrameRadius 6/8（紧凑/普通）、PM_TopLevelWindowRadius 18、PM_ContentsMargins/Spacing 10、PM_FocusBorderWidth 2、Switch 轨道 24×20/30×24、PM_ButtonMinimizedSize 24/36、ToolTip 宽 300、FloatingWidget ShadowRadius 4/8。对话框：DEFAULT_WIDTH 380、BORDER_RADIUS 4、BUTTON_HEIGHT 28（dialog_constants.h）；BUTTON_HEIGHT 22（dconstants.h）。字号 DFontSizeManager T1–T11（dstyleoption.h:165）。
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
- **DFileDialog 规格**（T27 collections 截图 `DFileDialog_1/_2.png` 逐像素测量；native 1074×658、圆角 18、1px 9% 前景边框；截图 1116×702 另含 21px 合成阴影）：**工具条** 58（#FDFDFD，下方 20px DShadowLine 渐变）：home 钮 36×36@(12,11) 蓝色渐变圆角 10、返回/前进胶囊 86×42@(68,8) #E5E5E5（chevron 中心 88/133）、右侧图标中心 808/874/916/970/1045（y 29，搜索/网格/列表/详情/关闭；当前视图 Highlight 蓝）。**侧栏** 163.5 白底：11 项（最近访问/主文件夹/桌面/文档/图片/视频/音乐/下载/回收站/SnapDrop/计算机）行高 42、列表顶 60、选中胶囊 153×42 左 4 圆角 10 Highlight 白字、图标 20 盒左 17 / 文本左 48 16px #536076；回收站与 SnapDrop 后 6% 前景分隔线。**内容区** #F8F8F8 可滚动：卡片 197.5×194 圆角 12 白底（暗 #2D2D2D）、水平间距 24 / 垂直 29、边距 24、128 DCI 图标、标签 16px 居中；列表/详情行高 40。**页脚** #FCFCFC：顶线 1px、计数行 35（12px 居中 + 右距 24 的 136×18 点线滑杆：2×6 点距 5、18 圆手柄 #0081FF、蓝/灰分界 55%）、标题行 52（20px Bold 居中）、名称行 42（标签左 13.5 宽 69 16px；编辑框 #E8E8E8 圆角 8 左内距 16、白底 26 清除圆钮右距 9；取消 151×42 #E5E5E5、保存 154×42 渐变 #23B5FF→#0098FF 白字）；有格式行时（_2）：名称/格式框加宽至按钮列左侧（x=82.5 w=812.5）、取消在名称行 / 保存在格式行（按钮列 x=909 w=154）、格式行 y=604.5（圆角 8、右缘 14 的 down chevron）。文本 #536076（暗 #C0C6D4）、边框 9% / 分隔线 6% 前景；标题近黑/白。
- **DCircleProgress/DWaterProgress/DTickEffect 规格**（T23 C++ + oracle）：DWaterProgress 最小 100×100；波层贴图 500% 宽×110% 高（SVG 383×115，浅 front #01C4FF/back #007DFF，深 #0172FF/#0031A7）；33ms 定时，front 左移 40%/s（越过 −4w 回 w）、back 右移 60%/s（越过 5w 回 0），公倍周期 25s；水面 y=(100−value−10)%×h；渐变圆 #1F08FF→#50FFF7 α.28；气泡 3 个 size 7/8/11、xSpeed −1.8/1.2/0.8、ySpeed 0.6/1.0/1.6，25×ySpeed %/s 上浮、sin 横摆 ±18·xSpeed+50、白 30%、仅 value>30；文本白色 value==100→35%h 居中、否则 40%h（数字框左 22.5%w 宽 max(文本,45%w)、% 字号减半）+ 椭圆遮罩；投影 rgba(1,153,248,.25) offset(0,6) blur12。DCircleProgress 默认 value 40、lineWidth 3、chunk cyan、bg darkCyan；圆环几何按 QRect setWidth/setHeight/setTop/setLeft 怪癖：lw3/100 → 路径 span [2,96]（中心 49 半径 47）、lw8/150 → [7,136]（中心 71.5 半径 64.5），非正方形为椭圆；弧 12 点顺时针 value%，背景弧 12 点逆时针补足；点击发 clicked。DTickEffect 内容快照画两份（p 与 p−size），时长 int(len/fixPixel)×1000ms（默认 30px/s），四方向（LTR/RTL/TTB/BTT），play/stop/pause/resume。

- **DRubberBand（T31 C++ + oracle 差分）**：`DRubberBand` 是 QRubberBand typedef；collections
  示例布局 = stretch + `DRubberBand.png` 550×356（`setFixedSize` + `ScaledContents`）+ 底部 30；
  交互 = press 记录原点并 show、move `setGeometry(QRect(origin,pos).normalized())`、release hide。
  QRect 宽高含右下端点（跨度+1）。oracle 实测 QRubberBand 绘制**只有 1px 描边、无填充**；
  描边色 = 调色板 Highlight（本机 accent `#1F6EE7`）×30% 不透明度（像素回归 (30,109,229)、
  α≈0.28）。静态图中的淡蓝框/勾选标记属于截图内容，不是控件。
- **DCalendarWidget（T32 golden 实测；QCalendarWidget typedef，Qt 6.8）**：控件宽 **391**
  （7 列 ×55.86，列中心 1116.5/1172.3/1228.1/1284/1339.8/1395.7/1451.5 @golden x），
  导航条 **58**（◀ 中心距左 25.4、8×14/3px；标题组居中：月名 +7 +⌄(11×6,2px) +10 +
  「2026」+7 +⌄；月名/年号 16px bold）、周标题 **40**（16px；周一..周五 Text #4D4D4D、周六/日
  accent、底部 2px #F3F3F3 分隔线左右内缩 9）、日期行 **40**（16px 居中；本月 Text、
  非本月 Disabled Text #B8B8B8、本月周末 accent #1F6EE7；选中/今日 = 38px accent 实心圆 +
  HighlightedText 白字）。首列周一（`firstDayOfWeek=周一`）；6×7 网格含前后月补位；
  Qt 6.8 周末色 = accent（不是构造里的 Qt::red），非本月颜色最后覆盖周末色。
  交互：◀/▶ = 以选中日期加减月（QDate::addMonths 裁月末）并同步选中；点日期只改选中
  （`QCalendarView::mousePressEvent`，不换月）；月按钮 QMenu、年按钮 QSpinBox（gallery 用
  `TitlebarMenu` 列表替代，年 ±5）。页面 = 白色 DFrame 面板 + 日历 + 50 + `DCalendarWidget.png`
  550×406（ScaledContents）。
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

## 决策与死路（追加式）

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
- 2026-11-29 **T32 决策**：Widget 页 = **golden 逐像素实测 + 页面内自绘**（DCalendarWidget 是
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

## 接力索引
- 会话账本：`.relay/state.json`
- 交接文档：`.relay/journal/HANDOFF-*.md`（以最新为准）
- 参考源码：`.reference/{dtkwidget,dtkgui,dtkdeclarative,ely-gpui-components}` + `.reference/dtk6widget-examples-extract/`（Qt collections 二进制）+ `~/work/repo/dde/dtkcore`（DCI 容器）
- 约定：`.relay/` 建议纳入版本库（团队接力）；个人项目可自行 gitignore。
