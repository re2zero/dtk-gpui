//! gallery —— Qt `collections` 示例的 1:1 复刻（验收基准）。
//!
//! 壳层直接复用 widgets 库的窗口实现（`WindowFrame` + `Titlebar`，即
//! DMainWindow 那套）；主题切换、关于、退出放在标题栏菜单里。页面按组件
//! 拆分到 `pages/`（一页一模块），本文件只负责启动参数与应用装配。
//!
//! 用法：
//!   cargo run -p gallery
//!   cargo run -p gallery -- --page Slider [--dark|--system] [--compact]
//!   cargo run -p gallery -- --page SizeMode --scale 2   # HiDPI 2x
//!   cargo run -p gallery -- --screenshot /tmp/out.png   # 渲染后离屏截图并退出

mod app;
mod assets;
mod capture;
mod lcd_raster;
mod pages;
mod prelude;
mod shell;
mod system_theme;
mod ui;

use crate::capture::{capture_and_exit, WIN_TITLE, SCREENSHOT_MODE};
use crate::pages::{EXTRA_PAGES, PAGES};
use app::{Gallery, ThemeMode};
use gpui_kit::prelude::*;
use gpui_kit::{
    px, size, Bounds, SharedString, TitlebarOptions, WindowBackgroundAppearance, WindowBounds,
    WindowDecorations, WindowOptions,
};
use icons::DtkIconState;
use theme::{DtkTheme, FontConfig};

fn main() {
    let mut dark = false;
    let mut system = false;
    let mut compact = false;
    let mut scale: Option<f64> = None;
    let mut screenshot: Option<String> = None;
    let mut page: Option<String> = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dark" => dark = true,
            "--system" => system = true,
            "--compact" => compact = true,
            "--scale" => scale = it.next().and_then(|v| v.parse().ok()),
            "--screenshot" => {
                screenshot = it.next();
                SCREENSHOT_MODE.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            "--page" => page = it.next(),
            other => eprintln!(
                "未知参数 {other}（--page <Name> / --dark / --system / --compact / --scale <dpr> / --screenshot <path>）"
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
    // 主题模式：--dark 优先；--system 跟随系统（DConfig/GNOME/GTK 回退）；
    // 缺省浅色，保证 oracle/回归截图可复现。
    let theme_mode = if dark {
        ThemeMode::Dark
    } else if system {
        ThemeMode::System
    } else {
        ThemeMode::Light
    };
    let color_type = theme_mode.color_type();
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
            // T7：视觉基准字体改为应用级注入（库默认系统字体，不再硬编码）。
            // Noto Sans CJK SC 是 Linux 逐像素基准的显式字体环境
            // （DTK_FIDELITY_FONT 语义；跨平台由 FontConfig.family 覆盖）。
            DtkTheme::set_font(
                cx,
                FontConfig {
                    family: Some(std::env::var("DTK_FIDELITY_FONT")
                        .unwrap_or_else(|_| "Noto Sans CJK SC".into())
                        .into()),
                    ..FontConfig::system()
                },
            );
            // T19/T21：文案走 i18n；默认 zh-CN（DTK 视觉 oracle 基线），
            // DTK_LOCALE 环境变量可覆盖（--locale 参数在 T21 接入 CLI）。
            widgets::i18n::set_locale(&std::env::var("DTK_LOCALE").unwrap_or_else(|_| "zh-CN".into()));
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
                // 标题栏由 gallery 自己绘制（widgets::Titlebar），X11 上请求
                // 客户端装饰；无合成器时 gpui 会回退服务端装饰。
                window_decorations: Some(WindowDecorations::Client),
                // 客户端装饰的圆角靠 WindowFrame 的 rounded + overflow_hidden
                // 裁切实现；窗口表面本身必须透明，否则圆角外仍是窗口的默认
                // 不透明底色（看上去是"圆角里套了个方块"）。
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            };
            // 关键：直接用 `App::open_window` 而不是 `gpui_kit::open_window`。
            // 后者会再包一层 gpui-base `Root`，gpui-component 的 Root 插件会给
            // 窗口套上 `WindowBorder`（20px 透明边距 + 主题 18px 圆角 + 自己的
            // 边框/阴影）——对 DTK 窗口壳是多余的一层，四角会与
            // `widgets::WindowFrame` 的 12px 圆角叠成两道弧线（"叠加了多层"）。
            // DTK 的 DMainWindow 本身就是顶层壳，WindowFrame 直接作为根视图。
            cx.open_window(options, |window, cx| {
                cx.new(|cx| Gallery::new(selected, theme_mode, window, cx))
            })
            .expect("failed to open gallery window");

            if let Some(path) = screenshot {
                capture_and_exit(path);
            }
        });
}
