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

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::*;
use gpui_kit::{
    px, size, Bounds, Context, IntoElement, Render, SharedString, TitlebarOptions, Window,
    WindowBounds, WindowOptions,
};
use theme::{ActiveDtkTheme, ColorType, DtkTheme};

/// 与 Qt collections 侧边栏一致的 16 页。
const PAGES: [&str; 16] = [
    "Button", "Edit", "Slider", "Menu", "ListView", "Window", "ToolTip", "Spinner", "Dialog",
    "ProgressBar", "Layout", "ScrollBar", "RubberBand", "Widget", "LCDNumber", "ImageViewer",
];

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
        .and_then(|p| PAGES.iter().position(|n| n.eq_ignore_ascii_case(&p)))
        .unwrap_or(0);

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            DtkTheme::init(cx, color_type);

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
            gpui_kit::open_window(options, cx, |_window, cx| {
                cx.new(|cx| Gallery::new(selected, cx))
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
}

impl Gallery {
    fn new(selected: usize, cx: &mut Context<Self>) -> Self {
        Self {
            selected,
            handle: cx.entity().downgrade(),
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
        let sel = self.selected;
        let nav_handle = self.handle.clone();

        // 标题栏中央的浅/深切换（对应 collections 的 DButtonBox）
        let light_btn = {
            let b = Button::new("mode-light").label("浅色模式").compact();
            if dark { b } else { b.primary() }
        };
        let dark_btn = {
            let b = Button::new("mode-dark").label("深色模式").compact();
            if dark { b.primary() } else { b }
        };
        let switch = gpui_kit::div()
            .flex()
            .flex_row()
            .items_center()
            .gap_px()
            .child(light_btn.on_click({
                let h = self.handle.clone();
                move |_, _, cx| {
                    let _ = h.update(cx, |g, cx| g.set_mode(false, cx));
                }
            }))
            .child(dark_btn.on_click({
                let h = self.handle.clone();
                move |_, _, cx| {
                    let _ = h.update(cx, |g, cx| g.set_mode(true, cx));
                }
            }));

        // 侧边导航：DTK 列表选中条（Highlight 圆角底 + HighlightedText）
        let sidebar = gpui_kit::div()
            .flex()
            .flex_col()
            .w(px(200.))
            .flex_shrink_0()
            .py(px(6.))
            .bg(p.window().to_hsla())
            .children(PAGES.iter().enumerate().map(|(i, name)| {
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
            }));

        // 内容区：页面标题 + 描述列（Qt collections 左列描述的占位）
        let content = gpui_kit::div()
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
            );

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
