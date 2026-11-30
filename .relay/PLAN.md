# 项目计划：dtk-gpui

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
- [ ] M2 P0 基础控件（约 20 个） —— 验收：gallery Button/Edit/Slider/Spinner/ProgressBar 页截图对照通过
- [ ] M3 列表与视图 —— 验收：gallery ListView/ScrollBar/Widget 页截图对照通过
- [ ] M4 反馈与特效 —— 验收：gallery ToolTip/Dialog/Window 页对照通过
- [ ] M5 应用层与收尾 —— 验收：16 页全回归对照通过 + README/使用文档
## 当前焦点
- 当前里程碑：M2（P0 基础控件）
- 下一步精确动作：`python3 relay.py next-task` → 认领 T10（按钮族：DPushButton/DSuggestButton/DWarningButton/DIconButton/DToolButton/DButtonBox/DFloatingButton/DCommandLinkButton；hover/press 特征色用 theme::adjust_lightness/blend_color 复刻 generatedBrush：Button hover L±10（light -10 → #E5E5E5→#CECECE），press adjust(L-20,B+20)+blend highlight α0.1；对照 `.reference/dtkwidget/src/widgets/dstyle.cpp` generatedBrush 与 dbuttonbox.cpp 滑块动画）。
- M0/M1 已完成（T1–T9）：workspace / theme 颜色系统 / oracle 管线 / gallery 壳+浅深切换 / DCI 容器+布局匹配+渲染+查找链 / 图标矩阵页；icons+theme 合计 33 单测全部通过；DCI 图标与 XDG SVG 均实测渲染。
- 任务账本：plan.json T1–T29；M2 内 T10–T14 互不重叠可并行（lanes），均依赖 T2/T4（已完成）。

## 关键规格速查（实现时直接对照，勿重新调查）

- **调色板真值**：`.reference/dtkgui/src/kernel/dguiapplicationhelper.cpp` L793–867 四张表（light_qpalette/dark_qpalette/light_dpalette/dark_dpalette）。关键值：Window `#f8f8f8`/`#252525`、Base `white`/`#282828`、Button `#e5e5e5`/`#444444`、Highlight `#0081ff`/`#024CCA`、HighlightedText `white`/`#F1F6FF`、Text `rgba(0,0,0,.70)`/`rgba(255,255,255,.70)`、TextWarning `#FF5736`/`#E43F2E`、ItemBackground `rgba(0,0,0,.03)`/`rgba(255,255,255,.05)`、TextTips `rgba(*,*,*,.60)`、FrameBorder `rgba(0,0,0,.05)`/`rgba(255,255,255,.1)`、PlaceholderText `rgba(85,85,85,.4)`/`rgba(192,198,212,.4)`、ObviousBackground `rgba(*,*,*,.1)`。派生规则：Disabled=blendColor(原色, window×alphaF) light .6/dark .7；Inactive light .4/dark .6；toColorType 亮度阈值 `Y=0.299R+0.587G+0.114B`，`round(Y*255)>191` → Light。adjustColor：HSL/RGB/Alpha 各 ±100，正向 `(max-base)*inc/100+base`，负向 `base*(1+inc/100)`。
- **像素规格**：`.reference/dtkwidget/src/widgets/dstyle.cpp:1645-1725`。PM_FrameRadius 6/8（紧凑/普通）、PM_TopLevelWindowRadius 18、PM_ContentsMargins/Spacing 10、PM_FocusBorderWidth 2、Switch 轨道 24×20/30×24、PM_ButtonMinimizedSize 24/36、ToolTip 宽 300、FloatingWidget ShadowRadius 4/8。对话框：DEFAULT_WIDTH 380、BORDER_RADIUS 4、BUTTON_HEIGHT 28（dialog_constants.h）；BUTTON_HEIGHT 22（dconstants.h）。字号 DFontSizeManager T1–T11（dstyleoption.h:165）。
- **DCI 格式**：容器在 `~/work/repo/dde/dtkcore/src/dci/ddcifile.cpp`（magic `"DCI"`3B+0 填充、version 1B、fileCount 3B LE 小端、每节点 72B=type1+name63(0 填充)+size8 LE；symlink data=目标路径；目录内子节点按名排序）。包内布局与匹配在 `.reference/dtkgui/src/util/ddciicon.cpp`：`/<size>/<mode.theme>/<scale>/<layer>.webp`，mode∈normal/disabled/hover/pressed，theme∈light/dark，层名属性链 prior→format[.alpha8]→[Np]→palette(role 或 role_h_s_l_r_g_b_a 8 段)；匹配权重 mode+2/theme+1，mode 可回退 normal，**theme 不跨亮暗回退**；HiDPI 取 `imagePixelRatio>=ceil(dpr)` 层否则最大层。palette 4 角色 Foreground/Background/HighlightForeground/Highlight（ddciiconpalette.h），SourceIn 着色 + adjustColor 层微调。动图 DDciIconPlayer 逐帧。
- **图标查找链**：`.reference/dtkgui/src/util/dicontheme.cpp` L230–315。路径序 `$XDG_DATA_HOME/dsg/icons` → `$DSG_DATA_DIRS`（空则 `/usr/share/dsg`）+`/icons` → 应用内资源；名字降级 `组/name.dci`→`name.dci`（无组）→无主题→built-in 兜底。引擎优先级 DCI→builtin→XDG→原生；XDG SVG 对 `.ColorScheme-Text/.ColorScheme-Highlight` 注入调色板样式表。
- **gpui-kit 扩展点**：ThemeRegistry JSON 热重载（`apply_config`）；`AssetSource::load(path)` + `Icon::default().data(bytes)` 字节直喂；单色 SVG 自动染色（alpha mask）；多色图走 `img()`。Ely-GPUI-Components（`.reference/ely-gpui-components`）与 gpui-kit 同 gpui-pre 快照可同窗共存，palette 36 角色 + 73 token 的组织方式值得参考。
- **视觉基准**：Qt 原版截图 `.reference/dtk-collections.png`；oracle 工作流已验证：`wmctrl -l` 定位窗口 → `xdotool windowactivate --sync` → `scrot -a X,Y,W,H`。

## 决策与死路（追加式）

- 2026-11-28 初始化计划。
- 2026-11-28 **命名约定（用户指示）**：项目根已叫 dtk-gpui，crate 目录与包名去掉 `dtk-` 前缀 → `theme/`、`icons/`、`widgets/`、`gallery/` + 根 facade（包名 dtk-gpui，src/lib.rs re-export）。原方案的 `dtk-core` 拆除：Rust 包名 `core` 与内建 core crate 冲突（E0659 歧义）——DCI 容器解析并入 `icons`（仅图标使用），颜色算法并入 `theme`。
- 2026-11-28 **架构分层**：行为层继承 gpui-kit 0.11.0（不 fork），外观层 DTK 化。双层取色：gpui-kit ThemeRegistry JSON 承载可映射角色（让 gpui-kit 自带组件也呈 DTK 观感）+ 自有 `DtkPalette: Global` 承载 DPalette 11 个扩展角色。控件实现三分法：A=gpui-kit 组件+DTK 主题覆盖；B=gpui base 原语拼装；C=纯自研 custom element。
- 2026-11-28 **图标**：运行时读系统图标（不打包进二进制），三级链 dsg DCI → built-in → XDG bloom SVG；解析结果全局缓存。webp 解码用 image crate（含动图帧），alpha8 为裸灰度缓冲。
- 2026-11-28 **验收方法**：1:1 不靠目测——tools/oracle.sh 启动 Qt collections 截 golden 图，gallery 每页提供 `--page <name> --screenshot <file>` 离屏截图参数，逐页对照检查单（颜色值/圆角/间距/字号/状态/图标）。像素级文本一致明确不作为验收标准。
- 2026-11-28 **环境事实**：deepin rolling，X11（:0），Vulkan OK（GTX 1650S+AMD 核显），Noto Sans CJK SC 在位，Rust 1.99.1，scrot/wmctrl/xdotool 可用。sudo 需密码（不可交互输入）→ 系统包一律 `apt-get download` + `dpkg-deb -x`（已用此法拿到 collections 二进制）。

## 接力索引
- 会话账本：`.relay/state.json`
- 交接文档：`.relay/journal/HANDOFF-*.md`（以最新为准）
- 参考源码：`.reference/{dtkwidget,dtkgui,dtkdeclarative,ely-gpui-components}` + `.reference/dtk6widget-examples-extract/`（Qt collections 二进制）+ `~/work/repo/dde/dtkcore`（DCI 容器）
- 约定：`.relay/` 建议纳入版本库（团队接力）；个人项目可自行 gitignore。
