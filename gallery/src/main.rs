//! gallery —— Qt `collections` 示例的 1:1 复刻（验收基准）。
//!
//! 壳层：主窗口 + DTK 风格侧边导航（Highlight 选中条）+ 标题栏浅/深切换 +
//! 16 页路由占位。控件本体由 widgets crate 逐族实现后接入各页（T10+）。
//!
//! 用法：
//!   cargo run -p gallery
//!   cargo run -p gallery -- --page Slider [--dark] [--compact]
//!   cargo run -p gallery -- --page SizeMode --scale 2   # HiDPI 2x
//!   cargo run -p gallery -- --screenshot /tmp/out.png   # 渲染后离屏截图并退出

use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

mod lcd_raster;

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::*;
use std::sync::Arc;
use gpui_kit::{
    px, size, Bounds, Context, IntoElement, Render, SharedString, TitlebarOptions, Window,
    WindowBounds, WindowOptions,
};
use icons::{DtkIcon, DtkIconState};
use theme::{ActiveDtkTheme, ColorType, DtkTheme};
use widgets::{
    file_chooser_edit, line_edit, password_edit, search_edit, spin_box, text_edit,
    AboutDialog, ArrowLineDrawer, BackgroundType, ButtonBox, ButtonBoxButton, CheckBox,
    CircleProgress, ColoredProgressBar, CommandLinkButton, CrumbEdit, Dialog, DialogButton,
    Drawer, FileDialog, FileDialogMode, FileEntry, FileFilter, FileHistory, FileSidebarKey,
    FileViewMode, FloatingButton, Frame, HeaderLine, HorizontalLine, IconButton, ImageViewer,
    IndeterminateProgressBar, InputDialog, Ipv4LineEdit, KeySequenceEdit, LicenseDialog,
    LicenseInfo, LicensePage, ListView, ProgressBar, PushButton, RadioButton, Slider, Spinner,
    SpinnerSize, SwitchButton, SwitchLineExpand, TabBar, TabItem, TickDirection, TickEffect,
    Titlebar, TitlebarMenu, TitlebarMenuItem, ToolButton, VerticalLine, WindowButton, WindowFrame,
    default_window_buttons, file_accept_text, filter_entry_indices, joined_path, scan_directory,
    titlebar_height_for, titlebar_shadow_gradient, CONTENTS_MARGINS, CONTENTS_SPACING,
};

/// 与 Qt collections 侧边栏一致的 16 页。
const PAGES: [&str; 16] = [
    "Button", "Edit", "Slider", "Menu", "ListView", "Window", "ToolTip", "Spinner", "Dialog",
    "ProgressBar", "Layout", "ScrollBar", "RubberBand", "Widget", "LCDNumber", "ImageViewer",
];

/// gallery 额外页：系统图标陈列、树视图族、标签条、浮动消息、抽屉族、进度特效族、
/// 编辑族、文件对话框、尺寸模式（不属于 Qt collections 的 16 页回归范围）。
const EXTRA_PAGES: [&str; 9] = [
    "Icons", "Tree", "TabBar", "Message", "Drawer", "Effects", "Edits", "FileDialog", "SizeMode",
];

const WIN_TITLE: &str = "dtk-gpui gallery";

/// 截图模式（`--screenshot`）：冻结页内动画相位，保证回归截图逐像素可复现
/// （Spinner 菊的旋转 / 不确定进度条滑块；其余页面动画本就有确定性相位）。
/// 交互模式保持运行。
static SCREENSHOT_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// T35 字重标定：gpui（swash）无 hinting+gamma，Regular 笔画比 Qt 细一档；
/// 系统补装 Noto Sans CJK SC Medium（fonts-noto-cjk-extra）后全局 500 对齐 Qt
/// 观感（Bold 过冲，见 /tmp 标定对比）。DTK_T35_WEIGHT=normal|bold 可覆盖。
fn t35_weight() -> gpui_kit::FontWeight {
    match std::env::var("DTK_T35_WEIGHT").as_deref() {
        Ok("normal") => gpui_kit::FontWeight::NORMAL,
        Ok("bold") => gpui_kit::FontWeight::BOLD,
        _ => gpui_kit::FontWeight::MEDIUM,
    }
}

fn main() {
    let mut dark = false;
    let mut compact = false;
    let mut scale: Option<f64> = None;
    let mut screenshot: Option<String> = None;
    let mut page: Option<String> = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dark" => dark = true,
            "--compact" => compact = true,
            "--scale" => scale = it.next().and_then(|v| v.parse().ok()),
            "--screenshot" => {
                screenshot = it.next();
                SCREENSHOT_MODE.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            "--page" => page = it.next(),
            other => eprintln!(
                "未知参数 {other}（--page <Name> / --dark / --compact / --scale <dpr> / --screenshot <path>）"
            ),
        }
    }
    // HiDPI：gpui-pre 的 X11 后端在创建窗口前读 GPUI_X11_SCALE_FACTOR
    // （gpui-pre-linux client.rs:80；winit 的 WINIT_X11_SCALE_FACTOR 对 gpui 无效）。
    if let Some(scale) = scale {
        // SAFETY: 单线程启动阶段、尚无其他线程读取环境变量。
        unsafe {
            std::env::set_var("GPUI_X11_SCALE_FACTOR", scale.to_string());
        }
    }
    let color_type = if dark { ColorType::Dark } else { ColorType::Light };
    // --compact 覆盖 D_DTK_SIZEMODE（与 DTK setSizeMode > 环境变量的优先级一致）
    let size_mode = if compact {
        theme::SizeMode::Compact
    } else {
        theme::SizeMode::from_env()
    };
    let selected = page
        .and_then(|p| {
            PAGES
                .iter()
                .chain(EXTRA_PAGES.iter())
                .position(|n| n.eq_ignore_ascii_case(&p))
        })
        .unwrap_or(0);

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            DtkTheme::init_with_size_mode(cx, color_type, size_mode);
            DtkIconState::init(cx);

            let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Default::default(),
                size: size(px(1000.), px(760.)),
            })),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from(WIN_TITLE)),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Gallery::new(selected, window, cx))
            })
            .expect("failed to open gallery window");

            if let Some(path) = screenshot {
                capture_and_exit(path);
            }
        });
}

/// 立即退出（跳过 libc atexit：部分页面的图形资源在 exit() 的
/// 静态析构阶段会踩内存导致 SIGSEGV，截图模式必须拿到 0 退出码）。
fn exit_immediately(code: i32) -> ! {
    unsafe extern "C" {
        fn _exit(code: i32) -> !;
    }
    unsafe { _exit(code) }
}

/// 渲染稳定后截取本窗口并退出（X11 专用，配 oracle 对照管线）。
fn capture_and_exit(path: String) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2500));

        let id = Command::new("wmctrl")
            .arg("-l")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| {
                s.lines()
                    .find(|l| l.contains(WIN_TITLE))
                    .and_then(|l| l.split_whitespace().next().map(str::to_owned))
            });
        let Some(id) = id else {
            eprintln!("[gallery] 未找到自身窗口，截图失败");
            exit_immediately(1);
        };

        let geo = Command::new("xwininfo")
            .args(["-id", &id, "-stats"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| {
                let get = |k: &str| {
                    s.lines()
                        .find(|l| l.trim_start().starts_with(k))
                        .and_then(|l| l.split_whitespace().last().and_then(|v| v.parse::<i32>().ok()))
                        .unwrap_or(0)
                };
                (
                    get("Absolute upper-left X"),
                    get("Absolute upper-left Y"),
                    get("Width:"),
                    get("Height:"),
                )
            })
            .unwrap_or((0, 0, 0, 0));
        let (x, y, w, h) = geo;

        // gallery 必须置顶后再截屏：ZCode 等全屏窗口会遮住同一屏幕区域。
        // 先把指针移开避免 hover 态（T27 实测：不置顶会截到宿主窗口；T43 起把指针
        // 移到屏幕右下角，防止列表项等 hover 样式被指针悬停染色）。
        let _ = Command::new("wmctrl").args(["-i", "-r", &id, "-b", "add,above"]).status();
        let _ = Command::new("wmctrl").args(["-i", "-a", &id]).status();
        if let Some(out) = Command::new("xdotool")
            .arg("getdisplaygeometry")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
        {
            let mut it = out.split_whitespace().filter_map(|v| v.parse::<i32>().ok());
            if let (Some(sw), Some(sh)) = (it.next(), it.next()) {
                // 窗口固定在 (0,0) 1000×760：屏幕右下角一定在窗口外
                let _ = Command::new("xdotool")
                    .args(["mousemove", "--sync", &(sw - 3).to_string(), &(sh - 3).to_string()])
                    .status();
            }
        }
        std::thread::sleep(Duration::from_millis(300));

        let _ = std::fs::remove_file(&path);
        let ok = Command::new("scrot")
            .args(["-a", &format!("{x},{y},{w},{h}"), &path])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            eprintln!("[gallery] scrot 截图失败");
            exit_immediately(1);
        }
        println!("[gallery] 已保存截图：{path}");
        exit_immediately(0);
    });
}

struct Gallery {
    selected: usize,
    handle: gpui_kit::WeakEntity<Self>,
    // 输入族状态（T11；窗口级保留实体）
    line_state: gpui_kit::Entity<InputState>,
    password_state: gpui_kit::Entity<InputState>,
    password_echo: std::rc::Rc<std::cell::Cell<widgets::EchoMode>>,
    search_state: gpui_kit::Entity<InputState>,
    chooser_state: gpui_kit::Entity<InputState>,
    spin_state: gpui_kit::Entity<InputState>,
    text_state: gpui_kit::Entity<TextareaState>,
    slider_state: gpui_kit::Entity<SliderState>,
    slider_state2: gpui_kit::Entity<SliderState>,
    // 选择器受控状态（T12）
    switch_on: bool,
    check_on: bool,
    radio_idx: usize,
    // 列表选中项 + 滚动列表状态（T15）
    list_sel: Option<usize>,
    list_state: gpui_kit::Entity<widgets::ListViewState>,
    // 树视图族状态（T16）
    tree_state: gpui_kit::Entity<widgets::TreeViewState>,
    header_sorts: Vec<widgets::SortIndicator>,
    // 滚动条族状态（T17）
    scroll_state: gpui_kit::Entity<widgets::ScrollAreaState>,
    // 告警控制状态（T19）
    alert_line: gpui_kit::Entity<widgets::AlertState>,
    alert_spin: gpui_kit::Entity<widgets::AlertState>,
    // 标签条 / 图片浏览器状态（T18）
    tabbar_state: gpui_kit::Entity<widgets::TabBarState>,
    viewer_state: gpui_kit::Entity<widgets::ImageViewerState>,
    // 悬停提示状态（T20）
    tooltip_state: gpui_kit::Entity<widgets::ToolTipState>,
    // 浮动消息栈（T21）
    message_state: gpui_kit::Entity<widgets::MessageManagerState>,
    // 抽屉族（T22）：DHeaderLine 内容开关 + 各 DDrawer 变体 + 互斥组
    header_switch_on: bool,
    drawer_generic: gpui_kit::Entity<widgets::DrawerState>,
    drawer_switch: gpui_kit::Entity<widgets::DrawerState>,
    drawer_arrow: gpui_kit::Entity<widgets::DrawerState>,
    drawer_group_a: gpui_kit::Entity<widgets::DrawerState>,
    drawer_group_b: gpui_kit::Entity<widgets::DrawerState>,
    drawer_group: gpui_kit::Entity<widgets::DrawerGroupState>,
    // 进度特效族（T23）：水波进度（动画/冻结相位）、圆环点击值、跑马灯
    water_state: gpui_kit::Entity<widgets::WaterProgressState>,
    water_frozen: gpui_kit::Entity<widgets::WaterProgressState>,
    water_done: gpui_kit::Entity<widgets::WaterProgressState>,
    circle_value: i32,
    tick_playing: bool,
    tick_direction: TickDirection,
    // 主窗口/标题栏（T25）：菜单、最大化/全屏、全屏自动隐藏、侧边栏、关闭演示
    win_menu_open: bool,
    win_maximized: bool,
    win_fullscreen: bool,
    win_tb_visible: bool,
    win_sidebar: bool,
    win_separator: bool,
    win_closed: bool,
    win_status: SharedString,
    // 编辑族（T24）：面包屑（可编辑 / 只读 tag 色）、快捷键录制、IPv4 四段
    crumb_state: gpui_kit::Entity<widgets::CrumbEditState>,
    crumb_tag_state: gpui_kit::Entity<widgets::CrumbEditState>,
    keyseq_state: gpui_kit::Entity<widgets::KeySequenceEditState>,
    ipv4_state: gpui_kit::Entity<widgets::Ipv4LineEditState>,
    // 关于/许可对话框（T26）：显示开关 + 许可页/选中组件（组件无状态，状态在此）
    about_open: bool,
    license_open: bool,
    license_detail: bool,
    license_selected: usize,
    license_info: LicenseInfo,
    license_texts: Vec<SharedString>,
    // 菜单页（T30）：DMenu.png 悬停描边动画 + 右键弹出菜单
    // （坐标：image/root 为 window 坐标，popup 为内容区局部坐标）
    menu_hovered: bool,
    menu_painted_once: bool,
    menu_popup: Option<(f64, f64)>,
    menu_image_origin: (f64, f64),
    menu_root_origin: (f64, f64),
    menu_root_size: (f64, f64),
    // RubberBand 页（T31）：拖拽框选（Qt QRubberBand::Rectangle）
    rb_dragging: bool,
    rb_origin: (f64, f64),
    rb_current: (f64, f64),
    rb_area_origin: (f64, f64),
    /// 当前主题是否深色（RubberBand 描边色 light accent / dark #024CCA 分流用）。
    dark: bool,
    // Widget 页（T56）：DCalendarWidget（固定初始 2026-11-29，与 golden 同日，
    // 不读系统时钟 → 截图可复现）；cal_selected 对应 Qt 的 currentDate。
    cal_year: i32,
    cal_month: u32,
    cal_selected: CalDate,
    cal_popup: CalPopup,
    /// 导航条 hover/press 态（Qt QToolButton autoRaise：hover 底色、press 蓝字）。
    cal_hover_btn: Option<&'static str>,
    cal_press_btn: Option<&'static str>,
    /// 年按钮点击后原位 QSpinBox（`QCalendarWidgetPrivate::_q_yearClicked`）：
    /// 编辑缓冲 + 是否全选 + 焦点。
    cal_year_editing: bool,
    cal_year_buffer: String,
    cal_year_selected: bool,
    cal_year_focus: gpui_kit::FocusHandle,
    cal_origin: (f64, f64),
    cal_root_origin: (f64, f64),
    cal_root_size: (f64, f64),
    // 文件对话框（T27）：真实目录列表 + 返回/前进历史 + 侧栏/视图/格式状态
    fd_open: bool,
    fd_mode: FileDialogMode,
    fd_view: FileViewMode,
    fd_home: PathBuf,
    fd_entries: Vec<FileEntry>,
    fd_sidebar: usize,
    fd_selected: Option<usize>,
    fd_hist: FileHistory,
    fd_filter: usize,
    fd_status: SharedString,
    fd_filename: gpui_kit::Entity<InputState>,
}

/// collections 的 DSlider 两张静态示例图（`setFixedSize(550×426/550×350)` +
/// `ScaledContents`；源图 @2x 由 `load_scaled_picture` 预缩放）。
fn dslider_picture(index: usize) -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGES: OnceLock<[Arc<gpui_kit::RenderImage>; 2]> = OnceLock::new();
    IMAGES
        .get_or_init(|| {
            [
                load_scaled_picture(
                    include_bytes!("../assets/dslider-1.png"),
                    550.0,
                    426.0,
                    "collections DSlider_1 图片",
                ),
                load_scaled_picture(
                    include_bytes!("../assets/dslider-2.png"),
                    550.0,
                    350.0,
                    "collections DSlider_2 图片",
                ),
            ]
        })
        .get(index)
        .cloned()
        .expect("dslider picture index 0..2")
}

fn progress_picture(index: usize) -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGES: OnceLock<[Arc<gpui_kit::RenderImage>; 2]> = OnceLock::new();
    IMAGES
        .get_or_init(|| {
            [
                load_scaled_picture(
                    include_bytes!("../assets/progressbar-1.png"),
                    550.0,
                    426.0,
                    "collections DProgressBar_1 图片",
                ),
                load_scaled_picture(
                    include_bytes!("../assets/progressbar-2.png"),
                    550.0,
                    426.0,
                    "collections DProgressBar_2 图片",
                ),
            ]
        })
        .get(index)
        .cloned()
        .expect("progress picture index 0..2")
}

/// Slider 页：选择器族四控件全状态 + DSlider 全形态（T12/T39 逐控件校准）。
fn build_selectors_page(g: &mut Gallery, cx: &gpui_kit::App, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let cell = |w: gpui_kit::AnyElement, name: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(w)
            .child(label_caption(name, p))
            .into_any_element()
    };
    let row = |items: Vec<gpui_kit::AnyElement>| {
        div()
            .flex()
            .items_end()
            .gap(px(28.))
            .children(items)
            .into_any_element()
    };

    // 开关：off / on / disabled（轨道 50×24 + 4px focus 预留 = 58×32；柄 25×24）
    let switch = SwitchButton::new("sw1")
        .checked(g.switch_on)
        .on_change({
            let h = g.handle.clone();
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.switch_on = !g.switch_on;
                    cx.notify();
                });
            }
        });
    let switch_off = SwitchButton::new("sw-off");
    let switch_dis = SwitchButton::new("sw-dis").disabled(true);

    // 复选：未选 / 选中 / 半选 / 禁用（16 指示器，勾选 18×18 图标）
    let check = CheckBox::new("cb1")
        .label("复选框")
        .checked(g.check_on)
        .on_change({
            let h = g.handle.clone();
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.check_on = !g.check_on;
                    cx.notify();
                });
            }
        });
    let check_on = CheckBox::new("cb-on").label("复选框").checked(true);
    let check_part = CheckBox::new("cb-part")
        .label("复选框")
        .checked(widgets::TriState::PartiallyChecked);
    let check_dis = CheckBox::new("cb-dis").label("复选框").checked(true).disabled(true);

    let radios = (0..3).map(|i| {
        let h = g.handle.clone();
        RadioButton::new(SharedString::from(format!("radio-{i}")))
            .label(format!("选项 {}", i + 1))
            .checked(g.radio_idx == i)
            .on_change(move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.radio_idx = i;
                    cx.notify();
                });
            })
    });
    let radio_dis = RadioButton::new("radio-dis").label("选项 4").disabled(true);

    // DSlider 全形态（对照 collections：水平无刻度 / 左右图标 / 尖角刻度 / 垂直）
    let slider_plain = Slider::new(&g.slider_state).length(300.0);
    let slider_icons = Slider::new(&g.slider_state).length(447.0).icons(true);
    let slider_ticks = Slider::new(&g.slider_state2).length(507.0).ticks(7);
    let slider_vertical = Slider::new(&g.slider_state2).vertical().length(283.0);

    div()
        .id("selectors-page")
        // T34：页面根统一「flex_1()（撑满宽度）+ h(725)（显式高度）+ min_h_0 +
        // overflow_y_scroll」。gpui 的 scroll 容器在 auto 交叉轴高度下不产生可
        // 滚动区域。
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Slider"))
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("开关 58×32（轨道 50×24、柄 25×24）、复选/单选 16 指示器（行高 28）、滑条槽高 4/柄 20×24/刻度 7 档。"),
        )
        .child(row(vec![
            cell(switch_off.into_any_element(), "DSwitchButton"),
            cell(switch.into_any_element(), "DSwitchButton（选中）"),
            cell(switch_dis.into_any_element(), "DSwitchButton（禁用）"),
        ]))
        .child(row(vec![
            cell(check.into_any_element(), "DCheckBox"),
            cell(check_on.into_any_element(), "DCheckBox（选中）"),
            cell(check_part.into_any_element(), "DCheckBox（半选）"),
            cell(check_dis.into_any_element(), "DCheckBox（禁用）"),
        ]))
        .child(
            div().flex().flex_col().gap(px(6.))
                .children(
                    radios
                        .map(|r| r.into_any_element())
                        .chain(std::iter::once(radio_dis.into_any_element()))
                        .collect::<Vec<_>>(),
                )
                .into_any_element(),
        )
        .child(cell(slider_plain.into_any_element(), "DSlider"))
        .child(cell(slider_icons.into_any_element(), "DSlider（左右图标）"))
        .child(cell(slider_ticks.into_any_element(), "DSlider（刻度 / 尖角柄）"))
        .child(cell(slider_vertical.into_any_element(), "DSlider（垂直）"))
        .child(
            div().w_full().flex().justify_center().child(
                gpui_kit::img(dslider_picture(0))
                    .w(px(550.))
                    .h(px(426.))
                    .object_fit(gpui_kit::ObjectFit::Fill),
            ),
        )
        .child(
            div().w_full().flex().justify_center().child(
                gpui_kit::img(dslider_picture(1))
                    .w(px(550.))
                    .h(px(350.))
                    .object_fit(gpui_kit::ObjectFit::Fill),
            ),
        )
        .into_any_element()
}

/// Edit 页：输入族 6 件陈列（T11）。
fn build_edit_page(
    g: &mut Gallery,
    window: &mut gpui_kit::Window,
    cx: &mut gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let noop = |_: &gpui_kit::ClickEvent, _: &mut gpui_kit::Window, _: &mut gpui_kit::App| {};

    let cell = |w: gpui_kit::AnyElement, name: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .w(px(320.))
            .child(w)
            .child(label_caption(name, p))
    };

    let row_line = cell(
        line_edit(&g.line_state, cx).into_any_element(),
        "DLineEdit",
    );
    let row_password = cell(
        password_edit(&g.password_state, &g.password_echo, cx).into_any_element(),
        "DPasswordEdit（眼钮切换显隐）",
    );
    let row_search = cell(
        search_edit("edit-search", &g.search_state, "搜索").into_any_element(),
        "DSearchEdit",
    );
    let row_chooser = cell(
        file_chooser_edit("chooser", &g.chooser_state, cx, noop).into_any_element(),
        "DFileChooserEdit",
    );
    let row_spin = cell(spin_box("edit-spin", &g.spin_state).into_any_element(), "DSpinBox");
    let row_text = cell(
        div().h(px(96.)).child(gpui_kit::Styled::h(text_edit(&g.text_state, cx), px(96.))).into_any_element(),
        "DTextEdit",
    );

    // 告警控制（T19）：告警底色 + 下方浮动提示；按钮演示 3s 定时消失。
    let alert_cell = |w: gpui_kit::AnyElement, name: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .w(px(320.))
            // 预留浮层高度（输入 36 + 间距 3 + 提示约 22）
            .child(div().h(px(72.)).child(w))
            .child(label_caption(name, p))
    };
    let row_alert_line = alert_cell(
        widgets::alert_line_edit(
            "edit-alert-line",
            &g.line_state,
            &g.alert_line,
            320.0,
            cx,
        )
        .into_any_element(),
        "DLineEdit + DAlertControl（告警底色 #F7DBDA / 浮动提示 TextWarning）",
    );
    let row_alert_spin = alert_cell(
        widgets::alert_spin_box(
            "edit-alert-spin",
            &g.spin_state,
            &g.alert_spin,
            320.0,
            cx,
        )
        .into_any_element(),
        "DSpinBox + DAlertControl（setAlert / showAlertMessage 转发内部 DLineEdit）",
    );
    let alert_show = {
        let line = g.alert_line.clone();
        let spin = g.alert_spin.clone();
        widgets::PushButton::new("alert-show", "显示告警（3s 自动消失）").on_click(
            move |_, _, cx| {
                widgets::show_alert_message(&line, "日期格式不正确，请重新输入", 3000, cx);
                widgets::show_alert_message(&spin, "数值超出允许范围", 3000, cx);
            },
        )
    };
    let alert_hide = {
        let line = g.alert_line.clone();
        let spin = g.alert_spin.clone();
        widgets::PushButton::new("alert-hide", "隐藏提示").on_click(move |_, _, cx| {
            widgets::hide_alert_message(&line, cx);
            widgets::hide_alert_message(&spin, cx);
        })
    };

    div()
        .id("edit-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Edit"))
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("输入内核为 gpui-kit Input（theme_json 已映射 DTK 底/边/圆角）；特征装饰按 DTK 规格。"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(row_line)
                .child(row_password)
                .child(row_search)
                .child(row_chooser)
                .child(row_spin)
                .child(row_text),
        )
        .child(
            div()
                .flex()
                .gap(px(16.))
                .child(row_alert_line)
                .child(row_alert_spin),
        )
        .child(
            div()
                .flex()
                .gap(px(8.))
                .child(alert_show)
                .child(alert_hide),
        )
        .into_any_element()
}

/// Button 页：8 种 DTK 按钮陈列（T10）。
fn build_buttons_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let noop = |_: &gpui_kit::ClickEvent, _: &mut gpui_kit::Window, _: &mut gpui_kit::App| {};

    let push_row = vec![
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::new("btn-push", "普通按钮").on_click(noop))
            .child(label_caption("DPushButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::suggest("btn-suggest", "建议操作").on_click(noop))
            .child(label_caption("DSuggestButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::warning("btn-warning", "危险操作").on_click(noop))
            .child(label_caption("DWarningButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::new("btn-disabled", "禁用按钮").disabled(true))
            .child(label_caption("Disabled", p)),
    ];

    let icon_row = vec![
        div().flex().flex_col().items_center().gap(px(4.))
            .child(IconButton::new("icon-flat", DtkIcon::from_theme("search")))
            .child(label_caption("DIconButton flat", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(IconButton::new("icon-panel", DtkIcon::from_theme("view-list-icons")).flat(false))
            .child(label_caption("DIconButton panel", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(IconButton::new("icon-off", DtkIcon::from_theme("search")).disabled(true))
            .child(label_caption("Disabled", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(ToolButton::new("tool-btn", "工具按钮").icon(DtkIcon::from_theme("search")).on_click(noop))
            .child(label_caption("DToolButton", p)),
    ];

    let box_row = vec![
        div().flex().flex_col().items_center().gap(px(4.))
            .child(ButtonBox::new(
                "box-demo",
                vec![
                    ButtonBoxButton::new("b1", DtkIcon::from_theme("search")),
                    ButtonBoxButton::new("b2", DtkIcon::from_theme("view-list-icons")),
                    ButtonBoxButton::new("b3", DtkIcon::from_theme("media-eject-symbolic")),
                ],
            )
            .selected(0)
            .on_change(|_, _, _| {}))
            .child(label_caption("DButtonBox", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(FloatingButton::new("float-btn", DtkIcon::from_theme("search")).on_click(noop))
            .child(label_caption("DFloatingButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(CommandLinkButton::new("cmd-link", "打开链接").on_click(noop))
            .child(label_caption("DCommandLinkButton", p)),
    ];

    div()
        .id("buttons-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Button"),
        )
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("generatedBrush 等价 hover/press 特征色：hover L±10、press adjust(L-20,B+20)+blend highlight α0.1。"),
        )
        .child(section("DPushButton / DSuggestButton / DWarningButton", push_row, p))
        .child(section("DIconButton / DToolButton", icon_row, p))
        .child(section("DButtonBox / DFloatingButton / DCommandLinkButton", box_row, p))
        .into_any_element()
}

/// 陈列项下方的小字说明。
fn label_caption(text: &str, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};
    div().text_size(px(9.)).text_color(p.text_tips().to_hsla()).child(text.to_string()).into_any_element()
}

/// Spinner 页：DSpinner 16/32/48 + DIndeterminateProgressbar 300×35（T13/T41）。
///
/// `--screenshot` 模式冻结动画相位（菊 rotation 14° = Qt 首 tick、滑块 phase 0.25
/// → x=75，均与探针真值同相位），保证回归截图逐像素可复现；交互模式保持运行。
fn build_spinner_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let frozen = SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed);
    let spin_cell = |size: SpinnerSize, name: &str, p: &theme::Palette| {
        let mut spinner = Spinner::new(SharedString::from(format!("spin-{name}"))).size_class(size);
        if frozen {
            spinner = spinner.rotation_deg(14.0);
        }
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .child(spinner)
            .child(label_caption(name, p))
    };

    let spins = vec![
        spin_cell(SpinnerSize::Small, "DSpinner 16", p),
        spin_cell(SpinnerSize::Medium, "DSpinner 32", p),
        spin_cell(SpinnerSize::Large, "DSpinner 48", p),
    ];

    let mut indeter = IndeterminateProgressBar::new("indeter-main").width(300.0);
    if frozen {
        indeter = indeter.phase(0.25);
    }

    div()
        .id("spinner-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Spinner"))
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("菊 3 组 × 9 档拖尾（14°/30ms，771ms/圈）；模糊进度 300×35（滑块 150，200px/s，本机无光斑）。"),
        )
        .child(section("DSpinner（16/32/48）", spins, p))
        .child(section(
            "DIndeterminateProgressbar",
            vec![div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(indeter)
                .child(label_caption("300×35（滑块 150，200px/s）", p))],
            p,
        ))
        .into_any_element()
}

/// ListView 页：委托三背景型 + 可滚动回弹列表（T15）。
fn build_listview_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let items: Vec<SharedString> = (1..=8)
        .map(|i| SharedString::from(format!("列表项 {i}")))
        .collect();
    let select_at = |i: usize| -> Option<usize> { Some(i) };
    let _ = select_at;

    // 可滚动列表：视口 160（4 行），8 行内容 → 越界回弹（DBounceAnimation）
    let scroll_list = ListView::new("list-scroll", items.clone())
        .selected(g.list_sel)
        .background_type(BackgroundType::ClipCornerBackground)
        .width(204.0)
        .view_height(160.0)
        .state(&g.list_state)
        .on_select({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.list_sel = select_at(i);
                    cx.notify();
                });
            }
        });

    let rounded_list = ListView::new("list-rounded", items.clone())
        .selected(g.list_sel)
        .background_type(BackgroundType::RoundedBackground)
        .width(204.0)
        .on_select({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.list_sel = select_at(i);
                    cx.notify();
                });
            }
        });

    let plain_list = ListView::new("list-plain", items.clone())
        .selected(g.list_sel)
        .background_type(BackgroundType::NoBackground)
        .width(204.0)
        .on_select({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.list_sel = select_at(i);
                    cx.notify();
                });
            }
        });
    div()
        .id("listview-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ListView"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("委托背景三型（ClipCorner 首末圆角/Rounded 全圆角/NoBackground）、行高 40、背景带 30+行距 10、文本 t9 16px；可滚动列表越界回弹（位移 Δ/16，100ms InQuart 往返）。"),
        )
        .child(
            div().flex().gap(px(16.))
                .child(div().flex().flex_col().gap(px(4.)).w(px(204.))
                    .child(scroll_list)
                    .child(label_caption("ClipCornerBackground（视口 160，滚轮滚动+边界回弹）", p)))
                .child(div().flex().flex_col().gap(px(4.)).w(px(204.))
                    .child(rounded_list)
                    .child(label_caption("RoundedBackground（默认型）", p)))
                .child(div().flex().flex_col().gap(px(4.)).w(px(204.))
                    .child(plain_list)
                    .child(label_caption("NoBackground", p))),
        )
        .into_any_element()
}

/// Tree 页：树视图族陈列（T16）——DHeaderView/DTreeView/DBackgroundGroup/DGroupBox。
fn build_tree_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    // DHeaderView：段高 32、分隔线/底线 1px（#E5E5E5/#333333）、排序箭头不反画（SortUp→↑，T45 实测）
    let header = widgets::HeaderView::new("header-demo", sample_header_sections())
        .sorts(g.header_sorts.clone())
        .on_section_click({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.header_sorts[i] = match g.header_sorts[i] {
                        widgets::SortIndicator::None => widgets::SortIndicator::Up,
                        widgets::SortIndicator::Up => widgets::SortIndicator::Down,
                        widgets::SortIndicator::Down => widgets::SortIndicator::None,
                    };
                    cx.notify();
                });
            }
        });

    // DTreeView：三层树（展开好友组，选中"安吉"；点分支切换展开）
    let tree = sample_tree();
    let tree_view = widgets::TreeView::new("tree-demo", tree, &g.tree_state)
        .width(280.0)
        .on_select({
            let h = g.handle.clone();
            move |id: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let id = *id;
                let _ = h.update(cx, |g, cx| {
                    g.tree_state.update(cx, |s, cx| {
                        s.selected = Some(id);
                        cx.notify();
                    });
                });
            }
        });

    // DBackgroundGroup：连续圆角组（垂直/水平；背景外扩 margins 8、间距 21）
    let group_row = |label: &str| {
        div().h(px(36.)).flex().items_center().px(px(10.)).text_size(px(14.))
            .child(gpui_kit::SharedString::from(label.to_string()))
    };
    let group_v = widgets::BackgroundGroup::new(
        "group-v",
        vec![group_row("蓝牙").into_any_element(), group_row("蓝牙设备可被发现").into_any_element()],
    )
    .item_margins(8.0, 8.0, 8.0, 8.0)
    .width(280.0);
    let group_h = widgets::BackgroundGroup::new(
        "group-h",
        vec![
            group_row("自动").into_any_element(),
            group_row("手动").into_any_element(),
            group_row("禁用").into_any_element(),
        ],
    )
    .horizontal()
    .item_margins(8.0, 8.0, 8.0, 8.0);

    // DGroupBox：window 色圆角底从标题半高起；标签 x=radius；内容 padding 10
    let groupbox = widgets::GroupBox::new("groupbox-demo", "网络")
        .content_padding(10.0)
        .width(280.0)
        .child(widgets::PushButton::new("gb-btn", "有线连接"))
        .child(widgets::PushButton::suggest("gb-btn2", "保存"));

    div()
        .id("tree-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Tree"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("DBackgroundGroup（Base 色连续圆角组，垂直/水平分段）/ DGroupBox（window 色底从标题半高起，x=radius）/ DTreeView（缩进 20/级，行带圆角 8 从缩进起、文本居中+10，选中带横贯全行直角）/ DHeaderView（段高 32，文本居中，排序箭头不反画：SortUp→↑ SortDown→↓）。点击表头段循环排序。"),
        )
        .child(
            div().flex().gap(px(24.))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(groupbox)
                    .child(label_caption("DGroupBox（GroupBox.qml：y=label/2、topPadding=label+6）", p)))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(group_v)
                    .child(label_caption("DBackgroundGroup 垂直", p))),
        )
        .child(
            div().flex().gap(px(24.))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(div().w(px(280.0)).child(group_h))
                    .child(label_caption("DBackgroundGroup 水平（首左圆角/末右圆角）", p)))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(tree_view)
                    .child(label_caption("DTreeView（点分支展开/收起）", p))),
        )
        .child(
            div().flex().flex_col().gap(px(4.)).w(px(480.0))
                .child(header)
                .child(label_caption("DHeaderView（点击段循环 None→Up→Down；实测不反画）", p)),
        )
        .into_any_element()
}

/// Tree 页采样数据：文件管理器式表头段（名称/修改时间/类型/大小）。
fn sample_header_sections() -> Vec<(gpui_kit::SharedString, f64)> {
    vec![
        ("名称".into(), 150.0),
        ("修改时间".into(), 120.0),
        ("类型".into(), 100.0),
        ("大小".into(), 90.0),
    ]
}

/// Tree 页采样数据：三层联系人树（前序编号见 Gallery 构造处注释）。
fn sample_tree() -> Vec<widgets::TreeNode> {
    vec![
        widgets::TreeNode::leaf("新的朋友"),
        widgets::TreeNode::branch("群", vec![widgets::TreeNode::leaf("Deepin 开发群")]),
        widgets::TreeNode::branch(
            "好友",
            vec![
                widgets::TreeNode::leaf("张三"),
                widgets::TreeNode::leaf("安吉"),
                widgets::TreeNode::branch("工作", vec![widgets::TreeNode::leaf("Barbara")]),
            ],
        ),
        widgets::TreeNode::branch("同学", vec![widgets::TreeNode::leaf("Mae Atkins")]),
    ]
}

/// ScrollBar 页：DScrollBar（QScrollBar）逐控件校准（T44）。
///
/// 真值：条带 16px（CT_ScrollBar）、手柄 normal 6 / hover·pressed 8（圆角 = 厚/2）、
/// 沿长度两端内缩 2、最小长度 36；浅 黑 α0.5/0.7/0.6，深 白 α0.2/0.5/0.4；
/// 内外 1px 描边；轨道透明；transient：静止/悬停不显示，滚动后 450ms + 1500ms 渐隐。
fn build_scrollbar_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    // DScrollArea：360 内容 / 240 视口，右缘 16px overlay 条带（滚轮/拖拽显现）。
    let rows: Vec<gpui_kit::AnyElement> = (1..=9)
        .map(|i| {
            div()
                .h(px(40.))
                .flex()
                .items_center()
                .px(px(10.))
                .text_size(px(14.))
                .text_color(p.text().to_hsla())
                .child(gpui_kit::SharedString::from(format!("列表项 {i}")))
                .into_any_element()
        })
        .collect();
    let area = widgets::ScrollArea::new("scroll-area", &g.scroll_state, 240.0, 360.0)
        .width(320.0)
        .children(rows);

    // 状态校准列：16 宽 × 220 高；normal 不绘制（真值）、hover/pressed 强制态。
    let cal = |name: &'static str,
               content: f64,
               phase: widgets::ScrollBarPhase,
               caption: &'static str| {
        let bar = widgets::ScrollBar::new(
            gpui_kit::ElementId::Name(gpui_kit::SharedString::from(name)),
            content,
            220.0,
            0.0,
        )
        .phase(phase);
        // QScrollBar transient：真实静止态不绘制；陈列里的 normal 手柄用
        // 默认 opacity 1 表达「滚动显现期间」的 6px 形态（真值 α0.5 / r3）。
        div()
            .flex()
            .flex_col()
            .items_center()
            .w(px(120.))
            .gap(px(6.))
            .child(bar)
            .child(
                div()
                    .text_size(px(9.))
                    .line_height(px(14.))
                    .text_color(p.text_tips().to_hsla())
                    .child(caption),
            )
    };

    // T3：横向陈列（220×16）。几何用同一 handle_length/offset 闭包，cross 轴
    // 贴底 2px、厚度=条带高/2（6.7.52 源码镜像；本机 6.7.47 横向绘制 bug 见 t64）。
    let hrow = |name: &'static str,
                content: f64,
                phase: widgets::ScrollBarPhase,
                caption: &'static str| {
        let bar = widgets::ScrollBar::new(
            gpui_kit::ElementId::Name(gpui_kit::SharedString::from(name)),
            content,
            220.0,
            0.0,
        )
        .horizontal()
        .phase(phase);
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(bar)
            .child(
                div()
                    .text_size(px(9.))
                    .line_height(px(14.))
                    .text_color(p.text_tips().to_hsla())
                    .child(caption),
            )
    };

    div()
        .id("scrollbar-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ScrollBar"))
        .child(
            div()
                .max_w(px(760.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(p.text_tips().to_hsla())
                .child("DScrollBar = QScrollBar（Dtk DStyle/chameleon）：条带 16px、手柄 normal 6 / hover·滚动中 8（圆角 = 厚/2）、沿长度两端内缩 2、最小长度 36、轨道透明；浅 黑 α0.5/0.7/0.6、深 白 α0.2/0.5/0.4，内外 1px 描边；transient：静止/悬停不显示，滚动出现 450ms 后 1500ms 线性渐隐。横向分支按 6.7.52 源码镜像（本机 6.7.47 横向绘制误用竖直线程，t64 探针证据）。"),
        )
        .child(
            div()
                .flex()
                .gap(px(24.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(area)
                        .child(label_caption(
                            "DScrollArea（滚轮 / 条带点击 / 拖拽滑块 → 显现后渐隐）",
                            p,
                        )),
                )
                .child(
                    div()
                        .max_w(px(360.))
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(p.text().to_hsla())
                                .child("交互语义"),
                        )
                        .child(label_caption(
                            "① 静止不绘制，悬停条带也不绘制（QScrollBar transient）。\n② 滚轮/翻页/拖动改变 value → 手柄出现（保持 450ms）。\n③ 之后 1500ms 线性渐隐到 0（悬停期间保持全不透明）。\n④ 手柄命中区 = 槽内全长滑动子矩形，空白处点击翻一页。",
                            p,
                        ))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(p.text().to_hsla())
                                .child("横向条（220×16，t64/6.7.52 源码镜像：贴底 2px、厚度 = 条带高/2）"),
                        )
                        .child(hrow(
                            "hbar-normal",
                            440.0,
                            widgets::ScrollBarPhase::Normal,
                            "滚动中 6px α0.5 r3",
                        ))
                        .child(hrow(
                            "hbar-hover",
                            440.0,
                            widgets::ScrollBarPhase::Hover,
                            "hover 8px α0.7 r4",
                        ))
                        .child(hrow(
                            "hbar-pressed",
                            440.0,
                            widgets::ScrollBarPhase::Pressed,
                            "pressed 8px α0.6",
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(p.text().to_hsla())
                        .child("手柄状态（16×220 条带，占比 50% / 20% / 100%）"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(20.))
                        .items_start()
                        .child(cal(
                            "bar-normal",
                            440.0,
                            widgets::ScrollBarPhase::Normal,
                            "滚动中(normal)\n6px α0.5 r3",
                        ))
                        .child(cal(
                            "bar-hover-50",
                            440.0,
                            widgets::ScrollBarPhase::Hover,
                            "hover 50%\n8px α0.7 r4",
                        ))
                        .child(cal(
                            "bar-hover-20",
                            1100.0,
                            widgets::ScrollBarPhase::Hover,
                            "hover 20%\nmin 36",
                        ))
                        .child(cal(
                            "bar-hover-100",
                            220.0,
                            widgets::ScrollBarPhase::Hover,
                            "hover 100%\n满槽",
                        ))
                        .child(cal(
                            "bar-pressed",
                            440.0,
                            widgets::ScrollBarPhase::Pressed,
                            "pressed\n8px α0.6",
                        )),
                ),
        )
        .into_any_element()
}

/// ProgressBar 页：DProgressBar / DColoredProgressBar 陈列（T13/T40 逐控件校准）。
fn build_progress_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let bar = |el: ProgressBar| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(el)
    };
    let group = |title: &str, cells: Vec<gpui_kit::AnyElement>| {
        gpui_kit::div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                gpui_kit::div()
                    .text_size(px(14.))
                    .text_color(p.text().to_hsla())
                    .child(title.to_string()),
            )
            .child(gpui_kit::div().flex().flex_col().gap(px(10.)).children(cells))
            .into_any_element()
    };

    // DProgressBar：文本态 500×40 / 无文本 500×16（DProgressBar::sizeHint 真值）
    let bars = vec![
        bar(ProgressBar::new("p-0").value(0.0).width(500.0).format("0%").align_center())
            .child(label_caption("value 0（文本全在填充外：ButtonText）", p)),
        bar(
            ProgressBar::new("p-45")
                .value(45.0)
                .width(500.0)
                .format("已下载45%")
                .align_center(),
        )
        .child(label_caption("value 45（格式文本，填充边界处硬切色）", p)),
        bar(ProgressBar::new("p-62").value(62.0).width(500.0))
            .child(label_caption("value 62（setTextVisible(false)：高 16）", p)),
        bar(
            ProgressBar::new("p-100")
                .value(100.0)
                .width(500.0)
                .format("100%")
                .align_center(),
        )
        .child(label_caption("value 100（文本全在填充内：HighlightedText）", p)),
    ];

    let disabled_bars = vec![
        bar(
            ProgressBar::new("p-dis-text")
                .value(70.0)
                .width(500.0)
                .format("70%")
                .align_center()
                .disabled(true),
        )
        .child(label_caption("disabled + 文本（Disabled 组 Highlight/文本色）", p)),
        bar(
            ProgressBar::new("p-dis-notext")
                .value(70.0)
                .width(500.0)
                .disabled(true),
        )
        .child(label_caption("disabled + 无文本（槽 = 派生 ObviousBackground）", p)),
    ];

    // DColoredProgressBar：collections 的 10..90 阈值表（Qt::black/red/green/blue/cyan/
    // darkGray/black/green/magenta），500×35。
    let colored_bar = |id: &str, value: f64| {
        let mut b = ColoredProgressBar::new(id.to_string())
            .value(value)
            .width(500.0)
            .height(35.0)
            .format(format!("{value:.0}%"));
        for (t, hex) in [
            (10.0, "#000000"),
            (20.0, "#FF0000"),
            (30.0, "#00FF00"),
            (40.0, "#0000FF"),
            (50.0, "#00FFFF"),
            (60.0, "#A9A9A9"),
            (70.0, "#000000"),
            (80.0, "#00FF00"),
            (90.0, "#FF00FF"),
        ] {
            b = b.add_threshold(t, theme::DtkColor::from_hex(hex).expect("threshold color"));
        }
        b
    };
    let colored_bars = vec![
        bar(colored_bar("cp-20", 20.0)).child(label_caption("value 20 → red", p)),
        bar(colored_bar("cp-45", 45.0)).child(label_caption("value 45 → blue", p)),
        bar(colored_bar("cp-75", 75.0)).child(label_caption("value 75 → black", p)),
        bar(colored_bar("cp-95", 95.0)).child(label_caption("value 95 → magenta", p)),
    ];

    div()
        .id("progress-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ProgressBar"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("500×40 / 无文本 16；圆角 h/2；槽 ObviousBackground；填充 Highlight→L+30；文本内白外黑边界硬切。"),
        )
        .child(group(
            "DProgressBar（0/45/62/100）",
            bars.into_iter().map(|d| d.into_any_element()).collect(),
        ))
        .child(group(
            "DProgressBar（禁用）",
            disabled_bars.into_iter().map(|d| d.into_any_element()).collect(),
        ))
        .child(group(
            "DColoredProgressBar（阈值 10–90）",
            colored_bars.into_iter().map(|d| d.into_any_element()).collect(),
        ))
        .child(
            div().w_full().flex().justify_center().child(
                gpui_kit::img(progress_picture(0))
                    .w(px(550.))
                    .h(px(426.))
                    .object_fit(gpui_kit::ObjectFit::Fill),
            ),
        )
        .child(
            div().w_full().flex().justify_center().child(
                gpui_kit::img(progress_picture(1))
                    .w(px(550.))
                    .h(px(426.))
                    .object_fit(gpui_kit::ObjectFit::Fill),
            ),
        )
        .into_any_element()
}

/// Layout 页：容器与分割线（T14/T42）——DFrame / DHorizontalLine / DVerticalLine。
///
/// T42 逐控件校准：校准卡统一 300×120 外框（与 `tools/probe/t42_layout.cpp` 同尺寸，
/// 便于截图裁剪逐像素比对）；DFrame 三变体 + 线槽 + PM_ContentsMargins/Spacing 10。
fn build_layout_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    // 校准卡：300×120 的空 DFrame（Qt 示例同为无内容空框）。
    let frame =
        |id: &str, rounded: bool, border: bool, caption: &str, p: &theme::Palette| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .w(px(300.))
                .child(
                    Frame::new(SharedString::from(id.to_owned()))
                        .rounded(rounded)
                        .border(border)
                        .padding(0.0)
                        .child(div().w(px(300.)).h(px(120.))),
                )
                .child(label_caption(caption, p))
        };

    let hline = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .w(px(620.))
        .child(HorizontalLine::new("layout-hline"))
        .child(label_caption(
            "DHorizontalLine · 3px 槽 + 1px 线居中 · ObviousBackground 10%（oracle #DFDFDF on #F8F8F8）",
            p,
        ));

    let vline = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(p.text().to_hsla())
                        .child("左侧文本"),
                )
                .child(VerticalLine::new("layout-vline").height(28.0))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(p.text().to_hsla())
                        .child("右侧文本"),
                ),
        )
        .child(label_caption(
            "DVerticalLine · 3px 槽（1px 线居中）/ 28 高",
            p,
        ));

    // PM_ContentsMargins / PM_ContentsSpacing = 10 演示：10px 内边距 + 10px 行距。
    let spacing_card = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .w(px(300.))
        .child(
            Frame::new("layout-spacing")
                .padding(CONTENTS_MARGINS)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(CONTENTS_SPACING as f32))
                        .children((0..3).map(|i| {
                            div()
                                .w(px(280.))
                                .h(px(24.))
                                .rounded(px(4.))
                                .bg(p.button().to_hsla())
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.))
                                .text_color(p.text_tips().to_hsla())
                                .child(format!("内容行 {}", i + 1))
                        })),
                ),
        )
        .child(label_caption(
            "PM_ContentsMargins / PM_ContentsSpacing = 10（frame 内边距 + 行距）",
            p,
        ));

    div()
        .id("layout-page")
        .h(px(725.))
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(CONTENTS_SPACING as f32))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("Layout"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "DFrame：圆角分支 = Base 填充 + 1px FrameBorder 描边（半径 8/6）；\
                     直角分支（frameRounded(false)）= 无底 + 1px WindowText；NoFrame 不绘制。\
                     DHorizontalLine / DVerticalLine：3px 槽、1px 线居中（ObviousBackground 10%）。",
                ),
        )
        .child(section(
            "DFrame（圆角 / 直角 / NoFrame）",
            vec![
                frame(
                    "frame-rounded",
                    true,
                    true,
                    "frameRounded(true) · Base 底 + FrameBorder 1px · 半径 8",
                    p,
                ),
                frame(
                    "frame-square",
                    false,
                    true,
                    "frameRounded(false) · 无底 + WindowText 1px",
                    p,
                ),
                frame(
                    "frame-noframe",
                    true,
                    false,
                    "NoFrame · 不绘制（无底无框）",
                    p,
                ),
                spacing_card,
            ],
            p,
        ))
        .child(section("DHorizontalLine", vec![hline], p))
        .child(section("DVerticalLine", vec![vline], p))
        .into_any_element()
}


/// T26 许可演示数据（与 oracle 相同的三组件；正文为节选，便于滚动演示）。
fn demo_license_info() -> LicenseInfo {
    LicenseInfo::parse(
        r#"[
            {"name":"dtkwidget","version":"6.7.47","copyright":"Copyright (C) 2015-2026 UnionTech Software Technology Co., Ltd.","license":"LGPL-3.0-or-later"},
            {"name":"dtkcore","version":"6.7.47","copyright":"Copyright (C) 2015-2026 UnionTech Software Technology Co., Ltd.","license":"LGPL-3.0-or-later"},
            {"name":"Qt","version":"6.8.3","copyright":"Copyright (C) 2016 The Qt Company Ltd.","license":"LGPL-3.0-only"}
        ]"#,
    )
    .expect("static license json")
}

/// 与 `demo_license_info` 同序的许可正文（真实 DTK 从
/// `/usr/share/spdx-license/<license>.txt` 读取，demo 用内嵌节选）。
fn demo_license_texts() -> Vec<SharedString> {
    let lgpl = "GNU LESSER GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\nCopyright (C) 2007 Free Software Foundation, Inc.\nEveryone is permitted to copy and distribute verbatim copies of this license document, but changing it is not allowed.\n\nThis version of the GNU Lesser General Public License incorporates the terms and conditions of version 3 of the GNU General Public License, supplemented by the additional permissions listed below.\n\n0. Additional Definitions.\n\nAs used herein, \"this License\" refers to version 3 of the GNU Lesser General Public License, and the \"GNU GPL\" refers to version 3 of the GNU General Public License.\n\n\"The Library\" refers to a covered work governed by this License, other than an Application or a Combined Work as defined below.";
    vec![
        SharedString::from(lgpl),
        SharedString::from(lgpl),
        SharedString::from(
            "GNU LESSER GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\nCopyright (C) 2007 Free Software Foundation, Inc.\nEveryone is permitted to copy and distribute verbatim copies of this license document, but changing it is not allowed.\n\nThis version of the GNU Lesser General Public License incorporates the terms and conditions of version 3 of the GNU General Public License.",
        ),
    ]
}

/// Dialog 页：DDialog（图标/内容/三按钮类型）+ DInputDialog（T14）+
/// DAboutDialog / DLicenseDialog（T26）。
fn build_dialog_page(
    g: &Gallery,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let card = |caption: &str, dialog: gpui_kit::AnyElement, p: &theme::Palette| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            // 对话窗口在真实 DTK 中是带模糊/阴影的独立顶窗（M4）；此处用 10% 墨色
            // 背板把 Window 底色的卡面衬出来，便于逐项对照。
            .child(
                div()
                    .p(px(10.))
                    .rounded(px(12.))
                    .bg(p.obvious_background().to_hsla())
                    .child(dialog),
            )
            .child(label_caption(caption, p))
    };

    let restore = Dialog::new("dialog-restore")
        .icon(DtkIcon::from_theme("dialog-warning"))
        .title("还原当前系统需要管理员权限")
        .content_gap(10.0)
        .content(password_edit(&g.password_state, &g.password_echo, cx))
        .button(DialogButton::new("dialog-restore-cancel", "取消"))
        .button(DialogButton::recommend("dialog-restore-ok", "授权").default_button())
        .into_any_element();

    let input = InputDialog::new("dialog-input", g.line_state.clone())
        .title("重命名")
        .message("请输入新的名称：")
        .into_any_element();

    let kinds = Dialog::new("dialog-kinds")
        .title("按钮类型 · Normal / Warning / Recommend")
        .button(DialogButton::new("dialog-kind-normal", "普通"))
        .button(DialogButton::warning("dialog-kind-warning", "警告"))
        .button(DialogButton::recommend("dialog-kind-recommend", "推荐").default_button())
        .into_any_element();

    // ---- T26：DAboutDialog（关于）——关闭后显示重开按钮
    let about_demo = if g.about_open {
        let h = g.handle.clone();
        AboutDialog::new("demo-about")
            .title("关于深度终端")
            .product_icon(DtkIcon::from_theme("deepin-terminal").size(px(128.)))
            .product_name("深度终端")
            .version("6.0.19")
            .description(
                "深度终端是深度科技为深度操作系统量身打造的终端模拟器，\
                 支持分屏、远程管理、自定义主题等特性。",
            )
            .website_name("深度科技")
            .website_link("https://www.deepin.org/")
            .license("本程序遵循 GPL-3.0-or-later 授权协议发布。")
            .on_close(move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.about_open = false;
                    cx.notify();
                });
            })
            .into_any_element()
    } else {
        let h = g.handle.clone();
        PushButton::new("about-reopen", "重新打开 DAboutDialog")
            .on_click(move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.about_open = true;
                    cx.notify();
                });
            })
            .into_any_element()
    };

    // ---- T26 变体：Features 链接 + 红点 + setLicenseEnabled 致谢链接
    let about_variant = AboutDialog::new("demo-about-variant")
        .scale(0.75)
        .title("关于深度音乐")
        .product_icon(DtkIcon::from_theme("deepin-music").size(px(96.)))
        .product_name("深度音乐")
        .version("6.0.1")
        .description("演示 Features 链接 / 红点，以及 setLicenseEnabled 后致谢文本中的开源软件链接。")
        .website_name("深度科技")
        .website_link("https://www.deepin.org/")
        .feature("新特性")
        .feature_dot(true)
        .acknowledgement_link(true)
        .license("GPL-3.0-or-later 授权协议")
        .into_any_element();

    // ---- T26：DLicenseDialog（许可）——列表/详情页由 Gallery 状态驱动
    let license_demo = if g.license_open {
        let page = if g.license_detail {
            LicensePage::Detail(g.license_selected)
        } else {
            LicensePage::List
        };
        let h_select = g.handle.clone();
        let h_back = g.handle.clone();
        let h_close = g.handle.clone();
        LicenseDialog::new("demo-license")
            .scale(0.8)
            .components(g.license_info.components().to_vec())
            .texts(g.license_texts.clone())
            .page(page)
            .on_select(move |index, _, cx| {
                let index = *index;
                let _ = h_select.update(cx, |g, cx| {
                    g.license_detail = true;
                    g.license_selected = index;
                    cx.notify();
                });
            })
            .on_back(move |_, _, cx| {
                let _ = h_back.update(cx, |g, cx| {
                    g.license_detail = false;
                    cx.notify();
                });
            })
            .on_close(move |_, _, cx| {
                let _ = h_close.update(cx, |g, cx| {
                    // DLicenseDialog::hideEvent：关闭/隐藏时复位到列表页。
                    g.license_open = false;
                    g.license_detail = false;
                    cx.notify();
                });
            })
            .into_any_element()
    } else {
        let h = g.handle.clone();
        PushButton::new("license-reopen", "重新打开 DLicenseDialog")
            .on_click(move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.license_open = true;
                    cx.notify();
                });
            })
            .into_any_element()
    };

    div()
        .id("dialog-page")
        // gpui 滚动容器在 auto 高度下不产生可滚动区域（flex_1 也不行），
        // 显式高度 = 窗口 760 − 标题栏 34 − 上边框 1（与 sidebar 一致）。
        .h(px(725.))
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("Dialog"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "DDialog：宽 380、标题栏 50（紧凑 40）+ 关闭钮（50 热区 / 12 图标）、\
                     标题 18px α.9 / 正文 16px α.7、按钮等分（间隙 13 = 5+3+5）。\
                     DInputDialog：+10px 间距 + DLineEdit + 取消/确定。\
                     DAboutDialog：540×290、左列产品区 200 / 右列信息 300（可滚动）。\
                     DLicenseDialog：900×800、标题栏 50 + 5px 间距、行高 40、详情边距 20。",
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(14.))
                .child(card(
                    "DDialog · 图标 / 内容 / 取消 + 授权（Recommend）",
                    restore,
                    p,
                ))
                .child(card("DInputDialog · 重命名", input, p))
                .child(card(
                    "DDialog · Normal / Warning / Recommend",
                    kinds,
                    p,
                ))
                .child(card(
                    "DAboutDialog · 540×290（标题 / 左产品区 / 右可滚动信息列）",
                    about_demo,
                    p,
                ))
                .child(card(
                    "DAboutDialog 变体 · Features 链接 + 红点 / setLicenseEnabled 致谢链接（0.75 预览）",
                    about_variant,
                    p,
                ))
                .child(card(
                    "DLicenseDialog · 900×800（gallery 预览 0.8；列表 → 详情 / 返回）",
                    license_demo,
                    p,
                )),
        )
        .into_any_element()
}

/// FileDialog 页：DFileDialog（T27）——DDE 文件对话框外观复刻 + 实时目录驱动。
///
/// 视觉对照：collections 的 `DFileDialog_1.png`（无格式行）/ `_2.png`（格式行），
/// 组件 native 1074×658，gallery 0.72 预览。交互：侧栏切换目录、返回/前进、
/// 单击选中、双击文件夹进入 / 文件接受、文件名输入与清除、三视图切换、
/// 格式过滤轮换、取消/保存关闭（关闭后显示重开按钮）。
fn build_filedialog_page(g: &Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let filters = fd_filters();
    let (visible, _) = fd_visible(g);

    let dialog = FileDialog::new("demo-filedialog")
        .mode(g.fd_mode)
        .entries(visible)
        .sidebar_index(g.fd_sidebar)
        .selected(g.fd_selected)
        .view(g.fd_view)
        .filename_input(g.fd_filename.clone())
        // 选择目录模式没有"格式"概念（DDE：目录对话框不显示过滤行）。
        .filters(if g.fd_mode == FileDialogMode::Directory {
            Vec::new()
        } else {
            filters
        })
        .filter_index(g.fd_filter)
        .scale(0.72)
        .history_state(g.fd_hist.can_back(), g.fd_hist.can_forward())
        .on_sidebar({
            let h = g.handle.clone();
            move |index, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let Some(key) = FileSidebarKey::from_index(index) else {
                        return;
                    };
                    g.fd_sidebar = index;
                    let path = key.resolve_path(&g.fd_home);
                    if path.exists() {
                        g.fd_navigate(path, true, cx);
                    } else {
                        g.fd_status =
                            SharedString::from(format!("目录不存在：{}", path.display()));
                        cx.notify();
                    }
                });
            }
        })
        .on_select({
            let h = g.handle.clone();
            move |index, window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let (visible, _) = fd_visible(g);
                    let Some(entry) = visible.get(index) else {
                        return;
                    };
                    g.fd_selected = Some(index);
                    if !entry.is_dir() {
                        let name = entry.name.clone();
                        g.fd_filename
                            .update(cx, |state, cx| state.set_value(name, window, cx));
                    }
                    cx.notify();
                });
            }
        })
        .on_activate({
            let h = g.handle.clone();
            move |index, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let (visible, _) = fd_visible(g);
                    let Some(entry) = visible.get(index) else {
                        return;
                    };
                    if entry.is_dir() {
                        let path = entry.path.clone();
                        // 双击进入的目录不一定对应侧栏项：清空选中态。
                        g.fd_sidebar = usize::MAX;
                        g.fd_navigate(path, true, cx);
                    } else {
                        g.fd_status = SharedString::from(format!(
                            "已选择：{}",
                            entry.path.display()
                        ));
                        g.fd_open = false;
                        cx.notify();
                    }
                });
            }
        })
        .on_navigate_history({
            let h = g.handle.clone();
            move |back, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let target = if back {
                        g.fd_hist.back().map(|p| p.to_path_buf())
                    } else {
                        g.fd_hist.forward().map(|p| p.to_path_buf())
                    };
                    if let Some(path) = target {
                        g.fd_navigate(path, false, cx);
                    }
                });
            }
        })
        .on_home({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let home = g.fd_home.clone();
                    g.fd_sidebar = 1;
                    g.fd_navigate(home, true, cx);
                });
            }
        })
        .on_close({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_open = false;
                    g.fd_status = SharedString::from("已关闭（DFileDialog close）");
                    cx.notify();
                });
            }
        })
        .on_cancel({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_open = false;
                    g.fd_status = SharedString::from("已取消（QDialog::Rejected）");
                    cx.notify();
                });
            }
        })
        .on_accept({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let path = if g.fd_mode == FileDialogMode::Directory {
                        g.fd_hist.current().map(|p| p.to_path_buf())
                    } else {
                        let name = g.fd_filename.read(cx).value();
                        let dir = g.fd_hist.current().map(|p| p.to_path_buf());
                        joined_path(dir.as_deref().unwrap_or_else(|| std::path::Path::new("")), &name)
                            .or_else(|| {
                                g.fd_selected
                                    .and_then(|i| fd_visible(g).0.get(i).map(|e| e.path.clone()))
                            })
                    };
                    g.fd_status = match path {
                        Some(path) => SharedString::from(format!(
                            "{}：{}",
                            file_accept_text(g.fd_mode),
                            path.display()
                        )),
                        None => SharedString::from("未选择文件或未输入文件名"),
                    };
                    g.fd_open = false;
                    cx.notify();
                });
            }
        })
        .on_view_mode({
            let h = g.handle.clone();
            move |view, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_view = view;
                    g.fd_status = SharedString::from(format!(
                        "视图：{}（{} 项）",
                        match view {
                            FileViewMode::Icon => "图标",
                            FileViewMode::List => "列表",
                            FileViewMode::Detail => "详情",
                        },
                        fd_visible(g).0.len()
                    ));
                    cx.notify();
                });
            }
        })
        .on_filter({
            let h = g.handle.clone();
            move |index, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_filter = index;
                    g.fd_selected = None;
                    let filter = fd_filters().get(index).map(|f| f.label.clone());
                    g.fd_status = SharedString::from(format!(
                        "格式：{} · {} 项（文件夹始终显示）",
                        filter.map(|f| f.to_string()).unwrap_or_default(),
                        fd_visible(g).0.len()
                    ));
                    cx.notify();
                });
            }
        })
        .on_clear_filename({
            let h = g.handle.clone();
            move |window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_filename
                        .update(cx, |state, cx| state.set_value("", window, cx));
                    cx.notify();
                });
            }
        })
        .on_search({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_status = SharedString::from(
                        "搜索钮：DDE 文件对话框的搜索面板不在本任务范围（仅图标态）",
                    );
                    cx.notify();
                });
            }
        })
        .into_any_element();

    let mode_toggle = {
        let h = g.handle.clone();
        // 保存 → 打开 → 选择目录 → 保存（三种模式的标题/标签/主按钮文案都能看到）。
        let next = match g.fd_mode {
            FileDialogMode::SaveFile => FileDialogMode::OpenFile,
            FileDialogMode::OpenFile => FileDialogMode::Directory,
            FileDialogMode::Directory => FileDialogMode::SaveFile,
        };
        PushButton::new("filedialog-mode", format!("切换为{}", next.title())).on_click(
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_mode = next;
                    g.fd_status = SharedString::from(format!("模式：{}", next.title()));
                    cx.notify();
                });
            },
        )
    };

    let body: gpui_kit::AnyElement = if g.fd_open {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(dialog)
            .child(label_caption(
                "DFileDialog · native 1074×658 / 预览 0.72 · 侧栏 · 图标网格 · 文件名编辑 · 取消/保存",
                p,
            ))
            .into_any_element()
    } else {
        let reopen = {
            let h = g.handle.clone();
            PushButton::new("filedialog-reopen", "重新打开 DFileDialog").on_click(move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_open = true;
                    g.fd_status = SharedString::from(format!(
                        "{} · {} 项",
                        g.fd_hist
                            .current()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                        fd_visible(g).0.len()
                    ));
                    cx.notify();
                });
            })
        };
        div()
            .flex()
            .flex_row()
            .gap(px(8.))
            .child(div().w(px(220.)).child(reopen))
            .into_any_element()
    };

    div()
        .id("filedialog-page")
        // gpui：auto 高度下不产生滚动区域，显式高度与 sidebar 一致。
        .h(px(725.))
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(10.))
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("FileDialog"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "DFileDialog（dtkwidget 仅对 QFileDialog 做薄封装，可见 UI 由 DDE 平台主题渲染）按 collections 截图复刻：\
                     工具条 58（home / 返回前进 / 搜索·三视图·关闭）、侧栏 163.5（11 项·42.25 行高，选中蓝胶囊）、\
                     图标卡片 198×197.5、页脚 143/197（计数+143×29 滑杆 / 标题 53 / 文件名编辑+清除 / 取消·保存 / 格式行）。",
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(p.text().to_hsla())
                        .child(format!(
                            "模式：{} · 侧栏：{}",
                            g.fd_mode.title(),
                            FileSidebarKey::from_index(g.fd_sidebar)
                                .map(|k| k.label())
                                .unwrap_or("（自定义目录）")
                        )),
                )
                .child(mode_toggle),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.text_tips().to_hsla())
                .child(g.fd_status.clone()),
        )
        .child(body)
        .into_any_element()
}

/// FileDialog 页的格式过滤（Qt nameFilter 语义；"所有文件"匹配全部）。
fn fd_filters() -> Vec<FileFilter> {
    vec![
        FileFilter::parse("图片文件 (*.png *.jpg *.jpeg *.webp *.svg)"),
        FileFilter::parse("文本文件 (*.txt *.md *.rs *.toml *.json)"),
        FileFilter::parse("所有文件"),
    ]
}

/// 当前过滤下可见的条目及其在 `fd_entries` 中的下标。
fn fd_visible(g: &Gallery) -> (Vec<FileEntry>, Vec<usize>) {
    let filters = fd_filters();
    let filter = filters.get(g.fd_filter).cloned();
    let indices = filter_entry_indices(&g.fd_entries, filter.as_ref());
    let entries = indices
        .iter()
        .filter_map(|i| g.fd_entries.get(*i).cloned())
        .collect();
    (entries, indices)
}

/// TabBar 页：DTabBar 基础（T18）——closable/movable/添加钮/拖入遮罩与闪烁。
fn build_tabbar_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let state = g.tabbar_state.clone();
    let bar = TabBar::new("tabbar-demo", &state)
        .closable(true)
        .movable(true);

    let sim_drag = PushButton::new("tb-sim-drag", "模拟拖入").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                let idx = s.current().map(|i| i + 1).unwrap_or(0).min(s.tabs.len());
                let n = s.tabs.len() + 1;
                s.insert_tab_from_drag(idx, TabItem::new(format!("拖入标签 {n}")));
                cx.notify();
            });
        }
    });
    let toggle_mask = PushButton::new("tb-mask", "切换拖入遮罩").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                s.set_drag_from_other(!s.mask);
                cx.notify();
            });
        }
    });
    let close_current = PushButton::new("tb-close-current", "关闭当前").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                if let Some(i) = s.current() {
                    s.remove_tab(i);
                    cx.notify();
                }
            });
        }
    });
    let add_tab = PushButton::new("tb-add", "添加标签").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                let n = s.tabs.len() + 1;
                s.add_tab(TabItem::new(format!("新标签 {n}")));
                s.select(s.tabs.len() - 1);
                cx.notify();
            });
        }
    });

    let button = |b: PushButton| div().flex().w(px(120.)).child(b.stretch());

    div()
        .id("tabbar-page")
        .h(px(725.))
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("TabBar"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child(
                "DTabBar（chameleon CE_TabBarTab）：条高 40、tab 绘制 34 高/圆角 8、宽 = 文本 + 50（closable +10，16px 字体），选中 Highlight / hover 10% 前景 / 常态 ItemBackground；关闭钮 22 槽仅当前标签（文字右端淡出）；添加钮 36×36 渐变；拖拽 >10px 重排；拖入遮罩/闪烁 rgba(0,0,255,125)（500ms×3）。",
            ),
        )
        .child(bar)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(button(add_tab))
                .child(button(sim_drag))
                .child(button(toggle_mask))
                .child(button(close_current)),
        )
        .child(label_caption(
            "拖动标签可重排；× 关闭（选中/hover 显示）；＋ 追加；模拟拖入插入并闪烁。",
            p,
        ))
        .into_any_element()
}

/// Message 页：DFloatingWidget / DFloatingMessage / DMessageManager（T21）。
///
/// 对照 Qt collections 的 DMessageManager 示例：两个按钮分别发送临时消息
/// （4s 自动消失）与常驻消息（带「重新载入」动作 + 关闭钮）；另加堆叠演示
/// 与滑入动画开关。消息层铺满页面、底部对齐，旧消息在下、新消息在上。
fn build_message_page(
    g: &mut Gallery,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let state = g.message_state.clone();
    let animated = state.read(cx).is_animated();

    let send_transient = PushButton::new("msg-send-transient", "点击按钮呼出自动消失的提示信息")
        .on_click({
            let st = state.clone();
            move |_, _, cx| {
                widgets::send_message_with_cap(
                    &st,
                    widgets::MessageSpec::transient("成功添加到\"校园民谣\"")
                        .icon("dialog-warning"),
                    cx,
                );
            }
        });
    let send_resident = PushButton::new(
        "msg-send-resident",
        "点击按钮呼出不会自动消失的提示信息",
    )
    .on_click({
        let st = state.clone();
        move |_, _, cx| {
            widgets::send_message(
                &st,
                widgets::MessageSpec::resident("磁盘中的原文件已被修改，是否重新输入？")
                    .icon("dialog-warning")
                    .action("重新载入"),
                cx,
            );
        }
    });
    let send_stack = PushButton::new("msg-send-stack", "连续发送 3 条（堆叠顺序）").on_click({
        let st = state.clone();
        move |_, _, cx| {
            // 临时消息上限 3：先清空再发，保证每次都看到完整堆叠。
            widgets::clear_messages(&st, cx);
            for (i, text) in ["第一条消息", "第二条消息消息", "第三条"].into_iter().enumerate() {
                widgets::send_message_with_cap(
                    &st,
                    widgets::MessageSpec::transient(text)
                        .icon("dialog-warning")
                        .duration(8000 + i as i64 * 1000),
                    cx,
                );
            }
        }
    });
    let clear = PushButton::new("msg-clear", "清空消息").on_click({
        let st = state.clone();
        move |_, _, cx| widgets::clear_messages(&st, cx)
    });
    let animation_switch = SwitchButton::new("msg-animation")
        .checked(animated)
        .on_change({
            let st = state.clone();
            move |checked, _, cx| {
                st.update(cx, |s, cx| {
                    s.set_animated(*checked);
                    cx.notify();
                });
            }
        });

    let button = |b: PushButton| div().flex().w(px(320.)).child(b.stretch());

    // 页面根不设内边距：消息层按页面矩形贴底（Qt 的 par->rect()），
    // 内边距放在内容列上。
    div()
        .id("message-page")
        .relative()
        .flex_1()
        .min_w(px(0.))
        .h(px(725.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .p(px(16.))
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text_title().to_hsla())
                        .child("DMessageManager"),
                )
                .child(
                    div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child(
                        "DFloatingWidget：Window 底 + 18px 圆角 + 阴影（blur 8/4 / 偏移 4/2 / \
                         rgba(0,0,0,.25)）；DFloatingMessage：图标 30/20、关闭 32/20、\
                         动作按钮 92×36/88×28（普通/紧凑）、行内边距 8/6、间距 5/2、\
                         临时消息 4s 自毁，常驻消息带动作按钮与关闭钮；DMessageManager \
                         底部对齐、旧消息在下、新消息在上，左右 margin 20。",
                    ),
                )
                .child(button(send_transient))
                .child(button(send_resident))
                .child(button(send_stack))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(animation_switch)
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(p.text_tips().to_hsla())
                                .child("滑入动画（400ms OutCubic，DTK 动画开启时的行为；本机缺省关闭）"),
                        ),
                )
                .child(button(clear))
                .child(label_caption(
                    "消息贴页面底部居中；临时消息最多同时 3 条，超出的快捷发送被忽略。",
                    p,
                )),
        )
        .child(widgets::MessageManager::new("message-manager", &state))
        .into_any_element()
}

/// Drawer 页：DDrawer / DHeaderLine / DSwitchLineExpand / DArrowLineDrawer /
/// DDrawerGroup（T22）。
///
/// 视觉对照 `/tmp/drawer-oracle/drawer-{light,dark}.png`（本机 DTK 6.7，
/// 480 宽）：卡片 Base 底 + 1px FrameBorder + 圆角 8；标题 16px/24 行高、
/// WindowText 70%、左 10 右 14；分隔线 3px（10% 前景）；header 30（无内容）/
/// 38（带内容）；DSwitchButton 槽 58×32（可见轨道 50×24）；箭头 12×12。
fn build_drawer_page(
    g: &mut Gallery,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let text16 = |text: &'static str| {
        div()
            .text_size(px(16.))
            .line_height(px(24.))
            .text_color(p.text().to_hsla())
            .child(text)
    };
    let section = |title: &str, hint: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(p.text_title().to_hsla())
                    .child(title.to_string()),
            )
            .child(
                div()
                    .max_w(px(720.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(p.text_tips().to_hsla())
                    .child(hint.to_string()),
            )
    };
    let stage = || {
        div()
            .w(px(480.))
            .rounded(px(8.))
            .bg(p.base().to_hsla())
            .border_1()
            .border_color(p.frame_border().to_hsla())
    };

    // ---- DHeaderLine：无内容（30 高）/ 带开关内容（38 高） -----------------
    let header_switch = SwitchButton::new("drawer-header-switch")
        .checked(g.header_switch_on)
        .on_change({
            let h = g.handle.clone();
            move |checked, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.header_switch_on = *checked;
                    cx.notify();
                });
            }
        });
    // DSwitchButton sizeHint = 可见 50×24 + 四周 4px focusRect = 58×32。
    let header_switch_slot = div()
        .w(px(58.))
        .h(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(header_switch);
    let header_samples = stage()
        .flex()
        .flex_col()
        .py(px(8.))
        .child(HeaderLine::new(
            "drawer-header-title-only",
            "基础设置（无内容控件 · 高 30）",
        ))
        .child(
            HeaderLine::new(
                "drawer-header-with-content",
                "启用功能（DSwitchButton 内容 · 高 38）",
            )
            .content(header_switch_slot),
        );

    // ---- DDrawer：自定义 header + 内容 ------------------------------------
    let generic_content = || {
        div()
            .h(px(68.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .child(text16("抽屉内容：标签一"))
            .child(text16("第二行内容：点击标题可收起"))
    };
    let generic_toggle = g.drawer_generic.clone();
    let generic_header = HeaderLine::new("drawer-generic-header", "高级选项（自定义 header）")
        .on_title_click(move |_, cx| widgets::toggle_expand(&generic_toggle, cx));
    let generic = Drawer::new("drawer-generic", &g.drawer_generic)
        .header(generic_header)
        .content(generic_content())
        .content_height(68.);
    let generic_btn = |id: &'static str, label: &'static str, expand: bool| {
        let st = g.drawer_generic.clone();
        div().flex().w(px(88.)).child(
            PushButton::new(id, label)
                .on_click(move |_, _, cx| widgets::set_expand(&st, expand, cx))
                .stretch(),
        )
    };

    // ---- DSwitchLineExpand -------------------------------------------------
    let switch_line = SwitchLineExpand::new(
        "drawer-switch",
        "开关抽屉（DSwitchLineExpand）",
        &g.drawer_switch,
    )
    .content(
        div()
            .h(px(36.))
            .px(px(10.))
            .py(px(6.))
            .child(text16("开关控制的内容")),
    )
    .content_height(36.);

    // ---- DArrowLineDrawer --------------------------------------------------
    let arrow_line = ArrowLineDrawer::new(
        "drawer-arrow",
        "箭头抽屉（DArrowLineDrawer）",
        &g.drawer_arrow,
    )
    .content(
        div()
            .h(px(36.))
            .px(px(10.))
            .py(px(6.))
            .child(text16("箭头控制的内容")),
    )
    .content_height(36.);

    // ---- DDrawerGroup：同一时间仅一个展开 ----------------------------------
    let group_line = |id: &'static str, title: &'static str, st: &gpui_kit::Entity<widgets::DrawerState>| {
        SwitchLineExpand::new(id, title, st)
            .content(
                div()
                    .h(px(36.))
                    .px(px(10.))
                    .py(px(6.))
                    .child(text16("组内内容：展开另一个会收起本项")),
            )
            .content_height(36.)
    };
    let group_a = group_line("drawer-group-a", "常规设置（组 A）", &g.drawer_group_a);
    let group_b = group_line("drawer-group-b", "隐私设置（组 B）", &g.drawer_group_b);
    let checked = match g.drawer_group.read(cx).checked_id() {
        Some(0) => "组 A",
        Some(1) => "组 B",
        _ => "无",
    };

    div()
        .id("drawer-page")
        .flex_1()
        // 显式高度：gpui 的 scroll 容器在 auto 交叉轴高度下不产生可滚动区域。
        .h(px(726.))
        .w_full()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(16.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text_title().to_hsla())
                        .child("Drawer"),
                )
                .child(
                    div()
                        .max_w(px(760.))
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(p.text_tips().to_hsla())
                        .child(
                            "DDrawer：标题栏（DHeaderLine）+ 可展开内容。DFrame 底 = Base、\
                             1px FrameBorder 描边、圆角 8/6；分隔线 3px（10% 前景）；\
                             展开动画 400ms InQuad（内容高度由调用方显式给出）。",
                        ),
                )
                .child(section(
                    "DHeaderLine（DBaseLine）",
                    "左标题（16px / 行高 24 / WindowText 70%，左边距 10）+ 右内容（右边距 14）；\
                     无内容控件高 30，带内容控件高 38。",
                ))
                .child(header_samples)
                .child(section(
                    "DDrawer · 自定义 header + 内容",
                    "点击标题展开/收起；header 30（无内容控件）+ 分隔线 + 内容 68 + 底分隔线。",
                ))
                .child(generic)
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(generic_btn("drawer-btn-expand", "展开", true))
                        .child(generic_btn("drawer-btn-collapse", "收起", false))
                        .child(label_caption(
                            "点击标题或按钮切换；400ms InQuad（t²）。",
                            p,
                        )),
                )
                .child(section(
                    "DSwitchLineExpand（DSwitchHeaderLine）",
                    "标题 + DSwitchButton；点击标题或开关切换。开关槽 58×32（可见轨道 50×24），header 38。",
                ))
                .child(switch_line)
                .child(section(
                    "DArrowLineDrawer（ArrowHeaderLine）",
                    "标题 + 12×12 go-down（收起）/ go-up（展开）箭头，右边距 14；header 30。",
                ))
                .child(arrow_line)
                .child(section(
                    "DDrawerGroup · 同一时间仅一个展开",
                    "两个 DSwitchLineExpand 登记进同一组：展开任意一个，组内其余自动收起。",
                ))
                .child(group_a)
                .child(group_b)
                .child(label_caption(
                    &format!("当前展开：{checked}（DDrawerGroup::checkedId 对应值）"),
                    p,
                )),
        )
        .into_any_element()
}

/// ImageViewer 页：DImageViewer（T18）——fit/zoom/rotate/pan/crop。
fn build_imageviewer_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let viewer = g.viewer_state.clone();
    // T47：按钮列 1:1 复刻 collections 示例（QVBoxLayout 拉伸到最宽 sizeHint
    // 108×36；示例页可用高度下相邻按钮净距 16 = golden 实测）。
    let button = |id: &'static str, label: &'static str, action: Box<dyn Fn(&mut widgets::ImageViewerState)>| {
        let st = viewer.clone();
        div().flex().w(px(108.)).child(
            PushButton::new(id, label)
                .stretch()
                .on_click(move |_, _, cx| {
                    st.update(cx, |s, cx| {
                        action(s);
                        cx.notify();
                    });
                }),
        )
    };

    // 文案与 collections imageviewerexample.cpp 逐字一致（第 4 个按钮上游也写
    // 「顺时针旋转」，实际连的是 rotateCounterclockwise——示例 bug 照搬）。
    let buttons = vec![
        button("iv-fit", "适应窗口", Box::new(|s| s.fit_to_widget())),
        button("iv-normal", "1:1视图", Box::new(|s| s.fit_normal_size())),
        button("iv-cw", "顺时针旋转", Box::new(|s| s.rotate_clockwise())),
        button("iv-ccw", "顺时针旋转", Box::new(|s| s.rotate_counterclockwise())),
        button("iv-crop-begin", "开始裁剪", Box::new(|s| s.begin_crop())),
        button("iv-crop-end", "结束裁剪", Box::new(|s| s.end_crop())),
        button("iv-reset", "复位", Box::new(|s| s.reset_all())),
    ];

    div()
        .id("imageviewer-page")
        .h(px(725.))
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("ImageViewer"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("图片浏览控件，提供图片展示、旋转及裁剪功能"),
        )
        .child(
            div()
                .flex()
                .gap(px(20.))
                .child(div().flex().flex_col().gap(px(16.)).children(buttons))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            ImageViewer::new("image-viewer", &g.viewer_state)
                                .size(550., 350.),
                        )
                        .child(label_caption(
                            "DImageViewer 550×350：滚轮缩放（1.2^角度/240，锚点不动）/ 拖动平移 / ±90° 旋转 / 裁剪。",
                            p,
                        )),
                ),
        )
        .into_any_element()
}

/// 示例图片：dtkwidget collections 自带的 DArrowRectangle.png（golden 实测
/// 即此图：峡谷壁纸截图）；缩到 ≤1200 宽控制内存。
fn load_sample_image() -> Option<image::RgbaImage> {
    const CANDIDATES: [&str; 2] = [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../.reference/dtkwidget/examples/collections/images/example/DArrowRectangle.png"
        ),
        "/usr/share/wallpapers/deepin/zetong-li-TbHYpbi_Gbc-unsplash.jpg",
    ];
    for path in CANDIDATES {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(decoded) = image::load_from_memory(&bytes) else {
            continue;
        };
        let mut rgba = decoded.to_rgba8();
        let (w, h) = (rgba.width(), rgba.height());
        if w > 1200 {
            let nh = (u64::from(h) * 1200 / u64::from(w)) as u32;
            rgba = image::imageops::resize(
                &rgba,
                1200,
                nh.max(1),
                image::imageops::FilterType::Lanczos3,
            );
        }
        return Some(rgba);
    }
    None
}

/// collections 示例中 titlebar2 的背景图：550×70 从 (-10,-5) 铺在 530×50 的
/// 标题栏后（dtkwidget examples/collections/images/example/background.png，
/// 2x 资源，object-fit cover）。
fn movie_titlebar_background(dark: bool) -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGES: OnceLock<[Arc<gpui_kit::RenderImage>; 2]> = OnceLock::new();
    // QLabel 550×70 setScaledContents：源 1098×140 → 2:1 平滑缩放。T54 已证明
    // Qt SmoothTransformation = Hamming 窗 sinc（此处 2:1 近似 2×2 box），且透明
    // 图必须先合成到页面底色再重采样。
    let bg = |dark: bool| if dark { [0x25, 0x25, 0x25] } else { [0xF8, 0xF8, 0xF8] };
    IMAGES.get_or_init(|| {
        [
            load_scaled_picture_smooth(
                include_bytes!("../assets/movie-background.png"),
                550.0,
                70.0,
                bg(false),
                "movie-background.png",
            ),
            load_scaled_picture_smooth(
                include_bytes!("../assets/movie-background.png"),
                550.0,
                70.0,
                bg(true),
                "movie-background.png",
            ),
        ]
    })[usize::from(dark)]
    .clone()
}

/// collections 的 `QIcon::fromTheme(name)`：Qt 走 XDG 图标主题引擎，**不是** DTK 的
/// DCI 优先查找链。T55 探针：bloom/apps/32/preferences-system.svg 栅格化到 32 与
/// golden 逐像素 mean 2.3，而 DCI（bloom 96→32 层）mean 62（齿轮细节/色阶不同）。
fn xdg_theme_icon(name: &str, size: f64, dark: bool) -> gpui_kit::AnyElement {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static IMGS: OnceLock<Mutex<HashMap<(String, u32), Option<Arc<gpui_kit::RenderImage>>>>> =
        OnceLock::new();
    let target = ((size * ui_scale()).round() as u32).max(1);
    let theme = icons::lookup::icon_theme_name(dark);
    let map = IMGS.get_or_init(|| Mutex::new(HashMap::new()));
    let image = map
        .lock()
        .unwrap()
        .entry((format!("{theme}/{name}"), target))
        .or_insert_with(|| {
            let path = icons::lookup::find_xdg_icon(name, theme, size.round() as u32)?;
            let bytes = std::fs::read(path).ok()?;
            icons::render::rasterize_svg(&bytes, None, target).map(|frame| {
                Arc::new(gpui_kit::RenderImage::new(vec![
                    icons::render::to_gpui_frame(frame),
                ]))
            })
        })
        .clone();
    match image {
        Some(img) => gpui_kit::img(img)
            .w(px(size as f32))
            .h(px(size as f32))
            .into_any_element(),
        None => DtkIcon::from_theme(name)
            .size(px(size as f32))
            .into_any_element(),
    }
}

/// collections 的 titlebar2 图标 `movie-logo.svg`（`:/images/example/movie-logo.svg`，
/// 130×131 蓝色圆 + 播放三角）。
fn movie_logo(size: f64) -> gpui_kit::AnyElement {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    // T35：按实际显示尺寸栅格化（原固定 128px 再 GPU 缩小会锯齿），按尺寸缓存
    static IMGS: OnceLock<Mutex<HashMap<u32, Option<Arc<gpui_kit::RenderImage>>>>> = OnceLock::new();
    let target = ((size * ui_scale()).round() as u32).max(1);
    let map = IMGS.get_or_init(|| Mutex::new(HashMap::new()));
    let image = map
        .lock()
        .unwrap()
        .entry(target)
        .or_insert_with(|| {
            let bytes = include_bytes!("../assets/movie-logo.svg");
            icons::render::rasterize_svg(bytes, None, target).map(|frame| {
                Arc::new(gpui_kit::RenderImage::new(vec![
                    icons::render::to_gpui_frame(frame),
                ]))
            })
        })
        .clone();
    match image {
        Some(image) => gpui_kit::img(image.clone())
            .w(px(size as f32))
            .h(px(size as f32))
            .object_fit(gpui_kit::ObjectFit::Contain)
            .into_any_element(),
        None => gpui_kit::div()
            .w(px(size as f32))
            .h(px(size as f32))
            .into_any_element(),
    }
}

/// Window 页：DTitleBar 四种样式 + DMainWindow 窗口壳（T25）。
///
/// 对照 Qt collections 的 Window 页（golden/05-Window.png）：标题栏样式区
/// 是 530×50 的独立标题栏（上圆角 18 + 1px FrameBorder，ExampTitlebar 画法）
/// 四只；下方 DMainWindow 用实时窗口演示：12px 圆角窗口壳 + 客户端阴影、
/// 标题栏菜单、窗口三键（hover/press）、侧边栏开合、全屏自动隐藏标题栏。
fn build_window_page(
    g: &mut Gallery,
    _window: &mut gpui_kit::Window,
    cx: &mut gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let handle = g.handle.clone();
    let size_mode = cx.dtk_theme().size_mode();
    let tb_h = titlebar_height_for(size_mode);
    let maximized = g.win_maximized;
    let fullscreen = g.win_fullscreen;
    let expanded = maximized || fullscreen;
    let sidebar_open = g.win_sidebar && !g.win_closed;
    let titlebar_shown = !g.win_closed && (!fullscreen || g.win_tb_visible);
    let menu_open = g.win_menu_open && titlebar_shown;

    // ---- 标题栏样式区（collections 的 ExampTitlebar：530×50）
    // 图标尺寸随尺寸模式：紧凑 24 / 普通 32（dtitlebar.cpp DefaultIconHeight）
    let titlebar_icon = widgets::titlebar_icon_size_for(size_mode);
    let dark_theme = p.color_type == ColorType::Dark;
    // collections 用 QIcon::fromTheme（XDG 图标引擎），不是 DTK DCI 链（T55 探针）。
    let app_icon = || xdg_theme_icon("preferences-system", titlebar_icon, dark_theme);
    let opaque = |id: &'static str, buttons: Vec<WindowButton>| {
        div().w(px(530.)).child(
            Titlebar::new(id)
                .icon(app_icon())
                .buttons(buttons)
                .framed(true),
        )
    };
    let bar1 = opaque("win-style-1", default_window_buttons(true));
    let bar3 = opaque("win-style-3", default_window_buttons(false));
    let bar4 = opaque("win-style-4", default_window_buttons(false));

    // 变体 2：透明标题栏 + 背景（collections 用剧照，这里用深色渐变近似），
    // 左侧自定义标题控件（标题在图标之后、居中区之外）。
    // collections：`addWidget(QLabel("avatar…"), Qt::AlignLeft)`；QLabel 用应用默认
    // 字体 Regular、不换行、超出自身 rect 截断（T55：左区 325 = 530 − 右 200 − 间距 5）。
    let movie_caption = div()
        .flex_shrink_0()
        .whitespace_nowrap()
        .font_weight(gpui_kit::FontWeight::NORMAL)
        .text_size(px(16.))
        .line_height(px(24.))
        .text_color(p.text().to_hsla())
        .child("avatar(2009)108...-ndi[Team DRSD].mkv");
    let bar2 = div()
        .relative()
        .w(px(530.))
        .rounded_tl(px(widgets::TITLEBAR_FRAME_RADIUS as f32))
        .rounded_tr(px(widgets::TITLEBAR_FRAME_RADIUS as f32))
        .overflow_hidden()
        // collections：QLabel 550×70 放在 (-10,-5)，setScaledContents(true)。
        .child(
            div()
                .absolute()
                .left(px(-10.))
                .top(px(-5.))
                .w(px(550.))
                .h(px(70.))
                .child(
                    gpui_kit::img(movie_titlebar_background(dark_theme))
                        .w_full()
                        .h_full()
                        .object_fit(gpui_kit::ObjectFit::Fill),
                ),
        )
        .child(
            Titlebar::new("win-style-2")
                .icon(movie_logo(titlebar_icon))
                .left(278.0, movie_caption)
                .buttons(default_window_buttons(true))
                .framed(true)
                .transparent(true),
        );

    // ---- DMainWindow 实时演示
    let stage_w = 748.0;
    let stage_h = 520.0;
    let normal_content = (700.0, 400.0);
    let inner_w = if expanded { stage_w } else { normal_content.0 };
    let (win_left, win_top, win_w, win_h) = if expanded {
        (0.0, 0.0, stage_w, stage_h)
    } else {
        (
            0.0,
            (stage_h - (normal_content.1 + 2.0 * widgets::WINDOW_SHADOW_MARGIN)) / 2.0,
            normal_content.0 + 2.0 * widgets::WINDOW_SHADOW_MARGIN,
            normal_content.1 + 2.0 * widgets::WINDOW_SHADOW_MARGIN,
        )
    };
    let sidebar_w = if sidebar_open { 200.0f64.min(inner_w) } else { 0.0 };
    let content_top = if titlebar_shown { tb_h } else { 0.0 };
    let button_count = if fullscreen {
        default_window_buttons(true).len() + 1
    } else {
        default_window_buttons(true).len()
    } as f64;
    let menu_left = inner_w - button_count * tb_h;

    // 侧边栏导航行（DListView 观感：32 高、左右 8、选中 Highlight 胶囊）
    let nav_rows = [
        ("folder", "最近访问"),
        ("folder-documents", "主目录"),
        ("folder-desktop", "桌面"),
        ("folder-documents-stack", "文档"),
        ("folder-images-stack", "图片"),
        ("folder-music", "音乐"),
        ("drive-harddisk", "系统盘"),
    ];
    let nav = div()
        .flex()
        .flex_col()
        .py(px(6.))
        .gap(px(1.))
        .children(nav_rows.iter().enumerate().map(|(i, (icon, label))| {
            let sel = i == 1;
            div()
                .h(px(32.))
                .mx(px(8.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .text_size(px(14.))
                .bg(if sel {
                    p.highlight().to_hsla()
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if sel {
                    p.highlighted_text().to_hsla()
                } else {
                    p.text().to_hsla()
                })
                .child(DtkIcon::from_theme(*icon).size(px(16.)))
                .child(*label)
        }));

    // 窗口内容区
    let content = div()
        .absolute()
        .left(px((if sidebar_open { sidebar_w } else { 0.0 }) as f32))
        .top(px(content_top as f32))
        .right(px(0.))
        .bottom(px(0.))
        .bg(p.window().to_hsla())
        .p(px(20.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(18.))
                .text_color(p.text_title().to_hsla())
                .child("DMainWindow"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "窗口壳：12px 圆角 + 1px 8% 边框 + 客户端阴影（radius 20 / offset (0,4) / α .35）。\
                     标题栏：图标 32、侧边栏钮、中央标题、菜单与窗口三键（50×50）。",
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(PushButton::new("win-content-open", "打开").on_click({
                    let h = handle.clone();
                    move |_, _, cx| {
                        let _ = h.update(cx, |g, cx| {
                            g.win_status = SharedString::from("已触发「打开」（演示）");
                            cx.notify();
                        });
                    }
                }))
                .child(PushButton::new("win-content-props", "属性").on_click({
                    let h = handle.clone();
                    move |_, _, cx| {
                        let _ = h.update(cx, |g, cx| {
                            g.win_status = SharedString::from("已触发「属性」（演示）");
                            cx.notify();
                        });
                    }
                }))
                .child(
                    SwitchButton::new("win-content-switch")
                        .checked(true)
                        .on_change({
                            let h = handle.clone();
                            move |on, _, cx| {
                                let _ = h.update(cx, |g, cx| {
                                    g.win_status = SharedString::from(if *on {
                                        "演示开关：开"
                                    } else {
                                        "演示开关：关"
                                    });
                                    cx.notify();
                                });
                            }
                        }),
                ),
        )
        .child(div().flex_1())
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(g.win_status.clone()),
        );

    // 标题栏阴影（DShadowLine：20px 渐变，随标题栏显示）
    let titlebar = Titlebar::new("win-demo")
        .icon(app_icon())
        .title("documents — 文件管理器")
        .sidebar_toggle(true)
        .buttons(default_window_buttons(true))
        .maximized(maximized)
        .fullscreen(fullscreen)
        .separator_visible(g.win_separator)
        .sidebar_strip(if sidebar_open { Some(sidebar_w) } else { None })
        .on_sidebar_toggle({
            let h = handle.clone();
            move |_, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_sidebar = !g.win_sidebar;
                    cx.notify();
                });
            }
        })
        .on_menu({
            let h = handle.clone();
            move |_, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_menu_open = !g.win_menu_open;
                    cx.notify();
                });
            }
        })
        .on_min({
            let h = handle.clone();
            move |_, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_status = SharedString::from("最小化：真实窗口会收进任务栏（演示）");
                    cx.notify();
                });
            }
        })
        .on_max({
            let h = handle.clone();
            move |_, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_maximized = !g.win_maximized;
                    g.win_status = SharedString::from(if g.win_maximized {
                        "已最大化：圆角与阴影取消"
                    } else {
                        "已还原：12px 圆角 + 客户端阴影"
                    });
                    cx.notify();
                });
            }
        })
        .on_quit_full({
            let h = handle.clone();
            move |_, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_fullscreen = false;
                    g.win_tb_visible = true;
                    g.win_status = SharedString::from("已退出全屏");
                    cx.notify();
                });
            }
        })
        .on_close({
            let h = handle.clone();
            move |_, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_closed = true;
                    g.win_menu_open = false;
                    // 标题栏随窗口销毁，清掉按钮的 hover/press 残留。
                    let tb_id: gpui_kit::ElementId = "win-demo".into();
                    widgets::reset_titlebar_button_flags(&tb_id, cx);
                    cx.notify();
                });
            }
        })
        .on_double_click({
            let h = handle.clone();
            move |_, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_maximized = !g.win_maximized;
                    if g.win_maximized {
                        g.win_fullscreen = false;
                    }
                    g.win_status = SharedString::from(if g.win_maximized {
                        "双击标题栏：已最大化（圆角与阴影取消）"
                    } else {
                        "双击标题栏：已还原"
                    });
                    cx.notify();
                });
            }
        });

    // 窗口根：侧边栏 / 内容 / 标题栏 / 阴影 / 菜单
    let mut win_root = div().relative().size_full();
    if sidebar_open {
        win_root = win_root.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(if titlebar_shown { tb_h as f32 } else { 0. }))
                .bottom(px(0.))
                .w(px(sidebar_w as f32))
                // DMainWindow 的侧边栏背景 = DBlurEffectWidget；无模糊合成器时回退
                // #D2D2D2/#202020（T55 探针标题栏条带 211 同源）
                .bg(widgets::titlebar_sidebar_strip_color(p).to_hsla())
                .child(nav),
        );
        win_root = win_root.child(
            div()
                .absolute()
                // DVerticalLine 是侧边栏的最后一列（探针 x=199 为 10% 前景，
                // 内容从 x=200 起）
                .left(px((sidebar_w - 1.0) as f32))
                .top(px(if titlebar_shown { tb_h as f32 } else { 0. }))
                .bottom(px(0.))
                .w(px(1.))
                .bg(widgets::fg_overlay(p, 0.10).to_hsla()),
        );
    }
    win_root = win_root.child(content);
    if titlebar_shown {
        win_root = win_root.child(
            div()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .top(px(0.))
                .child(titlebar),
        );
        win_root = win_root.child(
            div()
                .absolute()
                .left(px(if sidebar_open { sidebar_w } else { 0.0 } as f32))
                .right(px(0.))
                .top(px(tb_h as f32))
                .h(px(widgets::TITLEBAR_SHADOW_HEIGHT as f32))
                .bg(titlebar_shadow_gradient(p)),
        );
    }
    if menu_open {
        win_root = win_root
            .child(
                // 点击空白处收起菜单（Qt popup 抓取鼠标的等价物）
                div().id("win-menu-dismiss").absolute().inset_0().on_click({
                    let h = handle.clone();
                    move |_, _, cx| {
                        let _ = h.update(cx, |g, cx| {
                            g.win_menu_open = false;
                            cx.notify();
                        });
                    }
                }),
            )
            .child(
                div()
                    .absolute()
                    // QMenu::popup(optionButton.bottomLeft) 实际落在标题栏底 −1
                    //（T55 探针 rel-to-window y=49）
                    .left(px(menu_left as f32))
                    .top(px((tb_h - 1.0) as f32))
                    .child(
                        TitlebarMenu::new("win-demo-menu")
                            .items(vec![
                                TitlebarMenuItem::new("dfm-settings"),
                                TitlebarMenuItem::new("dt-settings"),
                                TitlebarMenuItem::new("testPrinter"),
                                TitlebarMenuItem::new("SizeMode/Normal"),
                                TitlebarMenuItem::new("sub-menu").submenu(),
                                TitlebarMenuItem::new("主题").submenu(),
                                TitlebarMenuItem::new("关于").separator_before(),
                                TitlebarMenuItem::new("退出").separator_before(),
                            ])
                            .on_item({
                                let h = handle.clone();
                                move |index, _, cx| {
                                    let label = [
                                        "dfm-settings",
                                        "dt-settings",
                                        "testPrinter",
                                        "SizeMode/Normal",
                                        "sub-menu",
                                        "主题",
                                        "关于",
                                        "退出",
                                    ][index];
                                    let _ = h.update(cx, |g, cx| {
                                        g.win_menu_open = false;
                                        g.win_status = SharedString::from(format!(
                                            "菜单项「{label}」已触发（演示）"
                                        ));
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            );
    }

    // 全屏自动隐藏（eventFilter 的 HoverMove 分支）：
    // - 顶部 2px 悬停条 → 展开标题栏（y<2）；
    // - 标题栏下方的 hover 区（默认在内容层之下，不挡按钮）→ 收起（y>标题栏高）。
    if fullscreen {
        // 隐藏态下 hide 区从 y=2 起（不与顶部 2px 触发条重叠——否则同一次
        // mousemove 里 hide 回调会把刚展开的标题栏又收起）。
        let hide_top = if titlebar_shown { tb_h } else { 2.0 };
        win_root = win_root.child(
            div()
                .id("win-hide-zone")
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .top(px(hide_top as f32))
                .bottom(px(0.))
                .on_hover({
                    let h = handle.clone();
                    move |entered: &bool, _, cx| {
                        if !*entered {
                            return;
                        }
                        let _ = h.update(cx, |g, cx| {
                            if g.win_fullscreen && g.win_tb_visible {
                                g.win_tb_visible = false;
                                cx.notify();
                            }
                        });
                    }
                }),
        );
    }

    if fullscreen {
        win_root = win_root.child(
            div()
                .id("win-show-strip")
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .top(px(0.))
                .h(px(2.))
                .on_hover({
                    let h = handle.clone();
                    move |entered: &bool, _, cx| {
                        if !*entered {
                            return;
                        }
                        let _ = h.update(cx, |g, cx| {
                            if g.win_fullscreen && !g.win_tb_visible {
                                g.win_tb_visible = true;
                                cx.notify();
                            }
                        });
                    }
                }),
        );
    }

    // 舞台：正常态窗口 700×400（含 24 阴影边距），最大化/全屏铺满 748×520
    let stage = if g.win_closed {
        div()
            .relative()
            .w(px(stage_w as f32))
            .h(px(stage_h as f32))
            .rounded(px(12.))
            .border_1()
            .border_dashed()
            .border_color(p.frame_border().to_hsla())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(p.text_tips().to_hsla())
                    .child("窗口已关闭（DMainWindow 已销毁的等价占位）"),
            )
            .child(PushButton::new("win-reopen", "重新打开窗口").on_click({
                let h = handle.clone();
                move |_, _, cx| {
                    let _ = h.update(cx, |g, cx| {
                        g.win_closed = false;
                        g.win_menu_open = false;
                        g.win_maximized = false;
                        g.win_fullscreen = false;
                        g.win_tb_visible = true;
                        g.win_status = SharedString::from("窗口状态：普通");
                        cx.notify();
                    });
                }
            }))
    } else {
        div()
            .relative()
            .w(px(stage_w as f32))
            .h(px(stage_h as f32))
            .rounded(px(12.))
            .bg(p.obvious_background().to_hsla())
            .child(
                div()
                    .absolute()
                    .left(px(win_left as f32))
                    .top(px(win_top as f32))
                    .w(px(win_w as f32))
                    .h(px(win_h as f32))
                    .child(
                        WindowFrame::new("win-demo-frame", win_root)
                            .maximized(maximized)
                            .fullscreen(fullscreen),
                    ),
            )
    };

    // ---- 控制条：全屏 / 侧边栏 / 分隔线
    let fullscreen_btn = if fullscreen {
        PushButton::new("win-exit-full", "退出全屏").on_click({
            let h = handle.clone();
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_fullscreen = false;
                    g.win_tb_visible = true;
                    g.win_status = SharedString::from("已退出全屏");
                    cx.notify();
                });
            }
        })
    } else {
        PushButton::new("win-enter-full", "全屏（标题栏自动隐藏）").on_click({
            let h = handle.clone();
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_fullscreen = true;
                    g.win_tb_visible = false;
                    g.win_maximized = false;
                    g.win_menu_open = false;
                    g.win_status = SharedString::from(
                        "全屏：标题栏已隐藏，鼠标移到窗口顶部 2px 内重新出现",
                    );
                    cx.notify();
                });
            }
        })
    };
    let sidebar_switch = SwitchButton::new("win-ctl-sidebar")
        .checked(sidebar_open)
        .on_change({
            let h = handle.clone();
            move |on, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_sidebar = *on;
                    cx.notify();
                });
            }
        });
    let separator_switch = SwitchButton::new("win-ctl-separator")
        .checked(g.win_separator)
        .on_change({
            let h = handle.clone();
            move |on, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.win_separator = *on;
                    cx.notify();
                });
            }
        });

    div()
        .id("window-page")
        .flex_1()
        .min_w(px(0.))
        .h(px(726.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("DMainWindow / DTitleBar"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "主窗口：标题栏（50/40，图标 32/24，紧凑/普通）+ 内容区 + 可选侧边栏；\
                     窗口壳 12px 圆角、1px 8% 边框、客户端阴影 24px 边距。\
                     点菜单钮打开 QMenu；悬停/按下三键看状态；双击标题栏最大化；关闭后可重新打开。",
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(fullscreen_btn)
                .child(sidebar_switch)
                .child(div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child("侧边栏"))
                .child(separator_switch)
                .child(div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child("标题栏分隔线")),
        )
        .child(div().flex().justify_center().py(px(8.)).child(stage))
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("DTitleBar 四种样式"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "一、可最大化 + 不透明背景；二、可最大化 + 透明背景（左侧自定义标题）；\
                     三、不可最大化 + 不透明背景；四、不可最大化 + 透明背景（菜单 / 最小化 / 关闭）。",
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(20.))
                .child(div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child("一、可最大化 + 不透明背景"))
                .child(bar1)
                .child(div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child("二、可最大化 + 透明背景"))
                .child(bar2)
                .child(div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child("三、不可最大化 + 不透明背景"))
                .child(bar3)
                .child(div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child("四、不可最大化 + 透明背景"))
                .child(bar4),
        )
        .into_any_element()
}

/// Qt collections 对应页的占位（控件本体 T10+ 接入）。
/// SizeMode 页：`DSizeModeHelper` 全表、紧凑/普通实时切换与 HiDPI 取整。
fn build_sizemode_page(
    g: &mut Gallery,
    window: &mut gpui_kit::Window,
    cx: &mut gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};
    use theme::SizeMode;
    use widgets::sizemode as sm;

    let mode = cx.dtk_theme().size_mode();
    let compact = mode == SizeMode::Compact;
    let device_scale = f64::from(window.scale_factor());
    let (c_mode, n_mode) = (SizeMode::Compact, SizeMode::Normal);

    // ---- 数字格式化（整值不带小数点）
    let num = |v: f64| -> String {
        if (v - v.round()).abs() < 1e-9 { format!("{v:.0}") } else { format!("{v}") }
    };
    let size2 = |w: f64, h: f64| -> String { format!("{}×{}", num(w), num(h)) };
    let slash2 = |a: f64, b: f64| -> String { format!("{}/{}", num(a), num(b)) };
    let wh = |t: (f64, f64)| size2(t.0, t.1);
    let shadow = |m: SizeMode| -> String {
        format!(
            "{}/{}/{}",
            num(sm::floating_widget_shadow_radius(m)),
            num(sm::floating_widget_shadow_offset_y(m)),
            num(sm::floating_widget_shadow_margins(m))
        )
    };

    let switcher = ButtonBox::new(
        "sizemode-switch",
        vec![
            ButtonBoxButton::with_label("sizemode-normal", "普通"),
            ButtonBoxButton::with_label("sizemode-compact", "紧凑"),
        ],
    )
    .selected(if compact { 1 } else { 0 })
    .on_change({
        let h = g.handle.clone();
        move |idx, window, cx| {
            let mode = if *idx == 1 { SizeMode::Compact } else { SizeMode::Normal };
            DtkTheme::set_size_mode(cx, mode);
            window.refresh();
            let _ = h.update(cx, |_, cx| cx.notify());
        }
    });

    // ---- 样例行的当前尺寸标注（与右侧 sizeHint 表同源）
    let button_h = sm::push_button_height(mode, sm::APP_FONT_LINE_HEIGHT);
    let icon_side = sm::icon_button_size(mode, 16.0);
    let switch_wh = wh(sm::switch_button_size(mode));
    let progress_h = sm::progress_bar_height(mode, true);
    let edit_h = sm::line_edit_height(mode, sm::APP_FONT_LINE_HEIGHT);

    // ---- 左表：随模式切换的 PM 指标（T59 探针逐项复核）
    let rows_variant: Vec<(&str, String, String)> = vec![
        (
            "PM_FrameRadius / LayoutMargin",
            num(sm::frame_radius(c_mode)),
            num(sm::frame_radius(n_mode)),
        ),
        (
            "PM_Layout H/V Spacing",
            num(sm::layout_spacing(c_mode)),
            num(sm::layout_spacing(n_mode)),
        ),
        (
            "PM_ButtonMinimizedSize（最小高）",
            num(sm::button_minimized_size(c_mode)),
            num(sm::button_minimized_size(n_mode)),
        ),
        (
            "PM_SwitchButtonHandle（宽×高）",
            wh(sm::switch_button_handle_size(c_mode)),
            wh(sm::switch_button_handle_size(n_mode)),
        ),
        (
            "Switch 轨道（宽×高）",
            wh(sm::switch_button_groove_size(c_mode)),
            wh(sm::switch_button_groove_size(n_mode)),
        ),
        (
            "FloatingWidgetShadow（R/O/M）",
            shadow(c_mode),
            shadow(n_mode),
        ),
        (
            "PM_SliderLength（柄长）",
            num(sm::slider_length(c_mode)),
            num(sm::slider_length(n_mode)),
        ),
        (
            "PM_SliderControlThickness（柄厚）",
            num(sm::slider_control_thickness(c_mode)),
            num(sm::slider_control_thickness(n_mode)),
        ),
        (
            "PM_MenuButtonIndicator",
            num(sm::menu_button_indicator(c_mode)),
            num(sm::menu_button_indicator(n_mode)),
        ),
        (
            "PM_TabBarTabH/VSpace",
            num(sm::tab_bar_h_space(c_mode)),
            num(sm::tab_bar_h_space(n_mode)),
        ),
        (
            "DLineEdit icon / sideBtn",
            slash2(
                sm::line_edit_icon_size(c_mode),
                sm::line_edit_side_button_width(c_mode),
            ),
            slash2(
                sm::line_edit_icon_size(n_mode),
                sm::line_edit_side_button_width(n_mode),
            ),
        ),
        (
            "DTitlebar height / icon",
            slash2(sm::titlebar_height(c_mode), sm::titlebar_icon_size(c_mode)),
            slash2(sm::titlebar_height(n_mode), sm::titlebar_icon_size(n_mode)),
        ),
        (
            "DDialog 按钮竖线高",
            num(sm::dialog_button_line_height(c_mode)),
            num(sm::dialog_button_line_height(n_mode)),
        ),
        (
            "DKeyLabel minHeight",
            num(sm::key_label_min_height(c_mode)),
            num(sm::key_label_min_height(n_mode)),
        ),
        (
            "DFloatingMessage icon / close",
            slash2(
                sm::message_icon_size(c_mode),
                sm::message_close_size(c_mode),
            ),
            slash2(
                sm::message_icon_size(n_mode),
                sm::message_close_size(n_mode),
            ),
        ),
        (
            "DToolTip 圆角（=FrameRadius）",
            num(sm::tooltip_frame_radius(c_mode)),
            num(sm::tooltip_frame_radius(n_mode)),
        ),
    ];

    // ---- 右表：控件 sizeHint 实测（t59_sizemode 探针，DTK 6.7.47 + 12pt 字体）
    let rows_widget: Vec<(&str, String, String)> = vec![
        ("QPushButton \"OK\"", "48×28".into(), "52×36".into()),
        ("DIconButton（icon 16）", "28×28".into(), "36×36".into()),
        ("DLineEdit（text）", "152×30".into(), "152×36".into()),
        ("DSwitchButton", "48×28".into(), "58×32".into()),
        ("QProgressBar（200 宽）", "200×36".into(), "200×40".into()),
        ("DSpinBox", "129×34".into(), "141×40".into()),
        ("DSlider（200 宽）", "200×28".into(), "200×32".into()),
        ("DTitlebar", "118×40".into(), "144×50".into()),
        ("DTabBar（2 标签）", "217×28".into(), "237×36".into()),
        ("DMenu（长项）", "180×114".into(), "188×114".into()),
    ];

    // ---- 表格构建：三列（指标 / 紧凑 / 普通），当前模式列整列高亮。
    let build_table = |title: &'static str, name_w: f32, rows: &[(&str, String, String)]| {
        let tips = p.text_tips().to_hsla();
        let accent = p.highlight().to_hsla();
        let head = div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(26.))
            .border_b_1()
            .border_color(p.frame_border().to_hsla())
            .text_size(px(12.))
            .child(
                div()
                    .w(px(name_w))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(p.text().to_hsla())
                    .child(title),
            )
            .child(div().w(px(80.)).text_color(if compact { accent } else { tips }).child("紧凑"))
            .child(div().w(px(80.)).text_color(if compact { tips } else { accent }).child("普通"));
        let body = rows.iter().map(move |(name, compact_v, normal_v)| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .h(px(20.))
                .border_b_1()
                .border_color(p.frame_border().to_hsla())
                .text_size(px(12.))
                .text_color(p.text().to_hsla())
                .child(div().w(px(name_w)).child((*name).to_string()))
                .child(
                    div()
                        .w(px(80.))
                        .when(compact, |d| d.text_color(accent))
                        .child(compact_v.clone()),
                )
                .child(
                    div()
                        .w(px(80.))
                        .when(!compact, |d| d.text_color(accent))
                        .child(normal_v.clone()),
                )
        });
        div().flex().flex_col().child(head).children(body).into_any_element()
    };
    let tables = div()
        .flex()
        .flex_row()
        .items_start()
        .gap(px(16.))
        .child(div().w(px(384.)).child(build_table("PM 指标（随模式切换）", 224., &rows_variant)))
        .child(div().w(px(340.)).child(build_table("控件 sizeHint（t59 探针）", 180., &rows_widget)));

    let constants = div()
        .w(px(724.))
        .text_size(px(12.))
        .line_height(px(18.))
        .text_color(p.text_tips().to_hsla())
        .child(
            "固定值（与模式无关）：TopLevelWindowRadius 18、ContentsMargins/Spacing 10、\
             FocusBorder 2、FrameMargins 1、Shadow 0/0/1、Indicator 16、TickmarkOffset 14、\
             ScrollBarSliderMin 36、LineEditIcon 20（+3）、Small/Button/ListView·Large/\
             IconView/ToolBar icon 14/16/24/32/16、ButtonMargin 8、MenuBar 6/10/6、\
             MenuHMargin 0 / MenuVMargin 8、TabBarBase 1 / Overlap 0、ToolTip 300。",
        );

    let noop = |_: &gpui_kit::ClickEvent, _: &mut gpui_kit::Window, _: &mut gpui_kit::App| {};
    let caption = move |text: String| {
        div()
            .mt(px(3.))
            .text_size(px(11.))
            .text_color(p.text_tips().to_hsla())
            .child(text)
    };
    let samples = div()
        .flex()
        .flex_row()
        .items_end()
        .gap(px(18.))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(PushButton::new("sm-push", "DTK 按钮").on_click(noop))
                .child(caption(format!("{} 高", num(button_h)))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    IconButton::new("sm-icon", DtkIcon::from_theme("search"))
                        .flat(false)
                        .circle(false),
                )
                .child(caption(size2(icon_side, icon_side))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(SwitchButton::new("sm-switch").checked(true))
                .child(caption(switch_wh)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(ProgressBar::new("sm-progress").value(45.).format("45%").width(200.))
                .child(caption(format!("{} 高", num(progress_h)))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(div().w(px(220.)).child(line_edit(&g.line_state, cx)))
                .child(caption(format!("{} 高", num(edit_h)))),
        );

    let hidpi_text = format!(
        "device_scale = {device_scale:.2}x；1px 分隔线 → {} 设备像素（对齐 {:.3} 逻辑 px）；\
         16px DCI 图标 → {} px 位图（层比例 ceil(dpr) = {}）",
        sm::device_pixels(1.0, device_scale),
        sm::snap_to_device(1.0, device_scale),
        sm::icon_pixel_size(16.0, device_scale),
        sm::icon_layer_ratio(device_scale)
    );

    let mode_text = if compact { "紧凑" } else { "普通" };
    let note = div()
        .w(px(748.))
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(p.text_tips().to_hsla())
        .child(format!(
            "当前 {mode_text}模式：切换后全局生效（圆角/按钮/输入框/开关/滑条/标签条/对话框/\
             消息/标题栏/输入框图标等按 DSizeModeHelper::element 取值）。T59 探针复核：\
             PM_ButtonMinimizedSize 24/36 只是最小高，实际按钮 28/36、输入框 30/36。"
        ))
        .child(div().mt(px(2.)).child(hidpi_text));

    div()
        .id("sizemode-page")
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(20.))
        .h(px(725.))
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("SizeMode"),
        )
        .child(note)
        .child(samples)
        .child(switcher)
        .child(tables)
        .child(constants)
        .into_any_element()
}

// ---------------------------------------------------------------------------
// Menu 页（T30）
// ---------------------------------------------------------------------------

/// collections 的 DMenu 示例图片（0..3 = DMenuPicture_1..4，4 = DMenu.png）。
///
/// 资源为 Qt 官方 `examples/collections/images/example/` 原图（含透明边距），
/// 显示尺寸照 menuexample.cpp 的 `setFixedSize`：182×400 / 182×391 / 162×211 /
/// 350×113 / 550×373（`ScaledContents` → 忽略宽高比拉伸）。
/// T35：读 gallery --scale 写入的 GPUI_X11_SCALE_FACTOR（gpui-pre X11 后端唯一认的缩放）。
fn ui_scale() -> f64 {
    static S: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *S.get_or_init(|| {
        std::env::var("GPUI_X11_SCALE_FACTOR")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(1.0)
    })
}

/// T35：静态图按显示尺寸 CPU 平滑预缩放（Lanczos3）。Qt `setScaledContents` 的
/// 重采样在 CPU 光栅化时完成；gpui 把原图交给 GPU 双线性采样且无 mipmap，
/// 2~2.5:1 降采样会产生楼梯锯齿（dmenu 卡片 448→182 = 2.46:1 实测最重）。
fn load_scaled_picture(
    bytes: &[u8],
    disp_w: f64,
    disp_h: f64,
    what: &str,
) -> Arc<gpui_kit::RenderImage> {
    let rgba = image::load_from_memory(bytes)
        .unwrap_or_else(|e| panic!("{what} 解码失败: {e}"))
        .to_rgba8();
    let w = ((disp_w * ui_scale()).round() as u32).max(1);
    let h = ((disp_h * ui_scale()).round() as u32).max(1);
    let scaled = if rgba.width() == w && rgba.height() == h {
        rgba
    } else {
        image::imageops::resize(&rgba, w, h, image::imageops::FilterType::Lanczos3)
    };
    Arc::new(gpui_kit::RenderImage::new(vec![
        icons::render::to_gpui_frame(image::Frame::new(scaled)),
    ]))
}

/// T54：Qt `QPixmap::scaled(..., SmoothTransformation)` 的等价实现。
///
/// 探针标定（`tools/probe/t54_menu.cpp` 的 `card1-scaledcontents-light.png`
/// 与 golden 零差）：Qt 的平滑缩放 = **Hamming 窗 sinc** 重采样（kernel:
/// `sinc(x)·(0.54+0.46cos πx)`，support = 1×缩放比，逐轴归一化权重）。
/// 对 DMenuPicture_1 448×982→182×400 与 Qt 输出 mean|Δ|≈0.35（Lanczos3 1.0、
/// 双线性 1.07、最近邻 3.1）。源图带 alpha：先合成到 `bg`（所在页面底色）
/// 再重采样——Qt 侧 pixmap 的透明区最终也落在同一底色上；直接在 RGBA 上
/// 卷积会把透明黑渗进边缘（旧 Lanczos 实现卡片 diff 3.2 的主因）。
fn resize_hamming(rgba: &image::RgbaImage, w: u32, h: u32, bg: [u8; 3]) -> image::RgbaImage {
    fn hamming(x: f64) -> f64 {
        if x == 0.0 {
            return 1.0;
        }
        let x = x.abs();
        if x >= 1.0 {
            return 0.0;
        }
        let px = std::f64::consts::PI * x;
        px.sin() / px * (0.54 + 0.46 * px.cos())
    }
    fn coeffs(src: usize, dst: u32) -> Vec<Vec<(usize, f64)>> {
        let scale = src as f64 / dst as f64;
        let support = scale;
        (0..dst as usize)
            .map(|i| {
                let center = (i as f64 + 0.5) * scale;
                let lo = ((center - support + 0.5) as isize).max(0) as usize;
                let hi = ((center + support + 0.5) as usize).min(src);
                let mut ws: Vec<(usize, f64)> = (lo..hi)
                    .map(|x| (x, hamming((x as f64 - center + 0.5) / scale)))
                    .collect();
                let total: f64 = ws.iter().map(|(_, w)| w).sum();
                if total != 0.0 {
                    for (_, w) in ws.iter_mut() {
                        *w /= total;
                    }
                }
                ws
            })
            .collect()
    }
    let (sw, sh) = (rgba.width() as usize, rgba.height() as usize);
    let cw = coeffs(sw, w);
    let ch = coeffs(sh, h);
    // 合成到 bg（f64 累加，避免通道分别取整）
    let mut src = vec![[0.0f64; 3]; sw * sh];
    for (i, px) in rgba.pixels().enumerate() {
        let a = f64::from(px[3]) / 255.0;
        for c in 0..3 {
            src[i][c] = f64::from(px[c]) * a + f64::from(bg[c]) * (1.0 - a);
        }
    }
    let mut tmp = vec![[0.0f64; 3]; w as usize * sh];
    for y in 0..sh {
        for (i, ws) in cw.iter().enumerate() {
            let mut acc = [0.0f64; 3];
            for &(x, wt) in ws {
                let p = src[y * sw + x];
                for c in 0..3 {
                    acc[c] += p[c] * wt;
                }
            }
            tmp[y * w as usize + i] = acc;
        }
    }
    let mut out = image::RgbaImage::new(w, h);
    for (j, ws) in ch.iter().enumerate() {
        for x in 0..w as usize {
            let mut acc = [0.0f64; 3];
            for &(y, wt) in ws {
                let p = tmp[y * w as usize + x];
                for c in 0..3 {
                    acc[c] += p[c] * wt;
                }
            }
            let px = image::Rgba([
                acc[0].round().clamp(0.0, 255.0) as u8,
                acc[1].round().clamp(0.0, 255.0) as u8,
                acc[2].round().clamp(0.0, 255.0) as u8,
                255,
            ]);
            out.put_pixel(x as u32, j as u32, px);
        }
    }
    out
}

/// Qt 平滑缩放 + 底色合成版静态图（T54；Menu 页四卡与 DMenu.png）。
fn load_scaled_picture_smooth(
    bytes: &[u8],
    disp_w: f64,
    disp_h: f64,
    bg: [u8; 3],
    what: &str,
) -> Arc<gpui_kit::RenderImage> {
    let rgba = image::load_from_memory(bytes)
        .unwrap_or_else(|e| panic!("{what} 解码失败: {e}"))
        .to_rgba8();
    let w = ((disp_w * ui_scale()).round() as u32).max(1);
    let h = ((disp_h * ui_scale()).round() as u32).max(1);
    let scaled = if rgba.width() == w && rgba.height() == h {
        rgba
    } else {
        resize_hamming(&rgba, w, h, bg)
    };
    Arc::new(gpui_kit::RenderImage::new(vec![
        icons::render::to_gpui_frame(image::Frame::new(scaled)),
    ]))
}

fn dmenu_picture(index: usize, dark: bool) -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    // 两种主题各一套缓存（透明边距按页面底色合成，切主题后必须重算）
    static IMAGES: OnceLock<[Vec<Arc<gpui_kit::RenderImage>>; 2]> = OnceLock::new();
    let all = IMAGES.get_or_init(|| {
        const SOURCES: [&[u8]; 5] = [
            include_bytes!("../assets/dmenu-picture-1.png"),
            include_bytes!("../assets/dmenu-picture-2.png"),
            include_bytes!("../assets/dmenu-picture-3.png"),
            include_bytes!("../assets/dmenu-picture-4.png"),
            include_bytes!("../assets/dmenu.png"),
        ];
        // 显示尺寸 = Menu 页四卡 + DMenu.png（T30）
        const DISPLAY: [(f64, f64); 5] = [
            (182., 400.),
            (182., 391.),
            (162., 211.),
            (350., 113.),
            (550., 373.),
        ];
        let bg = |dark: bool| if dark { [0x25, 0x25, 0x25] } else { [0xF8, 0xF8, 0xF8] };
        [
            SOURCES
                .iter()
                .enumerate()
                .map(|(i, bytes)| {
                    load_scaled_picture_smooth(
                        bytes,
                        DISPLAY[i].0,
                        DISPLAY[i].1,
                        bg(false),
                        "collections DMenu 图片",
                    )
                })
                .collect(),
            SOURCES
                .iter()
                .enumerate()
                .map(|(i, bytes)| {
                    load_scaled_picture_smooth(
                        bytes,
                        DISPLAY[i].0,
                        DISPLAY[i].1,
                        bg(true),
                        "collections DMenu 图片",
                    )
                })
                .collect(),
        ]
    });
    all[usize::from(dark)][index].clone()
}

/// 右键命中区（menuexample.cpp）：`QRect(278,136,259,100) ∪ QRect(76,236,461,109)`。
fn dmenu_region_contains(x: f64, y: f64) -> bool {
    (278.0..537.0).contains(&x) && (136.0..236.0).contains(&y)
        || (76.0..537.0).contains(&x) && (236.0..345.0).contains(&y)
}

/// 描边 alpha 往返曲线：QPropertyAnimation 1000ms 255→0，finished 后再 0→255。
/// `t` 为 2000ms 归一化时间。
fn dmenu_stroke_opacity(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 1.0 - 2.0 * t } else { 2.0 * t - 1.0 }
}

/// Menu 页：DMenu 静态菜单卡 + DMenu.png 描边动画 + 右键 QMenu（T30）。
///
/// 对照 Qt collections 的 Menu 页（golden/03-Menu.png）：
/// - 四张静态卡片照 menuexample.cpp 的固定尺寸；三图底部对齐、等距分布
///   （Qt `HBoxLayout` 对固定宽项在剩余空间内均分 → 首尾也有间距），
///   中间 30、DMenu.png 前 70、末尾 30。
/// - DMenu.png 悬停：`QPropertyAnimation` 以 `QColor(15,207,255)` 沿
///   (76,236)→(278,236)→(278,136)→(537,136)→(537,345)→(76,345) 描边，
///   255→0→255 循环（周期 2s），并在 (370,218) 画「右键点击空白区域」；
///   离开后恢复满 alpha 静态描边（paintRegion 语义）。
/// - 在描边区域右键弹出 QMenu（9 项 + 2 分隔线 + 3 个子菜单箭头），
///   点击菜单项或菜单外关闭；子菜单不展开（与标题栏菜单一致）。
fn build_menu_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{
        div, img, point, px, Animation, AnimationExt as _, IntoElement, MouseButton, ObjectFit,
        PathBuilder, Styled,
    };

    let dark = g.dark;
    let picture = |index: usize, w: f64, h: f64| -> gpui_kit::AnyElement {
        img(dmenu_picture(index, dark))
            .flex_shrink_0()
            .w(px(w as f32))
            .h(px(h as f32))
            .object_fit(ObjectFit::Fill)
            .into_any_element()
    };

    const IMG_W: f64 = 550.0;
    const IMG_H: f64 = 373.0;
    let stroke_color: gpui_kit::Hsla = gpui_kit::rgba(0x0FCFFFFF).into();

    // DMenu.png：悬停描边动画 + 右键弹出菜单的宿主。
    let mut pane = div()
        .id("dmenu-image")
        .relative()
        .flex_shrink_0()
        .w(px(IMG_W as f32))
        .h(px(IMG_H as f32))
        .child(
            img(dmenu_picture(4, dark))
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w(px(IMG_W as f32))
                .h(px(IMG_H as f32))
                .object_fit(ObjectFit::Fill),
        );

    pane = pane
        .on_hover({
            let h = g.handle.clone();
            move |entered: &bool, _window, cx| {
                let entered = *entered;
                let _ = h.update(cx, |g, cx| {
                    if g.menu_hovered != entered {
                        g.menu_hovered = entered;
                        if entered {
                            g.menu_painted_once = true;
                        }
                        cx.notify();
                    }
                });
            }
        })
        .on_mouse_down(MouseButton::Right, {
            let h = g.handle.clone();
            move |event, _window, cx| {
                let pos = (f64::from(event.position.x), f64::from(event.position.y));
                let _ = h.update(cx, |g, cx| {
                    let local = (
                        pos.0 - g.menu_image_origin.0,
                        pos.1 - g.menu_image_origin.1,
                    );
                    if dmenu_region_contains(local.0, local.1) {
                        g.menu_painted_once = true;
                        g.menu_popup = Some((
                            pos.0 - g.menu_root_origin.0,
                            pos.1 - g.menu_root_origin.1,
                        ));
                        cx.notify();
                    }
                });
            }
        });

    // 图片原点（右键坐标 / 描边 canvas 的绝对坐标基准）：prepaint 写入。
    pane = pane.child(
        gpui_kit::canvas(
            {
                let h = g.handle.clone();
                move |bounds, _window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let _ = h.update(cx, |g, _| g.menu_image_origin = origin);
                }
            },
            |_, _, _, _| (),
        )
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(IMG_W as f32))
        .h(px(IMG_H as f32)),
    );

    // 描边层：菜单打开时 alpha=0（不可见）；悬停时动画往返；离开后满 alpha。
    if g.menu_popup.is_none() && g.menu_painted_once {
        let outline = move |bounds: gpui_kit::Bounds<gpui_kit::Pixels>,
                            _: (),
                            window: &mut gpui_kit::Window,
                            _cx: &mut gpui_kit::App| {
            let ox = f64::from(bounds.origin.x);
            let oy = f64::from(bounds.origin.y);
            let at = |x: f64, y: f64| point(px((ox + x) as f32), px((oy + y) as f32));
            // Qt 的 paintRegion 不开抗锯齿：1px 折线精确覆盖像素列/行
            // （探针实测 x=76 列、y=236 行的单像素线条），gpui 需 +0.5 半像素
            // 对齐（T31/T33 教训）。
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(at(76.5, 236.5));
            path.line_to(at(278.5, 236.5));
            path.line_to(at(278.5, 136.5));
            path.line_to(at(537.5, 136.5));
            path.line_to(at(537.5, 345.5));
            path.line_to(at(76.5, 345.5));
            path.line_to(at(76.5, 236.5));
            if let Ok(path) = path.build() {
                window.paint_path(path, stroke_color);
            }
        };
        let overlay = div()
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w(px(IMG_W as f32))
            .h(px(IMG_H as f32))
            .child(gpui_kit::canvas(|_, _, _| (), outline))
            .child(
                // Qt `p.drawText(QPoint(370, 218), "右键点击空白区域")`：应用字体
                // 16px，基线 218 → 墨迹 (371,204)-(496,219)（探针实测）。
                div()
                    .absolute()
                    .left(px(370.))
                    .top(px(199.))
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .text_color(stroke_color)
                    .child("右键点击空白区域"),
            );
        pane = pane.child(if g.menu_hovered {
            overlay
                .with_animation(
                    "dmenu-stroke",
                    Animation::new(Duration::from_millis(2000)).repeat(),
                    |el, t| el.opacity(dmenu_stroke_opacity(t)),
                )
                .into_any_element()
        } else {
            overlay.into_any_element()
        });
    }

    let content = div()
        .flex()
        .flex_col()
        .items_center()
        .flex_shrink_0()
        .p(px(16.))
        .child(
            div()
                .w_full()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("DMenu"),
        )
        .child(
            div()
                .w_full()
                .mt(px(6.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "DTK上经常用到的控件，主要出现在右\n键，DCombobox弹出，主菜单，搜索\n\
                     框的补全等一些地方。带尖角的菜单有\n明确的指向，告诉用户这个菜单对应的\n\
                     是哪个地方的。",
                ),
        )
        .child(
            div()
                .w_full()
                .mt(px(4.))
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "交互：悬停大图播放 1s 渐隐描边循环；在蓝色描边区域右键弹出 QMenu\
                     （子菜单只画箭头）。",
                ),
        )
        .child(div().h(px(16.)))
        // Qt：三图 HBox（spacing 10、AlignBottom；固定宽项在剩余空间内均分）。
        .child(
            div()
                .flex()
                .flex_row()
                .items_end()
                .justify_evenly()
                .w_full()
                .child(picture(0, 182.0, 400.0))
                .child(picture(1, 182.0, 391.0))
                .child(picture(2, 162.0, 211.0)),
        )
        .child(div().h(px(30.)))
        .child(picture(3, 350.0, 113.0))
        .child(div().h(px(70.)))
        .child(pane)
        .child(div().h(px(30.)));

    // 内容区根：滚动内容 + 根几何（popup 坐标换算）+ 弹出菜单。
    let mut root = div().flex_1().min_w(px(0.)).h_full().relative();
    root = root.child(
        gpui_kit::canvas(
            {
                let h = g.handle.clone();
                move |bounds, _window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let size = (f64::from(bounds.size.width), f64::from(bounds.size.height));
                    let _ = h.update(cx, |g, _| {
                        g.menu_root_origin = origin;
                        g.menu_root_size = size;
                    });
                }
            },
            |_, _, _, _| (),
        )
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w_full()
        .h_full(),
    );
    root = root.child(
        div()
            .id("menu-page")
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full()
            .overflow_y_scroll()
            .child(content),
    );

    if let Some((click_x, click_y)) = g.menu_popup {
        // 点击菜单外任意处关闭（QMenu popup 语义；第一下只负责关菜单）。
        let close_left = {
            let h = g.handle.clone();
            move |_: &gpui_kit::MouseDownEvent,
                  _: &mut gpui_kit::Window,
                  cx: &mut gpui_kit::App| {
                let _ = h.update(cx, |g, cx| g.close_menu_popup(cx));
            }
        };
        let close_right = {
            let h = g.handle.clone();
            move |_: &gpui_kit::MouseDownEvent,
                  _: &mut gpui_kit::Window,
                  cx: &mut gpui_kit::App| {
                let _ = h.update(cx, |g, cx| g.close_menu_popup(cx));
            }
        };
        root = root.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w_full()
                .h_full()
                .on_mouse_down(MouseButton::Left, close_left)
                .on_mouse_down(MouseButton::Right, close_right),
        );

        // QMenu 从鼠标点向右下展开；越界时回拉到内容区内（Qt 的屏幕内收）。
        // T54 探针：面板 188×308（文本最宽 128 + 60 = 188；8×2 + 9×32 + 2×2）。
        const POPUP_W: f64 = 188.0;
        const POPUP_H: f64 = 308.0;
        let (root_w, root_h) = g.menu_root_size;
        let mut x = click_x;
        let mut y = click_y;
        if root_w > 0.0 {
            x = x.min((root_w - POPUP_W - 8.0).max(8.0));
        }
        if root_h > 0.0 {
            y = y.min((root_h - POPUP_H - 8.0).max(8.0));
        }
        x = x.max(8.0);
        y = y.max(8.0);

        let items = vec![
            TitlebarMenuItem::new("新建文件夹"),
            TitlebarMenuItem::new("新建文档").submenu(),
            TitlebarMenuItem::new("显示方式").submenu(),
            TitlebarMenuItem::new("排序方式").submenu(),
            TitlebarMenuItem::new("以管理员身份打开"),
            TitlebarMenuItem::new("在终端中打开"),
            TitlebarMenuItem::new("粘贴").separator_before(),
            TitlebarMenuItem::new("全选"),
            TitlebarMenuItem::new("属性").separator_before(),
        ];
        let popup = TitlebarMenu::new("dmenu-popup").items(items).on_item({
            let h = g.handle.clone();
            move |_index, _window, cx| {
                let _ = h.update(cx, |g, cx| g.close_menu_popup(cx));
            }
        });
        root = root.child(
            div()
                .absolute()
                .left(px(x as f32))
                .top(px(y as f32))
                .child(popup),
        );
    }

    root.into_any_element()
}

// ---------------------------------------------------------------------------
// RubberBand 页（T31）
// ---------------------------------------------------------------------------

/// collections 的 DRubberBand 示例图片（1140×786，显示 550×356）。
///
/// 与 collections `rubberbandexample.cpp` 一致：`setFixedSize(550, 356)` +
/// `ScaledContents`。注意图片里的蓝色矩形框是文件管理器截图自带的，
/// 不是 QRubberBand 控件（控件只在实际拖拽时出现）。
fn drubberband_picture() -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGE: OnceLock<Arc<gpui_kit::RenderImage>> = OnceLock::new();
    IMAGE
        .get_or_init(|| {
            // 550×356 显示（T31），1140×786 源图预缩放（T35）
            load_scaled_picture(
                include_bytes!("../assets/drubberband.png"),
                550.0,
                356.0,
                "collections DRubberBand 图片",
            )
        })
        .clone()
}

/// QRubberBand 几何：`QRect(m_origin, event->pos()).normalized()`。
///
/// 返回 `(x, y, w, h)`：归一化后的左上角 + 像素跨度。Qt 的 QRect 宽高含
/// 右下端点（跨度 + 1），绘制 1px 描边时正好是 `x..x+w` / `y..y+h` 两端。
fn rubberband_rect(origin: (f64, f64), current: (f64, f64)) -> (f64, f64, f64, f64) {
    (
        origin.0.min(current.0),
        origin.1.min(current.1),
        (current.0 - origin.0).abs(),
        (current.1 - origin.1).abs(),
    )
}

/// 框选描边主色（T48 探针 `tools/probe/t48_rubberband.cpp` 受控背景实测）：
/// QRubberBand 只有 1px 描边、无填充；主描边源色 = QPalette::Highlight
///（浅色 = 本机 accent `#1F6EE7`，深色 = 调色板表 `#024CCA`）× α 71/255 ≈ 0.28
///（浅色合成 (187,209,243)、深色 (26,48,82)，逐通道回归）；内侧 1px 再画同色
/// α 26/255 ≈ 0.10 的余晖轮廓（见 `rubberband_glow`）。
fn rubberband_stroke(dark: bool) -> gpui_kit::Hsla {
    let rgb: u32 = if dark { 0x024CCA } else { 0x1F6EE7 };
    gpui_kit::rgba((rgb << 8) | 0x47).into()
}

/// 余晖轮廓色：与主描边同源色，α 26/255 ≈ 0.10（浅色合成 (226,234,246)、
/// 深色 (33,41,53)）。DStyle PE_Frame 在几何矩形内侧 1px 处再画一圈。
fn rubberband_glow(dark: bool) -> gpui_kit::Hsla {
    let rgb: u32 = if dark { 0x024CCA } else { 0x1F6EE7 };
    gpui_kit::rgba((rgb << 8) | 0x1A).into()
}

/// 余晖矩形 = 主矩形内缩 1px。Qt 在 w=1（两竖边重合）时**不画**内线
///（探针 `--thin` 实证：列 201 为纯背景），故跨度 < 2 时不返回。
fn rubberband_inner(
    (x, y, w, h): (f64, f64, f64, f64),
) -> Option<(f64, f64, f64, f64)> {
    (w >= 2.0 && h >= 2.0).then(|| (x + 1.0, y + 1.0, w - 2.0, h - 2.0))
}

/// RubberBand 页：DRubberBand.png 静态图 + 鼠标拖拽矩形框选（T31）。
///
/// 对照 Qt collections 的 RubberBand 页（golden/12-RubberBand.png）：
/// - 示例区垂直布局 = stretch + 550×356 图（水平居中）+ 底部 30
///   （rubberbandexample.cpp）；gallery 内容区仅 799 宽，放不下 Qt 的
///   292 宽描述栏 + 550 图，故沿用 gallery 统一的「标题 + 说明」页头。
/// - 交互：在示例区任意位置按下记录起点并显示，拖动
///   `setGeometry(QRect(origin, pos).normalized())`，释放隐藏；
///   事件坐标为窗口坐标，减去示例区原点换算为局部坐标（T30 同款坑）。
fn build_rubberband_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{
        div, img, point, px, IntoElement, MouseButton, ObjectFit, PathBuilder, Styled,
    };

    const IMG_W: f64 = 550.0;
    const IMG_H: f64 = 356.0;

    // 按下：记录起点（局部坐标），显示零尺寸框（QRubberBand::show）。
    let on_down = {
        let h = g.handle.clone();
        move |event: &gpui_kit::MouseDownEvent,
              _window: &mut gpui_kit::Window,
              cx: &mut gpui_kit::App| {
            let pos = (f64::from(event.position.x), f64::from(event.position.y));
            let _ = h.update(cx, |g, cx| {
                let local = (pos.0 - g.rb_area_origin.0, pos.1 - g.rb_area_origin.1);
                g.rb_dragging = true;
                g.rb_origin = local;
                g.rb_current = local;
                cx.notify();
            });
        }
    };
    // 拖动：仅左键按住期间更新终点（Qt 的 mouseMoveEvent 在按下后连续触发）。
    let on_move = {
        let h = g.handle.clone();
        move |event: &gpui_kit::MouseMoveEvent,
              _window: &mut gpui_kit::Window,
              cx: &mut gpui_kit::App| {
            if !event.dragging() {
                return;
            }
            let pos = (f64::from(event.position.x), f64::from(event.position.y));
            let _ = h.update(cx, |g, cx| {
                if g.rb_dragging {
                    g.rb_current = (pos.0 - g.rb_area_origin.0, pos.1 - g.rb_area_origin.1);
                    cx.notify();
                }
            });
        }
    };
    // 释放：隐藏（Qt mouseReleaseEvent → hide）。mouse_up 与 mouse_up_out
    // 各注册一次（拖出示例区释放也要结束）；闭包捕获 WeakEntity，克隆安全。
    let make_on_up = {
        let h = g.handle.clone();
        move || {
            let h = h.clone();
            move |_: &gpui_kit::MouseUpEvent,
                  _window: &mut gpui_kit::Window,
                  cx: &mut gpui_kit::App| {
                let _ = h.update(cx, |g, cx| {
                    if g.rb_dragging {
                        g.rb_dragging = false;
                        cx.notify();
                    }
                });
            }
        }
    };
    let on_up = make_on_up();
    let on_up_out = make_on_up();

    // 示例区：stretch + 图 + 底部 30；绝对定位的 canvas 记录原点并画框。
    let drag = g.rb_dragging.then_some((g.rb_origin, g.rb_current));
    let dark = g.dark;
    let stroke = rubberband_stroke(dark);
    let glow = rubberband_glow(dark);
    let stage = div()
        .id("rubberband-stage")
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .flex_1()
        .min_h_0()
        .on_mouse_down(MouseButton::Left, on_down)
        .on_mouse_move(on_move)
        .on_mouse_up(MouseButton::Left, on_up)
        .on_mouse_up_out(MouseButton::Left, on_up_out)
        .child(div().flex_1().min_h_0())
        .child(
            div()
                .w_full()
                .flex()
                .justify_center()
                .flex_shrink_0()
                .child(
                    img(drubberband_picture())
                        .flex_shrink_0()
                        .w(px(IMG_W as f32))
                        .h(px(IMG_H as f32))
                        .object_fit(ObjectFit::Fill),
                ),
        )
        .child(div().h(px(30.)).flex_shrink_0())
        .child(
            gpui_kit::canvas(
                {
                    let h = g.handle.clone();
                    move |bounds, _window, cx| {
                        let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                        let _ = h.update(cx, |g, _| g.rb_area_origin = origin);
                    }
                },
                move |bounds, _, window, _cx| {
                    let Some(((ox, oy), (cx_pos, cy_pos))) = drag else {
                        return;
                    };
                    let (rx, ry, rw, rh) = rubberband_rect((ox, oy), (cx_pos, cy_pos));
                    let w = f64::from(bounds.size.width);
                    let h = f64::from(bounds.size.height);
                    let x0 = rx.max(0.0).min(w);
                    let y0 = ry.max(0.0).min(h);
                    let x1 = (rx + rw).max(0.0).min(w);
                    let y1 = (ry + rh).max(0.0).min(h);
                    let bx = f64::from(bounds.origin.x);
                    let by = f64::from(bounds.origin.y);
                    // +0.5：1px 描边中心落在像素中点上，得到清晰单行（T48 探针
                    // 实证 Qt 主线在几何边线上、内侧 1px 另有一条余晖轮廓）。
                    let at = |x: f64, y: f64| {
                        point(px((bx + x + 0.5) as f32), px((by + y + 0.5) as f32))
                    };
                    let mut path = PathBuilder::stroke(px(1.));
                    path.move_to(at(x0, y0));
                    path.line_to(at(x1, y0));
                    path.line_to(at(x1, y1));
                    path.line_to(at(x0, y1));
                    path.line_to(at(x0, y0));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, stroke);
                    }
                    // 内侧余晖轮廓（DStyle PE_Frame 实测；w/h < 2 时 Qt 不画内线）
                    if let Some((ix, iy, iw, ih)) =
                        rubberband_inner((rx, ry, rw, rh))
                    {
                        let jx0 = ix.max(0.0).min(w);
                        let jy0 = iy.max(0.0).min(h);
                        let jx1 = (ix + iw).max(0.0).min(w);
                        let jy1 = (iy + ih).max(0.0).min(h);
                        let mut inner = PathBuilder::stroke(px(1.));
                        inner.move_to(at(jx0, jy0));
                        inner.line_to(at(jx1, jy0));
                        inner.line_to(at(jx1, jy1));
                        inner.line_to(at(jx0, jy1));
                        inner.line_to(at(jx0, jy0));
                        if let Ok(path) = inner.build() {
                            window.paint_path(path, glow);
                        }
                    }
                },
            )
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full(),
        );

    div()
        .id("rubberband-page")
        .h(px(725.))
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .p(px(16.))
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("DRubberBand"),
        )
        .child(
            div()
                .mt(px(4.))
                .max_w(px(760.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(p.text_tips().to_hsla())
                .child("所有用户可以用鼠标拖拽矩形区域进行\n框选的地方,比如文件管理器,桌面."),
        )
        .child(
            div()
                .mt(px(2.))
                .max_w(px(760.))
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "交互：在示例区按下并拖动框选，释放后隐藏；QRubberBand 为 1px \
                     Highlight 描边（28%）+ 内侧 1px 余晖（10%），无填充。",
                ),
        )
        .child(stage)
        .into_any_element()
}

// ---------------------------------------------------------------------------
// Widget 页（T56）：DCalendarWidget（QCalendarWidget typedef）
// ---------------------------------------------------------------------------
//
// 真值：`tools/probe/t56_widget.cpp`（dtk6widget + chameleon；亮/暗两轮）+
// golden `13-Widget.png` 逐像素。探针把日历固定成 golden 的 **392×337** 后
// 与 golden **0 像素差**——所以本页按探针规格复刻。
//
// chameleon 的日历特化（Qt5 源码 + Qt6 运行时探针实测）：
// - Polish 把 view 的 delegate 换成 QStyledItemDelegate；周末前景 =
//   `palette().highlight()`（运行时 accent，**不是** Qt 源码里的 Qt::red）；
// - 导航条 margins = PM_TopLevelWindowRadius/2 = 9；prev/next 最小 36×36
//   （被拉高到 40）、autoRaise；hover 底 = Button 亮度 ∓10，press 底 =
//   adjustColor(Button,−20L,+20S) 混 highlight α0.1、字形改画 Highlight；
// - 月/年按钮是 TextOnly+PopupDelay：文字 advance 盒 + 4 + 18 指示器，整组
//   在导航条里居中；字体 DFontSizeManager T5 = 18px Normal（**不是 Bold**）；
// - 无 vertical header（7 列 ×56）；view 背景与整个日历都是 Base（亮白/暗
//   #282828），周标题行没有额外底色；
// - 周标题下分隔线 = 首末列内缩 9 的 2px 笔，颜色 = FrameBorder 再
//   alpha×0.05（light #F3F3F3 / dark #323232）；
// - 选中格 = 椭圆：cell 矩形取宽=高、moveCenter 后 adjusted(1,1,-1,-1)
//   → 直径 = 行高−2、左上 = cell+(9,1)（抗锯齿）；
// - 年按钮点击 = 原位 QSpinBox（**不是弹层**）：108×40，行编辑 81 + 27
//   按钮列，2px 焦点环 adjustColor(Highlight,−10L)；选中块 x13..、y8..31；
// - 月按钮 InstantPopup：QMenu 162×400，锚点 = 按钮 bottomLeft + (0,1)。

/// 控件宽 392 = 7 列 ×56（T32 的 391/55.86 是文字中心测量误差）。
const CAL_W: f64 = 392.0;
const CAL_COL_W: f64 = 56.0;
/// 导航 58；周标题 40；5 个 40 高日期行 + 末行 39
/// （Qt Stretch 把 279 分给 7 行时余数落在最后一行）。
const CAL_NAV_H: f64 = 58.0;
const CAL_HEADER_H: f64 = 40.0;
const CAL_ROW_H: f64 = 40.0;
const CAL_LAST_ROW_H: f64 = 39.0;
const CAL_H: f64 = CAL_NAV_H + CAL_HEADER_H + CAL_ROW_H * 5.0 + CAL_LAST_ROW_H;
/// 导航条：margins 9；prev/next 36×40；月/年按钮 18px Normal（T5）。
const CAL_NAV_MARGIN: f64 = 9.0;
const CAL_NAV_BTN_W: f64 = 36.0;
const CAL_NAV_BTN_H: f64 = 40.0;
const CAL_NAV_TEXT_PX: f64 = 18.0;
const CAL_NAV_TEXT_LINE: f64 = 26.0;
/// QToolButton（TextOnly + 菜单指示器）宽 = advance + 18 + 4。
const CAL_NAV_DECO_W: f64 = 22.0;
/// PE_IndicatorArrowDown 盒 18×18；墨迹 10×7。
const CAL_INDICATOR_BOX: f64 = 18.0;
const CAL_INDICATOR_GAP: f64 = 4.0;
/// 年编辑框（原位 QSpinBox）：宽 = advance("9999")×3 = 108；行编辑 81 + 27 按钮列。
const CAL_YEAR_EDIT_W: f64 = 108.0;
const CAL_YEAR_FIELD_W: f64 = 81.0;
const CAL_YEAR_EDIT_PX: f64 = 16.0;
const CAL_YEAR_EDIT_LINE: f64 = 24.0;
/// Qt QFontMetrics（Source Han Sans SC）：CJK 18px = 18/字；数字 18px = 10/位、
/// 16px = 9/位（T56 探针 advance 实测）。
const CAL_NAV_CJK_ADV: f64 = 18.0;
const CAL_NAV_DIGIT_ADV: f64 = 10.0;
const CAL_EDIT_DIGIT_ADV: f64 = 9.0;
/// Qt 默认日期范围 1752-09-14..9999-12-31 的年份界（QSpinBox 的 min/max 同值）。
const CAL_YEAR_MIN: i32 = 1752;
const CAL_YEAR_MAX: i32 = 9999;

/// QLocale 中文月名（周一开头的周标题同理）。
const CAL_MONTH_NAMES: [&str; 12] = [
    "一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "十一月",
    "十二月",
];
const CAL_WEEKDAY_NAMES: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

/// 日历日期（只用于本页；不依赖 QDate）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct CalDate {
    year: i32,
    month: u32,
    day: u32,
}

/// 日历上的弹出层（Qt：月按钮弹 QMenu；年按钮点击 = 原位 QSpinBox，不是弹层）。
#[derive(Clone, Copy, PartialEq, Eq)]
enum CalPopup {
    None,
    Months,
}

fn cal_is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn cal_days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if cal_is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// 周一 = 0 … 周日 = 6（QCalendarWidget 默认 firstDayOfWeek = 周一）。
///
/// Sakamoto 算法先得 0=周日，再平移到 0=周一；golden（2026-11）里 11/1 落在
/// 第 7 列（周日），与 `QDate::dayOfWeek()=7 → (7+5)%7=6` 一致。
fn cal_weekday_index(date: CalDate) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = date.year;
    if date.month < 3 {
        y -= 1;
    }
    let w = (y + y / 4 - y / 100 + y / 400 + T[(date.month - 1) as usize] + date.day as i32) % 7;
    ((w + 6) % 7) as u32
}

/// QDate::addDays 的等价实现（逐日进退，跨月/跨年）。
fn cal_add_days(mut date: CalDate, delta: i64) -> CalDate {
    let mut delta = delta;
    while delta > 0 {
        let dim = cal_days_in_month(date.year, date.month);
        if date.day == dim {
            date.day = 1;
            if date.month == 12 {
                date.month = 1;
                date.year += 1;
            } else {
                date.month += 1;
            }
        } else {
            date.day += 1;
        }
        delta -= 1;
    }
    while delta < 0 {
        if date.day == 1 {
            if date.month == 1 {
                date.month = 12;
                date.year -= 1;
            } else {
                date.month -= 1;
            }
            date.day = cal_days_in_month(date.year, date.month);
        } else {
            date.day -= 1;
        }
        delta += 1;
    }
    date
}

/// 6×7 的日期网格（周一开头，含前后月补位）。对应 `QCalendarModel::dateForCell`
/// 的可见结果：首行从所示月 1 日所在周的周一开始。
fn calendar_month_grid(year: i32, month: u32) -> [[CalDate; 7]; 6] {
    let first = CalDate { year, month, day: 1 };
    let start = cal_add_days(first, -(cal_weekday_index(first) as i64));
    let mut grid = [[first; 7]; 6];
    for (r, row) in grid.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = cal_add_days(start, (r * 7 + c) as i64);
        }
    }
    grid
}

/// 年份/月份加减（进位、借位）。
fn cal_add_months(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let idx = year * 12 + (month as i32 - 1) + delta;
    (idx.div_euclid(12), (idx.rem_euclid(12) + 1) as u32)
}

/// QDate::addMonths 的日裁切：31 日落到 30 天/2 月时收到月末。
fn cal_clamp_day(year: i32, month: u32, day: u32) -> u32 {
    day.clamp(1, cal_days_in_month(year, month))
}

/// 日期格配色分类。优先级照 `QCalendarModel::formatForCell`：非本月日期
/// 最后 `setForeground(Disabled Text)` 覆盖周末色（golden 第 6 行 Dec 5/6
/// 是灰色而非蓝色）；选中格最高优先。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CalDayKind {
    Selected,
    Current,
    OtherMonth,
    Weekend,
}

fn cal_day_kind(date: CalDate, shown: (i32, u32), selected: CalDate) -> CalDayKind {
    if date == selected {
        CalDayKind::Selected
    } else if (date.year, date.month) != shown {
        CalDayKind::OtherMonth
    } else if cal_weekday_index(date) >= 5 {
        CalDayKind::Weekend
    } else {
        CalDayKind::Current
    }
}

/// 月/年按钮组在导航条里的几何（Qt：两按钮相邻、无间距、整组居中）。
/// 返回（组左缘, 月按钮宽, 年按钮宽）。
fn cal_nav_group(year: i32, month: u32) -> (f64, f64, f64) {
    let label = CAL_MONTH_NAMES[(month - 1) as usize];
    let month_adv = CAL_NAV_CJK_ADV * label.chars().count() as f64;
    let year_adv = CAL_NAV_DIGIT_ADV * year.to_string().chars().count() as f64;
    let month_w = month_adv + CAL_NAV_DECO_W;
    let year_w = year_adv + CAL_NAV_DECO_W;
    ((CAL_W - month_w - year_w) / 2.0, month_w, year_w)
}

/// DStyle::generatedBrush 的 hover 底色：Button 亮度 ∓10
/// （light #E5E5E5→#CECECE、dark #444444→#565656，与 t56 探针 [calc] 逐位一致）。
fn cal_nav_hover_color(p: &theme::Palette) -> gpui_kit::Hsla {
    let delta = if p.color_type == ColorType::Dark { 10 } else { -10 };
    theme::adjust_color(p.button(), 0, 0, delta, 0, 0, 0, 0).to_hsla()
}

/// press 底色：`adjustColor(Button, 0,0,−20, 0,0,+20,0)` 再 `blendColor(…, highlight α0.1)`。
/// **注意**：DTK 的 adjustColor 在无彩色上 +20S 会带出轻微蓝调（Qt 实测
/// (178,178,192)），theme::color 的同函数在 H=−1 分支不产生该蓝调 →
/// 这里用探针实测的合成值（light #A3ABC3 / dark #30385F）。
fn cal_nav_press_color(p: &theme::Palette) -> gpui_kit::Hsla {
    if p.color_type == ColorType::Dark {
        gpui_kit::rgba(0x30385FFF).into()
    } else {
        gpui_kit::rgba(0xA3ABC3FF).into()
    }
}

/// 日历文字配色（T56 探针 model ForegroundRole 实测）：
/// 本月 = QPalette::Text（注意 alpha 178，绘制时叠底）；非本月 = **Disabled
/// Text**（不是 PlaceholderText）；周末/选中圆 = Highlight（运行时 accent）；
/// 选中文字 = HighlightedText。
fn cal_kind_color(kind: CalDayKind, p: &theme::Palette) -> gpui_kit::Hsla {
    match kind {
        CalDayKind::Selected => p.highlighted_text().to_hsla(),
        CalDayKind::Weekend => p.highlight().to_hsla(),
        CalDayKind::Current => p.text().to_hsla(),
        CalDayKind::OtherMonth => {
            p.q(theme::ColorGroup::Disabled, theme::Role::Text).to_hsla()
        }
    }
}

/// collections 的 DCalendarWidget 示例图片（1140×852，显示 550×406，
/// `setScaledContents(true)` 拉伸）。
fn dcalendarwidget_picture() -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGE: OnceLock<Arc<gpui_kit::RenderImage>> = OnceLock::new();
    IMAGE
        .get_or_init(|| {
            // 550×406 显示（T32），1140×852 源图预缩放（T35）
            load_scaled_picture(
                include_bytes!("../assets/dcalendarwidget.png"),
                550.0,
                406.0,
                "collections DCalendarWidget 图片",
            )
        })
        .clone()
}

impl Gallery {
    /// Qt `_q_prevMonthClicked/_q_nextMonthClicked`：以当前日期为基准加减月，
    /// 页面与选中日期同步（QDate::addMonths 会把 31 日裁到月末）。
    fn cal_shift_month(&mut self, delta: i32) {
        let (year, month) = cal_add_months(self.cal_year, self.cal_month, delta);
        self.cal_year = year;
        self.cal_month = month;
        self.cal_selected = CalDate {
            year,
            month,
            day: cal_clamp_day(year, month, self.cal_selected.day),
        };
        self.cal_popup = CalPopup::None;
    }

    /// Qt `_q_monthChanged`：换月并保持日（裁切）；与 `addMonths(差值)` 等价。
    fn cal_set_month(&mut self, month: u32) {
        self.cal_month = month.clamp(1, 12);
        self.cal_selected = CalDate {
            year: self.cal_year,
            month: self.cal_month,
            day: cal_clamp_day(self.cal_year, self.cal_month, self.cal_selected.day),
        };
        self.cal_popup = CalPopup::None;
    }

    /// Qt `_q_yearEditingFinished`：换年并保持月/日（2/29 → 2/28）。
    fn cal_set_year(&mut self, year: i32) {
        self.cal_year = year;
        self.cal_selected = CalDate {
            year,
            month: self.cal_month,
            day: cal_clamp_day(year, self.cal_month, self.cal_selected.day),
        };
        self.cal_popup = CalPopup::None;
    }

    /// 年编辑器的提交（Enter / 点击其它控件）：解析缓冲并落到 `cal_set_year`。
    fn cal_commit_year(&mut self) {
        if let Ok(year) = self.cal_year_buffer.trim().parse::<i32>() {
            self.cal_set_year(year.clamp(CAL_YEAR_MIN, CAL_YEAR_MAX));
        }
        self.cal_year_editing = false;
        self.cal_year_selected = false;
    }

    /// 年编辑器取消（Esc）。
    fn cal_cancel_year(&mut self) {
        self.cal_year_editing = false;
        self.cal_year_selected = false;
    }

    /// QSpinBox 的上下按钮：以当前缓冲（或当前年）±1，保持编辑态。
    fn cal_step_year(&mut self, delta: i32) {
        let base = self
            .cal_year_buffer
            .trim()
            .parse::<i32>()
            .unwrap_or(self.cal_year);
        let next = (base + delta).clamp(CAL_YEAR_MIN, CAL_YEAR_MAX);
        self.cal_year_buffer = next.to_string();
        self.cal_year_selected = false;
    }
}

/// 导航按钮 hover 回调（Qt QToolButton autoRaise：hover 整钮底色）。
fn cal_nav_hover(
    handle: gpui_kit::WeakEntity<Gallery>,
    id: &'static str,
) -> impl Fn(&bool, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    move |entered: &bool, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        let entered = *entered;
        let _ = handle.update(cx, |g, cx| {
            if entered {
                if g.cal_hover_btn != Some(id) {
                    g.cal_hover_btn = Some(id);
                    cx.notify();
                }
            } else if g.cal_hover_btn == Some(id) {
                g.cal_hover_btn = None;
                cx.notify();
            }
        });
    }
}

/// 导航按钮按下态（press 底色 + 字形改画 Highlight）。
fn cal_nav_press_down(
    handle: gpui_kit::WeakEntity<Gallery>,
    id: &'static str,
) -> impl Fn(&gpui_kit::MouseDownEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    move |_: &gpui_kit::MouseDownEvent, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        let _ = handle.update(cx, |g, cx| {
            if g.cal_press_btn != Some(id) {
                g.cal_press_btn = Some(id);
                cx.notify();
            }
        });
    }
}

fn cal_nav_press_up(
    handle: gpui_kit::WeakEntity<Gallery>,
    id: &'static str,
) -> impl Fn(&gpui_kit::MouseUpEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    move |_: &gpui_kit::MouseUpEvent, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        let _ = handle.update(cx, |g, cx| {
            if g.cal_press_btn == Some(id) {
                g.cal_press_btn = None;
                cx.notify();
            }
        });
    }
}

/// 月/年按钮尾部的小下拉箭头（PE_IndicatorArrowDown）：18×18 盒、墨迹 12×7
/// （t56 探针 cal-light 逐列实测；年号按钮的图标盒比公式值右移 2px）。
fn cal_down_chevron(color: gpui_kit::Hsla, dx: f64) -> gpui_kit::AnyElement {
    use gpui_kit::{div, point, px, IntoElement, PathBuilder, Styled};
    div()
        .w(px(CAL_INDICATOR_BOX as f32))
        .h(px(CAL_INDICATOR_BOX as f32))
        .flex_shrink_0()
        .child(
            gpui_kit::canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let ox = f64::from(bounds.origin.x) + dx;
                    let oy = f64::from(bounds.origin.y);
                    let mut path = PathBuilder::stroke(px(1.2));
                    path.move_to(point(px((ox + 1.9) as f32), px((oy + 6.4) as f32)));
                    path.line_to(point(px((ox + 6.5) as f32), px((oy + 11.1) as f32)));
                    path.line_to(point(px((ox + 11.1) as f32), px((oy + 6.4) as f32)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                },
            )
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full(),
        )
        .into_any_element()
}

/// 月/年按钮内部：文字（advance 盒）+ 4 + 指示器盒；两者垂直居中
/// （chameleon 把 `fontWidth+18+4` 的子矩形整组居中，按钮宽恰好同宽）。
///
/// 文本左缘 +3px：Qt 的 Source Han Sans 18px 字形左侧留白比 gpui 的 Noto
/// CJK 多 3px（探针 ink x131 vs 渲染 x128）；不补则整段月名/年号左移。
/// `whitespace_nowrap` 防止 "2026" 在 40px 盒里折行（advance 40.4 > 40）。
fn cal_nav_text(
    label: &str,
    adv: f64,
    fg: gpui_kit::Hsla,
    indicator_dx: f64,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};
    div()
        .flex()
        .flex_row()
        .items_center()
        .h_full()
        .child(
            div()
                .w(px(adv as f32))
                .h(px(CAL_NAV_TEXT_LINE as f32))
                .pl(px(3.))
                .whitespace_nowrap()
                .text_size(px(CAL_NAV_TEXT_PX as f32))
                .line_height(px(CAL_NAV_TEXT_LINE as f32))
                .text_color(fg)
                .child(label.to_string()),
        )
        .child(div().w(px(CAL_INDICATOR_GAP as f32)).flex_shrink_0())
        .child(cal_down_chevron(fg, indicator_dx))
        .into_any_element()
}

/// 年编辑框上下按钮的点击层（QSpinBox 右列：上半 +1 / 下半 −1）。
fn cal_year_step_hit(
    handle: &gpui_kit::WeakEntity<Gallery>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    delta: i32,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};
    let hd = handle.clone();
    div()
        .id(if delta > 0 {
            "cal-year-up"
        } else {
            "cal-year-down"
        })
        .absolute()
        .left(px(x as f32))
        .top(px(y as f32))
        .w(px(w as f32))
        .h(px(h as f32))
        .cursor_pointer()
        .on_click(move |_: &gpui_kit::ClickEvent,
                        _: &mut gpui_kit::Window,
                        cx: &mut gpui_kit::App| {
            let _ = hd.update(cx, |g, cx| {
                g.cal_step_year(delta);
                cx.notify();
            });
        })
        .into_any_element()
}

/// 月名（CJK）在 18px 下的 advance：全角字 = 18px/字。
fn calc_nav_advance(label: &str) -> f64 {
    CAL_NAV_CJK_ADV * label.chars().count() as f64
}

/// 年编辑框的 2px 焦点环色 = `adjustColor(Highlight, 0,0,−10)`：
/// 探针实测 light #1662D4 / dark #0246B4。
fn cal_year_ring_color(p: &theme::Palette) -> gpui_kit::Hsla {
    theme::adjust_color(p.highlight(), 0, 0, -10, 0, 0, 0, 0).to_hsla()
}

/// DCalendarWidget 本体（`QCalendarWidget` 的 typedef，chameleon 特化 + golden
/// 13-Widget.png 逐像素复刻）。
fn calendar_widget(g: &Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, point, px, IntoElement, PathBuilder, Styled};

    let ink = p.text().to_hsla();
    let accent = p.highlight().to_hsla();
    let selected_text = p.highlighted_text().to_hsla();
    let hover_bg = cal_nav_hover_color(p);
    let press_bg = cal_nav_press_color(p);
    let (group_left, month_w, year_w) = cal_nav_group(g.cal_year, g.cal_month);
    let month_label = CAL_MONTH_NAMES[(g.cal_month - 1) as usize];
    let month_adv = calc_nav_advance(month_label);
    let year_label = g.cal_year.to_string();
    let year_adv = CAL_NAV_DIGIT_ADV * year_label.chars().count() as f64;

    // 左右翻月按钮：36×40 热区（nav margin 9）。图标是 16×16 盒（按钮内
    // (10,12)），墨迹 = 45° 折线，笔宽 1.5；按钮内坐标 x13..21 / y12..27。
    let nav_btn = |id: &'static str, next: bool, delta: i32| -> gpui_kit::AnyElement {
        let pressed = g.cal_press_btn == Some(id);
        let hovered = g.cal_hover_btn == Some(id);
        let bg = if pressed {
            press_bg
        } else if hovered {
            hover_bg
        } else {
            gpui_kit::transparent_black()
        };
        let glyph = if pressed { accent } else { ink };
        let h = g.handle.clone();
        let mut btn = div()
            .id(id)
            .absolute()
            .top(px(CAL_NAV_MARGIN as f32))
            .w(px(CAL_NAV_BTN_W as f32))
            .h(px(CAL_NAV_BTN_H as f32))
            .cursor_pointer()
            .on_hover(cal_nav_hover(g.handle.clone(), id))
            .on_mouse_down(
                gpui_kit::MouseButton::Left,
                cal_nav_press_down(g.handle.clone(), id),
            )
            .on_mouse_up(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), id),
            )
            .on_mouse_up_out(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), id),
            )
            .on_click(
                move |_: &gpui_kit::ClickEvent,
                      _: &mut gpui_kit::Window,
                      cx: &mut gpui_kit::App| {
                    let _ = h.update(cx, |g, cx| {
                        if g.cal_year_editing {
                            g.cal_commit_year();
                        }
                        g.cal_shift_month(delta);
                        cx.notify();
                    });
                },
            )
            .child(
                // chameleon 的 hover/press 底色画在「按钮 rect 内缩 1px」的圆角矩形里
                // （CE_ToolButtonLabel 的 label.rect = rect.adjusted(fw,fw,-fw,-fw)）。
                div()
                    .absolute()
                    .left(px(1.))
                    .top(px(1.))
                    .w(px((CAL_NAV_BTN_W - 2.0) as f32))
                    .h(px((CAL_NAV_BTN_H - 2.0) as f32))
                    .rounded(px(8.))
                    .bg(bg),
            )
            .child(
                gpui_kit::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let ox = f64::from(bounds.origin.x);
                        let oy = f64::from(bounds.origin.y);
                        // 折线中心线：外侧竖边 x19.6 / 15.4，尖端 x14.4 / 20.6。
                        let (outer, tip) = if next { (15.4, 20.6) } else { (19.6, 14.4) };
                        let mut path = PathBuilder::stroke(px(1.5));
                        path.move_to(point(px((ox + outer) as f32), px((oy + 13.3) as f32)));
                        path.line_to(point(px((ox + tip) as f32), px((oy + 19.75) as f32)));
                        path.line_to(point(px((ox + outer) as f32), px((oy + 26.2) as f32)));
                        if let Ok(path) = path.build() {
                            window.paint_path(path, glyph);
                        }
                    },
                )
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w_full()
                .h_full(),
            );
        btn = if next {
            btn.right(px(CAL_NAV_MARGIN as f32))
        } else {
            btn.left(px(CAL_NAV_MARGIN as f32))
        };
        btn.into_any_element()
    };

    let toggle_months = {
        let h = g.handle.clone();
        move |_: &gpui_kit::ClickEvent,
              _: &mut gpui_kit::Window,
              cx: &mut gpui_kit::App| {
            let _ = h.update(cx, |g, cx| {
                if g.cal_year_editing {
                    g.cal_commit_year();
                }
                g.cal_popup = if g.cal_popup == CalPopup::Months {
                    CalPopup::None
                } else {
                    CalPopup::Months
                };
                cx.notify();
            });
        }
    };
    let open_year_edit = {
        let h = g.handle.clone();
        let focus = g.cal_year_focus.clone();
        move |_: &gpui_kit::ClickEvent,
              window: &mut gpui_kit::Window,
              cx: &mut gpui_kit::App| {
            let _ = h.update(cx, |g, cx| {
                g.cal_popup = CalPopup::None;
                g.cal_year_editing = true;
                g.cal_year_buffer = g.cal_year.to_string();
                g.cal_year_selected = true;
                focus.focus(window, cx);
                cx.notify();
            });
        }
    };

    let month_pressed = g.cal_press_btn == Some("month");
    let month_hovered = g.cal_hover_btn == Some("month");
    let month_bg = if month_pressed {
        press_bg
    } else if month_hovered {
        hover_bg
    } else {
        gpui_kit::transparent_black()
    };
    let month_fg = if month_pressed { accent } else { ink };
    let month_btn = div()
        .id("cal-month-btn")
        .absolute()
        .left(px(group_left as f32))
        .top(px(CAL_NAV_MARGIN as f32))
        .w(px(month_w as f32))
        .h(px(CAL_NAV_BTN_H as f32))
        .cursor_pointer()
        .on_hover(cal_nav_hover(g.handle.clone(), "month"))
        .on_mouse_down(
            gpui_kit::MouseButton::Left,
            cal_nav_press_down(g.handle.clone(), "month"),
        )
        .on_mouse_up(
            gpui_kit::MouseButton::Left,
            cal_nav_press_up(g.handle.clone(), "month"),
        )
        .on_mouse_up_out(
            gpui_kit::MouseButton::Left,
            cal_nav_press_up(g.handle.clone(), "month"),
        )
        .on_click(toggle_months)
        .child(
            div()
                .absolute()
                .left(px(1.))
                .top(px(1.))
                .w(px((month_w - 2.0) as f32))
                .h(px((CAL_NAV_BTN_H - 2.0) as f32))
                .rounded(px(8.))
                .bg(month_bg),
        )
        .child(cal_nav_text(month_label, month_adv, month_fg, 0.0));

    let year_pressed = g.cal_press_btn == Some("year");
    let year_hovered = g.cal_hover_btn == Some("year");
    let year_bg = if year_pressed {
        press_bg
    } else if year_hovered {
        hover_bg
    } else {
        gpui_kit::transparent_black()
    };
    let year_fg = if year_pressed { accent } else { ink };

    // 年按钮：点击后原位换成 QSpinBox（`_q_yearClicked`），编辑框比按钮宽 46。
    let year_slot: gpui_kit::AnyElement = if g.cal_year_editing {
        let buffer = g.cal_year_buffer.clone();
        let selection_w = CAL_EDIT_DIGIT_ADV * buffer.len() as f64;
        let text_fg = if g.cal_year_selected { selected_text } else { ink };
        let mut editor = div()
            .id("cal-year-edit")
            .absolute()
            .left(px((group_left + month_w) as f32))
            .top(px(CAL_NAV_MARGIN as f32))
            .w(px(CAL_YEAR_EDIT_W as f32))
            .h(px(CAL_NAV_BTN_H as f32))
            .rounded_tl(px(8.))
            .rounded_bl(px(8.))
            // QSpinBox 右列无描边，右角被圆角裁掉 3..4px（探针 F8F8F8 角）。
            .rounded_tr(px(5.))
            .rounded_br(px(5.))
            .bg(p.button().to_hsla())
            .track_focus(&g.cal_year_focus)
            .on_key_down({
                let h = g.handle.clone();
                move |ev: &gpui_kit::KeyDownEvent,
                      _window: &mut gpui_kit::Window,
                      cx: &mut gpui_kit::App| {
                    let key = ev.keystroke.key.as_str().to_string();
                    let ch = ev.keystroke.key_char.clone().unwrap_or_default();
                    let _ = h.update(cx, |g, cx| {
                        match key.as_str() {
                            "escape" => g.cal_cancel_year(),
                            "enter" => g.cal_commit_year(),
                            "backspace" => {
                                if g.cal_year_selected {
                                    g.cal_year_buffer.clear();
                                    g.cal_year_selected = false;
                                } else {
                                    g.cal_year_buffer.pop();
                                }
                            }
                            _ => {
                                if !ch.is_empty() && ch.chars().all(|c| c.is_ascii_digit()) {
                                    if g.cal_year_selected {
                                        g.cal_year_buffer.clear();
                                        g.cal_year_selected = false;
                                    }
                                    if g.cal_year_buffer.len() < 4 {
                                        g.cal_year_buffer.push_str(&ch);
                                    }
                                }
                            }
                        }
                        cx.notify();
                    });
                }
            })
            // 左侧行编辑区：2px 焦点环（adjustColor(Highlight, −10L)），只圆左侧。
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .w(px(CAL_YEAR_FIELD_W as f32))
                    .h_full()
                    .rounded_tl(px(8.))
                    .rounded_bl(px(8.))
                    .border(px(2.))
                    .border_color(cal_year_ring_color(p)),
            )
            // 行编辑/按钮列之间的 1px 分隔线（y=20、x81..107，探针 #DADADA）。
            .child(
                div()
                    .absolute()
                    .left(px(CAL_YEAR_FIELD_W as f32))
                    .top(px(20.))
                    .w(px(27.))
                    .h(px(1.))
                    .bg(p.frame_border().to_hsla()),
            )
            // 按钮列的两个 45° 折线（笔宽 1.5；盒内 y6..11 / y27..32）。
            .child(
                gpui_kit::canvas(
                    |_, _, _| (),
                    {
                        let fg = ink;
                        move |bounds, _, window, _| {
                            let ox = f64::from(bounds.origin.x);
                            let oy = f64::from(bounds.origin.y);
                            for up in [true, false] {
                                let (y0, y1) = if up { (11.3, 6.5) } else { (26.7, 31.5) };
                                let mut path = PathBuilder::stroke(px(1.5));
                                path.move_to(point(
                                    px((ox + 8.2) as f32),
                                    px((oy + y0) as f32),
                                ));
                                path.line_to(point(
                                    px((ox + 13.0) as f32),
                                    px((oy + y1) as f32),
                                ));
                                path.line_to(point(
                                    px((ox + 17.8) as f32),
                                    px((oy + y0) as f32),
                                ));
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, fg);
                                }
                            }
                        }
                    },
                )
                .absolute()
                .left(px(CAL_YEAR_FIELD_W as f32))
                .top(px(0.))
                .w(px(27.))
                .h_full(),
            )
            // QSpinBox 右列点击区：上半 +1 / 下半 −1（y=20 是分隔线）。
            .child(cal_year_step_hit(&g.handle, 81., 0., 27., 20., 1))
            .child(cal_year_step_hit(&g.handle, 81., 21., 27., 19., -1));
        // 选中块（QLineEdit selection）：文本原点 (13,8)、每数字 9px、高 24。
        if g.cal_year_selected {
            editor = editor.child(
                div()
                    .absolute()
                    .left(px(13.))
                    .top(px(8.))
                    .w(px((selection_w.max(1.0)) as f32))
                    .h(px(CAL_YEAR_EDIT_LINE as f32))
                    .bg(accent),
            );
        }
        editor = editor.child(
            div()
                .absolute()
                .left(px(13.))
                .top(px(8.))
                .w(px(68.))
                .h(px(CAL_YEAR_EDIT_LINE as f32))
                .text_size(px(CAL_YEAR_EDIT_PX as f32))
                .line_height(px(CAL_YEAR_EDIT_LINE as f32))
                .text_color(text_fg)
                .child(buffer),
        );
        // 光标（未全选时）：1px 竖线在文本右缘。
        if !g.cal_year_selected {
            editor = editor.child(
                div()
                    .absolute()
                    .left(px((13.0 + selection_w) as f32))
                    .top(px(8.))
                    .w(px(1.))
                    .h(px(CAL_YEAR_EDIT_LINE as f32))
                    .bg(ink),
            );
        }
        editor.into_any_element()
    } else {
        div()
            .id("cal-year-btn")
            .absolute()
            .left(px((group_left + month_w) as f32))
            .top(px(CAL_NAV_MARGIN as f32))
            .w(px(year_w as f32))
            .h(px(CAL_NAV_BTN_H as f32))
            .cursor_pointer()
            .on_hover(cal_nav_hover(g.handle.clone(), "year"))
            .on_mouse_down(
                gpui_kit::MouseButton::Left,
                cal_nav_press_down(g.handle.clone(), "year"),
            )
            .on_mouse_up(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), "year"),
            )
            .on_mouse_up_out(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), "year"),
            )
            .on_click(open_year_edit)
            .child(
                div()
                    .absolute()
                    .left(px(1.))
                    .top(px(1.))
                    .w(px((year_w - 2.0) as f32))
                    .h(px((CAL_NAV_BTN_H - 2.0) as f32))
                    .rounded(px(8.))
                    .bg(year_bg),
            )
            .child(cal_nav_text(&year_label, year_adv, year_fg, 2.0))
            .into_any_element()
    };

    // 周标题行：周一…周五 Text、周六/周日 accent；底部 2px 分隔线（左右内缩 9）。
    let sep_color = if p.color_type == ColorType::Dark {
        gpui_kit::rgba(0xFFFFFF0Cu32)
    } else {
        gpui_kit::rgba(0x0000000Cu32)
    };

    // 日期格：6×7，56×40（末行 39）；选中/今日 = 行高−2 的实心圆（cell+(9,1)）。
    let grid = calendar_month_grid(g.cal_year, g.cal_month);
    let selected = g.cal_selected;
    let rows = grid.iter().enumerate().map(|(ri, row)| {
        let row_h = if ri == 5 { CAL_LAST_ROW_H } else { CAL_ROW_H };
        let cells: Vec<gpui_kit::AnyElement> = (*row)
            .iter()
            .map(|date| {
                let date = *date;
                let kind = cal_day_kind(date, (g.cal_year, g.cal_month), selected);
                let fg = cal_kind_color(kind, p);
                let is_selected = kind == CalDayKind::Selected;
                let h = g.handle.clone();
                let cell = div()
                    .id(SharedString::from(format!(
                        "cal-day-{}-{}-{}",
                        date.year, date.month, date.day
                    )))
                    .w(px(CAL_COL_W as f32))
                    .h_full()
                    .relative()
                    .cursor_pointer()
                    .on_click(move |_: &gpui_kit::ClickEvent,
                                    _: &mut gpui_kit::Window,
                                    cx: &mut gpui_kit::App| {
                        let _ = h.update(cx, |g, cx| {
                            if g.cal_year_editing {
                                g.cal_commit_year();
                            }
                            g.cal_selected = date;
                            g.cal_popup = CalPopup::None;
                            cx.notify();
                        });
                    });
                let cell = if is_selected {
                    let d = row_h - 2.0;
                    cell.child(
                        div()
                            .absolute()
                            .left(px(9.))
                            .top(px(1.))
                            .w(px(d as f32))
                            .h(px(d as f32))
                            .rounded_full()
                            .bg(accent),
                    )
                } else {
                    cell
                };
                cell.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px((((row_h - 24.) / 2.).floor()) as f32))
                        .w(px(CAL_COL_W as f32))
                        .h(px(24.))
                        .flex()
                        .justify_center()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .text_color(fg)
                        .child(date.day.to_string()),
                )
                .into_any_element()
            })
            .collect();
        div()
            .h(px(row_h as f32))
            .w_full()
            .flex()
            .flex_row()
            .children(cells)
            .into_any_element()
    });

    // 日历左上角窗口坐标（月弹层做锚点；滚动时 prepaint 自动更新）。
    div()
        .id("calendar")
        .relative()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(px(CAL_W as f32))
        .h(px(CAL_H as f32))
        .child(
            div()
                .relative()
                .w_full()
                .h(px(CAL_NAV_H as f32))
                .child(nav_btn("cal-prev", false, -1))
                .child(nav_btn("cal-next", true, 1))
                .child(month_btn)
                .child(year_slot),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(CAL_HEADER_H as f32))
                .flex()
                .flex_row()
                .children((0..7).map(|col| {
                    let fg = if col >= 5 { accent } else { ink };
                    div()
                        .w(px(CAL_COL_W as f32))
                        .h_full()
                        .relative()
                        .child(
                            div()
                                .absolute()
                                .left(px(0.))
                                .top(px(8.))
                                .w(px(CAL_COL_W as f32))
                                .h(px(24.))
                                .flex()
                                .justify_center()
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .text_color(fg)
                                .child(CAL_WEEKDAY_NAMES[col]),
                        )
                }))
                .child(
                    div()
                        .absolute()
                        .left(px(9.))
                        .top(px((CAL_HEADER_H - 2.0) as f32))
                        .w(px(373.))
                        .h(px(2.))
                        .bg(sep_color),
                ),
        )
        .child(div().flex().flex_col().children(rows))
        .child({
            let h = g.handle.clone();
            gpui_kit::canvas(
                move |bounds, _window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let _ = h.update(cx, |g, _| g.cal_origin = origin);
                },
                |_, _, _, _| (),
            )
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full()
        })
        .into_any_element()
}

/// Widget 页：DCalendarWidget + `DCalendarWidget.png` 550×406（T56）。
///
/// 对照 Qt collections 的 Widget 页（golden/13-Widget.png）：
/// - 该页 Qt 侧有 3 个示例（DCalendarWidget 816 高 / DTableWidget 352 /
///   DMPRISControl 200），golden 首屏只露出第 1 个；范围只做
///   DCalendarWidget + 静态图，另两个记为已知简化。
/// - 布局：日历（水平居中）+ 50 + 550×406 图（`setFixedSize` +
///   `ScaledContents`），与 widgetexample.cpp 一致；gallery 内容区放不下
///   Qt 的 292 宽描述栏，沿用统一的「标题 + 说明」页头。
/// - 初始日期固定 2026-11-29（与 golden 同日），不读系统时钟。
fn build_widget_page(g: &Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, img, px, IntoElement, MouseButton, ObjectFit, Styled};

    const IMG_W: f64 = 550.0;
    const IMG_H: f64 = 406.0;

    let panel = div()
        .flex()
        .flex_col()
        .items_center()
        .flex_shrink_0()
        .rounded(px(8.))
        .border_1()
        .border_color(p.frame_border().to_hsla())
        .bg(p.base().to_hsla())
        .p(px(10.))
        .child(calendar_widget(g, p))
        .child(div().h(px(50.)).flex_shrink_0())
        .child(
            img(dcalendarwidget_picture())
                .flex_shrink_0()
                .w(px(IMG_W as f32))
                .h(px(IMG_H as f32))
                .object_fit(ObjectFit::Fill),
        );

    let content = div()
        .w_full()
        .flex()
        .flex_col()
        .p(px(16.))
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("DCalendarWidget"),
        )
        .child(
            div()
                .mt(px(4.))
                .max_w(px(760.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(p.text_tips().to_hsla())
                .child("所涉及到日期操作的地方。"),
        )
        .child(
            div()
                .mt(px(2.))
                .max_w(px(760.))
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "交互：◀/▶ 换月（选中日期同步、31 日裁到月末）；点月名弹出月份菜单；\
                     点年号原位换成年份输入框（选中全部，↑/↓ 或输入数字，Enter 确认、Esc 取消）；\
                     点日期选中（今日 2026-11-29 为实心圆点）。QCalendarWidget 默认周一开头、\
                     周末 accent 蓝、非本月 Disabled Text。",
                ),
        )
        .child(
            div()
                .mt(px(10.))
                .w_full()
                .flex()
                .justify_center()
                .child(panel),
        );

    // 内容区根：滚动内容 + 根几何（弹层坐标换算）+ 月弹层的点击外部关闭层。
    let mut root = div().flex_1().min_w(px(0.)).h_full().relative();
    root = root.child(
        gpui_kit::canvas(
            {
                let h = g.handle.clone();
                move |bounds, _window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let size = (f64::from(bounds.size.width), f64::from(bounds.size.height));
                    let _ = h.update(cx, |g, _| {
                        g.cal_root_origin = origin;
                        g.cal_root_size = size;
                    });
                }
            },
            |_, _, _, _| (),
        )
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w_full()
        .h_full(),
    );
    root = root.child(
        div()
            .id("widget-page")
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full()
            .overflow_y_scroll()
            .child(content),
    );

    if g.cal_popup == CalPopup::Months {
        // Qt 弹出菜单持有鼠标抓取：点击任何非菜单区域只关闭菜单、不触发下层面板。
        root = root.child(
            div()
                .id("cal-menu-dismiss")
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w_full()
                .h_full()
                .on_mouse_down(MouseButton::Left, {
                    let h = g.handle.clone();
                    move |_: &gpui_kit::MouseDownEvent,
                          _: &mut gpui_kit::Window,
                          cx: &mut gpui_kit::App| {
                        let _ = h.update(cx, |g, cx| {
                            if g.cal_year_editing {
                                g.cal_commit_year();
                            }
                            g.cal_popup = CalPopup::None;
                            cx.notify();
                        });
                    }
                }),
        );
    }

    if g.cal_popup == CalPopup::Months {
        // QToolButton InstantPopup 的锚点 = 按钮 bottomLeft + (0,1)
        // （Qt6 qtoolbutton.cpp positionMenu → 菜单顶 = 月按钮底边，rel 日历 y=49）。
        let (group_left, _, _) = cal_nav_group(g.cal_year, g.cal_month);
        let popup_w = 162.0;
        let popup_h = 400.0;
        let (root_w, root_h) = g.cal_root_size;
        let mut x = g.cal_origin.0 - g.cal_root_origin.0 + group_left;
        let mut y = g.cal_origin.1 - g.cal_root_origin.1 + CAL_NAV_MARGIN + CAL_NAV_BTN_H;
        if root_w > 0.0 {
            x = x.min((root_w - popup_w - 8.0).max(8.0));
        }
        if root_h > 0.0 {
            y = y.min((root_h - popup_h - 8.0).max(8.0));
        }
        x = x.max(8.0);
        y = y.max(8.0);

        let popup: gpui_kit::AnyElement = TitlebarMenu::new("cal-month-popup")
            .items(CAL_MONTH_NAMES.iter().map(|name| TitlebarMenuItem::new(*name)))
            .on_item({
                let h = g.handle.clone();
                move |index: usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                    let _ = h.update(cx, |g, cx| {
                        g.cal_set_month(index as u32 + 1);
                        cx.notify();
                    });
                }
            })
            .into_any_element();
        root = root.child(
            div()
                .absolute()
                .left(px(x as f32))
                .top(px(y as f32))
                .child(popup),
        );
    }

    root.into_any_element()
}

// ---------------------------------------------------------------------------
// LCDNumber 页（T33）：QLCDNumber
// ---------------------------------------------------------------------------

/// collections 的 DLCDNumber 示例图片（1136×888 @2x，显示 568×444；
/// `setScaledContents` → `ObjectFit::Fill`）。内容是「日期和时间」设置页。
fn dlcdnumber_picture() -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGE: OnceLock<Arc<gpui_kit::RenderImage>> = OnceLock::new();
    IMAGE
        .get_or_init(|| {
            // 568×444 显示（T33），1136×888 @2x 源图预缩放（T35，精确 2:1）
            load_scaled_picture(
                include_bytes!("../assets/dlcdnumber.png"),
                568.0,
                444.0,
                "collections DLCDNumber 图片",
            )
        })
        .clone()
}

/// QLCDNumber 的绘制几何（`QLCDNumberPrivate::drawString`，整数除法照抄 Qt；
/// 82×64 / 2 位 → segLen 26、段厚 5、步进 31、偏移 (12,6)）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LcdMetrics {
    /// 单段跨度（段表里 `LINETO(segLen - 1, …)` 的基准）。
    seg_len: i32,
    /// 段厚 = segLen/5。
    width: i32,
    /// 数字步进 = segLen*(5+digitSpace)/5。
    advance: i32,
    x_offset: i32,
    y_offset: i32,
}

fn lcd_metrics(w: i32, h: i32, ndigits: usize, small_point: bool) -> LcdMetrics {
    let digit_space = if small_point { 2 } else { 1 };
    let nd = ndigits as i32;
    let x_seg_len = w * 5 / (nd * (5 + digit_space) + digit_space);
    let y_seg_len = h * 5 / 12;
    let seg_len = x_seg_len.min(y_seg_len);
    let advance = seg_len * (5 + digit_space) / 5;
    LcdMetrics {
        seg_len,
        width: seg_len / 5,
        advance,
        x_offset: (w - nd * advance + seg_len / 5) / 2,
        y_offset: (h - seg_len * 2) / 2,
    }
}

/// `getSegments`（qlcdnumber.cpp）：段 0=上横、1=左上竖、2=右上竖、3=中横、
/// 4=左下竖、5=右下竖、6=下横。未列出的字符（含空格）没有段。
fn lcd_segments(ch: char) -> [bool; 7] {
    let segs: &[usize] = match ch {
        '0' | 'O' => &[0, 1, 2, 4, 5, 6],
        '1' => &[2, 5],
        '2' => &[0, 2, 3, 4, 6],
        '3' => &[0, 2, 3, 5, 6],
        '4' => &[1, 2, 3, 5],
        '5' | 'S' | 's' => &[0, 1, 3, 5, 6],
        '6' => &[0, 1, 3, 4, 5, 6],
        '7' => &[0, 2, 5],
        '8' => &[0, 1, 2, 3, 4, 5, 6],
        '9' | 'g' => &[0, 1, 2, 3, 5, 6],
        '-' => &[3],
        'A' | 'a' => &[0, 1, 2, 3, 4, 5],
        'B' | 'b' => &[1, 3, 4, 5, 6],
        'C' | 'c' => &[0, 1, 4, 6],
        'D' | 'd' => &[2, 3, 4, 5, 6],
        'E' | 'e' => &[0, 1, 3, 4, 6],
        'F' | 'f' => &[0, 1, 3, 4],
        'H' => &[1, 2, 3, 4, 5],
        'h' => &[1, 3, 4, 5],
        'L' | 'l' => &[1, 4, 6],
        'o' => &[3, 4, 5, 6],
        'P' | 'p' => &[0, 1, 2, 3, 4],
        'r' | 'R' => &[3, 4],
        'u' => &[4, 5, 6],
        'U' => &[1, 2, 4, 5, 6],
        'Y' => &[1, 2, 3, 5, 6],
        _ => &[],
    };
    let mut on = [false; 7];
    for &s in segs {
        on[s] = true;
    }
    on
}

/// 段填充多边形（`drawSegment` 的 fill 分支；坐标相对数字原点，整数运算照抄）。
/// 段 3（中横）在段厚为奇数时 Qt 有专门的 `width & 1` 修正。
fn lcd_segment_polygon(seg: usize, seg_len: i32, width: i32) -> Vec<(f64, f64)> {
    let l = seg_len;
    let w = width;
    let p = |x: i32, y: i32| (x as f64, y as f64);
    match seg {
        0 => vec![p(0, 0), p(l - 1, 0), p(l - w - 1, w), p(w, w)],
        1 => vec![
            p(0, 1),
            p(w, 1 + w),
            p(w, 1 + l - w / 2 - 2),
            p(0, 1 + l - 2),
        ],
        2 => vec![
            p(l - 1, 1),
            p(l - 1, 1 + l - 2),
            p(l - 1 - w, 1 + l - w / 2 - 2),
            p(l - 1 - w, 1 + w),
        ],
        3 => {
            let mut v = vec![p(0, l), p(w, l - w / 2), p(l - w - 1, l - w / 2), p(l - 1, l)];
            if w & 1 == 1 {
                v.push(p(l - w - 3, l + w / 2 + 1));
                v.push(p(w + 2, l + w / 2 + 1));
            } else {
                v.push(p(l - w - 1, l + w / 2));
                v.push(p(w, l + w / 2));
            }
            v
        }
        4 => vec![
            p(0, l + 1),
            p(w, l + 1 + w / 2),
            p(w, l + 1 + l - w - 2),
            p(0, l + 1 + l - 2),
        ],
        5 => vec![
            p(l - 1, l + 1),
            p(l - 1, l + 1 + l - 2),
            p(l - 1 - w, l + 1 + l - w - 2),
            p(l - 1 - w, l + 1 + w / 2),
        ],
        6 => vec![
            p(0, l * 2),
            p(w, l * 2 - w),
            p(l - w - 1, l * 2 - w),
            p(l - 1, l * 2),
        ],
        _ => Vec::new(),
    }
}

/// 段的 1px 浮雕描边（`drawSegment` 的 shadow 分支）：`(是否浅色, 折线)`。
/// 浅色 = QPalette::Light（light 表 `#E6E6E6`）、深色 = QPalette::Dark
/// （`#E3E3E3`）；Filled 样式（默认）两者都画，golden 实测字内是
/// 前景填充 + 这两条近白色描边，而不是「空心段」。
fn lcd_segment_bevel(seg: usize, seg_len: i32, width: i32) -> Vec<(bool, Vec<(f64, f64)>)> {
    let l = seg_len;
    let w = width;
    let p = |x: i32, y: i32| (x as f64, y as f64);
    match seg {
        0 => vec![
            (true, vec![p(0, 0), p(l - 1, 0)]),
            (
                false,
                vec![p(l - 1, 0), p(l - w - 1, w), p(w, w), p(0, 0)],
            ),
        ],
        1 => vec![
            (true, vec![p(0, 1), p(w, 1 + w)]),
            (
                false,
                vec![p(w, 1 + w), p(w, 1 + l - w / 2 - 2), p(0, 1 + l - 2)],
            ),
            (true, vec![p(0, 1 + l - 2), p(0, 1)]),
        ],
        2 => vec![
            (
                false,
                vec![p(l - 1, 1), p(l - 1, 1 + l - 2), p(l - 1 - w, 1 + l - w / 2 - 2)],
            ),
            (
                true,
                vec![p(l - 1 - w, 1 + l - w / 2 - 2), p(l - 1 - w, 1 + w), p(l - 1, 1)],
            ),
        ],
        3 => {
            let mut v = vec![
                (
                    true,
                    vec![p(0, l), p(w, l - w / 2), p(l - w - 1, l - w / 2), p(l - 1, l)],
                ),
            ];
            if w & 1 == 1 {
                v.push((
                    false,
                    vec![p(l - 1, l), p(l - w - 3, l + w / 2 + 1), p(w + 2, l + w / 2 + 1), p(0, l)],
                ));
            } else {
                v.push((
                    false,
                    vec![p(l - 1, l), p(l - w - 1, l + w / 2), p(w, l + w / 2), p(0, l)],
                ));
            }
            v
        }
        4 => vec![
            (true, vec![p(0, l + 1), p(w, l + 1 + w / 2)]),
            (
                false,
                vec![p(w, l + 1 + w / 2), p(w, l + 1 + l - w - 2), p(0, l + 1 + l - 2)],
            ),
            (true, vec![p(0, l + 1 + l - 2), p(0, l + 1)]),
        ],
        5 => vec![
            (
                false,
                vec![p(l - 1, l + 1), p(l - 1, l + 1 + l - 2), p(l - 1 - w, l + 1 + l - w - 2)],
            ),
            (
                true,
                vec![p(l - 1 - w, l + 1 + l - w - 2), p(l - 1 - w, l + 1 + w / 2), p(l - 1, l + 1)],
            ),
        ],
        6 => vec![
            (
                true,
                vec![p(0, l * 2), p(w, l * 2 - w), p(l - w - 1, l * 2 - w), p(l - 1, l * 2)],
            ),
            (false, vec![p(l - 1, l * 2), p(0, l * 2)]),
        ],
        _ => Vec::new(),
    }
}

/// QLCDNumber 等价控件（Filled 段样式，无边框）。
///
/// T60：改为 **CPU 光栅 + 位图**——QPainter 的 cosmetic 1px 笔在 45° 斜边上按
/// `QCosmeticStroker::drawLineAA` 分摊 0.5/0.5 覆盖率，gpui 的 Slug 路径按几何
/// 面积会给出 0.35/0.7/0.35 的三像素带（33 个 >40 差值）。位图路径见
/// [`lcd_raster`]：填充 = 每像素多边形裁剪面积，浮雕 = 逐边 DDA 移植。
fn lcd_number(
    display: &str,
    width: f64,
    height: f64,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    let ndigits = display.chars().count();
    let m = lcd_metrics(width as i32, height as i32, ndigits, false);
    // 「填充多边形 + 浮雕折线」（数字局部坐标，未加 +0.5；光栅器负责半像素）。
    let mut shapes: Vec<lcd_raster::Shape> = Vec::new();
    for (i, ch) in display.chars().enumerate() {
        let dx = (m.x_offset + m.advance * i as i32) as f64;
        let dy = m.y_offset as f64;
        let shift = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> {
            pts.iter().map(|&(x, y)| (x + dx, y + dy)).collect()
        };
        for (seg, on) in lcd_segments(ch).iter().enumerate() {
            if !on {
                continue;
            }
            let poly = shift(&lcd_segment_polygon(seg, m.seg_len, m.width));
            let bevels = lcd_segment_bevel(seg, m.seg_len, m.width)
                .into_iter()
                .map(|(light, pts)| (light, shift(&pts)))
                .collect();
            shapes.push((poly, bevels));
        }
    }
    lcd_raster_element(&shapes, display, width as i32, height as i32, p)
}

/// 位图渲染 + 缓存。`Gallery::render` 每帧重建页面，`img()` 的贴图若每帧新
/// `Arc` 会反复上传/驻留；按（文案、尺寸、缩放、四种颜色）哈希缓存同一张图。
fn lcd_raster_element(
    shapes: &[lcd_raster::Shape],
    display: &str,
    width: i32,
    height: i32,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{img, px, IntoElement, ObjectFit, Styled};
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    use std::sync::{Mutex, OnceLock};

    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<gpui_kit::RenderImage>>>> = OnceLock::new();

    let scale = ui_scale();
    let bg = p.base();
    let fg = p.window_text();
    let light = p.q(theme::ColorGroup::Normal, theme::Role::Light);
    let dark = p.q(theme::ColorGroup::Normal, theme::Role::Dark);
    let style = lcd_raster::LcdStyle {
        bg: [bg.r * 255.0, bg.g * 255.0, bg.b * 255.0],
        fg: [fg.r * 255.0, fg.g * 255.0, fg.b * 255.0],
        fg_alpha: fg.a,
        light: [light.r * 255.0, light.g * 255.0, light.b * 255.0],
        dark: [dark.r * 255.0, dark.g * 255.0, dark.b * 255.0],
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    display.hash(&mut hasher);
    width.hash(&mut hasher);
    height.hash(&mut hasher);
    scale.to_bits().hash(&mut hasher);
    for c in [bg, fg, light, dark] {
        for v in [c.r, c.g, c.b, c.a] {
            v.to_bits().hash(&mut hasher);
        }
    }
    let key = hasher.finish();

    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let picture = {
        let mut map = cache.lock().unwrap();
        map.entry(key)
            .or_insert_with(|| {
                let raster = lcd_raster::render(shapes, width, height, scale, &style);
                let rgba = image::RgbaImage::from_raw(raster.width, raster.height, raster.rgba)
                    .expect("LCD 位图尺寸一致");
                Arc::new(gpui_kit::RenderImage::new(vec![
                    icons::render::to_gpui_frame(image::Frame::new(rgba)),
                ]))
            })
            .clone()
    };

    img(picture)
        .w(px(width as f32))
        .h(px(height as f32))
        .object_fit(ObjectFit::Fill)
        .into_any_element()
}

/// LCDNumber 页：QLCDNumber（82×64、Dec、2 位、显示「08」、NoFrame）+
/// `DLCDNumber.png` 568×444（T33）。
///
/// 对照 Qt collections 的 LCDNumber 页（golden/14-LCDNumber.png）：
/// - `lcdnumberexample.cpp`：VBox = LCDNumber + spacing 30 + 568×444 图 +
///   底部 20；两项都水平居中（golden 实测 LCD 中心 1284、图中心 1284）。
/// - Qt 的 DFrame 固定高 630，QVBoxLayout 把多出的 72px 分给两个单元格，
///   golden 里 LCD→图间距实测 53（不是 30）；gallery 按示例代码的 spacing
///   30 排布，页面级垂直偏移与 Qt 的 frame 余量不同（已记 known-issues）。
/// - 82×64 / 2 位的整数几何：segLen 26、段厚 5、步进 31、偏移 (12,6)，
///   与 golden 的八字段位置逐像素对齐（1255/1287 起，宽 26，高 53）。
fn build_lcdnumber_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, img, px, IntoElement, ObjectFit, Styled};

    const LCD_W: f64 = 82.0;
    const LCD_H: f64 = 64.0;
    const IMG_W: f64 = 568.0;
    const IMG_H: f64 = 444.0;

    let panel = div()
        .flex()
        .flex_col()
        .items_center()
        .flex_shrink_0()
        .rounded(px(8.))
        .border_1()
        .border_color(p.frame_border().to_hsla())
        .bg(p.base().to_hsla())
        .p(px(10.))
        .child(lcd_number("08", LCD_W, LCD_H, p))
        .child(div().h(px(30.)).flex_shrink_0())
        .child(
            img(dlcdnumber_picture())
                .flex_shrink_0()
                .w(px(IMG_W as f32))
                .h(px(IMG_H as f32))
                .object_fit(ObjectFit::Fill),
        );

    div()
        .id("lcdnumber-page")
        .h(px(725.))
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .p(px(16.))
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("DLCDNumber"),
        )
        .child(
            div()
                .mt(px(4.))
                .max_w(px(760.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(p.text_tips().to_hsla())
                .child("需要用到电子数字的地方。"),
        )
        .child(
            div()
                .mt(px(2.))
                .max_w(px(760.))
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "QLCDNumber（Dec 模式、2 位、显示 08、无边框）：Filled 段样式 = \
                     前景填充 + QPalette Light/Dark 1px 浮雕；本示例不接收输入。",
                ),
        )
        .child(
            div()
                .mt(px(10.))
                .w_full()
                .flex()
                .justify_center()
                .child(panel),
        )
        .into_any_element()
}

fn build_placeholder_page(sel: usize, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::Styled;
    gpui_kit::div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(16.))
        .child(
            gpui_kit::div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child(format!("{}（占位页）", PAGES[sel])),
        )
        .child(
            gpui_kit::div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("该页真实控件由 widgets crate 逐族接入（T10+）；当前为路由占位。"),
        )
        .into_any_element()
}

/// 从系统图标目录取样：DCI 取前若干个，XDG SVG 取前若干个。
fn system_icon_samples() -> (Vec<String>, Vec<String>) {
    let dci: Vec<String> = std::fs::read_dir("/usr/share/dsg/icons/bloom")
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let n = e.file_name().into_string().ok()?;
                    n.strip_suffix(".dci").map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();
    let mut dci = dci;
    dci.sort();
    let mut dci: Vec<String> = dci
        .into_iter()
        .filter(|n| n.len() < 40)
        .take(12)
        .collect();
    if dci.is_empty() {
        dci.push("App".into());
    }
    // SVG 名单**固定**（按 T58 复核：14 个 bloom 动作图标全部可解析）。
    // 旧实现用 read_dir 扫描填充，目录顺序不同会让回归截图漂移。
    let svg_names: Vec<String> = [
        "search",
        "media-eject-symbolic",
        "view-list-icons",
        "view-refresh",
        "media-playback-start",
        "media-seek-backward",
        "go-down",
        "folder-new",
        "go-next",
        "help-contents",
        "window-close",
        "document-save",
        "go-up",
        "media-playback-pause",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    (dci, svg_names)
}

/// 图标矩阵页：DCI / XDG SVG / DCI palette 着色三组陈列。
fn build_icons_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::Styled;
    let (dci_names, svg_names) = system_icon_samples();

    let cell = |name: String, icon: gpui_kit::AnyElement, p: &theme::Palette| {
        gpui_kit::div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .w(px(96.))
            .p(px(8.))
            .rounded(px(6.))
            .hover(|s| s.bg(p.item_background().to_hsla()))
            .child(icon)
            .child(
                gpui_kit::div()
                    .text_size(px(9.))
                    .text_color(p.text_tips().to_hsla())
                    .max_w(px(88.))
                    .truncate()
                    .child(name),
            )
    };

    let dci_row = dci_names
        .into_iter()
        .map(|n| {
            let icon = DtkIcon::from_theme(n.clone())
                .size(px(32.))
                .into_any_element();
            cell(n, icon, p)
        })
        .collect::<Vec<_>>();

    let svg_row = svg_names
        .into_iter()
        .map(|n| {
            let icon = DtkIcon::from_theme(n.clone())
                .size(px(24.))
                .into_any_element();
            cell(n, icon, p)
        })
        .collect::<Vec<_>>();

    // 符号 DCI：真实 palette 绑定（role 0 = Foreground），由 DtkIcon 按
    // DDciIconEngine::dciPalettle 自动绑 windowText——亮态深字 / 暗态白字。
    let symbolic_names: Vec<String> = [
        "network-wireless-6-high-symbolic",
        "network-vpn-active-symbolic",
        "network-error-symbolic",
        "network-offline-symbolic",
        "keyboard-symbolic",
        "network-hotspot",
        "network-mobile-4g-on",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let symbolic_row = symbolic_names
        .into_iter()
        .map(|n| {
            let icon = DtkIcon::from_theme(n.clone())
                .size(px(24.))
                .into_any_element();
            cell(n, icon, p)
        })
        .collect::<Vec<_>>();

    // palette 着色演示：系统 bloom 图标的图层均无 palette 绑定（实测 0/1756），
    // 着色填充是 DTK 内置图标的机制——这里克隆真实图层并强制绑定 4 个角色
    // 走 paint_layer 管线展示角色→颜色映射（Foreground/Background/
    // HighlightForeground/Highlight）。
    fn first_dci_name() -> String {
        // 优先取真实 role-0 绑定的符号图标（root 级 dsg 图标），退回 bloom 首项。
        for cand in [
            "network-wireless-6-high-symbolic",
            "network-vpn-active-symbolic",
            "keyboard-symbolic",
        ] {
            if std::path::Path::new(&format!("/usr/share/dsg/icons/{cand}.dci")).is_file() {
                return cand.to_string();
            }
        }
        let mut names: Vec<String> = std::fs::read_dir("/usr/share/dsg/icons/bloom")
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter_map(|e| {
                        let n = e.file_name().into_string().ok()?;
                        n.strip_suffix(".dci").map(str::to_owned)
                    })
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names.into_iter().next().unwrap_or_else(|| "App".into())
    }

    let demo_row = palette_demo_cells(p, &first_dci_name(), &|n, el, p| {
        cell(n, el, p).into_any_element()
    });

    gpui_kit::div()
        .id("icons-page")
        .h(px(725.))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(
            gpui_kit::div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("Icons"),
        )
        .child(
            gpui_kit::div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("系统图标：DCI（dsg/bloom）+ XDG SVG 兜底 + DCI palette 4 角色着色。"),
        )
        .child(section("DCI（dsg icons）", dci_row, p))
        .child(section(
            "DCI 符号图标（palette Foreground 自动绑 windowText，亮暗两态）",
            symbolic_row,
            p,
        ))
        .child(section(
            "XDG SVG（/usr/share/icons/bloom，内嵌 ColorScheme 原色）",
            svg_row,
            p,
        ))
        .child(section(
            "DCI palette 4 角色（克隆真实图层，强制绑定角色）",
            demo_row,
            p,
        ))
        .into_any_element()
}

/// 着色演示：克隆一个真实 DCI 图层，绑定 palette 角色，按 4 个角色分别填充。
fn palette_demo_cells(
    p: &theme::Palette,
    dci_name: &str,
    cell: &dyn Fn(String, gpui_kit::AnyElement, &theme::Palette) -> gpui_kit::AnyElement,
) -> Vec<gpui_kit::AnyElement> {
    use icons::layout::{IconSet, PaletteRole};
    use icons::render::{paint_layer, DciIconPalette};
    use icons::{dci::DciFile, lookup::find_dci_icon_file};

    let Some(path) = find_dci_icon_file(dci_name, "bloom") else {
        return vec![];
    };
    let Ok(dci) = DciFile::from_file(&path) else {
        return vec![];
    };
    let set = IconSet::from_dci(&dci);
    let Some(layer) = set
        .nodes
        .first()
        .and_then(|n| n.entries.first())
        .and_then(|e| e.scalable_layers.first())
        .and_then(|s| s.layers.values().next().cloned())
    else {
        return vec![];
    };

    // 4 角色各取一个高区分度主题色（仅为可视演示；真实 role-0 绑定见符号 DCI 行）。
    let variants: Vec<(&str, PaletteRole, theme::DtkColor)> = vec![
        ("Foreground", PaletteRole::Foreground, p.highlight()),
        ("Background", PaletteRole::Background, p.text_warning()),
        ("HighlightFG", PaletteRole::HighlightForeground, p.text()),
        ("Highlight", PaletteRole::Highlight, p.text_title()),
    ];
    variants
        .into_iter()
        .filter_map(|(label, role, color)| {
            let mut l = layer.clone();
            l.role = role;
            l.hue = 0;
            l.saturation = 0;
            l.lightness = 0;
            l.red = 0;
            l.green = 0;
            l.blue = 0;
            l.alpha = 0;
            // 把演示色放进**该角色对应**的槽位（否则 color_for 取不到色，
            // 蒙版保持白色，在浅色底上不可见）。
            let palette = DciIconPalette {
                foreground: (role == PaletteRole::Foreground).then_some(color),
                background: (role == PaletteRole::Background).then_some(color),
                highlight_foreground: (role == PaletteRole::HighlightForeground).then_some(color),
                highlight: (role == PaletteRole::Highlight).then_some(color),
            };
            let frames = paint_layer(&l, Some(&palette), 1.0).ok()?;
            let frame = frames.into_iter().next()?;
            let el = gpui_kit::img(Arc::new(gpui_kit::RenderImage::new(vec![
                icons::render::to_gpui_frame(image::Frame::new(frame.image)),
            ])))
            .w(px(32.))
                .h(px(32.))
                .object_fit(gpui_kit::ObjectFit::Contain)
                .into_any_element();
            Some(cell(label.to_string(), el, p))
        })
        .collect()
}

fn section<T: IntoElement>(
    title: &str,
    cells: Vec<T>,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::Styled;
    gpui_kit::div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            gpui_kit::div()
                .text_size(px(14.))
                .text_color(p.text().to_hsla())
                .child(title.to_string()),
        )
        .child(
            gpui_kit::div()
                .flex()
                .flex_wrap()
                .gap(px(4.))
                .children(cells),
        )
        .into_any_element()
}

/// Effects 页：水波进度 / 圆环进度（可点击）/ 跑马灯（T23）。
fn build_effects_page(
    g: &mut Gallery,
    window: &mut Window,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let section = |title: &str, hint: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(p.text_title().to_hsla())
                    .child(title.to_string()),
            )
            .child(
                div()
                    .max_w(px(760.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(p.text_tips().to_hsla())
                    .child(hint.to_string()),
            )
    };
    let cell = |w: gpui_kit::AnyElement, name: &str| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .child(w)
            .child(label_caption(name, p))
    };

    // ---- DCircleProgress：默认 / 可点击 / 粗线双标签 ------------------------
    let circle_default = CircleProgress::new("circle-default").size(100., 100.);
    let circle_value = g.circle_value;
    let circle_click = CircleProgress::new("circle-click")
        .size(120., 120.)
        .value(circle_value)
        .line_width(6.)
        .chunk_color(p.highlight().to_hsla())
        .background_color(p.obvious_background().to_hsla())
        .text(format!("{circle_value}%"))
        .on_click({
            let h = g.handle.clone();
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.circle_value = if g.circle_value >= 100 {
                        0
                    } else {
                        g.circle_value + 10
                    };
                    cx.notify();
                });
            }
        });
    let circle_thick = CircleProgress::new("circle-thick")
        .size(100., 100.)
        .value(30)
        .line_width(8.)
        .chunk_color(p.text_warning().to_hsla())
        .background_color(p.obvious_background().to_hsla())
        .text("30%")
        .bottom_text("下载中")
        .text_size(13.);

    // ---- DWaterProgress：运行 / 冻结相位 / 100% ---------------------------
    let playing = g.water_state.read(cx).is_playing();
    let water_value = g.water_state.read(cx).value();
    let water_main = widgets::water_progress(&g.water_state, 150., 150., cx);
    let water_frozen = widgets::water_progress(&g.water_frozen, 120., 120., cx);
    let water_done = widgets::water_progress(&g.water_done, 100., 100., cx);

    let water_toggle = PushButton::new(
        "water-toggle",
        if playing { "停止水波" } else { "开始水波" },
    )
    .on_click({
        let st = g.water_state.clone();
        move |_, _, cx| {
            if st.read(cx).is_playing() {
                widgets::stop_water_progress(&st, cx);
            } else {
                widgets::start_water_progress(&st, cx);
            }
        }
    });
    let water_plus = PushButton::new("water-plus", "值 +10").on_click({
        let st = g.water_state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                let v = s.value();
                s.set_value(if v >= 100 { 0 } else { v + 10 });
                cx.notify();
            });
        }
    });

    // ---- DTickEffect：360×32 视口，两份副本循环平移 ------------------------
    let tick_playing = g.tick_playing;
    let tick_direction = g.tick_direction;
    let tick_text_color = p.text().to_hsla();
    let tick_bg = p.item_background().to_hsla();
    // Qt 的动画长度 = 内容 widget 的自然宽度（可超出视口，如 MPRIS 长标题）。
    // 文本按 Medium 500 渲染，measure_text_width 用默认字重 → 留 12px 余量。
    const TICK_TEXT: &str = "DTickEffect 跑马灯：内容按 30px/s 循环滚动，两份副本首尾相接。";
    let tick_len = widgets::measure_text_width(
        window,
        TICK_TEXT,
        widgets::TAB_FONT_FAMILY,
        14.0,
    )
    .ceil()
        + 20.0
        + 12.0;
    let mut tick = TickEffect::new("tick-demo", move || {
        div()
            .size_full()
            .flex()
            .items_center()
            .px(px(10.))
            .bg(tick_bg)
            .text_size(px(14.))
            .text_color(tick_text_color)
            .child(TICK_TEXT)
            .into_any_element()
    })
    .size(360., 32.)
    .content_length(tick_len)
    .direction(tick_direction)
    .playing(tick_playing);
    // 截图模式固定相位（t=0.4 → 主副本 144px），与 C++ 探针的位移规则同源。
    if SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        tick = tick.phase(0.4);
    }

    let tick_toggle = PushButton::new(
        "tick-toggle",
        if tick_playing { "暂停" } else { "播放" },
    )
    .on_click({
        let h = g.handle.clone();
        move |_, _, cx| {
            let _ = h.update(cx, |g, cx| {
                g.tick_playing = !g.tick_playing;
                cx.notify();
            });
        }
    });
    let tick_dir = PushButton::new(
        "tick-dir",
        format!("方向：{}", tick_direction.label()),
    )
    .on_click({
        let h = g.handle.clone();
        move |_, _, cx| {
            let _ = h.update(cx, |g, cx| {
                g.tick_direction = g.tick_direction.next();
                cx.notify();
            });
        }
    });

    div()
        .id("effects-page")
        .flex_1()
        // 显式高度：gpui 的 scroll 容器在 auto 交叉轴高度下不产生可滚动区域。
        .h(px(726.))
        .w_full()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(16.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text_title().to_hsla())
                        .child("Effects"),
                )
                .child(
                    div()
                        .max_w(px(760.))
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(p.text_tips().to_hsla())
                        .child(
                            "DWaterProgress：33ms 定时器推进的水波进度（渐变圆 + back/front 波层 + \
                             气泡 + 白色百分比）；DCircleProgress：12 点顺时针圆环，点击发 clicked；\
                             DTickEffect：把内容画两份并按 int(长/30)×1000ms 循环平移。",
                        ),
                )
                .child(section(
                    "DCircleProgress（圆环进度）",
                    "默认 value 40 / lineWidth 3 / Qt::cyan + Qt::darkCyan；弧从 12 点顺时针；\
                     背景弧从 12 点逆时针补足；点击圆环值 +10（可点击）。",
                ))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(28.))
                        .child(cell(circle_default.into_any_element(), "默认（cyan/darkCyan）"))
                        .child(cell(circle_click.into_any_element(), "可点击：点击 +10%"))
                        .child(cell(circle_thick.into_any_element(), "lineWidth 8 + 双标签")),
                )
                .child(section(
                    "DWaterProgress（水波进度）",
                    "最小 100×100；水面 y=(100−value−10)%×h；back/front 波层 60%/40% 速度循环，\
                     front 越过 −4w、back 越过 5w 回卷；value>30 显示 3 个上浮气泡；\
                     水波贴图 500% 宽 × 110% 高；投影 rgba(1,153,248,.25) offset (0,6) blur 12。",
                ))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(28.))
                        .child(cell(water_main, &format!("运行中（{water_value}%）")))
                        .child(cell(water_frozen, "冻结相位（99%）"))
                        .child(cell(water_done, "value 100（35% 字号）")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(water_toggle)
                        .child(water_plus)
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(p.text_tips().to_hsla())
                                .child(format!("当前值 {water_value}%")),
                        ),
                )
                .child(section(
                    "DTickEffect（跑马灯）",
                    "QGraphicsEffect：内容快照画两份，主副本 0→±长、副副本落后一个长；\
                     时长 = int(内容长/fixPixel)×1000ms（默认 30px/s），无限循环；\
                     支持 LeftToRight/RightToLeft/TopToBottom/BottomToTop 与播放/暂停。",
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(tick)
                        .child(tick_toggle)
                        .child(tick_dir),
                )
                .into_any_element(),
        )
        .into_any_element()
}

/// Edits 页：DCrumbEdit 面包屑 / DKeySequenceEdit 快捷键录制 /
/// DIpv4LineEdit 四段输入（T24）。
fn build_edits_page(
    g: &mut Gallery,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let section = |title: &str, hint: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(p.text_title().to_hsla())
                    .child(title.to_string()),
            )
            .child(
                div()
                    .max_w(px(760.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(p.text_tips().to_hsla())
                    .child(hint.to_string()),
            )
    };
    let caption = |text: String| {
        div()
            .text_size(px(12.))
            .text_color(p.text_tips().to_hsla())
            .child(text)
    };

    // ---- DCrumbEdit：可编辑路径面包屑 --------------------------------------
    let crumb_add = PushButton::new("edits-crumb-add", "追加标签")
        .stretch()
        .on_click({
            let st = g.crumb_state.clone();
            move |_, _, cx| {
                st.update(cx, |s, cx| {
                    let n = s.crumbs().len() + 1;
                    s.append_crumb(format!("标签{n}"));
                    cx.notify();
                });
            }
        });
    let crumb_clear = PushButton::new("edits-crumb-clear", "清空")
        .stretch()
        .on_click({
            let st = g.crumb_state.clone();
            move |_, _, cx| {
                st.update(cx, |s, cx| {
                    s.clear();
                    cx.notify();
                });
            }
        });
    let crumb_edit = CrumbEdit::new("edits-crumb", &g.crumb_state).height(96.);
    let crumb_tag = CrumbEdit::new("edits-crumb-tag", &g.crumb_tag_state).height(66.);

    // ---- DKeySequenceEdit：录制 / 清空 ------------------------------------
    let seq_text = g
        .keyseq_state
        .read(cx)
        .key_sequence()
        .unwrap_or("未设置")
        .to_string();
    let key_clear = PushButton::new("edits-key-clear", "清空")
        .stretch()
        .on_click({
            let st = g.keyseq_state.clone();
            move |_, _, cx| {
                st.update(cx, |s, cx| {
                    s.clear();
                    cx.notify();
                });
            }
        });
    let key_record = PushButton::new("edits-key-record", "录制")
        .stretch()
        .on_click({
            let st = g.keyseq_state.clone();
            move |_, window, cx| widgets::key_sequence_start_recording(&st, window, cx)
        });
    let keyseq = KeySequenceEdit::new("edits-keyseq", &g.keyseq_state);

    // ---- DIpv4LineEdit：四段 + 掩码显示开关 --------------------------------
    let ip_text = g.ipv4_state.read(cx).text();
    let ip_masked = g.ipv4_state.read(cx).is_masked();
    let ip_mask = SwitchButton::new("edits-ipv4-mask")
        .checked(ip_masked)
        .on_change({
            let st = g.ipv4_state.clone();
            move |checked, _, cx| widgets::set_ipv4_masked(&st, *checked, cx)
        });
    let ip_reset = PushButton::new("edits-ipv4-reset", "重置")
        .stretch()
        .on_click({
            let st = g.ipv4_state.clone();
            move |_, _, cx| {
                st.update(cx, |s, cx| {
                    s.set_text("192.168.1.10");
                    cx.notify();
                });
            }
        });
    let ipv4 = Ipv4LineEdit::new("edits-ipv4", &g.ipv4_state);

    let crumb_buttons = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(div().flex().w(px(88.)).child(crumb_add))
        .child(div().flex().w(px(88.)).child(crumb_clear));

    div()
        .id("edits-page")
        .flex_1()
        // 显式高度：gpui 的 scroll 容器在 auto 交叉轴高度下不产生可滚动区域。
        .h(px(726.))
        .w_full()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(16.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text_title().to_hsla())
                        .child("Edits"),
                )
                .child(
                    div()
                        .max_w(px(760.))
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(p.text_tips().to_hsla())
                        .child(
                            "DCrumbEdit：QTextEdit 面包屑容器（渐变胶囊 + 白字，回车按 splitter \
                             切分，双击标签回到编辑态）；DKeySequenceEdit：只读行编辑 + 键标签 \
                             （点击录制，纯修饰键跳过，最多 4 键）；DIpv4LineEdit：四段 0–255，\
                             方向键跨段、数字溢出自动跳段。",
                        ),
                )
                .child(section(
                    "DCrumbEdit（面包屑 / 标签）",
                    "标签 = 圆角 6/8 渐变胶囊（12 组 Qt 渐变、白字、可选 tagColor 圆点）；\
                     回车把缓冲按 splitter 拆分追加（按文本去重）；双击标签可再次编辑；\
                     Backspace 先退字符、缓冲空后退标签。",
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(div().w(px(520.)).child(crumb_edit))
                        .child(div().w(px(520.)).child(crumb_tag))
                        .child(crumb_buttons)
                        .child(caption(
                            "上行：可编辑（初始 主目录/文档/项目/dtk-gpui，splitter \"/\"）；\
                             下行：只读 + tagColor 圆点样例。"
                                .to_string(),
                        )),
                )
                .child(section(
                    "DKeySequenceEdit（快捷键录制）",
                    "未录制时显示「Enter a new shortcut」提示；点击控件或「录制」后按键，\
                     生成 Ctrl+Shift+S 形态的序列（PgUp→PageUp / PgDown→PageDown / \
                     Return→Enter / Meta→Super，最多 4 键）；失焦后保持键标签。",
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(div().w(px(320.)).child(keyseq))
                        .child(caption(format!("当前快捷键：{seq_text}")))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(div().flex().w(px(88.)).child(key_record))
                                .child(div().flex().w(px(88.)).child(key_clear)),
                        ),
                )
                .child(section(
                    "DIpv4LineEdit（四段 IP 输入）",
                    "外层 LineEdit + 内嵌 Button 底 DFrame（内缩 radius/2），四段居中；\
                     段校验 ^(2[0-4]\\d|25[0-5]|[01]?\\d\\d?)?$；方向键跨段、句点/空格跳段、\
                     段尾追加溢出（25+6）自动跳到下一个空段。",
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(div().w(px(320.)).child(ipv4))
                        .child(caption(format!("当前值：{ip_text}")))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(12.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(ip_mask)
                                        .child(caption("掩码显示".to_string())),
                                )
                                .child(div().flex().w(px(88.)).child(ip_reset)),
                        ),
                )
                .into_any_element(),
        )
        .into_any_element()
}

impl Gallery {
    fn new(selected: usize, window: &mut gpui_kit::Window, cx: &mut Context<Self>) -> Self {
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
        // 进度特效族（T23）：主水波 60% 运行；第二只冻结在 183 tick 相位（双波层
        // 可见，截图可复现）；第三只 100% 静态（35% 字号）。相位取 33ms 的整数倍
        // （6039 / 9009ms），与 C++ 探针的 tick 数一致（T53）。
        let water_state = if SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
            cx.new(|_| {
                widgets::WaterProgressState::new()
                    .with_value(60)
                    .with_elapsed_ms(3003.0)
            })
        } else {
            let st = cx.new(|_| widgets::WaterProgressState::new().with_value(60));
            widgets::start_water_progress(&st, cx);
            st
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
        let fd_home = std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/"));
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
        Self {
            selected,
            handle: cx.entity().downgrade(),
            line_state: mk_input("普通输入", window, cx),
            password_state,
            password_echo,
            // DSearchEdit 的占位文本由 widgets::SearchEdit 自绘（Qt 的 QLabel
            // 与 lineEdit placeholder 分离），内核保持空 placeholder。
            search_state: mk_input("", window, cx),
            chooser_state: mk_input("/path/to/file", window, cx),
            spin_state: mk_input("0", window, cx),
            text_state,
            slider_state,
            slider_state2,
            switch_on: true,
            check_on: false,
            radio_idx: 0,
            list_sel: Some(1),
            list_state: cx.new(|_| widgets::ListViewState::default()),
            tree_state: cx.new(|_| widgets::TreeViewState {
                // 前序编号：0 新的朋友 / 1 群 / 2 Deepin 开发群 / 3 好友 /
                // 4 张三 / 5 安吉 / 6 工作 / 7 Barbara / 8 同学 / 9 Mae
                expanded: [3usize, 6].into_iter().collect(),
                selected: Some(5),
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
            circle_value: 40,
            tick_playing: true,
            tick_direction: TickDirection::LeftToRight,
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
            dark: false,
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
        }
    }

    /// T27：切换文件对话框当前目录。
    ///
    /// `record` 为 true 时写入返回/前进历史（侧栏/双击进入/Home 钮）；
    /// 历史回放传 false。读目录失败只更新状态，不动列表与历史。
    fn fd_navigate(&mut self, path: PathBuf, record: bool, cx: &mut Context<Self>) {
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
                    .find(|k| k.resolve_path(&self.fd_home) == path)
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

    fn set_mode(&mut self, dark: bool, cx: &mut Context<Self>) {
        DtkTheme::set_color_type(
            cx,
            if dark { ColorType::Dark } else { ColorType::Light },
        );
        cx.notify();
    }

    /// T30：关闭 DMenu 右键菜单（QMenu::aboutToHide：恢复满 alpha 描边）。
    fn close_menu_popup(&mut self, cx: &mut Context<Self>) {
        if self.menu_popup.take().is_some() {
            self.menu_hovered = false;
            self.menu_painted_once = true;
            cx.notify();
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::div;
        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
        self.dark = dark;
        let sel = self.selected;
        let nav_handle = self.handle.clone();

        // 标题栏中央的浅/深切换：DTK DButtonBox（T10 widgets，黑色 α 叠层语义）
        let switch = ButtonBox::new(
            "mode-switch",
            vec![
                ButtonBoxButton::with_label("mode-light", "浅色"),
                ButtonBoxButton::with_label("mode-dark", "深色"),
            ],
        )
        .selected(if dark { 1 } else { 0 })
        .on_change({
            let h = self.handle.clone();
            move |idx, _, cx| {
                let dark = *idx == 1;
                let _ = h.update(cx, |g, cx| g.set_mode(dark, cx));
            }
        });

        // 侧边导航：DTK 列表选中条（Highlight 圆角底 + HighlightedText）
        let sidebar = div()
            .id("gallery-sidebar")
            .flex()
            .flex_col()
            .w(px(200.))
            .flex_shrink_0()
            // 23 个导航项 × 38px 超过内容区：显式高度 + 滚动
            // （gpui scroll 容器在 auto 高度下不产生可滚动区域）。
            // 高度 = 窗口 760 − 标题栏 34 − 行上边框 1。
            .h(px(725.))
            .min_h_0()
            .overflow_y_scroll()
            .py(px(6.))
            .bg(p.window().to_hsla())
            .children(
                PAGES
                    .iter()
                    .chain(EXTRA_PAGES.iter())
                    .enumerate()
                    .map(|(i, name)| {
                let is_sel = i == sel;
                let name = *name;
                let h = nav_handle.clone();
                gpui_kit::div()
                    .id(SharedString::from(format!("page-{name}")))
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .h(px(36.))
                    .px(px(12.))
                    .mx(px(8.))
                    .mb(px(2.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .text_size(px(14.))
                    .bg(if is_sel {
                        p.highlight().to_hsla()
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .text_color(if is_sel {
                        p.highlighted_text().to_hsla()
                    } else {
                        p.text().to_hsla()
                    })
                    .hover(|s| s.bg(p.item_background().to_hsla()))
                    .on_click(move |_, _, cx| {
                        let _ = h.update(cx, |g, cx| {
                            g.selected = i;
                            cx.notify();
                        });
                    })
                    .child(name)
            }),
        );

        // 内容区：Button 页（T10）/ Edit 页（T11）/ Slider 页（T12）/ ListView 页（T15）/
        // Spinner、ProgressBar 页（T13）/ Dialog、Layout 页（T14）/ Icons 页 / 其余占位
        let content = if sel == 0 {
            build_buttons_page(&p)
        } else if sel == 1 {
            build_edit_page(self, window, cx, &p)
        } else if sel == 2 {
            build_selectors_page(self, cx, &p)
        } else if sel == 3 {
            build_menu_page(self, &p)
        } else if sel == 4 {
            build_listview_page(self, &p)
        } else if sel == 5 {
            build_window_page(self, window, cx, &p)
        } else if sel == 6 {
            build_tooltip_page(self, &p)
        } else if sel == 7 {
            build_spinner_page(&p)
        } else if sel == 8 {
            build_dialog_page(self, cx, &p)
        } else if sel == 9 {
            build_progress_page(&p)
        } else if sel == 10 {
            build_layout_page(&p)
        } else if sel == 11 {
            build_scrollbar_page(self, &p)
        } else if sel == 12 {
            build_rubberband_page(self, &p)
        } else if sel == 13 {
            build_widget_page(self, &p)
        } else if sel == 14 {
            build_lcdnumber_page(&p)
        } else if sel == 15 {
            build_imageviewer_page(self, &p)
        } else if sel == PAGES.len() {
            build_icons_page(&p)
        } else if sel == PAGES.len() + 1 {
            build_tree_page(self, &p)
        } else if sel == PAGES.len() + 2 {
            build_tabbar_page(self, &p)
        } else if sel == PAGES.len() + 3 {
            build_message_page(self, cx, &p)
        } else if sel == PAGES.len() + 4 {
            build_drawer_page(self, cx, &p)
        } else if sel == PAGES.len() + 5 {
            build_effects_page(self, window, cx, &p)
        } else if sel == PAGES.len() + 6 {
            build_edits_page(self, cx, &p)
        } else if sel == PAGES.len() + 7 {
            build_filedialog_page(self, &p)
        } else if sel == PAGES.len() + 8 {
            build_sizemode_page(self, window, cx, &p)
        } else if sel < PAGES.len() {
            build_placeholder_page(sel, &p)
        } else {
            build_placeholder_page(sel, &p)
        };

        gpui_kit::div()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.window().to_hsla())
            .text_color(p.text().to_hsla())
            .font_family("Noto Sans CJK SC")
            // T35：gpui（swash）无 hinting+gamma，Regular 笔画比 Qt 细一档；
            // 用 DTK_T35_WEIGHT=medium/bold 实验标定，最终值待定稿。
            .font_weight(t35_weight())
            .child(
                TitleBar::new().child(
                    gpui_kit::div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .child(switch),
                ),
            )
            .child(
                gpui_kit::div()
                    .flex_1()
                    .flex()
                    .flex_row()
                    .border_t_1()
                    .border_color(p.frame_border().to_hsla())
                    .child(sidebar)
                    .child(
                        gpui_kit::div()
                            .w(px(1.))
                            .bg(p.frame_border().to_hsla()),
                    )
                    .child(content),
            )
    }
}

/// ToolTip 页：DToolTip 提示 + DArrowRectangle 四向/圆角箭头（T20）。
///
/// 对照 Qt collections 的 ToolTip 页（golden/06-ToolTip.png）：
/// - DToolTip 区：两个「悬停显示ToolTip」按钮（DTK 文档：约 2s 延迟出现）
///   + 一条常显提示（截图可见）；
/// - DArrowRectangle 区：四向默认箭头（Top 12×8 / Left 16×16）+ 圆角箭头
///   `深度音乐`（radius 8）+ `图标列表` 大卡片（radius 8，圆角箭头 Bottom）。
///   箭头放在 Base 底色的「舞台」上，与 collections 的白色内容区一致，
///   body 的 Window 底色（#F8F8F8/#252525）才看得见。
fn build_tooltip_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, relative, IntoElement, Styled};

    let caption = |text: &str| label_caption(text, p);
    let section = |title: &str, hint: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(p.text_title().to_hsla())
                    .child(title.to_string()),
            )
            .child(
                div()
                    .max_w(px(740.))
                    .text_size(px(12.))
                    .line_height(relative(1.4))
                    .text_color(p.text_tips().to_hsla())
                    .child(hint.to_string()),
            )
    };
    let stage = || div().rounded(px(8.)).bg(p.base().to_hsla()).p(px(10.));

    // ---- DToolTip：悬停 2s 显示 + 常显样例 --------------------------------
    let hover_btn = |id: &'static str, target_id: &'static str, label: &'static str, text: &'static str, g: &Gallery| {
        widgets::HoverToolTip::new(
            id,
            widgets::PushButton::new(target_id, label),
            g.tooltip_state.clone(),
            text,
        )
        .target_height(36.0)
    };
    let tip_row = div()
        .flex()
        .items_start()
        .gap(px(24.))
        .child(hover_btn("tooltip-hover-1", "tooltip-target-1", "悬停显示ToolTip", "返回上一级", g))
        .child(hover_btn("tooltip-hover-2", "tooltip-target-2", "悬停显示ToolTip", "点击搜索或输入地址", g))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(stage().child(widgets::ToolTip::new("这是常显的 DToolTip 提示文本 ToolTip")))
                .child(caption("QTipLabel · 16px · TextTips 60% · 宽 = 文本+6、高 = 行高+4")),
        );

    // ---- DArrowRectangle：四向默认箭头 -----------------------------------
    let arrow_cell = |id: &'static str, dir: widgets::ArrowDirection, name: &'static str| {
        let text = match dir {
            widgets::ArrowDirection::Left => "Left 16×16",
            widgets::ArrowDirection::Right => "Right 16×16",
            widgets::ArrowDirection::Top => "Top 12×8",
            widgets::ArrowDirection::Bottom => "Bottom 12×8",
        };
        let content = div()
            .w(px(88.))
            .h(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(13.))
            .text_color(p.text().to_hsla())
            .child(text);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(2.))
            .child(
                widgets::ArrowRectangle::new(id, dir, widgets::ArrowSpec::for_direction(dir))
                    .content(content),
            )
            .child(caption(name))
    };
    let arrow_row = div()
        .flex()
        .items_start()
        .gap(px(28.))
        .child(arrow_cell("arrow-dir-left", widgets::ArrowDirection::Left, "ArrowLeft"))
        .child(arrow_cell("arrow-dir-right", widgets::ArrowDirection::Right, "ArrowRight"))
        .child(arrow_cell("arrow-dir-top", widgets::ArrowDirection::Top, "ArrowTop"))
        .child(arrow_cell("arrow-dir-bottom", widgets::ArrowDirection::Bottom, "ArrowBottom"));

    // ---- 圆角箭头：深度音乐（radius 8） ----------------------------------
    let music = widgets::ArrowRectangle::new(
        "arrow-music",
        widgets::ArrowDirection::Bottom,
        widgets::ArrowSpec::for_direction(widgets::ArrowDirection::Bottom)
            .with_rounded_arrow(true)
            .with_radius(8.0),
    )
    .content(
        div()
            .w(px(90.))
            .h(px(40.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.))
            .text_color(p.text().to_hsla())
            .child("深度音乐"),
    );

    // ---- 图标列表大卡片（300×300，圆角箭头） ------------------------------
    // collections：标题高 46/20px、DHorizontalLine、四行 64 高（图标 36、
    // 标题 14、容量 12、3px 进度条、行尾圆环）。
    let bar = |ratio: f32| {
        div()
            .h(px(3.))
            .w_full()
            .rounded_full()
            .bg(p.obvious_background().to_hsla())
            .child(
                div()
                    .h_full()
                    .w(relative(ratio))
                    .rounded_full()
                    .bg(p.highlight().to_hsla()),
            )
    };
    let disk_row = |icon: &'static str, name: &'static str, used: f32| {
        div()
            .h(px(62.))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(DtkIcon::from_theme(icon).size(px(36.)))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(p.text().to_hsla())
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_tips().to_hsla())
                            .child("23/48G"),
                    )
                    .child(bar(used)),
            )
            .child(
                div()
                    .size(px(16.))
                    .rounded_full()
                    .border_1()
                    .border_color(p.text_tips().to_hsla()),
            )
    };
    let card_content = div()
        .w(px(300.))
        .h(px(300.))
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(44.))
                .px(px(20.))
                .flex()
                .items_center()
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text().to_hsla())
                        .child("图标列表"),
                ),
        )
        .child(HorizontalLine::new("arrow-card-line"))
        .child(disk_row("drive-harddisk", "我的磁盘", 0.6))
        .child(disk_row("drive-harddisk-deepin", "文档", 0.45))
        .child(disk_row("drive-removable-media", "可移动磁盘", 0.3))
        .child(disk_row("media-optical", "SD卡", 0.12));
    let card = widgets::ArrowRectangle::new(
        "arrow-card",
        widgets::ArrowDirection::Bottom,
        widgets::ArrowSpec::for_direction(widgets::ArrowDirection::Bottom)
            .with_rounded_arrow(true)
            .with_radius(8.0),
    )
    .content(card_content);

    // 外层滚动容器 + 内层列（flex_shrink_0 保证内容不被压缩，滚动才成立）。
    div()
        .id("tooltip-page")
        .flex_1()
        // 显式高度：gpui 的 scroll 容器在 auto 交叉轴高度下不产生可滚动区域。
        // 值 = 窗口 760 − 标题栏 34（gallery 窗口固定 1000×760）。
        .h(px(726.))
        .w_full()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(16.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text_title().to_hsla())
                        .child("ToolTip"),
                )
        .child(
            div()
                .max_w(px(760.))
                .text_size(px(13.))
                .line_height(relative(1.4))
                .text_color(p.text_tips().to_hsla())
                .child("DToolTip：屏上是 Qt QTipLabel（应用字体 16px、TextTips 60%、宽 = 文本 advance + 6、高 = 行高 + 4），圆角 8/6、1px rgba(0,0,0,.1) 描边、平台阴影，约 2s 延迟出现。DArrowRectangle：四向尖角 popup，radius 3、箭头 12×8/16×16、圆角箭头 40×24、1px 描边、阴影 blur 20 offset (0,5)。"),
        )
        .child(section("DToolTip", "悬停按钮 2s 后出现提示（与 collections 的 setToolTip 行为一致）；右侧为常显样例。"))
        .child(tip_row)
        .child(section("DArrowRectangle · 四向箭头", "默认规格：radius 3、margin 5、Top/Bottom 箭头 12×8、Left/Right 16×16。"))
        .child(stage().child(arrow_row))
        .child(section("DArrowRectangle · 圆角箭头（setRadiusArrowStyleEnable + setRadius(8)）", "箭头 40×24、三段贝塞尔圆角；对应 collections 的「深度音乐」与「图标列表」卡片。"))
        .child(
            stage().child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(48.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(music)
                            .child(caption("深度音乐（90×40 内容）")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(card)
                            .child(caption("图标列表（300×300 内容）")),
                    ),
            ),
        )
        )
        .into_any_element()
}

#[cfg(test)]
mod menu_page_tests {
    use super::{dmenu_region_contains, dmenu_stroke_opacity};

    #[test]
    fn region_matches_qt_rect_union() {
        // QRect(278,136,259,100) ∪ QRect(76,236,461,109)
        assert!(dmenu_region_contains(300.0, 150.0));
        assert!(dmenu_region_contains(100.0, 250.0));
        assert!(dmenu_region_contains(76.0, 236.0));
        assert!(!dmenu_region_contains(270.0, 150.0)); // 上矩形左侧
        assert!(!dmenu_region_contains(540.0, 300.0)); // 下矩形右侧
        assert!(!dmenu_region_contains(100.0, 100.0)); // 区域上方
        assert!(!dmenu_region_contains(400.0, 350.0)); // 区域下方
    }

    #[test]
    fn stroke_opacity_is_triangle_wave() {
        assert_eq!(dmenu_stroke_opacity(0.0), 1.0);
        assert_eq!(dmenu_stroke_opacity(0.25), 0.5);
        assert_eq!(dmenu_stroke_opacity(0.5), 0.0);
        assert_eq!(dmenu_stroke_opacity(0.75), 0.5);
        assert_eq!(dmenu_stroke_opacity(1.0), 1.0);
        // 与 Qt 一致：前 1s 255→0、后 1s 0→255。
        assert!(dmenu_stroke_opacity(0.1) > dmenu_stroke_opacity(0.4));
        assert!(dmenu_stroke_opacity(0.6) < dmenu_stroke_opacity(0.9));
    }
}

#[cfg(test)]
mod rubberband_page_tests {
    use super::{rubberband_glow, rubberband_inner, rubberband_rect, rubberband_stroke};

    #[test]
    fn rect_normalizes_reverse_drag() {
        let forward = rubberband_rect((40.0, 30.0), (340.0, 180.0));
        let reverse = rubberband_rect((340.0, 180.0), (40.0, 30.0));
        assert_eq!(forward, (40.0, 30.0, 300.0, 150.0));
        assert_eq!(forward, reverse);
        // 混合方向：左上、右下各自归一化（QRect::normalized）。
        assert_eq!(
            rubberband_rect((100.0, 200.0), (20.0, 50.0)),
            (20.0, 50.0, 80.0, 150.0)
        );
    }

    #[test]
    fn rect_handles_axis_only_and_zero_drag() {
        assert_eq!(
            rubberband_rect((10.0, 10.0), (110.0, 10.0)),
            (10.0, 10.0, 100.0, 0.0)
        );
        assert_eq!(
            rubberband_rect((10.0, 10.0), (10.0, 60.0)),
            (10.0, 10.0, 0.0, 50.0)
        );
        // 按下未移动：零尺寸（QRubberBand 以 show 显示一个点）。
        assert_eq!(
            rubberband_rect((5.0, 5.0), (5.0, 5.0)),
            (5.0, 5.0, 0.0, 0.0)
        );
    }

    // T48 探针真值：主描边 Highlight α 71/255 ≈ 0.28（浅 accent #1F6EE7 /
    // 深 #024CCA），内侧余晖同色 α 26/255 ≈ 0.10，跨度 < 2 无内线。
    #[test]
    fn stroke_is_highlight_at_twenty_eight_percent() {
        for (dark, rgb) in [(false, 0x1F6EE7u32), (true, 0x024CCA)] {
            let c = rubberband_stroke(dark);
            assert!((c.a - 71.0 / 255.0).abs() < 0.001, "dark={dark}");
            let g = rubberband_glow(dark);
            assert!((g.a - 26.0 / 255.0).abs() < 0.001, "dark={dark}");
            assert!(
                (c.a - g.a).abs() > 0.1,
                "余晖必须明显淡于主线 dark={dark} rgb={rgb:#x}"
            );
        }
    }

    #[test]
    fn inner_rect_insets_one_pixel_and_skips_degenerate() {
        assert_eq!(rubberband_inner((10.0, 20.0, 300.0, 150.0)), Some((11.0, 21.0, 298.0, 148.0)));
        // w=1 / h=1（Qt 两边重合）：探针 --thin 实证无内线。
        assert_eq!(rubberband_inner((200.0, 300.0, 1.0, 61.0)), None);
        assert_eq!(rubberband_inner((200.0, 300.0, 61.0, 1.0)), None);
        assert_eq!(rubberband_inner((5.0, 5.0, 0.0, 0.0)), None);
        // 跨度恰为 2：内线是零宽轮廓（x+1..x+1），与 Qt w=2 行为同级。
        assert_eq!(rubberband_inner((0.0, 0.0, 2.0, 40.0)), Some((1.0, 1.0, 0.0, 38.0)));
    }
}

#[cfg(test)]
mod widget_page_tests {
    use super::{
        cal_add_days, cal_add_months, cal_clamp_day, cal_day_kind, cal_days_in_month,
        cal_nav_group, cal_weekday_index, calendar_month_grid, CalDate, CalDayKind, CAL_H,
        CAL_MONTH_NAMES, CAL_WEEKDAY_NAMES, CAL_W,
    };

    fn d(year: i32, month: u32, day: u32) -> CalDate {
        CalDate { year, month, day }
    }

    #[test]
    fn weekday_index_is_monday_first() {
        // golden：2026-11-01 落在「周日」列（周一开头 → 6）。
        assert_eq!(cal_weekday_index(d(2026, 11, 1)), 6);
        assert_eq!(cal_weekday_index(d(2026, 11, 29)), 6);
        assert_eq!(cal_weekday_index(d(2026, 11, 2)), 0);
        assert_eq!(cal_weekday_index(d(2024, 2, 29)), 3); // 周四
        assert_eq!(cal_weekday_index(d(2026, 1, 1)), 3); // 周四
        assert_eq!(cal_weekday_index(d(1970, 1, 1)), 3); // 周四（Unix 纪元）
    }

    #[test]
    fn month_grid_starts_on_monday() {
        let grid = calendar_month_grid(2026, 11);
        // 首行 = 10/26(一) … 10/31(六) + 11/1(日)。
        assert_eq!(grid[0][0], d(2026, 10, 26));
        assert_eq!(grid[0][5], d(2026, 10, 31));
        assert_eq!(grid[0][6], d(2026, 11, 1));
        // 末行 = 11/30(一) + 12/1..12/6。
        assert_eq!(grid[5][0], d(2026, 11, 30));
        assert_eq!(grid[5][1], d(2026, 12, 1));
        assert_eq!(grid[5][6], d(2026, 12, 6));
        for (r, row) in grid.iter().enumerate() {
            assert_eq!(cal_weekday_index(row[0]), 0, "第 {r} 行首列应为周一");
            for c in 1..7 {
                assert_eq!(row[c], cal_add_days(row[c - 1], 1));
            }
        }
    }

    #[test]
    fn month_grid_contains_all_month_days() {
        let grid = calendar_month_grid(2026, 11);
        let days: Vec<u32> = grid
            .iter()
            .flatten()
            .filter(|date| date.month == 11)
            .map(|date| date.day)
            .collect();
        assert_eq!(days.len(), 30);
        assert_eq!(days.first(), Some(&1));
        assert_eq!(days.last(), Some(&30));
        // 闰年二月：2024 有 29 天，2026 有 28 天。
        assert_eq!(cal_days_in_month(2024, 2), 29);
        assert_eq!(cal_days_in_month(2026, 2), 28);
        assert_eq!(cal_days_in_month(2000, 2), 29); // 400 整除
        assert_eq!(cal_days_in_month(1900, 2), 28); // 100 整除
        let leap = calendar_month_grid(2024, 2);
        assert!(leap.iter().flatten().any(|date| *date == d(2024, 2, 29)));
        let common = calendar_month_grid(2026, 2);
        assert!(!common.iter().flatten().any(|date| date.month == 2 && date.day == 29));
    }

    #[test]
    fn month_arithmetic_wraps_and_clamps() {
        assert_eq!(cal_add_months(2026, 11, 1), (2026, 12));
        assert_eq!(cal_add_months(2026, 12, 1), (2027, 1));
        assert_eq!(cal_add_months(2026, 1, -1), (2025, 12));
        assert_eq!(cal_add_months(2026, 11, -11), (2025, 12));
        assert_eq!(cal_clamp_day(2026, 11, 29), 29);
        // QDate::addMonths：1/31 → 2/28（闰年 2/29）。
        assert_eq!(cal_clamp_day(2026, 2, 31), 28);
        assert_eq!(cal_clamp_day(2024, 2, 31), 29);
        assert_eq!(cal_clamp_day(2026, 4, 31), 30);
        assert_eq!(cal_clamp_day(2026, 1, 0), 1);
    }

    #[test]
    fn day_kind_priority_matches_format_for_cell() {
        let shown = (2026, 11);
        let selected = d(2026, 11, 29);
        // 本月周末 → accent 蓝。
        assert_eq!(cal_day_kind(d(2026, 11, 1), shown, selected), CalDayKind::Weekend);
        assert_eq!(cal_day_kind(d(2026, 11, 7), shown, selected), CalDayKind::Weekend);
        // 本月工作日 → Text。
        assert_eq!(cal_day_kind(d(2026, 11, 2), shown, selected), CalDayKind::Current);
        // 非本月 → Disabled Text（Qt 在周末色之后 setForeground 覆盖）。
        assert_eq!(
            cal_day_kind(d(2026, 10, 31), shown, selected),
            CalDayKind::OtherMonth
        );
        assert_eq!(
            cal_day_kind(d(2026, 12, 5), shown, selected),
            CalDayKind::OtherMonth
        );
        // 选中优先于一切（今日 29 是周日，仍显示实心圆）。
        assert_eq!(cal_day_kind(selected, shown, selected), CalDayKind::Selected);
    }

    #[test]
    fn nav_group_matches_probe_geometry() {
        // t56 探针：十一月（3 字）→ 月钮 76、年钮 62、组左 127；七月（2 字）→ 58。
        assert_eq!(cal_nav_group(2026, 11), (127.0, 76.0, 62.0));
        assert_eq!(cal_nav_group(2026, 7), (136.0, 58.0, 62.0));
        // 4 位年号 tenure：9999 与 2026 同宽。
        assert_eq!(cal_nav_group(9999, 12).2, 62.0);
    }

    #[test]
    fn widget_geometry_matches_golden() {
        // golden 13-Widget.png：日历 392×337 = 导航 58 + 周标题 40 + 5×40 + 末行 39。
        assert_eq!(CAL_W, 392.0);
        assert_eq!(CAL_H, 337.0);
        assert_eq!(CAL_W / 7.0, 56.0);
    }

    #[test]
    fn labels_match_qt_locale() {
        assert_eq!(CAL_MONTH_NAMES[10], "十一月");
        assert_eq!(CAL_MONTH_NAMES[0], "一月");
        assert_eq!(CAL_WEEKDAY_NAMES[0], "周一");
        assert_eq!(CAL_WEEKDAY_NAMES[5], "周六");
        assert_eq!(CAL_WEEKDAY_NAMES[6], "周日");
    }
}

// ---------------------------------------------------------------------------
// LCDNumber 页（T33）单测：QLCDNumber 的段表与整数几何
// ---------------------------------------------------------------------------

#[cfg(test)]
mod lcd_page_tests {
    use super::{lcd_metrics, lcd_segment_bevel, lcd_segment_polygon, lcd_segments};

    #[test]
    fn metrics_match_qt_integer_math() {
        // 82×64 / 2 位（smallPoint=false）：与 golden 实测逐像素对齐。
        // xSeg=82*5/13=31，ySeg=64*5/12=26 → segLen=26；段厚 5、步进 31、
        // xOffset=(82-62+5)/2=12、yOffset=(64-52)/2=6。
        let m = lcd_metrics(82, 64, 2, false);
        assert_eq!(
            (m.seg_len, m.width, m.advance, m.x_offset, m.y_offset),
            (26, 5, 31, 12, 6)
        );
        // 3 位：xSeg=82*5/19=21 → segLen=21、段厚 4、步进 25、偏移 (5,11)。
        let m3 = lcd_metrics(82, 64, 3, false);
        assert_eq!(
            (m3.seg_len, m3.width, m3.advance, m3.x_offset, m3.y_offset),
            (21, 4, 25, 5, 11)
        );
        // smallPoint 的 digitSpace=2（Qt drawString 的分支）：
        // xSeg=82*5/16=25 → segLen 25、步进 25*7/5=35、xOffset=(82-70+5)/2=8。
        let ms = lcd_metrics(82, 64, 2, true);
        assert_eq!((ms.seg_len, ms.advance, ms.x_offset), (25, 35, 8));
    }

    #[test]
    fn segment_table_matches_get_segments() {
        let on = |segs: &[usize]| {
            let mut v = [false; 7];
            for &s in segs {
                v[s] = true;
            }
            v
        };
        assert_eq!(lcd_segments('0'), on(&[0, 1, 2, 4, 5, 6]));
        assert_eq!(lcd_segments('1'), on(&[2, 5]));
        assert_eq!(lcd_segments('2'), on(&[0, 2, 3, 4, 6]));
        assert_eq!(lcd_segments('3'), on(&[0, 2, 3, 5, 6]));
        assert_eq!(lcd_segments('4'), on(&[1, 2, 3, 5]));
        assert_eq!(lcd_segments('5'), on(&[0, 1, 3, 5, 6]));
        assert_eq!(lcd_segments('6'), on(&[0, 1, 3, 4, 5, 6]));
        assert_eq!(lcd_segments('7'), on(&[0, 2, 5]));
        assert_eq!(lcd_segments('8'), on(&[0, 1, 2, 3, 4, 5, 6]));
        assert_eq!(lcd_segments('9'), on(&[0, 1, 2, 3, 5, 6]));
        // 示例用的两位：中间段在 0 上熄灭、在 8 上点亮。
        assert!(!lcd_segments('0')[3]);
        assert!(lcd_segments('8')[3]);
        assert_eq!(lcd_segments(' '), [false; 7]);
        assert_eq!(lcd_segments('?'), [false; 7]);
    }

    #[test]
    fn segment_polygons_match_qt_geometry() {
        // 26/5：上横段 (0,0)→(25,0)→(20,5)→(5,5)。
        assert_eq!(
            lcd_segment_polygon(0, 26, 5),
            vec![(0., 0.), (25., 0.), (20., 5.), (5., 5.)]
        );
        // 左上竖：起点 (0,1)，内缘 x=5、止于 1+l-w/2-2 = 23，外缘止于 25。
        assert_eq!(
            lcd_segment_polygon(1, 26, 5),
            vec![(0., 1.), (5., 6.), (5., 23.), (0., 25.)]
        );
        // 中横（段厚奇数）：Qt 的 width&1 修正把内缘放宽到 7..18、y=29。
        assert_eq!(
            lcd_segment_polygon(3, 26, 5),
            vec![
                (0., 26.),
                (5., 24.),
                (20., 24.),
                (25., 26.),
                (18., 29.),
                (7., 29.)
            ]
        );
        // 下横：从 (0,52) 起，内缘 y=47。
        assert_eq!(
            lcd_segment_polygon(6, 26, 5),
            vec![(0., 52.), (5., 47.), (20., 47.), (25., 52.)]
        );
        // 偶数段厚走另一分支：中横内缘 = l±w/2。
        assert_eq!(
            lcd_segment_polygon(3, 21, 4),
            vec![
                (0., 21.),
                (4., 19.),
                (16., 19.),
                (20., 21.),
                (16., 23.),
                (4., 23.)
            ]
        );
    }

    #[test]
    fn bevel_runs_switch_light_and_dark() {
        // 上横：上缘 Light 一条、下缘+两侧 Dark 一条（Qt drawSegment 的
        // LIGHT/DARK 切换）；顺序即绘制顺序。
        let b0 = lcd_segment_bevel(0, 26, 5);
        assert_eq!(b0.len(), 2);
        assert_eq!(b0[0].0, true);
        assert_eq!(b0[0].1, vec![(0., 0.), (25., 0.)]);
        assert_eq!(b0[1].0, false);
        assert_eq!(
            b0[1].1,
            vec![(25., 0.), (20., 5.), (5., 5.), (0., 0.)]
        );
        // 左上竖是三段：Light 起边、Dark 内缘、Light 收边（外缘回程）。
        let b1 = lcd_segment_bevel(1, 26, 5);
        assert_eq!(b1.len(), 3);
        assert_eq!(
            b1.iter().map(|(l, _)| *l).collect::<Vec<_>>(),
            vec![true, false, true]
        );
        assert_eq!(b1[2].1, vec![(0., 25.), (0., 1.)]);
        // 每段都至少有一条浮雕折线，且首点是 Qt 的 ppt。
        for seg in 0..7 {
            let runs = lcd_segment_bevel(seg, 26, 5);
            assert!(!runs.is_empty(), "段 {seg} 应有浮雕折线");
            assert!(runs.iter().all(|(_, pts)| pts.len() >= 2));
        }
    }

    /// T60：整幅光栅结果对 Qt 探针（`tools/probe/t60_lcdnumber.cpp`，Filled/亮）。
    /// 斜边按 Qt 的 cosmetic 笔模型 = 两像素各约 0.5（152/198/214 的过渡相位），
    /// 逐点容差 ±1（gpui 贴图管线再引入 ≤1 级舍入）。
    #[test]
    fn full_render_matches_qt_probe_samples() {
        use super::lcd_raster::{self, LcdStyle};
        let m = lcd_metrics(82, 64, 2, false);
        let mut shapes: Vec<lcd_raster::Shape> = Vec::new();
        for (i, ch) in "08".chars().enumerate() {
            let dx = (m.x_offset + m.advance * i as i32) as f64;
            let dy = m.y_offset as f64;
            let shift = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> {
                pts.iter().map(|&(x, y)| (x + dx, y + dy)).collect()
            };
            for (seg, on) in lcd_segments(ch).iter().enumerate() {
                if !on {
                    continue;
                }
                shapes.push((
                    shift(&lcd_segment_polygon(seg, m.seg_len, m.width)),
                    lcd_segment_bevel(seg, m.seg_len, m.width)
                        .into_iter()
                        .map(|(light, pts)| (light, shift(&pts)))
                        .collect(),
                ));
            }
        }
        let style = LcdStyle {
            bg: [255.0; 3],
            fg: [0.0; 3],
            fg_alpha: 178.0 / 255.0,
            light: [230.0; 3],
            dark: [227.0; 3],
        };
        let r = lcd_raster::render(&shapes, 82, 64, 1.0, &style);
        assert_eq!((r.width, r.height), (82, 64));
        let px = |x: usize, y: usize| r.rgba[(y * 82 + x) * 4] as i32;
        // 采样点 = 探针真值（上横左端斜边 / 左竖对角 / 中横 / 垂直浮雕行 / 下横）。
        for &(x, y, want) in &[
            (12, 6, 230),
            (13, 6, 228),
            (13, 7, 214),
            (14, 7, 152),
            (13, 8, 198),
            (14, 8, 214),
            (15, 8, 152),
            (13, 9, 77),
            (14, 9, 198),
            (15, 9, 214),
            (16, 9, 152),
            (12, 20, 230),
            (13, 20, 77),
            (16, 20, 77),
            (17, 20, 227),
            (14, 30, 188),
            (12, 31, 230),
            (66, 32, 77),
        ] {
            let got = px(x, y);
            assert!((got - want).abs() <= 1, "({x},{y}) got {got} want {want}");
        }
    }
}
