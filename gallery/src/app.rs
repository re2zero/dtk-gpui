//! gallery app 模块。

use crate::prelude::*;
use crate::assets::{init_ui_scale, load_sample_image};
use crate::capture::SCREENSHOT_MODE;
use crate::pages::{EFFECTS_PAGE, IMAGEVIEWER_PAGE};
use crate::pages::dialog::{demo_license_info, demo_license_texts};
use crate::pages::widget::{CalDate, CalPopup};
use std::path::PathBuf;

/// gallery 主题模式（对应 DTK DConfig `themeType`：0 跟随系统 / 1 浅色 / 2 深色）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ThemeMode {
    Light,
    Dark,
    System,
}

impl ThemeMode {
    pub(crate) fn color_type(self) -> ColorType {
        match self {
            ThemeMode::Light => ColorType::Light,
            ThemeMode::Dark => ColorType::Dark,
            ThemeMode::System => {
                if crate::system_theme::prefers_dark() {
                    ColorType::Dark
                } else {
                    ColorType::Light
                }
            }
        }
    }
}

pub(crate) struct Gallery {
    pub(crate) selected: usize,
    pub(crate) handle: gpui_kit::WeakEntity<Self>,
    /// WebView 演示页实体（M6/T5，feature 门控）：惰性创建，重渲染复用——
    /// 原生视图生命周期归 DtkWebView，不能随渲染重建。
    #[cfg(feature = "webview")]
    pub(crate) webview: Option<gpui_kit::Entity<dtk_gpui::webview::DtkWebView>>,
    // gallery 窗口壳：侧边栏开合 / 标题栏菜单 / 关于弹窗
    pub(crate) sidebar_visible: bool,
    pub(crate) menu_open: bool,
    pub(crate) about_modal: bool,
    /// 标题栏「主题」子菜单当前展开的顶级项（None = 收起）。
    pub(crate) menu_submenu: Option<usize>,
    /// Window 演示页菜单的展开子菜单（演示状态，与壳层分开）。
    pub(crate) win_submenu: Option<usize>,
    pub(crate) theme_mode: ThemeMode,
    // 输入族状态（T11；窗口级保留实体）
    pub(crate) line_state: gpui_kit::Entity<InputState>,
    pub(crate) password_state: gpui_kit::Entity<InputState>,
    pub(crate) password_echo: std::rc::Rc<std::cell::Cell<widgets::EchoMode>>,
    pub(crate) search_state: gpui_kit::Entity<InputState>,
    pub(crate) chooser_state: gpui_kit::Entity<InputState>,
    pub(crate) spin_state: gpui_kit::Entity<InputState>,
    pub(crate) text_state: gpui_kit::Entity<TextareaState>,
    pub(crate) slider_state: gpui_kit::Entity<SliderState>,
    pub(crate) slider_state2: gpui_kit::Entity<SliderState>,
    // 选择器受控状态（T12）
    pub(crate) switch_on: bool,
    pub(crate) check_on: bool,
    pub(crate) radio_idx: usize,
    // 组合框（T9/M14）：下拉/选中/键盘
    pub(crate) combo_state: gpui_kit::Entity<widgets::ComboBoxState>,
    // 分段控件（T10/M14）：互斥段 + 滑动高亮
    pub(crate) seg_state: gpui_kit::Entity<widgets::SegmentedControlState>,
    // 列表选中项 + 滚动列表状态（T15）
    pub(crate) list_sel: Option<usize>,
    pub(crate) list_state: gpui_kit::Entity<widgets::ListViewState>,
    // 树视图族状态（T16）
    pub(crate) tree_state: gpui_kit::Entity<widgets::TreeViewState>,
    pub(crate) header_sorts: Vec<widgets::SortIndicator>,
    // 滚动条族状态（T17）
    pub(crate) scroll_state: gpui_kit::Entity<widgets::ScrollAreaState>,
    // 告警控制状态（T19）
    pub(crate) alert_line: gpui_kit::Entity<widgets::AlertState>,
    pub(crate) alert_spin: gpui_kit::Entity<widgets::AlertState>,
    // 标签条 / 图片浏览器状态（T18）
    pub(crate) tabbar_state: gpui_kit::Entity<widgets::TabBarState>,
    pub(crate) viewer_state: gpui_kit::Entity<widgets::ImageViewerState>,
    // 悬停提示状态（T20）
    pub(crate) tooltip_state: gpui_kit::Entity<widgets::ToolTipState>,
    // 浮动消息栈（T21）
    pub(crate) message_state: gpui_kit::Entity<widgets::MessageManagerState>,
    // 抽屉族（T22）：DHeaderLine 内容开关 + 各 DDrawer 变体 + 互斥组
    pub(crate) header_switch_on: bool,
    pub(crate) drawer_generic: gpui_kit::Entity<widgets::DrawerState>,
    pub(crate) drawer_switch: gpui_kit::Entity<widgets::DrawerState>,
    pub(crate) drawer_arrow: gpui_kit::Entity<widgets::DrawerState>,
    pub(crate) drawer_group_a: gpui_kit::Entity<widgets::DrawerState>,
    pub(crate) drawer_group_b: gpui_kit::Entity<widgets::DrawerState>,
    pub(crate) drawer_group: gpui_kit::Entity<widgets::DrawerGroupState>,
    // 进度特效族（T23）：水波进度（动画/冻结相位）、慧光进度、圆环点击值、跑马灯
    pub(crate) water_state: gpui_kit::Entity<widgets::WaterProgressState>,
    pub(crate) water_frozen: gpui_kit::Entity<widgets::WaterProgressState>,
    pub(crate) water_done: gpui_kit::Entity<widgets::WaterProgressState>,
    pub(crate) comet_state: gpui_kit::Entity<widgets::CometProgressState>,
    pub(crate) circle_value: i32,
    pub(crate) tick_playing: bool,
    pub(crate) tick_direction: TickDirection,
    // 动效语义演示（M13/T6）：presence 显隐 / collapse 展开 / 数值弹簧 / 滑动选中条
    pub(crate) motion_present: bool,
    pub(crate) motion_expanded: bool,
    pub(crate) motion_value: i32,
    pub(crate) motion_selected: usize,
    // 主窗口/标题栏（T25）：菜单、最大化/全屏、全屏自动隐藏、侧边栏、关闭演示
    pub(crate) win_menu_open: bool,
    pub(crate) win_maximized: bool,
    pub(crate) win_fullscreen: bool,
    pub(crate) win_tb_visible: bool,
    pub(crate) win_sidebar: bool,
    pub(crate) win_separator: bool,
    pub(crate) win_closed: bool,
    pub(crate) win_status: SharedString,
    // 编辑族（T24）：面包屑（可编辑 / 只读 tag 色）、快捷键录制、IPv4 四段
    pub(crate) crumb_state: gpui_kit::Entity<widgets::CrumbEditState>,
    pub(crate) crumb_tag_state: gpui_kit::Entity<widgets::CrumbEditState>,
    pub(crate) keyseq_state: gpui_kit::Entity<widgets::KeySequenceEditState>,
    pub(crate) ipv4_state: gpui_kit::Entity<widgets::Ipv4LineEditState>,
    // 关于/许可对话框（T26）：显示开关 + 许可页/选中组件（组件无状态，状态在此）
    pub(crate) about_open: bool,
    pub(crate) license_open: bool,
    pub(crate) license_detail: bool,
    pub(crate) license_selected: usize,
    pub(crate) license_info: LicenseInfo,
    pub(crate) license_texts: Vec<SharedString>,
    // 菜单页（T30）：DMenu.png 悬停描边动画 + 右键弹出菜单
    // （坐标：image/root 为 window 坐标，popup 为内容区局部坐标）
    pub(crate) menu_hovered: bool,
    pub(crate) menu_painted_once: bool,
    pub(crate) menu_popup: Option<(f64, f64)>,
    pub(crate) menu_image_origin: (f64, f64),
    pub(crate) menu_root_origin: (f64, f64),
    pub(crate) menu_root_size: (f64, f64),
    // RubberBand 页（T31）：拖拽框选（Qt QRubberBand::Rectangle）
    pub(crate) rb_dragging: bool,
    pub(crate) rb_origin: (f64, f64),
    pub(crate) rb_current: (f64, f64),
    pub(crate) rb_area_origin: (f64, f64),
    /// 当前主题是否深色（RubberBand 描边色 light accent / dark #024CCA 分流用）。
    pub(crate) dark: bool,
    // Widget 页（T56）：DCalendarWidget（固定初始 2026-11-29，与 golden 同日，
    // 不读系统时钟 → 截图可复现）；cal_selected 对应 Qt 的 currentDate。
    pub(crate) cal_year: i32,
    pub(crate) cal_month: u32,
    pub(crate) cal_selected: CalDate,
    pub(crate) cal_popup: CalPopup,
    /// 导航条 hover/press 态（Qt QToolButton autoRaise：hover 底色、press 蓝字）。
    pub(crate) cal_hover_btn: Option<&'static str>,
    pub(crate) cal_press_btn: Option<&'static str>,
    /// 年按钮点击后原位 QSpinBox（`QCalendarWidgetPrivate::_q_yearClicked`）：
    /// 编辑缓冲 + 是否全选 + 焦点。
    pub(crate) cal_year_editing: bool,
    pub(crate) cal_year_buffer: String,
    pub(crate) cal_year_selected: bool,
    pub(crate) cal_year_focus: gpui_kit::FocusHandle,
    pub(crate) cal_origin: (f64, f64),
    pub(crate) cal_root_origin: (f64, f64),
    pub(crate) cal_root_size: (f64, f64),
    // 文件对话框（T27）：真实目录列表 + 返回/前进历史 + 侧栏/视图/格式状态
    pub(crate) fd_open: bool,
    pub(crate) fd_mode: FileDialogMode,
    pub(crate) fd_view: FileViewMode,
    pub(crate) fd_home: PathBuf,
    pub(crate) fd_entries: Vec<FileEntry>,
    pub(crate) fd_sidebar: usize,
    pub(crate) fd_selected: Option<usize>,
    pub(crate) fd_hist: FileHistory,
    pub(crate) fd_filter: usize,
    pub(crate) fd_status: SharedString,
    pub(crate) fd_filename: gpui_kit::Entity<InputState>,
}

impl Gallery {
    pub(crate) fn new(
        selected: usize,
        theme_mode: ThemeMode,
        window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> Self {
        init_ui_scale(window);
        let mk_input =
            |ph: &str, window: &mut gpui_kit::Window, cx: &mut Context<Self>| {
                cx.new(|cx| InputState::new(window, cx).placeholder(ph))
            };
        let text_state = cx.new(|cx| TextareaState::new(window, cx));
        let password_state = mk_input("密码", window, cx);
        let password_echo = widgets::new_echo();
        widgets::sync_password_masked(&password_state, &password_echo, window, cx);
        let slider_state = cx.new(|_| {
            gpui_kit::component::slider::SliderState::new().min(0.0).max(100.0).step(1.0)
        });
        let slider_state2 = cx.new(|_| {
            gpui_kit::component::slider::SliderState::new().min(0.0).max(100.0).step(1.0)
        });
        // 告警控制初值：进入 Edit 页即可对照（定时消失由按钮演示）
        let alert_line = cx.new(|_| {
            widgets::AlertState::new()
                .with_alert(true)
                .with_message("日期格式不正确，请重新输入")
        });
        let alert_spin = cx.new(|_| {
            widgets::AlertState::new()
                .with_alert(true)
                .with_message("数值超出允许范围")
        });
        // 定时器只 notify AlertState 自身；Gallery 观察后重渲染。
        cx.observe(&alert_line, |_, _, cx| cx.notify()).detach();
        cx.observe(&alert_spin, |_, _, cx| cx.notify()).detach();
        let tooltip_state = cx.new(|_| widgets::ToolTipState::new());
        cx.observe(&tooltip_state, |_, _, cx| cx.notify()).detach();
        // 消息页常驻样例（与 Qt collections 的 DMessageManager 示例一致，
        // 截图可对照 oracle；临时消息由页面按钮触发）。
        let message_state = cx.new(|_| widgets::MessageManagerState::new());
        widgets::send_message(
            &message_state,
            widgets::MessageSpec::resident("磁盘中的原文件已被修改，是否重新输入？")
                .icon("dialog-warning")
                .action("重新载入"),
            cx,
        );
        cx.observe(&message_state, |_, _, cx| cx.notify()).detach();
        // 抽屉族（T22）：初次渲染不播动画；组 A 展开、组 B 收起。
        let drawer_generic = cx.new(|_| widgets::DrawerState::new());
        let drawer_switch = cx.new(|_| widgets::DrawerState::new().expanded(true));
        let drawer_arrow = cx.new(|_| widgets::DrawerState::new().expanded(true));
        let drawer_group_a = cx.new(|_| widgets::DrawerState::new().expanded(true));
        let drawer_group_b = cx.new(|_| widgets::DrawerState::new());
        let drawer_group = cx.new(|_| widgets::DrawerGroupState::new());
        widgets::add_expand(&drawer_group, &drawer_group_a, Some(0), cx);
        widgets::add_expand(&drawer_group, &drawer_group_b, Some(1), cx);
        for st in [
            &drawer_generic,
            &drawer_switch,
            &drawer_arrow,
            &drawer_group_a,
            &drawer_group_b,
        ] {
            cx.observe(st, |_, _, cx| cx.notify()).detach();
        }
        // 进度特效族（T23）：主水波 60%。**只在 Effects 页可见时运行**（见
        // `sync_effects_playing`）：33ms 定时器会驱动整个画廊 30fps 全窗重绘，
        // 长期驻留会让空闲 CPU 与弱 GPU 带宽白白消耗。第二只冻结在 183 tick
        // 相位（双波层可见，截图可复现）；第三只 100% 静态（35% 字号）。相位取
        // 33ms 的整数倍（6039 / 9009ms），与 C++ 探针的 tick 数一致（T53）。
        let water_state = if SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
            cx.new(|_| {
                widgets::WaterProgressState::new()
                    .with_value(60)
                    .with_elapsed_ms(3003.0)
            })
        } else {
            cx.new(|_| widgets::WaterProgressState::new().with_value(60))
        };
        cx.observe(&water_state, |_, _, cx| cx.notify()).detach();
        let water_frozen = cx.new(|_| {
            widgets::WaterProgressState::new()
                .with_value(99)
                .with_elapsed_ms(6039.0)
        });
        let water_done = cx.new(|_| {
            widgets::WaterProgressState::new()
                .with_value(100)
                .with_elapsed_ms(9009.0)
        });
        // 慧光进度条：截图模式固定相位，正常模式在 Effects 页可见时播放。
        let comet_state = cx.new(|_| {
            let state = widgets::CometProgressState::new().with_value(0.62);
            if SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
                state.with_elapsed_ms(1600.0)
            } else {
                state
            }
        });
        cx.observe(&comet_state, |_, _, cx| cx.notify()).detach();
        // 编辑族（T24）：面包屑用 "/" 分隔（路径演示）；只读样例展示 tagColor
        // 圆点；快捷键从 Ctrl+Shift+S 起录；IPv4 预填 192.168.1.10。
        let crumb_state = cx.new(|cx| {
            widgets::CrumbEditState::new(window, cx)
                .with_crumbs(["主目录", "文档", "项目", "dtk-gpui"])
                .with_splitter("/")
                .with_placeholder("输入路径片段后回车（/ 分隔）")
        });
        let crumb_tag_state = cx.new(|cx| {
            widgets::CrumbEditState::new(window, cx)
                .with_read_only(true)
                .with_tag_crumb("Red", widgets::CrumbTagColor::Red)
                .with_tag_crumb("Green", widgets::CrumbTagColor::Green)
                .with_tag_crumb("Blue", widgets::CrumbTagColor::Blue)
                .with_tag_crumb("Dark Cyan", widgets::CrumbTagColor::DarkCyan)
        });
        let keyseq_state = cx.new(|cx| {
            widgets::KeySequenceEditState::new(window, cx).with_sequence("Ctrl+Shift+S")
        });
        let ipv4_state = cx.new(|cx| {
            widgets::Ipv4LineEditState::new(cx).with_text("192.168.1.10")
        });
        cx.observe(&crumb_state, |_, _, cx| cx.notify()).detach();
        cx.observe(&crumb_tag_state, |_, _, cx| cx.notify()).detach();
        cx.observe(&keyseq_state, |_, _, cx| cx.notify()).detach();
        cx.observe(&ipv4_state, |_, _, cx| cx.notify()).detach();
        // 文件对话框（T27）：真实家目录（跳过隐藏项）+ 返回/前进历史；
        // 文件名输入预填 deepin_V20.jpg（与 collections 截图一致，便于对照清除钮）。
        // T2：家目录走跨平台抽象，不再直接读 $HOME。
        let fd_home = widgets::platform_paths::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let fd_entries = scan_directory(&fd_home, false).unwrap_or_default();
        let fd_status = SharedString::from(format!(
            "{} · {} 项（单击选中 / 双击文件夹进入 / 双击文件选择）",
            fd_home.display(),
            fd_entries.len()
        ));
        let fd_filename = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("文件名")
                .default_value("deepin_V20.jpg")
        });
        cx.observe(&fd_filename, |_, _, cx| cx.notify()).detach();
        let gallery = Self {
            selected,
            handle: cx.entity().downgrade(),
            #[cfg(feature = "webview")]
            webview: None,
            sidebar_visible: true,
            menu_open: false,
            about_modal: false,
            menu_submenu: None,
            win_submenu: None,
            theme_mode,
            line_state: mk_input("普通输入", window, cx),
            password_state,
            password_echo,
            search_state: mk_input("搜索", window, cx),
            chooser_state: mk_input("/path/to/file", window, cx),
            spin_state: mk_input("0", window, cx),
            text_state,
            slider_state,
            slider_state2,
            switch_on: true,
            check_on: false,
            radio_idx: 0,
            combo_state: cx.new(|cx| {
                widgets::ComboBoxState::with_items(
                    vec!["选项一", "选项二", "选项三", "选项四（较长文本项）"],
                    cx,
                )
            }),
            seg_state: cx.new(|cx| {
                widgets::SegmentedControlState::new(vec!["无", "手动", "自动"], cx)
            }),
            list_sel: Some(1),
            list_state: cx.new(|_| widgets::ListViewState::default()),
            tree_state: cx.new(|_| widgets::TreeViewState {
                // 前序编号：0 新的朋友 / 1 群 / 2 Deepin 开发群 / 3 好友 /
                // 4 张三 / 5 安吉 / 6 工作 / 7 Barbara / 8 同学 / 9 Mae
                // （初始无焦点 = Inactive 组选中色，与示例 setCurrentIndex 后
                // 视图未获焦的实机态一致；点击行获焦切 Active 色）
                expanded: [3usize, 6].into_iter().collect(),
                selected: Some(5),
                focused: false,
            }),
            header_sorts: vec![
                widgets::SortIndicator::Up,
                widgets::SortIndicator::None,
                widgets::SortIndicator::Down,
                widgets::SortIndicator::None,
            ],
            scroll_state: {
                let st = cx.new(|_| widgets::ScrollAreaState::default());
                cx.observe(&st, |_, _, cx| cx.notify()).detach();
                st
            },
            alert_line,
            alert_spin,
            tabbar_state: cx.new(|_| widgets::TabBarState::demo()),
            viewer_state: cx.new(|_| {
                let mut state = widgets::ImageViewerState::new();
                if let Some(image) = load_sample_image() {
                    state.set_image(image);
                }
                // collections 示例：setImage 后显式 fitToWidget()。
                state.fit_to_widget();
                state
            }),
            tooltip_state,
            message_state,
            header_switch_on: true,
            drawer_generic,
            drawer_switch,
            drawer_arrow,
            drawer_group_a,
            drawer_group_b,
            drawer_group,
            water_state,
            water_frozen,
            water_done,
            comet_state,
            circle_value: 40,
            tick_playing: true,
            tick_direction: TickDirection::LeftToRight,
            motion_present: true,
            motion_expanded: true,
            motion_value: 40,
            motion_selected: 1,
            // 主窗口演示初值：菜单收起、普通态、侧边栏展开、分隔线显示
            win_menu_open: false,
            win_maximized: false,
            win_fullscreen: false,
            win_tb_visible: true,
            win_sidebar: true,
            win_separator: true,
            win_closed: false,
            win_status: SharedString::from("窗口状态：普通"),
            crumb_state,
            crumb_tag_state,
            keyseq_state,
            ipv4_state,
            about_open: true,
            license_open: true,
            license_detail: false,
            license_selected: 0,
            license_info: demo_license_info(),
            license_texts: demo_license_texts(),
            menu_hovered: false,
            menu_painted_once: false,
            menu_popup: None,
            menu_image_origin: (0.0, 0.0),
            menu_root_origin: (0.0, 0.0),
            menu_root_size: (0.0, 0.0),
            rb_dragging: false,
            rb_origin: (0.0, 0.0),
            rb_current: (0.0, 0.0),
            rb_area_origin: (0.0, 0.0),
            dark: matches!(theme_mode.color_type(), ColorType::Dark),
            cal_year: 2026,
            cal_month: 11,
            cal_selected: CalDate { year: 2026, month: 11, day: 29 },
            cal_popup: CalPopup::None,
            cal_hover_btn: None,
            cal_press_btn: None,
            cal_year_editing: false,
            cal_year_buffer: String::new(),
            cal_year_selected: false,
            cal_year_focus: cx.focus_handle(),
            cal_origin: (0.0, 0.0),
            cal_root_origin: (0.0, 0.0),
            cal_root_size: (0.0, 0.0),
            fd_open: true,
            fd_mode: FileDialogMode::SaveFile,
            fd_view: FileViewMode::Icon,
            fd_hist: FileHistory::new(fd_home.clone()),
            fd_home,
            fd_entries,
            fd_sidebar: 1,
            fd_selected: None,
            fd_filter: 2,
            fd_status,
            fd_filename,
        };
        gallery.sync_effects_playing(cx);
        gallery.sync_imageviewer_gif(cx);
        gallery
    }

    /// 进度特效只在 Effects 页可见时运行。
    ///
    /// `DWaterProgress::start()` 的 33ms 循环与慧光进度条的 16ms 循环都会
    /// `cx.notify()`，gpui 随即重绘整个窗口——与当前页无关。把启停绑到页面
    /// 可见性，避免其它页空闲时仍以 30/60fps 空转（弱 GPU 上这是切页卡顿与
    /// CPU 占用的主要来源之一）。
    pub(crate) fn sync_effects_playing(&self, cx: &mut Context<Self>) {
        if SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let on_effects = self.selected == EFFECTS_PAGE;
        let water_playing = self.water_state.read(cx).is_playing();
        if on_effects && !water_playing {
            widgets::start_water_progress(&self.water_state, cx);
        } else if !on_effects && water_playing {
            widgets::stop_water_progress(&self.water_state, cx);
        }
        let comet_playing = self.comet_state.read(cx).is_playing();
        if on_effects && !comet_playing {
            widgets::start_comet_progress(&self.comet_state, cx);
        } else if !on_effects && comet_playing {
            widgets::stop_comet_progress(&self.comet_state, cx);
        }
    }

    /// GIF 动图只在 ImageViewer 页可见时播放（截图模式冻结，避免基线抖动）。
    pub(crate) fn sync_imageviewer_gif(&self, cx: &mut Context<Self>) {
        if SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let on_viewer = self.selected == IMAGEVIEWER_PAGE;
        widgets::sync_gif_playing(&self.viewer_state, on_viewer, cx);
    }
    ///
    /// `record` 为 true 时写入返回/前进历史（侧栏/双击进入/Home 钮）；
    /// 历史回放传 false。读目录失败只更新状态，不动列表与历史。
    pub(crate) fn fd_navigate(&mut self, path: PathBuf, record: bool, cx: &mut Context<Self>) {
        match scan_directory(&path, false) {
            Ok(entries) => {
                if record {
                    self.fd_hist.push(path.clone());
                }
                self.fd_entries = entries;
                self.fd_selected = None;
                // 目录能对应侧栏项时回填高亮（返回/前进/双击进入后仍有归属感）。
                self.fd_sidebar = FileSidebarKey::ALL
                    .iter()
                    .filter(|k| **k != FileSidebarKey::Recent)
                    .find(|k| k.resolve_path(&self.fd_home).as_deref() == Some(path.as_path()))
                    .map(|k| k.index())
                    .unwrap_or(usize::MAX);
                self.fd_status = SharedString::from(format!(
                    "{} · {} 项（单击选中 / 双击文件夹进入 / 双击文件选择）",
                    path.display(),
                    self.fd_entries.len()
                ));
                cx.notify();
            }
            Err(err) => {
                self.fd_status =
                    SharedString::from(format!("无法打开 {}：{err}", path.display()));
                cx.notify();
            }
        }
    }

    /// 应用主题模式（浅色 / 深色 / 跟随系统），对应 DTK `themeType`。
    pub(crate) fn apply_theme_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.theme_mode = mode;
        let color = mode.color_type();
        self.dark = matches!(color, ColorType::Dark);
        DtkTheme::set_color_type(cx, color);
        cx.notify();
    }

    /// T30：关闭 DMenu 右键菜单（QMenu::aboutToHide：恢复满 alpha 描边）。
    pub(crate) fn close_menu_popup(&mut self, cx: &mut Context<Self>) {
        if self.menu_popup.take().is_some() {
            self.menu_hovered = false;
            self.menu_painted_once = true;
            cx.notify();
        }
    }
}