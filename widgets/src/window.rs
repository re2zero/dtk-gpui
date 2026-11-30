//! DTK 主窗口与标题栏（T25）——DTitlebar / DMainWindow 窗口壳。
//!
//! 真值来源：dtkwidget `dtitlebar.cpp` / `dmainwindow.cpp` / `dstyle.cpp` /
//! `dshadowline.cpp` + 本机 DTK 6.7 X11 oracle 逐像素实测（light/dark，
//! 窗口 2064×828 @1x）。
//!
//! - **DTitlebar**：高 50（紧凑 40，`DSizeModeHelper::element(40, 50)`；
//!   DConfig `titlebarHeight` 0<v≤100 时覆盖）。Base 底；左侧图标 32×32
//!   （`element(24, 32)`，DIconButton 槽 48 宽，oracle 图标原点 (10, 9)）；
//!   可选侧边栏开合钮 48×48（DCI `window_sidebar`，oracle 字形 14×12）。
//!   中央区按 `updateCenterArea`：整条标题栏居中、左右各留
//!   max(左区宽, 右区宽)；标题 16px / Text 70%。右侧按钮区每钮
//!   titlebarHeight×titlebarHeight（50×50）且右缘贴窗口：菜单 / 最小化 /
//!   最大化（最大化后画 `window_restore`）/ 关闭；全屏时插 `window_quit_full`。
//! - **窗口三键绘制**：字形是 DCI `window_*`（dtkwidget 内嵌 3x webp 图层，
//!   图层 role=Foreground → 按前景色着色；本模块把图层内嵌到
//!   `widgets/assets/window/*.webp`）。oracle 字形尺寸：菜单 12×11、
//!   最小化 12×1、最大化 12×9、恢复 13×11、关闭 10×10（均居中于 50 盒）。
//!   非 hover 时背景透明、字形 ButtonText（70% 前景）；hover/press 背景 =
//!   10% 前景色（light #E5E5E5 / dark #3E3E3E，oracle 实测 229/61）；
//!   press 时字形改画 Highlight（oracle 蓝 #1F6EE7 = 本机 accent）。
//! - **标题栏阴影**（DShadowLine）：20px 竖向渐变（SVG 峰值 .03 light /
//!   .10 dark；oracle 合成后实测 ≈.055 / .12）；分隔线 1px 10% 前景色
//!   （light #E5E5E5 / dark 10% 白，默认隐藏，collections 显式开启）。
//! - **DMainWindow 窗口壳**：PM_TopLevelWindowRadius 18（compact 同值）、
//!   边框 1px（`DMainWindow::init` 亮度反转色 alpha .08 → light 黑 8% /
//!   dark 白 8%）、客户端阴影（PM_Shadow…由 DXcb 合成：radius 20、
//!   offset (0, 4)、normal α .35 / active α .6），四周留 24px 透明边距
//!   （gpui 元素外的阴影必须由元素自己画）。最大化/全屏：圆角与阴影消失。
//! - **全屏自动隐藏**（`setAutoHideOnFullscreen`）：全屏时标题栏高 0；
//!   鼠标 y<2 时恢复、y>标题栏高时收起（`eventFilter` 的 HoverMove 分支）。
//! - **QMenu（标题栏菜单）**：Window 底、1px 8% 前景边框、radius 8；面板
//!   上下 padding 8、项高 32、项左右内缩 6；文本 16px **纯黑/纯白**
//!   （oracle 实测，非 70% Text）；文本左边距 27、右边距 23（给子菜单箭头
//!   留位，oracle 面板宽 = 文本 + 64）；hover 高亮 Highlight +
//!   HighlightedText；分隔线 2px 10% 前景（宽同项）；子菜单箭头 4×9。
//!
//! 已知简化：标题栏拖拽移动窗口不做（gpui 元素内模拟无意义）；窗口阴影
//! 用 BoxShadow 近似 DXcb 合成阴影；侧边栏模糊底（BehindWindowBlend）用
//! Button 色平替（真实观感依赖壁纸）；菜单不做子菜单展开。

use std::collections::HashMap;
use std::io::Cursor;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, img, linear_color_stop, linear_gradient, point, px, AnyElement, App, BoxShadow,
    ElementId, IntoElement, MouseButton, ObjectFit, PathBuilder, RenderImage, RenderOnce,
    SharedString, Window,
};
use image::ImageDecoder as _;
use theme::color::DtkColor;
use theme::palette::Palette;
use theme::state::SizeMode;
use theme::ActiveDtkTheme;

use crate::buttons::child_id;
use crate::flags::{read_flag, set_flag};

// ---------------------------------------------------------------------------
// 规格常量（dstyle.cpp / dtitlebar.cpp / dshadowline.cpp + oracle）
// ---------------------------------------------------------------------------

/// DTitlebar 高：普通模式（dtitlebar `element(40, 50)`）。
pub const TITLEBAR_HEIGHT: f64 = 50.0;
/// DTitlebar 高：紧凑模式。
pub const TITLEBAR_HEIGHT_COMPACT: f64 = 40.0;
/// 标题栏图标尺寸：普通模式（`DefaultIconHeight` = `element(24, 32)`）。
pub const TITLEBAR_ICON_SIZE: f64 = 32.0;
/// 标题栏图标尺寸：紧凑模式。
pub const TITLEBAR_ICON_SIZE_COMPACT: f64 = 24.0;
/// 图标的 DIconButton 布局槽宽（32 图标 + 2×PM_ButtonMargin 8）。
pub const TITLEBAR_ICON_SLOT: f64 = 48.0;
/// 侧边栏开合钮尺寸（`DefaultExpandButtonHeight` = 48）。
pub const TITLEBAR_SIDEBAR_BUTTON: f64 = 48.0;
/// 标题字号（应用默认字体，oracle 16px）。
pub const TITLEBAR_FONT_SIZE: f64 = 16.0;
/// 标题行高（16px 字体的 QLabel 行高 ≈ 24）。
pub const TITLEBAR_LINE_HEIGHT: f64 = 24.0;
/// 标题栏按钮 hover/press 叠层 alpha（`QColor(0,0,0,255*0.1)` / 白 10%）。
pub const WINDOW_BUTTON_OVERLAY_ALPHA: f64 = 0.10;
/// 顶窗圆角（PM_TopLevelWindowRadius，compact 同值）。
pub const WINDOW_RADIUS: f64 = 18.0;
/// 顶窗边框宽（DXcb borderWidth 默认 1）。
pub const WINDOW_BORDER_WIDTH: f64 = 1.0;
/// 顶窗边框 alpha（`DMainWindow::init` 亮度反转色 alpha .08）。
pub const WINDOW_BORDER_ALPHA: f64 = 0.08;
/// 客户端阴影模糊半径（DXcb 默认 shadowRadius 20）。
pub const WINDOW_SHADOW_RADIUS: f64 = 20.0;
/// 客户端阴影 y 偏移（DXcb 默认 shadowOffset (0, 4)）。
pub const WINDOW_SHADOW_OFFSET_Y: f64 = 4.0;
/// 客户端阴影 alpha（`SHADOW_COLOR_NORMAL` 35%；激活 60%）。
pub const WINDOW_SHADOW_ALPHA: f64 = 0.35;
/// 客户端阴影 alpha：窗口激活（`SHADOW_COLOR_ACTIVE`）。
pub const WINDOW_SHADOW_ALPHA_ACTIVE: f64 = 0.60;
/// 窗口阴影预留边距（shadowRadius + shadowOffset）。
pub const WINDOW_SHADOW_MARGIN: f64 = 24.0;
/// 标题栏分隔线 alpha（DStyle 10% 前景；oracle light 229 / dark 59）。
pub const TITLEBAR_SEPARATOR_ALPHA: f64 = 0.10;
/// 标题栏阴影高度（DShadowLine 的 20px 渐变贴图）。
pub const TITLEBAR_SHADOW_HEIGHT: f64 = 20.0;
/// 标题栏阴影峰值 alpha：light（oracle 合成后 ≈5.5%）。
pub const TITLEBAR_SHADOW_ALPHA_LIGHT: f64 = 0.055;
/// 标题栏阴影峰值 alpha：dark（oracle 合成后 ≈12%）。
pub const TITLEBAR_SHADOW_ALPHA_DARK: f64 = 0.12;
/// 菜单面板圆角（oracle 角部曲线 ≈8）。
pub const MENU_RADIUS: f64 = 8.0;
/// 菜单面板边框 alpha（oracle light 222/248 → ≈8%；dark 53/40 → ≈6%）。
pub const MENU_BORDER_ALPHA: f64 = 0.08;
/// 菜单项高（oracle 高亮块 32）。
pub const MENU_ITEM_HEIGHT: f64 = 32.0;
/// 菜单面板上下 padding（oracle 首项 top − 面板内缘 = 8）。
pub const MENU_PADDING_Y: f64 = 8.0;
/// 菜单项左右内缩（oracle 高亮块距面板内缘 6）。
pub const MENU_ITEM_MARGIN_X: f64 = 6.0;
/// 菜单项文本左边距（oracle 文本 x − 项左缘 = 27）。
pub const MENU_TEXT_INSET: f64 = 27.0;
/// 菜单项文本右边距（给子菜单箭头留位；面板宽 = 文本 + 64）。
pub const MENU_TEXT_RIGHT: f64 = 23.0;
/// 菜单字号（应用默认字体，oracle 16px）。
pub const MENU_FONT_SIZE: f64 = 16.0;
/// 菜单项行高。
pub const MENU_LINE_HEIGHT: f64 = 24.0;
/// 菜单分隔线高度（oracle 2px）。
pub const MENU_SEPARATOR_HEIGHT: f64 = 2.0;
/// 菜单分隔线 alpha（oracle 227/251 ≈ 9.5%）。
pub const MENU_SEPARATOR_ALPHA: f64 = 0.10;
/// 子菜单箭头尺寸（oracle 4×9 折线）。
pub const MENU_ARROW_WIDTH: f64 = 8.0;
/// 子菜单箭头高度。
pub const MENU_ARROW_HEIGHT: f64 = 10.0;

// ---------------------------------------------------------------------------
// 纯函数：尺寸与几何
// ---------------------------------------------------------------------------

/// 标题栏高度（普通 50 / 紧凑 40）。
pub fn titlebar_height_for(mode: SizeMode) -> f64 {
    crate::sizemode::titlebar_height(mode)
}

/// DConfig `org.deepin.dtk.preference/titlebarHeight` 语义：
/// 0<v≤100 时取配置值，否则按尺寸模式回退。
pub fn titlebar_height_with_setting(mode: SizeMode, setting: Option<i32>) -> f64 {
    match setting {
        Some(v) if v > 0 && v <= 100 => v as f64,
        _ => titlebar_height_for(mode),
    }
}

/// 标题栏图标尺寸（普通 32 / 紧凑 24）。
pub fn titlebar_icon_size_for(mode: SizeMode) -> f64 {
    crate::sizemode::titlebar_icon_size(mode)
}

/// 窗口按钮边长 = 标题栏高（`updateTitleBarSize` 把 iconSize 设为
/// titlebarHeight×titlebarHeight，sizeHint 同值）。
pub fn window_button_size_for(mode: SizeMode) -> f64 {
    titlebar_height_for(mode)
}

/// 窗口圆角：最大化/全屏时为 0（DXcb 取消圆角），否则 18。
pub fn window_radius_for(_mode: SizeMode, maximized: bool, fullscreen: bool) -> f64 {
    if maximized || fullscreen { 0.0 } else { WINDOW_RADIUS }
}

/// 窗口壳几何：(圆角, 阴影边距, 是否画阴影)。
///
/// 最大化/全屏时圆角与阴影消失；最大化时保留边距以免模拟窗口跳变。
pub fn window_shell_metrics(radius: f64, maximized: bool, fullscreen: bool) -> (f64, f64, bool) {
    if fullscreen {
        (0.0, 0.0, false)
    } else if maximized {
        (0.0, WINDOW_SHADOW_MARGIN, false)
    } else {
        (radius, WINDOW_SHADOW_MARGIN, true)
    }
}

/// `updateCenterArea`：中央区两侧内缩 = max(0, 对侧宽 − 本侧宽)，
/// 从而中央区始终居中于**整条**标题栏。
pub fn titlebar_center_insets(left_width: f64, right_width: f64) -> (f64, f64) {
    (
        (right_width - left_width).max(0.0),
        (left_width - right_width).max(0.0),
    )
}

/// 左区宽：图标槽 + 侧边栏钮 + 自定义控件声明宽之和。
pub fn titlebar_left_width(has_icon: bool, has_sidebar_toggle: bool, extra: f64) -> f64 {
    let mut w = extra;
    if has_icon {
        w += TITLEBAR_ICON_SLOT;
    }
    if has_sidebar_toggle {
        w += TITLEBAR_SIDEBAR_BUTTON;
    }
    w
}

/// 右区宽：按钮数 × 按钮边长 + 自定义控件声明宽之和。
pub fn titlebar_right_width(button_count: usize, button_size: f64, extra: f64) -> f64 {
    extra + button_count as f64 * button_size
}

/// 菜单面板高度 = 2 边框 + 2 padding + 项数×32 + 分隔线数×2。
pub fn menu_height_for(item_count: usize, separator_count: usize) -> f64 {
    2.0 * WINDOW_BORDER_WIDTH
        + 2.0 * MENU_PADDING_Y
        + item_count as f64 * MENU_ITEM_HEIGHT
        + separator_count as f64 * MENU_SEPARATOR_HEIGHT
}

/// 菜单面板宽度 = 文本宽 + 左边距 27 + 右边距 23 + 2 项内缩 6 + 2 边框
/// （oracle：文本 130 → 面板 194）。
pub fn menu_width_for_text(text_width: f64) -> f64 {
    text_width + MENU_TEXT_INSET + MENU_TEXT_RIGHT + 2.0 * MENU_ITEM_MARGIN_X
        + 2.0 * WINDOW_BORDER_WIDTH
}

/// 菜单弹出位置：与菜单按钮左对齐，越界时收进窗口（Qt 按屏幕收）。
pub fn menu_rect(
    anchor_x: f64,
    anchor_y: f64,
    width: f64,
    height: f64,
    window_width: f64,
    window_height: f64,
) -> (f64, f64) {
    (
        anchor_x.clamp(0.0, (window_width - width).max(0.0)),
        anchor_y.clamp(0.0, (window_height - height).max(0.0)),
    )
}

// ---------------------------------------------------------------------------
// 纯函数：颜色
// ---------------------------------------------------------------------------

fn overlay(color: DtkColor, alpha: f64) -> DtkColor {
    DtkColor { a: alpha, ..color }
}

/// 10% 前景色叠层（light 黑 / dark 白）。
pub fn fg_overlay(p: &Palette, alpha: f64) -> DtkColor {
    let base = match p.color_type {
        theme::ColorType::Dark => DtkColor::from_rgba8(255, 255, 255, 255),
        _ => DtkColor::from_rgba8(0, 0, 0, 255),
    };
    overlay(base, alpha)
}

/// 顶窗边框色：亮度反转色 8%（light 黑 / dark 白）。
pub fn window_border_color(p: &Palette) -> DtkColor {
    fg_overlay(p, WINDOW_BORDER_ALPHA)
}

/// `DMainWindow::titlebarShadow`（DShadowLine）峰值 alpha。
pub fn titlebar_shadow_alpha(p: &Palette) -> f64 {
    match p.color_type {
        theme::ColorType::Dark => TITLEBAR_SHADOW_ALPHA_DARK,
        _ => TITLEBAR_SHADOW_ALPHA_LIGHT,
    }
}

/// 标题栏阴影渐变（上浓下淡）。
pub fn titlebar_shadow_gradient(p: &Palette) -> gpui_kit::Background {
    let peak = fg_overlay(p, titlebar_shadow_alpha(p));
    // gpui 的角度语义：0° 指向顶部（首色标在底部），180° 才是上浓下淡。
    linear_gradient(
        180.0,
        linear_color_stop(peak.to_hsla(), 0.0),
        linear_color_stop(overlay(peak, 0.0).to_hsla(), 1.0),
    )
}

/// 标题栏分隔线（DStyle 10% 前景）。
pub fn titlebar_separator_color(p: &Palette) -> DtkColor {
    fg_overlay(p, TITLEBAR_SEPARATOR_ALPHA)
}

/// 窗口按钮 hover/press 背景（10% 前景；未交互返回 None）。
pub fn window_button_background(p: &Palette, hovered: bool, pressed: bool) -> Option<DtkColor> {
    if hovered || pressed {
        Some(fg_overlay(p, WINDOW_BUTTON_OVERLAY_ALPHA))
    } else {
        None
    }
}

/// 窗口按钮字形色：press 时 Highlight（`PE_IconButtonIcon` 的 Sunken 分支）。
pub fn window_button_glyph_color(p: &Palette, pressed: bool) -> DtkColor {
    if pressed { p.highlight() } else { p.button_text() }
}

/// 菜单文本色：oracle 实测纯黑/纯白（QMenu 弹窗不用 70% Text）。
pub fn menu_text_color(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => DtkColor::from_rgba8(255, 255, 255, 255),
        _ => DtkColor::from_rgba8(0, 0, 0, 255),
    }
}

/// 菜单边框色。
pub fn menu_border_color(p: &Palette) -> DtkColor {
    fg_overlay(p, MENU_BORDER_ALPHA)
}

/// 菜单分隔线色。
pub fn menu_separator_color(p: &Palette) -> DtkColor {
    fg_overlay(p, MENU_SEPARATOR_ALPHA)
}

/// 窗口客户端阴影。
pub fn window_box_shadow(active: bool) -> BoxShadow {
    let alpha = if active {
        WINDOW_SHADOW_ALPHA_ACTIVE
    } else {
        WINDOW_SHADOW_ALPHA
    };
    BoxShadow {
        color: DtkColor::rgba(0.0, 0.0, 0.0, alpha).to_hsla(),
        offset: point(px(0.), px(WINDOW_SHADOW_OFFSET_Y as f32)),
        blur_radius: px(WINDOW_SHADOW_RADIUS as f32),
        spread_radius: px(0.),
        inset: false,
    }
}

/// 菜单浮层阴影（低 alpha 大模糊，oracle 边缘 ≈5% 黑）。
pub fn menu_box_shadow() -> BoxShadow {
    BoxShadow {
        color: DtkColor::rgba(0.0, 0.0, 0.0, 0.10).to_hsla(),
        offset: point(px(0.), px(2.)),
        blur_radius: px(18.),
        spread_radius: px(0.),
        inset: false,
    }
}

// ---------------------------------------------------------------------------
// 窗口字形（DCI window_* 内嵌图层）
// ---------------------------------------------------------------------------

/// 标题栏/窗口按钮字形（dtkwidget `assets/icons/bloom/window_*.dci` 的
/// light 图层；dark 在 DCI 中是 symlink 到 light，着色由调色板完成）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowGlyph {
    Close,
    Maximize,
    Minimize,
    Menu,
    Restore,
    QuitFull,
    Sidebar,
}

impl WindowGlyph {
    pub fn dci_name(self) -> &'static str {
        match self {
            Self::Close => "window_close",
            Self::Maximize => "window_maximize",
            Self::Minimize => "window_minimize",
            Self::Menu => "window_menu",
            Self::Restore => "window_restore",
            Self::QuitFull => "window_quit_full",
            Self::Sidebar => "window_sidebar",
        }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Close => include_bytes!("../assets/window/window_close.webp"),
            Self::Maximize => include_bytes!("../assets/window/window_maximize.webp"),
            Self::Minimize => include_bytes!("../assets/window/window_minimize.webp"),
            Self::Menu => include_bytes!("../assets/window/window_menu.webp"),
            Self::Restore => include_bytes!("../assets/window/window_restore.webp"),
            Self::QuitFull => include_bytes!("../assets/window/window_quit_full.webp"),
            Self::Sidebar => include_bytes!("../assets/window/window_sidebar.webp"),
        }
    }

    /// 字形墨迹尺寸（oracle 50 盒内实测，1x px）。
    pub fn ink_size(self) -> (f64, f64) {
        match self {
            Self::Close => (10.0, 10.0),
            Self::Maximize => (12.0, 9.0),
            Self::Minimize => (12.0, 1.0),
            Self::Menu => (12.0, 11.0),
            Self::Restore => (13.0, 11.0),
            Self::QuitFull => (12.0, 12.0),
            Self::Sidebar => (14.0, 12.0),
        }
    }

    /// DCI 图层画布（3x，150×150）。
    pub const CANVAS: u32 = 150;
}

/// 解码内嵌字形图层（未着色，R 通道为黑、alpha 为蒙版）。
pub fn decode_glyph(glyph: WindowGlyph) -> Option<image::RgbaImage> {
    let decoder = image::codecs::webp::WebPDecoder::new(Cursor::new(glyph.bytes())).ok()?;
    let (w, h) = decoder.dimensions();
    let mut buf = vec![0u8; decoder.total_bytes() as usize];
    decoder.read_image(&mut buf).ok()?;
    image::RgbaImage::from_raw(w, h, buf)
}

/// SourceIn 着色：rgb 全部替换为前景色，alpha = 蒙版 × 前景 alpha
/// （等价 `DDciIconPrivate::paint` 的单层着色）。
pub fn tint_glyph(mut image: image::RgbaImage, color: DtkColor) -> image::RgbaImage {
    for px in image.pixels_mut() {
        let mask = px.0[3] as f64 / 255.0;
        px.0 = [
            (color.r * 255.0).round() as u8,
            (color.g * 255.0).round() as u8,
            (color.b * 255.0).round() as u8,
            (mask * color.a * 255.0).round() as u8,
        ];
    }
    image
}

/// 着色后的字形 GPUI 图像（按 (字形, 颜色) 全局缓存）。
pub fn glyph_image(glyph: WindowGlyph, color: DtkColor) -> Option<Arc<RenderImage>> {
    type Key = (WindowGlyph, u32, u32, u32, u32);
    static CACHE: OnceLock<Mutex<HashMap<Key, Arc<RenderImage>>>> = OnceLock::new();
    let key = (
        glyph,
        (color.r * 255.0).round() as u32,
        (color.g * 255.0).round() as u32,
        (color.b * 255.0).round() as u32,
        (color.a * 255.0).round() as u32,
    );
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return Some(hit);
    }
    let image = tint_glyph(decode_glyph(glyph)?, color);
    let render = Arc::new(RenderImage::new(vec![icons::render::to_gpui_frame(
        image::Frame::new(image),
    )]));
    if let Ok(mut m) = cache.lock() {
        m.insert(key, render.clone());
    }
    Some(render)
}

/// 字形元素：画在 `size`×`size` 的盒子里（DCI 画布按盒缩放到 iconSize）。
fn glyph_element(glyph: WindowGlyph, color: DtkColor, size: f64) -> AnyElement {
    match glyph_image(glyph, color) {
        Some(image) => img(image)
            .w(px(size as f32))
            .h(px(size as f32))
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
        None => div().w(px(size as f32)).h(px(size as f32)).into_any_element(),
    }
}

// ---------------------------------------------------------------------------
// 标题栏按钮
// ---------------------------------------------------------------------------

/// 标题栏窗口按钮（顺序 = Qt buttonLayout 的添加顺序）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowButton {
    Menu,
    Min,
    Max,
    /// 全屏时的退出全屏按钮（`DWindowQuitFullButton`，只在全屏显示）。
    QuitFull,
    Close,
}

impl WindowButton {
    fn glyph(self, maximized: bool) -> WindowGlyph {
        match self {
            Self::Menu => WindowGlyph::Menu,
            Self::Min => WindowGlyph::Minimize,
            Self::Max if maximized => WindowGlyph::Restore,
            Self::Max => WindowGlyph::Maximize,
            Self::QuitFull => WindowGlyph::QuitFull,
            Self::Close => WindowGlyph::Close,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Menu => "option",
            Self::Min => "min",
            Self::Max => "max",
            Self::QuitFull => "quit-full",
            Self::Close => "close",
        }
    }

    pub fn accessible_label(self) -> &'static str {
        match self {
            Self::Menu => "窗口菜单",
            Self::Min => "最小化",
            Self::Max => "最大化",
            Self::QuitFull => "退出全屏",
            Self::Close => "关闭",
        }
    }
}

/// 默认按钮序列：`default_window_buttons(true)` → 菜单/最小化/最大化/关闭；
/// `false` → 菜单/最小化/关闭（collections 的 disableFlags 用法）。
pub fn default_window_buttons(maximize: bool) -> Vec<WindowButton> {
    if maximize {
        vec![
            WindowButton::Menu,
            WindowButton::Min,
            WindowButton::Max,
            WindowButton::Close,
        ]
    } else {
        vec![WindowButton::Menu, WindowButton::Min, WindowButton::Close]
    }
}

/// 全屏时在 max 之后、close 之前插入 `QuitFull`（idempotent）。
pub fn with_quit_full(buttons: Vec<WindowButton>) -> Vec<WindowButton> {
    if buttons.contains(&WindowButton::QuitFull) {
        return buttons;
    }
    let mut out = buttons;
    let pos = out
        .iter()
        .position(|b| *b == WindowButton::Close)
        .unwrap_or(out.len());
    out.insert(pos, WindowButton::QuitFull);
    out
}

type Callback = Rc<dyn Fn(&mut Window, &mut App)>;

/// 单个窗口按钮：50×50 热区、hover/press 10% 前景叠层、press 字形 Highlight。
fn window_button_element(
    id: &ElementId,
    button: WindowButton,
    size: f64,
    maximized: bool,
    callback: Option<Callback>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = cx.dtk_palette().clone();
    let bid = child_id(id, button.name());
    let hovered = read_flag(&bid, "hover", cx);
    // press 只在悬停时生效：标题栏因关闭窗口而消失时 mouse_up 收不到，
    // press 标志会残留（重开窗口后按钮显示为按下态）。
    let pressed = read_flag(&bid, "press", cx) && hovered;
    let bg = window_button_background(&p, hovered, pressed);
    let glyph_color = window_button_glyph_color(&p, pressed);
    let glyph = button.glyph(maximized);

    let el = div()
        .id(bid.clone())
        .flex()
        .items_center()
        .justify_center()
        .w(px(size as f32))
        .h(px(size as f32))
        .flex_shrink_0()
        .cursor_pointer()
        .when_some(bg, |d, c| d.bg(c.to_hsla()))
        .on_hover({
            let id = bid.clone();
            move |entered: &bool, window: &mut Window, cx: &mut App| {
                set_flag(&id, "hover", *entered, window, cx);
                // 悬停状态变化时清掉残留的按下态（见上方 pressed 注释）。
                set_flag(&id, "press", false, window, cx);
            }
        })
        .on_mouse_down(MouseButton::Left, {
            let id = bid.clone();
            move |_, window: &mut Window, cx: &mut App| {
                // 注意：这里不能 stop_propagation —— gpui-pre 的内部 click
                // 记账监听在本监听之后注册，被截断则 on_click 永不触发。
                set_flag(&id, "press", true, window, cx);
            }
        })
        .on_mouse_up(MouseButton::Left, {
            let id = bid.clone();
            move |_, window: &mut Window, cx: &mut App| {
                set_flag(&id, "press", false, window, cx);
            }
        })
        .when_some(callback, |d, cb| {
            let id = bid.clone();
            d.on_click(move |_, window, cx| {
                // click 监听先于 on_mouse_up 执行，且随后 stop_propagation，
                // 会跳过 mouse_up 清理 —— 必须在这里把按下态复位。
                set_flag(&id, "press", false, window, cx);
                cb(window, cx);
                cx.stop_propagation();
            })
        })
        .child(glyph_element(glyph, glyph_color, size));

    el.into_any_element()
}

// ---------------------------------------------------------------------------
// Titlebar
// ---------------------------------------------------------------------------

/// 清除标题栏按钮组残留的 hover/press 状态。
///
/// 用于标题栏随窗口关闭而销毁的场景：mouse_up 收不到，按下态会留在键控表里，
/// 重建窗口后按钮显示为按下。调用方负责 `cx.notify()`。
pub fn reset_titlebar_button_flags(id: &ElementId, cx: &mut App) {
    let mut ids = vec![child_id(id, "sidebar-toggle")];
    for button in [
        WindowButton::Menu,
        WindowButton::Min,
        WindowButton::Max,
        WindowButton::QuitFull,
        WindowButton::Close,
    ] {
        ids.push(child_id(id, button.name()));
    }
    for id in ids {
        for name in ["hover", "press"] {
            crate::flags::remove_flag(&id, name, cx);
        }
    }
}

/// DTitlebar：高 50，Base 底，左图标/右三键，中央标题或自定义控件。
#[derive(gpui_kit::IntoElement)]
pub struct Titlebar {
    id: ElementId,
    height: Option<f64>,
    icon: Option<AnyElement>,
    title: Option<SharedString>,
    center: Option<(f64, AnyElement)>,
    left: Vec<(f64, AnyElement)>,
    right: Vec<(f64, AnyElement)>,
    buttons: Vec<WindowButton>,
    maximized: bool,
    fullscreen: bool,
    sidebar_toggle: bool,
    on_sidebar_toggle: Option<Callback>,
    on_menu: Option<Callback>,
    on_min: Option<Callback>,
    on_max: Option<Callback>,
    on_quit_full: Option<Callback>,
    on_close: Option<Callback>,
    on_double_click: Option<Callback>,
    separator_visible: bool,
    framed: bool,
    transparent: bool,
    sidebar_strip: Option<f64>,
}

impl Titlebar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            height: None,
            icon: None,
            title: None,
            center: None,
            left: Vec::new(),
            right: Vec::new(),
            buttons: default_window_buttons(true),
            maximized: false,
            fullscreen: false,
            sidebar_toggle: false,
            on_sidebar_toggle: None,
            on_menu: None,
            on_min: None,
            on_max: None,
            on_quit_full: None,
            on_close: None,
            on_double_click: None,
            separator_visible: false,
            framed: false,
            transparent: false,
            sidebar_strip: None,
        }
    }

    /// 覆盖标题栏高度（缺省按尺寸模式 50/40）。
    pub fn height(mut self, height: f64) -> Self {
        self.height = Some(height);
        self
    }

    /// 左侧应用图标（32×32 元素）。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 中央标题（无自定义 center 控件时生效）。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `addWidget(w)`（无对齐）：中央自定义控件，`width` 用于中央区居中计算。
    pub fn center(mut self, width: f64, widget: impl IntoElement) -> Self {
        self.center = Some((width, widget.into_any_element()));
        self
    }

    /// `addWidget(w, AlignLeft)`。
    pub fn left(mut self, width: f64, widget: impl IntoElement) -> Self {
        self.left.push((width, widget.into_any_element()));
        self
    }

    /// `addWidget(w, AlignRight)`。
    pub fn right(mut self, width: f64, widget: impl IntoElement) -> Self {
        self.right.push((width, widget.into_any_element()));
        self
    }

    /// 按钮序列（`default_window_buttons` 或自定义子集）。
    pub fn buttons(mut self, buttons: Vec<WindowButton>) -> Self {
        self.buttons = buttons;
        self
    }

    /// 最大化态（决定 Max 按钮画 `window_restore` 还是 `window_maximize`）。
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    /// 全屏态（`quitFullButton` 的显示条件之一）。
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// 侧边栏开合钮（DCI window_sidebar，48×48；`setSidebarHelper`）。
    pub fn sidebar_toggle(mut self, toggle: bool) -> Self {
        self.sidebar_toggle = toggle;
        self
    }

    pub fn on_sidebar_toggle(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_sidebar_toggle = Some(Rc::new(cb));
        self
    }

    /// 菜单钮点击（`optionClicked` → `showMenu`）。
    pub fn on_menu(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_menu = Some(Rc::new(cb));
        self
    }

    /// 最小化钮（`_q_showMinimized`）。
    pub fn on_min(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_min = Some(Rc::new(cb));
        self
    }

    /// 最大化钮（`_q_toggleWindowState`）。
    pub fn on_max(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_max = Some(Rc::new(cb));
        self
    }

    /// 全屏退出钮（`DWindowQuitFullButton::clicked`）。
    pub fn on_quit_full(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_quit_full = Some(Rc::new(cb));
        self
    }

    /// 关闭钮（`_q_closeWindow`）。
    pub fn on_close(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(cb));
        self
    }

    /// 标题栏双击（`mouseDoubleClickEvent` → 最大化切换）。
    pub fn on_double_click(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_double_click = Some(Rc::new(cb));
        self
    }

    /// 底部分隔线（`setSeparatorVisible`）。
    pub fn separator_visible(mut self, visible: bool) -> Self {
        self.separator_visible = visible;
        self
    }

    /// 独立演示用外框：1px FrameBorder + 上圆角 18（collections 的
    /// ExampTitlebar 画法）。
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// 透明底（`setBackgroundTransparent`）。
    pub fn transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    /// 左侧侧边栏底条宽度（`sidebarBackgroundWidget`，Button 底色）。
    pub fn sidebar_strip(mut self, width: Option<f64>) -> Self {
        self.sidebar_strip = width;
        self
    }

    /// 左区宽度（供调用方计算布局/做测试）。
    pub fn left_width(&self) -> f64 {
        let extra: f64 = self.left.iter().map(|(w, _)| *w).sum();
        titlebar_left_width(self.icon.is_some(), self.sidebar_toggle, extra)
    }

    /// 右区宽度（含按钮区）。
    pub fn right_width(&self, size_mode: SizeMode) -> f64 {
        let extra: f64 = self.right.iter().map(|(w, _)| *w).sum();
        titlebar_right_width(
            self.buttons.len(),
            window_button_size_for(size_mode),
            extra,
        )
    }
}

impl RenderOnce for Titlebar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let height = self
            .height
            .unwrap_or_else(|| titlebar_height_for(mode));
        let left_width = self.left_width();
        let right_width = self.right_width(mode);
        let (inset_l, inset_r) = titlebar_center_insets(left_width, right_width);
        let id = self.id.clone();
        let separator = titlebar_separator_color(&p);
        let strip = self.sidebar_strip;

        // ---- 左区：图标槽 + 侧边栏钮 + 自定义控件
        let mut left_area = div()
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .h_full()
            .flex()
            .flex_row()
            .items_center();
        if let Some(icon) = self.icon.take() {
            left_area = left_area.child(
                div()
                    .w(px(TITLEBAR_ICON_SLOT as f32))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon),
            );
        }
        if self.sidebar_toggle {
            let sid = child_id(&id, "sidebar-toggle");
            let pressed = read_flag(&sid, "press", cx);
            let glyph_color = window_button_glyph_color(&p, pressed);
            let cb = self.on_sidebar_toggle.clone();
            left_area = left_area.child(
                div()
                    .id(sid.clone())
                    .w(px(TITLEBAR_SIDEBAR_BUTTON as f32))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_hover({
                        let id = sid.clone();
                        move |entered: &bool, window: &mut Window, cx: &mut App| {
                            set_flag(&id, "hover", *entered, window, cx);
                        }
                    })
                    .on_mouse_down(MouseButton::Left, {
                        let id = sid.clone();
                        move |_, window: &mut Window, cx: &mut App| {
                            set_flag(&id, "press", true, window, cx);
                        }
                    })
                    .on_mouse_up(MouseButton::Left, {
                        let id = sid.clone();
                        move |_, window: &mut Window, cx: &mut App| {
                            set_flag(&id, "press", false, window, cx);
                        }
                    })
                    .when_some(cb, |d, cb| {
                        let id = sid.clone();
                        d.on_click(move |_, window, cx| {
                            // 同上：click 后 stop_propagation 会跳过 mouse_up。
                            set_flag(&id, "press", false, window, cx);
                            cb(window, cx);
                            cx.stop_propagation();
                        })
                    })
                    .child(glyph_element(
                        WindowGlyph::Sidebar,
                        glyph_color,
                        TITLEBAR_SIDEBAR_BUTTON,
                    )),
            );
        }
        for (w, widget) in std::mem::take(&mut self.left) {
            left_area = left_area.child(
                div()
                    .w(px(w as f32))
                    .h_full()
                    .flex()
                    .items_center()
                    .child(widget),
            );
        }

        // ---- 中央区：绝对居中（两侧内缩 = 对侧宽 − 本侧宽）
        let center_area = div()
            .absolute()
            .left(px((left_width + inset_l) as f32))
            .right(px((right_width + inset_r) as f32))
            .top(px(0.))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(match self.center.take() {
                Some((w, widget)) => div()
                    .w(px(w as f32))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(widget)
                    .into_any_element(),
                None => div()
                    .text_size(px(TITLEBAR_FONT_SIZE as f32))
                    .line_height(px(TITLEBAR_LINE_HEIGHT as f32))
                    .text_color(p.text().to_hsla())
                    .child(self.title.clone().unwrap_or_default())
                    .into_any_element(),
            });

        // ---- 右区：自定义控件 + 按钮组（右缘贴齐）
        let button_size = window_button_size_for(mode);
        let mut right_area = div()
            .absolute()
            .right(px(0.))
            .top(px(0.))
            .h_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_end();
        for (w, widget) in std::mem::take(&mut self.right) {
            right_area = right_area.child(
                div()
                    .w(px(w as f32))
                    .h_full()
                    .flex()
                    .items_center()
                    .child(widget),
            );
        }
        let mut buttons = self.buttons.clone();
        if self.fullscreen {
            // 全屏时在 max 之后、close 之前插 quitFull（DTitlebarPrivate::init）
            buttons = with_quit_full(buttons);
        } else {
            buttons.retain(|b| *b != WindowButton::QuitFull);
        }
        for button in &buttons {
            let cb = match button {
                WindowButton::Menu => self.on_menu.clone(),
                WindowButton::Min => self.on_min.clone(),
                WindowButton::Max => self.on_max.clone(),
                WindowButton::QuitFull => self.on_quit_full.clone(),
                WindowButton::Close => self.on_close.clone(),
            };
            right_area = right_area.child(window_button_element(
                &id,
                *button,
                button_size,
                self.maximized,
                cb,
                window,
                cx,
            ));
        }

        // ---- 组装
        let double_cb = self.on_double_click.clone();
        let bar = div()
            .id(id.clone())
            .relative()
            .w_full()
            .h(px(height as f32))
            .when(!self.transparent, |d| d.bg(p.base().to_hsla()))
            .when(self.framed, |d| {
                d.rounded_tl(px(WINDOW_RADIUS as f32))
                    .rounded_tr(px(WINDOW_RADIUS as f32))
                    .border_1()
                    .border_color(p.frame_border().to_hsla())
            })
            .when_some(double_cb, |d, cb| {
                d.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    if event.click_count >= 2 {
                        cb(window, cx);
                    }
                })
            })
            .when_some(strip, |d, width| {
                d.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(0.))
                        .bottom(px(0.))
                        .w(px(width as f32))
                        .bg(p.button().to_hsla()),
                )
            })
            .child(left_area)
            .child(center_area)
            .child(right_area)
            .when(self.separator_visible, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(strip.map(|w| w as f32).unwrap_or(0.)))
                        .right(px(0.))
                        .bottom(px(0.))
                        .h(px(1.))
                        .bg(separator.to_hsla()),
                )
            });
        bar
    }
}

// ---------------------------------------------------------------------------
// 标题栏菜单
// ---------------------------------------------------------------------------

/// 菜单项（`QAction` 的可视子集）。
#[derive(Clone)]
pub struct TitlebarMenuItem {
    label: SharedString,
    separator_before: bool,
    submenu: bool,
    disabled: bool,
}

impl TitlebarMenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            separator_before: false,
            submenu: false,
            disabled: false,
        }
    }

    /// 本项之前画一条分隔线（`menu->addSeparator()`）。
    pub fn separator_before(mut self) -> Self {
        self.separator_before = true;
        self
    }

    /// 带子菜单箭头（`addMenu`）。
    pub fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }
}

/// 标题栏下拉菜单（QMenu 的 DTK 观感子集：文本项 + 分隔线 + 子菜单箭头）。
#[derive(gpui_kit::IntoElement)]
pub struct TitlebarMenu {
    id: ElementId,
    items: Vec<TitlebarMenuItem>,
    on_item: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl TitlebarMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            on_item: None,
        }
    }

    pub fn item(mut self, item: TitlebarMenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TitlebarMenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn on_item(mut self, cb: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_item = Some(Rc::new(cb));
        self
    }

    pub fn separator_count(&self) -> usize {
        self.items.iter().filter(|i| i.separator_before).count()
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }
}

impl RenderOnce for TitlebarMenu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let border = menu_border_color(&p);
        let separator = menu_separator_color(&p);
        let text = menu_text_color(&p);
        let highlight = p.highlight();
        let highlight_text = p.highlighted_text();
        let id = self.id.clone();
        let on_item = self.on_item.clone();

        let mut column = div().flex().flex_col().py(px(MENU_PADDING_Y as f32));
        for (index, item) in self.items.into_iter().enumerate() {
            if item.separator_before {
                column = column.child(
                    div()
                        .mx(px(MENU_ITEM_MARGIN_X as f32))
                        .h(px(MENU_SEPARATOR_HEIGHT as f32))
                        .bg(separator.to_hsla()),
                );
            }
            let iid = child_id(&id, format!("item-{index}"));
            let hovered = read_flag(&iid, "hover", cx) && !item.disabled;
            let fg = if hovered { highlight_text } else { text };
            let cb = on_item.clone();
            let disabled = item.disabled;
            column = column.child(
                div()
                    .id(iid.clone())
                    .mx(px(MENU_ITEM_MARGIN_X as f32))
                    .h(px(MENU_ITEM_HEIGHT as f32))
                    .flex()
                    .flex_row()
                    .items_center()
                    .rounded(px(4.))
                    .pl(px(MENU_TEXT_INSET as f32))
                    .pr(px(MENU_TEXT_RIGHT as f32))
                    .text_size(px(MENU_FONT_SIZE as f32))
                    .line_height(px(MENU_LINE_HEIGHT as f32))
                    .text_color(fg.to_hsla())
                    .when(hovered, |d| d.bg(highlight.to_hsla()))
                    .when(disabled, |d| d.opacity(0.4).cursor_default())
                    .when(!disabled, |d| {
                        d.cursor_pointer().on_hover({
                            let id = iid.clone();
                            move |entered: &bool, window: &mut Window, cx: &mut App| {
                                set_flag(&id, "hover", *entered, window, cx);
                            }
                        })
                    })
                    .when(!disabled, |d| {
                        d.when_some(cb, |d, cb| {
                            d.on_click(move |_, window, cx| {
                                cb(index, window, cx);
                                cx.stop_propagation();
                            })
                        })
                    })
                    .child(div().flex_1().child(item.label.clone()))
                    .when(item.submenu, |d| {
                        d.child(
                            div().w(px(MENU_ARROW_WIDTH as f32)).h(px(MENU_ARROW_HEIGHT as f32)).child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, _| {
                                        let cx = bounds.center().x;
                                        let cy = bounds.center().y;
                                        let mut path = PathBuilder::stroke(px(1.2));
                                        path.move_to(point(cx - px(2.), cy - px(4.)));
                                        path.line_to(point(cx + px(2.), cy));
                                        path.line_to(point(cx - px(2.), cy + px(4.)));
                                        if let Ok(path) = path.build() {
                                            window.paint_path(path, fg.to_hsla());
                                        }
                                    },
                                ),
                            ),
                        )
                    }),
            );
        }

        div()
            .id(id)
            .rounded(px(MENU_RADIUS as f32))
            .bg(p.window().to_hsla())
            .border_1()
            .border_color(border.to_hsla())
            .shadow(vec![menu_box_shadow()])
            .overflow_hidden()
            .child(column)
    }
}

// ---------------------------------------------------------------------------
// 窗口壳
// ---------------------------------------------------------------------------

/// DMainWindow 的窗口壳：18 圆角 + 1px 边框 + 客户端阴影边距。
///
/// 内容由调用方组装（标题栏 / 内容区 / 侧边栏）；本元素只负责窗口外层
/// 观感与圆角裁切。
#[derive(gpui_kit::IntoElement)]
pub struct WindowFrame {
    id: ElementId,
    radius: f64,
    maximized: bool,
    fullscreen: bool,
    shadow: bool,
    active: bool,
    child: AnyElement,
}

impl WindowFrame {
    pub fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            radius: WINDOW_RADIUS,
            maximized: false,
            fullscreen: false,
            shadow: true,
            active: true,
            child: child.into_any_element(),
        }
    }

    pub fn radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// 关闭客户端阴影（`setShadowRadius(0)` 等价）。
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// 激活态阴影（α .6 vs .35）。
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl RenderOnce for WindowFrame {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let (radius, margin, shadow) =
            window_shell_metrics(self.radius, self.maximized, self.fullscreen);
        let shadow = shadow && self.shadow;
        div()
            .id(self.id)
            .size_full()
            .p(px(margin as f32))
            .child(
                div()
                    .relative()
                    .size_full()
                    .rounded(px(radius as f32))
                    .bg(p.window().to_hsla())
                    .border_1()
                    .border_color(window_border_color(&p).to_hsla())
                    .when(shadow, |d| d.shadow(vec![window_box_shadow(self.active)]))
                    .overflow_hidden()
                    .child(self.child),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use theme::palette::standard_palette;
    use theme::ColorType;

    fn light() -> Palette {
        standard_palette(ColorType::Light)
    }

    fn dark() -> Palette {
        standard_palette(ColorType::Dark)
    }

    #[test]
    fn titlebar_height_follows_size_mode() {
        assert_eq!(titlebar_height_for(SizeMode::Normal), 50.0);
        assert_eq!(titlebar_height_for(SizeMode::Compact), 40.0);
    }

    #[test]
    fn titlebar_height_setting_clamps_to_1_100() {
        assert_eq!(titlebar_height_with_setting(SizeMode::Normal, Some(60)), 60.0);
        assert_eq!(titlebar_height_with_setting(SizeMode::Normal, Some(40)), 40.0);
        assert_eq!(titlebar_height_with_setting(SizeMode::Normal, Some(0)), 50.0);
        assert_eq!(titlebar_height_with_setting(SizeMode::Normal, Some(101)), 50.0);
        assert_eq!(titlebar_height_with_setting(SizeMode::Normal, Some(-3)), 50.0);
        assert_eq!(titlebar_height_with_setting(SizeMode::Compact, None), 40.0);
    }

    #[test]
    fn window_buttons_are_titlebar_square() {
        assert_eq!(window_button_size_for(SizeMode::Normal), 50.0);
        assert_eq!(window_button_size_for(SizeMode::Compact), 40.0);
        // 右区宽 = 4 × 50（collections oracle：close 中心 2038.5，窗口宽 2064）
        assert_eq!(titlebar_right_width(4, 50.0, 0.0), 200.0);
    }

    #[test]
    fn window_radius_vanishes_when_maximized_or_fullscreen() {
        assert_eq!(window_radius_for(SizeMode::Normal, false, false), 18.0);
        assert_eq!(window_radius_for(SizeMode::Compact, false, false), 18.0);
        assert_eq!(window_radius_for(SizeMode::Normal, true, false), 0.0);
        assert_eq!(window_radius_for(SizeMode::Normal, false, true), 0.0);
    }

    #[test]
    fn shell_metrics_keep_margin_when_maximized() {
        assert_eq!(
            window_shell_metrics(WINDOW_RADIUS, false, false),
            (18.0, 24.0, true)
        );
        assert_eq!(
            window_shell_metrics(WINDOW_RADIUS, true, false),
            (0.0, 24.0, false)
        );
        assert_eq!(window_shell_metrics(WINDOW_RADIUS, false, true), (0.0, 0.0, false));
    }

    #[test]
    fn center_insets_center_on_whole_titlebar() {
        // collections：左区 96（图标 48 + 侧栏钮 48）、右区 200 → 中央区左缩 104
        assert_eq!(titlebar_center_insets(96.0, 200.0), (104.0, 0.0));
        assert_eq!(titlebar_center_insets(200.0, 96.0), (0.0, 104.0));
        assert_eq!(titlebar_center_insets(150.0, 150.0), (0.0, 0.0));
    }

    #[test]
    fn left_width_counts_icon_and_sidebar_toggle() {
        assert_eq!(titlebar_left_width(false, false, 0.0), 0.0);
        assert_eq!(titlebar_left_width(true, false, 0.0), 48.0);
        assert_eq!(titlebar_left_width(true, true, 0.0), 96.0);
        assert_eq!(titlebar_left_width(true, true, 220.0), 316.0);
    }

    #[test]
    fn menu_geometry_matches_oracle_panel() {
        // oracle：8 项 + 1 分隔线 → 面板高 276（实测 275，含 1px 舍入）
        assert_eq!(menu_height_for(8, 1), 276.0);
        // oracle：文本 130 → 面板宽 194
        assert_eq!(menu_width_for_text(130.0), 194.0);
    }

    #[test]
    fn menu_rect_clamps_inside_window() {
        assert_eq!(menu_rect(1863.0, 50.0, 194.0, 276.0, 2064.0, 828.0), (1863.0, 50.0));
        // 越右缘时左移
        assert_eq!(menu_rect(2000.0, 50.0, 194.0, 276.0, 2064.0, 828.0), (1870.0, 50.0));
        // 越下缘时上移
        assert_eq!(menu_rect(10.0, 780.0, 194.0, 276.0, 800.0, 828.0), (10.0, 552.0));
        // 窗口比菜单小时贴 0
        assert_eq!(menu_rect(10.0, 10.0, 300.0, 400.0, 200.0, 300.0), (0.0, 0.0));
    }

    #[test]
    fn button_background_is_ten_percent_fg() {
        let p = light();
        assert!(window_button_background(&p, false, false).is_none());
        let hover = window_button_background(&p, true, false).unwrap();
        assert!((hover.a - 0.10).abs() < 1e-9);
        assert!(hover.r < 0.01 && hover.g < 0.01 && hover.b < 0.01);
        let d = dark();
        let hover_dark = window_button_background(&d, false, true).unwrap();
        assert!(hover_dark.r > 0.99 && hover_dark.g > 0.99);
    }

    #[test]
    fn button_glyph_uses_highlight_when_pressed() {
        let p = light();
        assert_eq!(window_button_glyph_color(&p, false).to_hex(), p.button_text().to_hex());
        assert_eq!(window_button_glyph_color(&p, true).to_hex(), p.highlight().to_hex());
    }

    #[test]
    fn window_border_matches_dtk_init_alpha() {
        let border = window_border_color(&light());
        assert!((border.a - 0.08).abs() < 1e-9);
        assert!(border.r < 0.01);
        let border_dark = window_border_color(&dark());
        assert!(border_dark.r > 0.99);
    }

    #[test]
    fn titlebar_shadow_alpha_per_theme() {
        assert!((titlebar_shadow_alpha(&light()) - 0.055).abs() < 1e-9);
        assert!((titlebar_shadow_alpha(&dark()) - 0.12).abs() < 1e-9);
    }

    #[test]
    fn menu_colors_match_oracle() {
        let p = light();
        assert_eq!(menu_text_color(&p).to_hex(), "#000000");
        assert_eq!(menu_text_color(&dark()).to_hex(), "#FFFFFF");
        assert!((menu_border_color(&p).a - 0.08).abs() < 1e-9);
        assert!((menu_separator_color(&p).a - 0.10).abs() < 1e-9);
    }

    #[test]
    fn glyph_ink_sizes_match_oracle() {
        assert_eq!(WindowGlyph::Close.ink_size(), (10.0, 10.0));
        assert_eq!(WindowGlyph::Minimize.ink_size(), (12.0, 1.0));
        assert_eq!(WindowGlyph::Maximize.ink_size(), (12.0, 9.0));
        assert_eq!(WindowGlyph::Menu.ink_size(), (12.0, 11.0));
        assert_eq!(WindowGlyph::Sidebar.ink_size(), (14.0, 12.0));
    }

    #[test]
    fn embedded_glyphs_decode_and_tint() {
        for glyph in [
            WindowGlyph::Close,
            WindowGlyph::Maximize,
            WindowGlyph::Minimize,
            WindowGlyph::Menu,
            WindowGlyph::Restore,
            WindowGlyph::QuitFull,
            WindowGlyph::Sidebar,
        ] {
            let image = decode_glyph(glyph).unwrap_or_else(|| panic!("decode {glyph:?}"));
            assert_eq!(image.dimensions(), (WindowGlyph::CANVAS, WindowGlyph::CANVAS));
            // 墨迹 bbox 尺寸 = ink_size × 3（3x 图层）
            let (iw, ih) = glyph.ink_size();
            let mut min_x = u32::MAX;
            let mut min_y = u32::MAX;
            let mut max_x = 0;
            let mut max_y = 0;
            for (x, y, px) in image.enumerate_pixels() {
                if px.0[3] > 0 {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
            let w = (max_x - min_x + 1) as f64 / 3.0;
            let h = (max_y - min_y + 1) as f64 / 3.0;
            assert!(
                (w - iw).abs() <= 1.0 && (h - ih).abs() <= 1.0,
                "{glyph:?} ink {w}×{h} != {iw}×{ih}"
            );
        }
    }

    #[test]
    fn tint_replaces_rgb_and_keeps_mask() {
        let image = decode_glyph(WindowGlyph::Close).unwrap();
        let tinted = tint_glyph(image, DtkColor::from_rgba8(255, 0, 0, 255));
        let mut found = false;
        for px in tinted.pixels() {
            if px.0[3] > 128 {
                assert_eq!(&px.0[..3], &[255, 0, 0]);
                found = true;
            }
        }
        assert!(found, "close glyph has ink");
    }

    #[test]
    fn glyph_image_is_cached_per_color() {
        let red = DtkColor::from_rgba8(255, 0, 0, 255);
        let a = glyph_image(WindowGlyph::Close, red).unwrap();
        let b = glyph_image(WindowGlyph::Close, red).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        let blue = DtkColor::from_rgba8(0, 0, 255, 255);
        let c = glyph_image(WindowGlyph::Close, blue).unwrap();
        assert!(!Arc::ptr_eq(&a, &c));
    }

    #[test]
    fn default_button_sets_match_disable_flags() {
        assert_eq!(
            default_window_buttons(true),
            vec![
                WindowButton::Menu,
                WindowButton::Min,
                WindowButton::Max,
                WindowButton::Close
            ]
        );
        assert_eq!(
            default_window_buttons(false),
            vec![WindowButton::Menu, WindowButton::Min, WindowButton::Close]
        );
    }

    #[test]
    fn window_shadow_defaults_match_dxcb() {
        let shadow = window_box_shadow(false);
        assert_eq!(f32::from(shadow.blur_radius), 20.0);
        assert_eq!(f32::from(shadow.offset.y), 4.0);
        assert!((shadow.color.a - 0.35).abs() < 1e-6);
        let active = window_box_shadow(true);
        assert!((active.color.a - 0.60).abs() < 1e-6);
        let menu = menu_box_shadow();
        assert_eq!(f32::from(menu.blur_radius), 18.0);
    }
}
