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
use std::sync::Arc;
use image::Frame as ImageFrame;
use gpui_kit::{
    px, size, Bounds, Context, IntoElement, Render, SharedString, TitlebarOptions, Window,
    WindowBounds, WindowOptions,
};
use icons::{DciIconPalette, DtkIcon, DtkIconState};
use theme::{ActiveDtkTheme, ColorType, DtkTheme};

/// 与 Qt collections 侧边栏一致的 16 页。
const PAGES: [&str; 16] = [
    "Button", "Edit", "Slider", "Menu", "ListView", "Window", "ToolTip", "Spinner", "Dialog",
    "ProgressBar", "Layout", "ScrollBar", "RubberBand", "Widget", "LCDNumber", "ImageViewer",
];

/// gallery 额外页：系统图标陈列（不属于 Qt collections 的 16 页回归范围）。
const EXTRA_PAGES: [&str; 1] = ["Icons"];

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
            let el = gpui_kit::img(Arc::new(gpui_kit::RenderImage::new(vec![ImageFrame::new(frame.image)])))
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

        // 内容区
        let content = if sel < PAGES.len() {
            build_placeholder_page(sel, &p)
        } else {
            build_icons_page(&p)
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
