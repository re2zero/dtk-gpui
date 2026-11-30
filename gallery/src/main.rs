//! gallery —— Qt `collections` 示例的 1:1 复刻（验收基准）。
//!
//! 壳层：主窗口 + DTK 风格侧边导航（Highlight 选中条）+ 标题栏浅/深切换 +
//! 16 页路由占位。控件本体由 widgets crate 逐族实现后接入各页（T10+）。
//!
//! 用法：
//!   cargo run -p gallery
//!   cargo run -p gallery -- --page Slider [--dark]
//!   cargo run -p gallery -- --screenshot /tmp/out.png   # 渲染后离屏截图并退出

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
    BackgroundType, ButtonBox, ButtonBoxButton, CheckBox, ColoredProgressBar, CommandLinkButton,
    Dialog, DialogButton, FloatingButton, Frame, HorizontalLine, IconButton,
    IndeterminateProgressBar, InputDialog, ListView, ProgressBar, PushButton, RadioButton, Spinner,
    SpinnerSize, SwitchButton, ToolButton, VerticalLine,
};

/// 与 Qt collections 侧边栏一致的 16 页。
const PAGES: [&str; 16] = [
    "Button", "Edit", "Slider", "Menu", "ListView", "Window", "ToolTip", "Spinner", "Dialog",
    "ProgressBar", "Layout", "ScrollBar", "RubberBand", "Widget", "LCDNumber", "ImageViewer",
];

/// gallery 额外页：系统图标陈列、树视图族（不属于 Qt collections 的 16 页回归范围）。
const EXTRA_PAGES: [&str; 2] = ["Icons", "Tree"];

const WIN_TITLE: &str = "dtk-gpui gallery";

fn main() {
    let mut dark = false;
    let mut screenshot: Option<String> = None;
    let mut page: Option<String> = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dark" => dark = true,
            "--screenshot" => screenshot = it.next(),
            "--page" => page = it.next(),
            other => eprintln!("未知参数 {other}（--page <Name> / --dark / --screenshot <path>）"),
        }
    }
    let color_type = if dark { ColorType::Dark } else { ColorType::Light };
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
            DtkTheme::init(cx, color_type);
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
            std::process::exit(1);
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

        let _ = std::fs::remove_file(&path);
        let ok = Command::new("scrot")
            .args(["-a", &format!("{x},{y},{w},{h}"), &path])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            eprintln!("[gallery] scrot 截图失败");
            std::process::exit(1);
        }
        println!("[gallery] 已保存截图：{path}");
        std::process::exit(0);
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

/// Dialog 页：DDialog（图标/内容/三按钮类型）+ DInputDialog（T14）。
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

    div()
        .id("dialog-page")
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
                    "DDialog：宽 380、标题栏 50 + 关闭钮（50 热区 / 12 图标）、标题 16px α.9 / 正文 14px α.7、\
                     按钮等分（间隙 13 = 5+3+5）。DInputDialog：+10px 间距 + DLineEdit + 取消/确定。",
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
                )),
        )
        .into_any_element()
}

/// Qt collections 对应页的占位（控件本体 T10+ 接入）。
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
        let sidebar = gpui_kit::div()
            .flex()
            .flex_col()
            .w(px(200.))
            .flex_shrink_0()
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
        } else if sel == PAGES.len() {
            build_icons_page(&p)
        } else if sel == PAGES.len() + 1 {
            build_tree_page(self, &p)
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
