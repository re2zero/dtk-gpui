//! 主题全局状态：亮暗类型、尺寸模式（紧凑/普通）与调色板入口。
//!
//! 对应 `DGuiApplicationHelper`（单例职责）+ `DSizeModeHelper`。
//! 平台侧的亮暗检测（DConfig org.deepin.dtk.preference / 窗口属性）由应用层
//! 决定后调 [`set_color_type`] 注入；本 crate 不做平台探测。

use gpui_kit::{App, Global};

use crate::color::{ColorType, DtkColor};
use crate::font::{FontConfig, TextMetrics};
use crate::palette::{standard_palette, standard_palette_with_accent, Palette};
use crate::theme_json;

/// 尺寸模式（`DGuiApplicationHelper::SizeMode`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SizeMode {
    #[default]
    Normal,
    Compact,
}

impl SizeMode {
    /// `DGuiApplicationHelper::isCompactMode()`。
    pub fn is_compact(self) -> bool {
        self == SizeMode::Compact
    }

    /// `PM_FrameRadius`：紧凑 6 / 普通 8（dstyle.cpp:1659）。
    /// 其余尺寸模式取值见 `widgets::sizemode`（依赖方向：widgets → theme）。
    pub fn frame_radius(self) -> f64 {
        match self {
            SizeMode::Compact => 6.0,
            SizeMode::Normal => 8.0,
        }
    }

    /// 解析 `D_DTK_SIZEMODE` 的取值。
    ///
    /// C++ 侧 `fetchSizeMode` 先 `toInt` 再 `static_cast<SizeMode>`，
    /// `isCompactMode` 只与枚举值 1（CompactMode）相等；因此 "1" 为紧凑，
    /// 其余合法整数（0/2/…）都按普通处理。
    pub fn from_env_value(value: &str) -> Self {
        match value.trim().parse::<i32>() {
            Ok(1) => SizeMode::Compact,
            _ => SizeMode::Normal,
        }
    }

    /// 读取环境变量 `D_DTK_SIZEMODE`（未设置/非法值回退普通模式）。
    pub fn from_env() -> Self {
        std::env::var("D_DTK_SIZEMODE")
            .map(|v| SizeMode::from_env_value(&v))
            .unwrap_or(SizeMode::Normal)
    }
}

/// 全局主题状态。
pub struct DtkTheme {
    color_type: ColorType,
    size_mode: SizeMode,
    palette: Palette,
    /// 应用级 accent 覆盖（宿主注入的高亮色）；`None` = 平台真值（env/默认）。
    accent: Option<DtkColor>,
    /// 应用级字体配置（T5）：默认系统字体，不绑定具体族名。
    font: FontConfig,
    /// 文本度量（T5）：remeasure 实测，无 TextSystem 时回退 24。
    metrics: TextMetrics,
}

impl Global for DtkTheme {}

impl DtkTheme {
    /// 初始化全局主题（应用启动时调用一次）。
    ///
    /// 尺寸模式取环境变量 `D_DTK_SIZEMODE`（DTK 的 `setSizeMode` > `D_DTK_SIZEMODE`
    /// > 系统值三级覆盖中的第二级语义）。
    pub fn init(cx: &mut App, color_type: ColorType) {
        Self::init_with_size_mode(cx, color_type, SizeMode::from_env());
    }

    /// 以显式尺寸模式初始化（gallery `--compact` / 宿主注入系统值）。
    pub fn init_with_size_mode(cx: &mut App, color_type: ColorType, size_mode: SizeMode) {
        let t = color_type.max_light();
        cx.set_global(Self {
            color_type: t,
            size_mode,
            palette: standard_palette(t),
            accent: None,
            font: FontConfig::system(),
            metrics: TextMetrics::fallback(),
        });
        theme_json::apply(cx, t, size_mode);
    }

    /// 当前亮暗类型。
    pub fn color_type(&self) -> ColorType {
        self.color_type
    }

    pub fn size_mode(&self) -> SizeMode {
        self.size_mode
    }

    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    /// `setPaletteType`：切换亮暗并重建调色板 + 应用 gpui-kit 主题。
    /// 重建保留已注入的应用级 accent（[`Self::set_accent`]）。
    pub fn set_color_type(cx: &mut App, color_type: ColorType) {
        let t = color_type.max_light();
        let size_mode = {
            let g = cx.global_mut::<Self>();
            g.color_type = t;
            g.palette = standard_palette_with_accent(t, g.accent);
            g.size_mode
        };
        theme_json::apply(cx, t, size_mode);
    }

    /// 应用级 accent 注入（宿主的 accent 语义；`None` 回到平台真值）。
    /// 重建调色板并重新应用 gpui-kit 主题，primary/ring 等派生键跟随新高亮色。
    pub fn set_accent(cx: &mut App, accent: Option<DtkColor>) {
        let (t, size_mode) = {
            let g = cx.global_mut::<Self>();
            g.accent = accent;
            g.palette = standard_palette_with_accent(g.color_type, accent);
            (g.color_type, g.size_mode)
        };
        theme_json::apply(cx, t, size_mode);
    }

    /// 当前 accent 覆盖（`None` = 平台真值）。
    pub fn accent(&self) -> Option<DtkColor> {
        self.accent
    }

    /// 切换尺寸模式并**重新应用主题 JSON**（圆角 token 由 8 → 6）。
    pub fn set_size_mode(cx: &mut App, mode: SizeMode) {
        let color_type = {
            let g = cx.global_mut::<Self>();
            g.size_mode = mode;
            g.color_type
        };
        theme_json::apply(cx, color_type, mode);
    }

    // ---- 字体与文本度量（T5） -------------------------------------------

    /// 当前字体配置（只读克隆）。
    pub fn font_config(cx: &App) -> FontConfig {
        cx.global::<Self>().font.clone()
    }

    /// 当前文本度量。
    pub fn text_metrics(cx: &App) -> TextMetrics {
        cx.global::<Self>().metrics
    }

    /// 生效行高：显式 `line_height` > 度量值 > 回退 24。
    pub fn effective_line_height(cx: &App) -> f64 {
        let g = cx.global::<Self>();
        g.font.effective_line_height(&g.metrics)
    }

    /// 应用级字体设置（`DtkTheme::setFont` 语义）：只改配置，不重建调色板。
    /// 度量随 [`Self::remeasure`] 刷新；行高显式值立即生效。
    pub fn set_font(cx: &mut App, font: FontConfig) {
        cx.global_mut::<Self>().font = font;
    }

    /// 用 TextSystem 实测当前字体的 ascent/descent 并更新度量
    /// （行高 = ascent + descent 四舍五入；Noto 基准 16px → 24）。
    ///
    /// 失败时保留上次度量并告警（不 panic——DTK C++ 侧同样不因字体缺失退出）。
    pub fn remeasure(cx: &mut App) {
        let (font, size) = {
            let g = cx.global::<Self>();
            (g.font.to_gpui_font(), g.font.size)
        };
        let ts = cx.text_system();
        let font_id = ts.resolve_font(&font);
        let ascent = f64::from(ts.ascent(font_id, gpui_kit::px(size as f32)));
        let descent = f64::from(ts.descent(font_id, gpui_kit::px(size as f32)));
        if !ascent.is_finite() || !descent.is_finite() || ascent <= 0.0 {
            log::warn!("DtkTheme::remeasure: 字体度量异常（ascent={ascent}），保留上次值");
            return;
        }
        cx.global_mut::<Self>().metrics = TextMetrics::measured(ascent, descent);
    }
}

impl ColorType {
    /// Unknown 时回退 Light（DTK toColorType 的调色板路径同样不会停在 Unknown）。
    fn max_light(self) -> ColorType {
        match self {
            ColorType::Unknown => ColorType::Light,
            t => t,
        }
    }
}

/// 组件侧取主题的门面（`cx.dtk_*()`）。
pub trait ActiveDtkTheme {
    fn dtk_theme(&self) -> &DtkTheme;
    fn dtk_palette(&self) -> &Palette {
        self.dtk_theme().palette()
    }

    /// 当前亮暗类型。
    fn dtk_color_type(&self) -> ColorType {
        self.dtk_theme().color_type()
    }

    /// 是否深色主题。
    fn dtk_is_dark(&self) -> bool {
        self.dtk_theme().color_type().is_dark()
    }

    /// `DSizeModeHelper::element(t1, t2)`：紧凑模式取 t1，普通取 t2。
    fn dtk_element<T>(&self, compact: T, normal: T) -> T {
        match self.dtk_theme().size_mode() {
            SizeMode::Compact => compact,
            SizeMode::Normal => normal,
        }
    }
}

impl ActiveDtkTheme for App {
    fn dtk_theme(&self) -> &DtkTheme {
        self.global::<DtkTheme>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_falls_back_to_light() {
        assert_eq!(ColorType::Unknown.max_light(), ColorType::Light);
        assert_eq!(ColorType::Dark.max_light(), ColorType::Dark);
    }

    #[test]
    fn size_mode_env_values() {
        // C++ fetchSizeMode：toInt 后 static_cast，isCompactMode 只认 1
        assert_eq!(SizeMode::from_env_value("1"), SizeMode::Compact);
        assert_eq!(SizeMode::from_env_value(" 1 "), SizeMode::Compact);
        assert_eq!(SizeMode::from_env_value("0"), SizeMode::Normal);
        assert_eq!(SizeMode::from_env_value("2"), SizeMode::Normal);
        assert_eq!(SizeMode::from_env_value("compact"), SizeMode::Normal);
        assert_eq!(SizeMode::from_env_value(""), SizeMode::Normal);
    }

    #[test]
    fn size_mode_frame_radius() {
        assert_eq!(SizeMode::Compact.frame_radius(), 6.0);
        assert_eq!(SizeMode::Normal.frame_radius(), 8.0);
        assert!(SizeMode::Compact.is_compact());
        assert!(!SizeMode::Normal.is_compact());
    }
}
