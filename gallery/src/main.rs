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
    file_chooser_edit, line_edit, password_edit, search_edit, slider, spin_box, text_edit,
    AboutDialog, ArrowLineDrawer, BackgroundType, ButtonBox, ButtonBoxButton, CheckBox,
    CircleProgress, ColoredProgressBar, CommandLinkButton, CrumbEdit, Dialog, DialogButton,
    Drawer, FileDialog, FileDialogMode, FileEntry, FileFilter, FileHistory, FileSidebarKey,
    FileViewMode, FloatingButton, Frame, HeaderLine, HorizontalLine, IconButton, ImageViewer,
    IndeterminateProgressBar, InputDialog, Ipv4LineEdit, KeySequenceEdit, LicenseDialog,
    LicenseInfo, LicensePage, ListView, ProgressBar, PushButton, RadioButton, Spinner,
    SpinnerSize, SwitchButton, SwitchLineExpand, TabBar, TabItem, TickDirection, TickEffect,
    Titlebar, TitlebarMenu, TitlebarMenuItem, ToolButton, VerticalLine, WindowButton, WindowFrame,
    default_window_buttons, file_accept_text, filter_entry_indices, joined_path, scan_directory,
    titlebar_height_for, titlebar_shadow_gradient,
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
            "--screenshot" => screenshot = it.next(),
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
        // 先把指针移开避免 hover 态（T27 实测：不置顶会截到宿主窗口）。
        let _ = Command::new("wmctrl").args(["-i", "-r", &id, "-b", "add,above"]).status();
        let _ = Command::new("wmctrl").args(["-i", "-a", &id]).status();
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

/// Slider 页：选择器族陈列（T12）。
fn build_selectors_page(g: &mut Gallery, cx: &gpui_kit::App, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let cell = |w: gpui_kit::AnyElement, name: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(w)
            .child(label_caption(name, p))
    };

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
    let slider_on = slider(&g.slider_state, cx, Some(25.0));
    let slider_plain = slider(&g.slider_state2, cx, None);

    div()
        .id("selectors-page")
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Slider"))
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("开关 50×24/柄 30×24、复选/单选 16 指示器、滑条槽高 4/柄 20×24 + 刻度。"),
        )
        .child(cell(switch.into_any_element(), "DSwitchButton"))
        .child(cell(check.into_any_element(), "DCheckBox"))
        .child(
            div().flex().flex_col().gap(px(6.))
                .children(radios.map(|r| r.into_any_element()).collect::<Vec<_>>())
                .into_any_element(),
        )
        .child(cell(slider_on, "DSlider（带刻度）"))
        .child(cell(slider_plain, "DSlider"))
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
        search_edit(&g.search_state, cx).into_any_element(),
        "DSearchEdit",
    );
    let row_chooser = cell(
        file_chooser_edit("chooser", &g.chooser_state, cx, noop).into_any_element(),
        "DFileChooserEdit",
    );
    let row_spin = cell(spin_box(&g.spin_state, cx).into_any_element(), "DSpinBox");
    let row_text = cell(
        div().h(px(96.)).child(text_edit(&g.text_state)).into_any_element(),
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
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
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
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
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

/// Spinner 页：DSpinner 三尺寸 + DIndeterminateProgressbar（T13）。
fn build_spinner_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let spin_cell = |size: SpinnerSize, name: &str, p: &theme::Palette| {
        div().flex().flex_col().items_center().gap(px(4.))
            .child(Spinner::new(SharedString::from(format!("spin-{}", name))).size_class(size))
            .child(label_caption(name, p))
    };

    let spins = vec![
        spin_cell(SpinnerSize::Small, "DSpinner 16", p),
        spin_cell(SpinnerSize::Medium, "DSpinner 32", p),
        spin_cell(SpinnerSize::Large, "DSpinner 48", p),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(Spinner::new("spin-stop").size_class(SpinnerSize::Medium).running(false))
            .child(label_caption("stopped", p)),
    ];

    div()
        .id("spinner-page")
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Spinner"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("菊 3 组 × 9 档拖尾（Highlight，周期 771ms）；模糊进度 500×35：滑块 150 往返 + 光斑扫掠。"),
        )
        .child(section("DSpinner（16/32/48 + 停止）", spins, p))
        .child(section(
            "DIndeterminateProgressbar",
            vec![
                div().flex().flex_col().gap(px(4.))
                    .child(IndeterminateProgressBar::new("indeter-main"))
                    .child(label_caption("500×35（陈列基准）", p)),
                div().flex().flex_col().gap(px(4.))
                    .child(IndeterminateProgressBar::new("indeter-slim").height(16.0))
                    .child(label_caption("500×16（圆角 h/2）", p)),
            ],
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
        .width(280.0)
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
        .width(280.0)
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
        .width(280.0)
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
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ListView"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("委托背景三型（ClipCorner 首末圆角/Rounded 全圆角/NoBackground）、行高 40、margins (10,8,10,8)；可滚动列表越界回弹（位移 Δ/16，100ms InQuart 往返）。"),
        )
        .child(
            div().flex().gap(px(16.))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(scroll_list)
                    .child(label_caption("ClipCornerBackground（视口 160，滚轮滚动+边界回弹）", p)))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(rounded_list)
                    .child(label_caption("RoundedBackground（默认型）", p)))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(plain_list)
                    .child(label_caption("NoBackground", p))),
        )
        .into_any_element()
}

/// Tree 页：树视图族陈列（T16）——DHeaderView/DTreeView/DBackgroundGroup/DGroupBox。
fn build_tree_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    // DHeaderView：段高 36、1px FrameBorder 分隔、排序箭头反画（SortUp→↓）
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
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Tree"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("DBackgroundGroup（Base 色连续圆角组，垂直/水平分段）/ DGroupBox（window 色底从标题半高起，x=radius）/ DTreeView（缩进 20/级，分支 1px 折线 ›/⌄）/ DHeaderView（段高 36，排序箭头反画：SortUp→↓）。点击表头段循环排序。"),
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
                .child(label_caption("DHeaderView（点击段循环 None→Up→Down；箭头反画）", p)),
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

/// ScrollBar 页：滚动条族陈列（T17）——DScrollBar 药丸把手/DScrollArea。
fn build_scrollbar_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    // DScrollArea：360 内容 / 160 视口，滚轮滚动，右缘药丸条覆盖
    let rows: Vec<gpui_kit::AnyElement> = (1..=9)
        .map(|i| {
            div()
                .h(px(40.))
                .flex()
                .items_center()
                .px(px(10.))
                .text_size(px(14.))
                .child(gpui_kit::SharedString::from(format!("列表项 {i}")))
                .into_any_element()
        })
        .collect();
    let area = widgets::ScrollArea::new("scroll-area", &g.scroll_state, 160.0, 360.0)
        .width(280.0)
        .children(rows);

    // 独立 DScrollBar：不同视口占比（50%/20%/贴满）
    let bar = |name: &'static str, content: f64, view: f64, caption: &'static str| {
        div().flex().flex_col().gap(px(4.))
            .child(widgets::ScrollBar::new(
                gpui_kit::ElementId::Name(gpui_kit::SharedString::from(name)),
                content,
                view,
                0.0,
            ))
            .child(label_caption(caption, p))
    };

    div()
        .id("scrollbar-page")
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ScrollBar"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("DScrollBar（padding 2/把手 4，hover 12 瞬切；药丸圆角=宽/2；浅 rgba(0,0,0,.5)/深 rgba(1,1,1,.3)，1px 内描边）/ DScrollArea（竖条贴右缘覆盖内容，滚轮滚动；隐藏链路 450ms 停顿+1500ms 渐隐）。"),
        )
        .child(
            div().flex().gap(px(24.))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(area)
                    .child(label_caption("DScrollArea（滚轮滚动，右缘把手占比 44%）", p))),
        )
        .child(
            div().flex().gap(px(24.)).items_end()
                .child(bar("bar-50", 320.0, 160.0, "占比 50%"))
                .child(bar("bar-20", 800.0, 160.0, "占比 20%"))
                .child(bar("bar-full", 160.0, 160.0, "占比 1（贴满）")),
        )
        .into_any_element()
}

/// ProgressBar 页：DProgressBar / DColoredProgressBar 陈列（T13）。
fn build_progress_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let bar_row = vec![
        div().flex().flex_col().gap(px(4.))
            .child(ProgressBar::new("p-0").value(0.0))
            .child(label_caption("value 0", p)),
        div().flex().flex_col().gap(px(4.))
            .child(ProgressBar::new("p-45").value(45.0))
            .child(label_caption("value 45", p)),
        div().flex().flex_col().gap(px(4.))
            .child(ProgressBar::new("p-62").value(62.0))
            .child(label_caption("value 62", p)),
        div().flex().flex_col().gap(px(4.))
            .child(ProgressBar::new("p-100").value(100.0))
            .child(label_caption("value 100", p)),
    ];

    let text_row = vec![
        div().flex().flex_col().gap(px(4.))
            .child(
                ProgressBar::new("p-text")
                    .value(45.0)
                    .format("已下载 45%"),
            )
            .child(label_caption("setFormat（填充内 HighlightedText/外 ButtonText）", p)),
        div().flex().flex_col().gap(px(4.))
            .child(ProgressBar::new("p-disabled").value(70.0).format("禁用").disabled(true))
            .child(label_caption("disabled（文本 opacity 0.4）", p)),
    ];

    // DColoredProgressBar：阈值色替换 Highlight（<30 高亮蓝 / ≥30 绿 / ≥60 橙 / ≥90 红）
    let green = theme::DtkColor::from_hex("#00B44A").expect("green");
    let orange = theme::DtkColor::from_hex("#FFAA00").expect("orange");
    let red = theme::DtkColor::from_hex("#F04844").expect("red");
    let colored_row = vec![
        div().flex().flex_col().gap(px(4.))
            .child(
                ColoredProgressBar::new("cp-20")
                    .value(20.0)
                    .add_threshold(30.0, green)
                    .add_threshold(60.0, orange)
                    .add_threshold(90.0, red),
            )
            .child(label_caption("value 20（Highlight）", p)),
        div().flex().flex_col().gap(px(4.))
            .child(
                ColoredProgressBar::new("cp-45")
                    .value(45.0)
                    .add_threshold(30.0, green)
                    .add_threshold(60.0, orange)
                    .add_threshold(90.0, red),
            )
            .child(label_caption("value 45（绿）", p)),
        div().flex().flex_col().gap(px(4.))
            .child(
                ColoredProgressBar::new("cp-75")
                    .value(75.0)
                    .add_threshold(30.0, green)
                    .add_threshold(60.0, orange)
                    .add_threshold(90.0, red),
            )
            .child(label_caption("value 75（橙）", p)),
        div().flex().flex_col().gap(px(4.))
            .child(
                ColoredProgressBar::new("cp-95")
                    .value(95.0)
                    .add_threshold(30.0, green)
                    .add_threshold(60.0, orange)
                    .add_threshold(90.0, red),
            )
            .child(label_caption("value 95（红）", p)),
    ];

    div()
        .id("progress-page")
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ProgressBar"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("300×36 圆角 8、底 rgba(0,0,0,.1)；填充 Highlight→hue(-10)S+40L+20 渐变 + 发光阴影；阈值变色即 DColoredProgressBar。"),
        )
        .child(section("DProgressBar（0/45/62/100）", bar_row, p))
        .child(section("格式文本 / 禁用", text_row, p))
        .child(section("DColoredProgressBar（阈值 30/60/90）", colored_row, p))
        .into_any_element()
}

/// Layout 页：容器与分割线（T14）——DFrame / DHorizontalLine / DVerticalLine。
fn build_layout_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let frame = |id: &str, rounded: bool, caption: &str, p: &theme::Palette| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                Frame::new(SharedString::from(id.to_owned()))
                    .rounded(rounded)
                    .padding(10.0)
                    .child(
                        div()
                            .w(px(380.))
                            .h(px(90.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(13.))
                            .text_color(p.text_tips().to_hsla())
                            .child(if rounded {
                                "DFrame · Base 底 · FrameBorder 1px · 圆角 8"
                            } else {
                                "DFrame · frameRounded(false)"
                            }),
                    ),
            )
            .child(label_caption(caption, p))
    };

    let hline = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .w(px(402.))
        .child(HorizontalLine::new("layout-hline"))
        .child(label_caption(
            "DHorizontalLine · 1px · ObviousBackground 10%",
            p,
        ));

    let vline = div()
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
        );

    div()
        .id("layout-page")
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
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
                    "DFrame：Base 底 + FrameBorder 1px + PM_FrameRadius 8/6；\
                     DHorizontalLine / DVerticalLine：1px、ObviousBackground 10%（oracle 实测 #DFDFDF on #F8F8F8）。",
                ),
        )
        .child(section(
            "DFrame（圆角 / 直角）",
            vec![
                frame("frame-rounded", true, "frameRounded(true)", p),
                frame("frame-square", false, "frameRounded(false)", p),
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
                     标题 16px α.9 / 正文 14px α.7、按钮等分（间隙 13 = 5+3+5）。\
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
                     工具条 58（home / 返回前进 / 搜索·三视图·关闭）、侧栏 163.5（11 项，选中蓝胶囊）、\
                     图标卡片 197.5×194、页脚（计数+滑杆 / 标题 / 文件名编辑+清除 / 取消·保存 / 格式行）。",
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
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("TabBar"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child(
                "DTabBar（chameleon CE_TabBarTab）：条高 40、tab 绘制 34 高/圆角 8、宽 = 文本 + \
                 50（closable +10），选中 Highlight / hover 10% 前景 / 常态 ItemBackground；\
                 关闭钮 22 槽仅选中/hover 显示；添加钮 36×36；拖拽超过 10px 重排（预览让位）；\
                 拖入遮罩与插入闪烁 rgba(0,0,255,125)（500ms×3）。",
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
                         动作按钮高 36/24（紧凑/普通）、行内边距 8、间距 5、\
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
    let button = |id: &'static str, label: &'static str, action: Box<dyn Fn(&mut widgets::ImageViewerState)>| {
        let st = viewer.clone();
        div().flex().w(px(112.)).child(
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

    let buttons = vec![
        button("iv-fit", "适应窗口", Box::new(|s| s.fit_to_widget())),
        button("iv-normal", "1:1 视图", Box::new(|s| s.fit_normal_size())),
        button("iv-cw", "顺时针旋转", Box::new(|s| s.rotate_clockwise())),
        button("iv-ccw", "逆时针旋转", Box::new(|s| s.rotate_counterclockwise())),
        button("iv-crop-begin", "开始裁剪", Box::new(|s| s.begin_crop())),
        button("iv-crop-end", "结束裁剪", Box::new(|s| s.end_crop())),
        button("iv-reset", "复位", Box::new(|s| s.reset_all())),
    ];

    div()
        .id("imageviewer-page")
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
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
                .child(div().flex().flex_col().gap(px(8.)).children(buttons))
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
fn movie_titlebar_background() -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMG: OnceLock<Arc<gpui_kit::RenderImage>> = OnceLock::new();
    IMG.get_or_init(|| {
        let bytes = include_bytes!("../assets/movie-background.png");
        let rgba = image::load_from_memory(bytes)
            .expect("movie-background.png 解码失败")
            .to_rgba8();
        Arc::new(gpui_kit::RenderImage::new(vec![
            icons::render::to_gpui_frame(image::Frame::new(rgba)),
        ]))
    })
    .clone()
}

/// collections 的 titlebar2 图标 `movie-logo.svg`（`:/images/example/movie-logo.svg`，
/// 130×131 蓝色圆 + 播放三角）。
fn movie_logo(size: f64) -> gpui_kit::AnyElement {
    use std::sync::OnceLock;
    static IMG: OnceLock<Option<Arc<gpui_kit::RenderImage>>> = OnceLock::new();
    let image = IMG.get_or_init(|| {
        let bytes = include_bytes!("../assets/movie-logo.svg");
        icons::render::rasterize_svg(bytes, None, 128).map(|frame| {
            Arc::new(gpui_kit::RenderImage::new(vec![
                icons::render::to_gpui_frame(frame),
            ]))
        })
    });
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
/// 四只；下方 DMainWindow 用实时窗口演示：18px 圆角窗口壳 + 客户端阴影、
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
    let app_icon = || DtkIcon::from_theme("preferences-system").size(px(titlebar_icon as f32));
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
    let movie_caption = div()
        .text_size(px(16.))
        .line_height(px(24.))
        .text_color(p.text().to_hsla())
        .child("avatar(2009)108...-ndi[Team DRSD].mkv");
    let bar2 = div()
        .relative()
        .w(px(530.))
        .rounded_tl(px(widgets::WINDOW_RADIUS as f32))
        .rounded_tr(px(widgets::WINDOW_RADIUS as f32))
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
                    gpui_kit::img(movie_titlebar_background())
                        .w_full()
                        .h_full()
                        .object_fit(gpui_kit::ObjectFit::Cover),
                ),
        )
        .child(
            Titlebar::new("win-style-2")
                .icon(movie_logo(titlebar_icon))
                .left(300.0, movie_caption)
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
        .left(px((if sidebar_open { sidebar_w + 1.0 } else { 0.0 }) as f32))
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
                    "窗口壳：18px 圆角 + 1px 8% 边框 + 客户端阴影（radius 20 / offset (0,4) / α .35）。\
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
                        "已还原：18px 圆角 + 客户端阴影"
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
                .bg(p.button().to_hsla())
                .child(nav),
        );
        win_root = win_root.child(
            div()
                .absolute()
                .left(px(sidebar_w as f32))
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
                    .left(px(menu_left as f32))
                    .top(px(tb_h as f32))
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
                     窗口壳 18px 圆角、1px 8% 边框、客户端阴影 24px 边距。\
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

    let compact = cx.dtk_theme().size_mode() == SizeMode::Compact;
    let device_scale = f64::from(window.scale_factor());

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
            let mode = if *idx == 1 {
                SizeMode::Compact
            } else {
                SizeMode::Normal
            };
            DtkTheme::set_size_mode(cx, mode);
            window.refresh();
            let _ = h.update(cx, |_, cx| cx.notify());
        }
    });

    // 指标表：紧凑 / 普通两列取自 sizemode 单一真值表。
    let rows: Vec<(&str, String, String)> = vec![
        (
            "PM_FrameRadius（圆角）",
            sm::frame_radius(SizeMode::Compact).to_string(),
            sm::frame_radius(SizeMode::Normal).to_string(),
        ),
        (
            "PM_ButtonMinimizedSize（按钮/输入框高）",
            sm::button_minimized_size(SizeMode::Compact).to_string(),
            sm::button_minimized_size(SizeMode::Normal).to_string(),
        ),
        (
            "PM_SwitchButtonHandle（开关柄）",
            format!("{:?}", sm::switch_button_handle_size(SizeMode::Compact)),
            format!("{:?}", sm::switch_button_handle_size(SizeMode::Normal)),
        ),
        (
            "PM_FloatingWidgetShadow（半径/偏移/边距）",
            format!(
                "{}/{}/{}",
                sm::floating_widget_shadow_radius(SizeMode::Compact),
                sm::floating_widget_shadow_offset_y(SizeMode::Compact),
                sm::floating_widget_shadow_margins(SizeMode::Compact)
            ),
            format!(
                "{}/{}/{}",
                sm::floating_widget_shadow_radius(SizeMode::Normal),
                sm::floating_widget_shadow_offset_y(SizeMode::Normal),
                sm::floating_widget_shadow_margins(SizeMode::Normal)
            ),
        ),
        (
            "PM_LayoutMargin / Spacing",
            format!(
                "{}/{}",
                sm::layout_margin(SizeMode::Compact),
                sm::layout_spacing(SizeMode::Compact)
            ),
            format!(
                "{}/{}",
                sm::layout_margin(SizeMode::Normal),
                sm::layout_spacing(SizeMode::Normal)
            ),
        ),
        (
            "PM_SliderLength × ControlThickness",
            format!("{:?}", sm::slider_handle_size(SizeMode::Compact)),
            format!("{:?}", sm::slider_handle_size(SizeMode::Normal)),
        ),
        (
            "DLineEdit iconSize / sideButtonWidth",
            format!(
                "{}/{}",
                sm::line_edit_icon_size(SizeMode::Compact),
                sm::line_edit_side_button_width(SizeMode::Compact)
            ),
            format!(
                "{}/{}",
                sm::line_edit_icon_size(SizeMode::Normal),
                sm::line_edit_side_button_width(SizeMode::Normal)
            ),
        ),
        (
            "DTitlebar height / iconSize",
            format!(
                "{}/{}",
                sm::titlebar_height(SizeMode::Compact),
                sm::titlebar_icon_size(SizeMode::Compact)
            ),
            format!(
                "{}/{}",
                sm::titlebar_height(SizeMode::Normal),
                sm::titlebar_icon_size(SizeMode::Normal)
            ),
        ),
        (
            "DFloatingMessage icon / close",
            format!(
                "{}/{}",
                sm::message_icon_size(SizeMode::Compact),
                sm::message_close_size(SizeMode::Compact)
            ),
            format!(
                "{}/{}",
                sm::message_icon_size(SizeMode::Normal),
                sm::message_close_size(SizeMode::Normal)
            ),
        ),
        (
            "DKeyLabel minHeight（实际 max(最小, 26)）",
            sm::key_label_min_height(SizeMode::Compact).to_string(),
            sm::key_label_min_height(SizeMode::Normal).to_string(),
        ),
    ];

    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(30.))
        .border_b_1()
        .border_color(p.frame_border().to_hsla())
        .text_size(px(12.))
        .text_color(p.text_tips().to_hsla())
        .child(div().w(px(300.)).child("指标"))
        .child(div().w(px(110.)).child("紧凑"))
        .child(div().w(px(110.)).child("普通"))
        .child(div().child("当前"));

    let table = rows.into_iter().map(|(name, compact_v, normal_v)| {
        let cur = if compact { compact_v.clone() } else { normal_v.clone() };
        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(28.))
            .border_b_1()
            .border_color(p.frame_border().to_hsla())
            .text_size(px(12.))
            .text_color(p.text().to_hsla())
            .child(div().w(px(300.)).child(name.to_string()))
            .child(div().w(px(110.)).child(compact_v))
            .child(div().w(px(110.)).child(normal_v))
            .child(
                div()
                    .text_color(p.highlight().to_hsla())
                    .child(cur),
            )
    });

    let noop = |_: &gpui_kit::ClickEvent, _: &mut gpui_kit::Window, _: &mut gpui_kit::App| {};
    let samples = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(16.))
        .child(PushButton::new("sm-push", "DTK 按钮").on_click(noop))
        .child(IconButton::new("sm-icon", DtkIcon::from_theme("search")))
        .child(SwitchButton::new("sm-switch").checked(true))
        .child(ProgressBar::new("sm-progress").value(45.).width(200.))
        .child(div().w(px(220.)).child(line_edit(&g.line_state, cx)));

    let hidpi_text = format!(
        "device_scale = {device_scale:.2}x；1px 分隔线 → {} 设备像素（对齐 {:.3} 逻辑 px）；\
         16px DCI 图标 → {} px 位图（层比例 ceil(dpr) = {}）",
        sm::device_pixels(1.0, device_scale),
        sm::snap_to_device(1.0, device_scale),
        sm::icon_pixel_size(16.0, device_scale),
        sm::icon_layer_ratio(device_scale)
    );

    let note = div()
        .w(px(740.))
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(p.text_tips().to_hsla())
        .child(
            "切换后全局生效：圆角/按钮高/开关/列表边距/对话框/消息/标题栏/输入框图标等按 \
             DSizeModeHelper::element 取值；Qt collections 的 16 页基准截图均为普通模式。",
        )
        .child(div().mt(px(4.)).child(hidpi_text));

    div()
        .id("sizemode-page")
        .flex()
        .flex_col()
        .gap(px(14.))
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
        .child(header)
        .child(div().flex().flex_col().children(table))
        .child(switcher)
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
    let svg: Vec<String> = ["actions", "apps", "devices"]
        .iter()
        .flat_map(|ctx| {
            std::fs::read_dir(format!("/usr/share/icons/bloom/{ctx}"))
                .map(|rd| {
                    rd.filter_map(|e| e.ok())
                        .filter_map(|e| e.file_name().into_string().ok())
                        .filter_map(|n| n.parse::<u32>().ok().map(|_| format!("{ctx}/")))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
        .collect();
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
    // SVG 名单：优先经典动作图标，缺则扫描
    let mut svg_names: Vec<String> = vec![
        "search".into(),
        "media-eject-symbolic".into(),
        "view-list-icons".into(),
    ];
    for ctx in ["actions", "apps", "devices", "places", "status", "mimetypes"] {
        let dir = format!("/usr/share/icons/bloom/{ctx}");
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for size_dir in rd.filter_map(|e| e.ok()).map(|e| e.path()) {
                if let Ok(files) = std::fs::read_dir(&size_dir) {
                    for f in files.filter_map(|e| e.ok()) {
                        if let Some(n) = f.file_name().into_string().ok() {
                            if let Some(base) = n.strip_suffix(".svg") {
                                if !svg_names.iter().any(|x| x == base) && base.len() < 40 {
                                    svg_names.push(base.to_string());
                                }
                            }
                        }
                        if svg_names.len() >= 15 {
                            break;
                        }
                    }
                }
                if svg_names.len() >= 15 {
                    break;
                }
            }
        }
        if svg_names.len() >= 15 {
            break;
        }
    }
    svg_names.truncate(15);
    let _ = svg;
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
                .color(p.text().to_hsla())
                .into_any_element();
            cell(n, icon, p)
        })
        .collect::<Vec<_>>();

    // palette 着色演示：系统 bloom 图标的图层均无 palette 绑定（实测 0/1756），
    // 着色填充是 DTK 内置图标的机制——这里克隆真实图层并强制绑定 Foreground
    // 走 paint_layer 管线展示两种角色色。
    fn first_dci_name() -> String {
        std::fs::read_dir("/usr/share/dsg/icons/bloom")
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter_map(|e| {
                        let n = e.file_name().into_string().ok()?;
                        n.strip_suffix(".dci").map(str::to_owned)
                    })
                    .min()
                    .unwrap_or_else(|| "App".into())
            })
            .unwrap_or_else(|_| "App".into())
    }

    let demo_row = palette_demo_cells(p, &first_dci_name(), &|n, el, p| {
        cell(n, el, p).into_any_element()
    });

    gpui_kit::div()
        .id("icons-page")
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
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
                .child("系统图标：DCI（dsg/bloom）+ XDG SVG 兜底 + DCI palette 着色。"),
        )
        .child(section("DCI（dsg icons）", dci_row, p))
        .child(section("XDG SVG（/usr/share/icons/bloom）", svg_row, p))
        .child(section(
            "DCI palette 着色（克隆真实图层，强制绑定 Foreground）",
            demo_row,
            p,
        ))
        .into_any_element()
}

/// 着色演示：克隆一个真实 DCI 图层，绑定 Foreground 角色，两种角色色填充。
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

    let variants: Vec<(&str, theme::DtkColor)> = vec![
        ("Highlight", p.highlight()),
        ("TextWarning", p.text_warning()),
    ];
    variants
        .into_iter()
        .filter_map(|(label, color)| {
            let mut l = layer.clone();
            l.role = PaletteRole::Foreground;
            l.hue = 0;
            l.saturation = 0;
            l.lightness = 0;
            l.red = 0;
            l.green = 0;
            l.blue = 0;
            l.alpha = 0;
            let frames = paint_layer(
                &l,
                Some(&DciIconPalette {
                    foreground: Some(color),
                    ..Default::default()
                }),
                1.0,
            )
            .ok()?;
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
    let tick = TickEffect::new("tick-demo", move || {
        div()
            .size_full()
            .flex()
            .items_center()
            .px(px(10.))
            .bg(tick_bg)
            .text_size(px(14.))
            .text_color(tick_text_color)
            .child("DTickEffect 跑马灯：内容按 30px/s 循环滚动，两份副本首尾相接。")
            .into_any_element()
    })
    .size(360., 32.)
    .direction(tick_direction)
    .playing(tick_playing);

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
        // 进度特效族（T23）：主水波 60% 运行；第二只冻结在 6s 相位（双波层可见，
        // 截图可复现）；第三只 100% 静态（35% 字号）。
        let water_state = cx.new(|_| widgets::WaterProgressState::new().with_value(60));
        widgets::start_water_progress(&water_state, cx);
        cx.observe(&water_state, |_, _, cx| cx.notify()).detach();
        let water_frozen = cx.new(|_| {
            widgets::WaterProgressState::new()
                .with_value(99)
                .with_elapsed_ms(6000.0)
        });
        let water_done = cx.new(|_| {
            widgets::WaterProgressState::new()
                .with_value(100)
                .with_elapsed_ms(9000.0)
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
            search_state: mk_input("搜索", window, cx),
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
            scroll_state: cx.new(|_| widgets::ScrollAreaState::default()),
            alert_line,
            alert_spin,
            tabbar_state: cx.new(|_| widgets::TabBarState::demo()),
            viewer_state: cx.new(|_| {
                let mut state = widgets::ImageViewerState::new();
                if let Some(image) = load_sample_image() {
                    state.set_image(image);
                }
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
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::div;
        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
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
            build_effects_page(self, cx, &p)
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
                .child(caption("DTipLabel · T7=13px · TextTips 60% · 宽 = 文本 + 8")),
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
                .child("DToolTip（DTipLabel）：T7 字号、TextTips 60%、无边框、平台窗口圆角 8/6（紧凑/普通）、约 2s 延迟出现。DArrowRectangle：四向尖角 popup，radius 3、箭头 12×8/16×16、1px rgba(0,0,0,.1) 描边、阴影 blur 20 offset (0,5)。"),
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
