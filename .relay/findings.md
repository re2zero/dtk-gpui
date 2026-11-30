# 发现与证据（append-only）

<!-- 磁盘工作记忆：每 2 次探索/检索、每解决一个错误，就追加一条，不要攒到会话末尾。
     一条一行，带证据：文件:行号 / 命令输出摘要 / 结论。本文件只追加不删改。
     写 HANDOFF 时从这里摘录关键项进「关键决策与死路」。
     命令：relay.py note "内容" -->

- 2026-11-28 21:48 [M0·#1] 命名决策（用户指示）：crate 目录去 dtk- 前缀 → theme/icons/widgets/gallery + 根 facade；原 dtk-core 拆除（Rust 包名 core 与内建 core 冲突 E0659）：DCI 容器并入 icons，颜色算法并入 theme。
- 2026-11-28 21:48 [M0·#1] 调色板真值位置：.reference/dtkgui/src/kernel/dguiapplicationhelper.cpp L793-867 四张表。关键值：Window #f8f8f8/#252525、Highlight #0081ff/#024CCA、HighlightedText white/#F1F6FF、TextWarning #FF5736/#E43F2E、ItemBackground rgba(0,0,0,.03)/rgba(255,255,255,.05)、TextTips alpha .60。派生：Disabled blend light.6/dark.7、Inactive light.4/dark.6；toColorType Y=0.299R+0.587G+0.114B>191→Light；adjustColor 正向(max-base)*inc/100+base 负向 base*(1+inc/100)。
- 2026-11-28 21:48 [M0·#1] 像素规格：.reference/dtkwidget/src/widgets/dstyle.cpp:1645-1725。radius 6/8(紧凑/普通)、window 18、contents 10、focus 2、switch 24x20/30x24、buttonMin 24/36、tooltip 300、floating shadow 4/8；dialog 380/r4/button28(dialog_constants.h)、BUTTON_HEIGHT 22(dconstants.h)；字号 DFontSizeManager T1-T11(dstyleoption.h:165)。
- 2026-11-28 21:48 [M0·#1] DCI 格式：容器 ~/work/repo/dde/dtkcore/src/dci/ddcifile.cpp（magic 'DCI'3B+0、version 1B、count 3B LE、节点 72B=type1+name63+size8 LE、symlink data=路径、目录内按名排序）。布局匹配 .reference/dtkgui/src/util/ddciicon.cpp：/<size>/<mode.theme>/<scale>/<layer>.webp、属性链 prior→format[.alpha8]→[Np]→palette(role|role_h_s_l_r_g_b_a)、权重 mode+2 theme+1、theme 不跨亮暗回退、HiDPI ceil(dpr)。palette 4 角色(ddciiconpalette.h)。查找链 dicontheme.cpp L230-315：XDG_DATA_HOME/dsg/icons→DSG_DATA_DIRS(默认/usr/share/dsg)→built-in；名字降级 组→无组→无主题。
- 2026-11-28 21:48 [M0·#1] gpui-kit 0.11.0 扩展点：ThemeRegistry JSON 热重载 apply_config（component/theme.md）；AssetSource+Icon::default().data(bytes) 字节直喂、单色 SVG 染色、多色走 img()（docs/assets.md）；pin crates.io gpui-pre。Ely-GPUI-Components 与其同快照可同窗共存（compat/kit），palette 36 角色 73 token 组织可参考。
- 2026-11-28 21:48 [M0·#1] 环境：deepin rolling X11(:0)、Vulkan OK(GTX1650S+AMD)、Noto Sans CJK SC、Rust 1.99.1、scrot/wmctrl/xdotool 可用。oracle 工作流已验证：wmctrl -l 定位→xdotool windowactivate --sync→scrot -a X,Y,W,H，产出 .reference/dtk-collections.png（Qt collections 首页基准图）。sudo 需密码→apt-get download+dpkg-deb -x 免 root（collections 二进制在 .reference/dtk6widget-examples-extract/usr/lib/x86_64-linux-gnu/dtk6/DWidget/examples/collections）。
- 2026-11-28 21:48 [M0·#1] 废弃类不复刻清单：DSegmentedControl/DImageButton/DToast/DBaseExpand/DExpandGroup/DSimpleListView/DThemeManager/DApplicationHelper。Qt typedef 别名类（DTableView 等）不单独实现。DSettingsDialog/DPrintPreviewDialog P2 按需。QML 版 dtk6-exhibition 非首选目标（用户指定的 sample 是 C++ collections）。
- 2026-11-28 21:55 [M0·#1] oracle.sh 已验证：--check 截首页、--page Slider 点击导航精准命中侧边栏第3项；capture 前鼠标移出窗口防 hover/浮层污染。golden/ 基准图入库。
- 2026-11-28 22:07 [M0·#1] T2 关键语义发现：adjustColor 的 L 微调走 HSL 域且 Qt getHsl/fromHsl 有整数舍入——light 模式按钮 hover L-10 实际是 #E5E5E5→#CECECE（变深不是变浅）；gpui-pre App 无 update_global，只有 global_mut + set_global；gpui-kit 在根 pub use ::gpui::*，依赖写 use gpui_kit::* 即可，无需直接依赖 gpui。
- 2026-11-28 22:22 [M1·#1] DCI 解析实测确认：真实 bloom .dci 包内层级为 /<size>/<mode.theme>/<scale>/<layer>（scale 层在 mode.theme 之下）；alias symlink 的 target 解析目标存在于包内且 data_ref 可达。
- 2026-11-28 22:50 [M1·#1] XDG SVG 渲染教训：gpui 的 svg().data() 对带 CSS <style> 的 currentColor SVG 静默不渲染（无错误日志）；改用 usvg 0.46 + resvg 0.46 自研栅格化（Options.style_sheet 注入 .ColorScheme-* 即可正确换色）。另：RenderOnce 类型必须 #[derive(IntoElement)] 才能进 AnyElement；gallery 传给 find_xdg_icon 的是裸图标名（context 由查找链拼）。
