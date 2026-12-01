//! 字体配置与文本度量（T5）。
//!
//! 设计要点（.relay/spec/cross-platform/design.md「字体」节）：
//! - 库默认**不绑定**任何具体字体族：`FontConfig::system()` 的 family 为
//!   `None`，渲染时映射 gpui 的 `.SystemUIFont`（跟随平台系统字体）；
//! - 文本度量来自 `TextSystem` 实测（`remeasure`），无 TextSystem 时回退
//!   DTK 基准 16px/24px（Noto Sans CJK SC 基准标定）；
//! - `line_height` 显式设置时优先于度量值（应用级覆盖）。

use gpui_kit::{App, Font, FontFallbacks, FontWeight, SharedString};

/// CJK 回退族（T8）：主字体缺汉字字形时按序尝试。
///
/// 覆盖三大平台桌面中文默认：Linux fontconfig（Noto CJK / 思源）、
/// Windows DirectWrite（微软雅黑）、macOS CoreText（苹方）。gpui 的
/// font-kit 各栈对逐字回退能力不同（见 docs/fonts.md），显式列表兜底。
pub const CJK_FALLBACK_FAMILIES: &[&str] = &[
    "Noto Sans CJK SC",
    "Source Han Sans SC",
    "Microsoft YaHei",
    "PingFang SC",
];

/// 应用级字体配置：`None` = 系统/主题默认（不绑定具体族名）。
#[derive(Clone, Debug, PartialEq)]
pub struct FontConfig {
    /// 正文字体族；`None` 映射 gpui `.SystemUIFont`。
    pub family: Option<SharedString>,
    /// 等宽字体族；`None` 暂随系统 UI 字体（平台等宽别名各栈不通用）。
    pub mono_family: Option<SharedString>,
    /// 逻辑 px 字号（DTK 基准 16.0，对应 Qt 12pt）。
    pub size: f64,
    /// 字重（DTK 基准 NORMAL；Qt 对齐注入 MEDIUM，见 gallery shell T35）。
    pub weight: FontWeight,
    /// 显式行高覆盖；`None` = 用 [`TextMetrics`] 的度量/回退值。
    pub line_height: Option<f64>,
    /// CJK 回退（T8）：默认开启，追加 [`CJK_FALLBACK_FAMILIES`] 到
    /// gpui `Font.fallbacks`；关闭后交由平台字体栈自行回退。
    pub cjk_fallback: bool,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self::system()
    }
}

impl FontConfig {
    /// 系统字体默认值：family=None、size=16.0、weight=NORMAL、line_height=None。
    pub fn system() -> Self {
        Self {
            family: None,
            mono_family: None,
            size: 16.0,
            weight: FontWeight::NORMAL,
            line_height: None,
            cjk_fallback: true,
        }
    }

    /// 映射为 gpui 渲染字体：family 为 `None` 时用 `.SystemUIFont`。
    pub fn to_gpui_font(&self) -> Font {
        let mut font = Font::default(); // ".SystemUIFont"
        if let Some(family) = &self.family {
            font.family = family.clone();
        }
        font.weight = self.weight;
        if self.cjk_fallback {
            font.fallbacks = Some(FontFallbacks::from_fonts(
                CJK_FALLBACK_FAMILIES
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ));
        }
        font
    }

    /// 生效字体族：显式 family > gpui 系统字体（`.SystemUIFont`）。
    /// T7：库内度量与渲染同源使用该值，不再硬编码具体族名。
    pub fn effective_family(&self) -> SharedString {
        self.family
            .clone()
            .unwrap_or_else(|| ".SystemUIFont".into())
    }

    /// 行高决策：显式设置 > 度量值。
    pub fn effective_line_height(&self, metrics: &TextMetrics) -> f64 {
        self.line_height.unwrap_or(metrics.line_height)
    }
}

/// 实测/回退的文本度量（逻辑 px）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextMetrics {
    /// 单行推荐行高（ascent + descent 四舍五入）。
    pub line_height: f64,
    /// 基线到字形顶部（hhea ascent，按当前字号换算）。
    pub ascent: f64,
    /// 基线到字形底部（hhea descent，按当前字号换算）。
    pub descent: f64,
}

impl Default for TextMetrics {
    fn default() -> Self {
        Self::fallback()
    }
}

impl TextMetrics {
    /// 无 TextSystem 时的回退值：DTK 基准 16px 字号行高 24
    /// （Noto Sans CJK SC hhea 1.16em/0.32em ≈ 23.7 → 24，与
    /// `widgets::sizemode::APP_FONT_LINE_HEIGHT` 一致）。
    pub fn fallback() -> Self {
        Self {
            line_height: 24.0,
            ascent: 18.5,
            descent: 5.5,
        }
    }

    /// 由实测 ascent/descent（同一字号）合成度量：行高 = 两者之和四舍五入。
    pub fn measured(ascent: f64, descent: f64) -> Self {
        Self {
            line_height: (ascent + descent).round(),
            ascent,
            descent,
        }
    }
}

/// `DtkTheme` 的字体门面（字体字段在 [`crate::state::DtkTheme`] 上，
/// 与 [`crate::state::ActiveDtkTheme`] 同风格挂到 `App`）。
pub trait DtkThemeFontExt {
    /// 当前字体配置。
    fn dtk_font(&self) -> FontConfig;
    /// 当前生效行高：显式 > 度量 > 回退 24。
    fn dtk_line_height(&self) -> f64;
}

impl DtkThemeFontExt for App {
    fn dtk_font(&self) -> FontConfig {
        crate::state::DtkTheme::font_config(self)
    }

    fn dtk_line_height(&self) -> f64 {
        crate::state::DtkTheme::effective_line_height(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_config_system_defaults() {
        let c = FontConfig::system();
        assert_eq!(c.family, None);
        assert_eq!(c.mono_family, None);
        assert_eq!(c.size, 16.0);
        assert_eq!(c.weight, FontWeight::NORMAL);
        assert_eq!(c.line_height, None);
        assert_eq!(c, FontConfig::default());
    }

    #[test]
    fn font_config_to_gpui_font() {
        // None → 系统字体（.SystemUIFont）。
        let f = FontConfig::system().to_gpui_font();
        assert_eq!(f.family, ".SystemUIFont");
        assert_eq!(f.weight, FontWeight::NORMAL);
        // Some → 显式族名 + 字重透传。
        let c = FontConfig {
            family: Some("My Font".into()),
            weight: FontWeight::MEDIUM,
            ..FontConfig::system()
        };
        let f = c.to_gpui_font();
        assert_eq!(f.family, "My Font");
        assert_eq!(f.weight, FontWeight::MEDIUM);
    }

    #[test]
    fn font_config_text_metrics_fallback() {
        let m = TextMetrics::fallback();
        assert_eq!(m.line_height, 24.0);
        assert_eq!(TextMetrics::default(), m);
    }

    #[test]
    fn font_config_measured_line_height_rounds() {
        // Noto Sans CJK SC 16px 实测约 18.56 + 5.12 → 24（DTK 基准）。
        let m = TextMetrics::measured(18.56, 5.12);
        assert_eq!(m.line_height, 24.0);
        assert_eq!(m.ascent, 18.56);
        assert_eq!(m.descent, 5.12);
    }

    #[test]
    fn font_config_cjk_fallback_default_on() {
        // T8：默认开启 CJK 回退，列表含三平台代表性中文字体。
        assert!(FontConfig::system().cjk_fallback);
        assert!(CJK_FALLBACK_FAMILIES.contains(&"Noto Sans CJK SC"));
        assert!(CJK_FALLBACK_FAMILIES.contains(&"Microsoft YaHei"));
        assert!(CJK_FALLBACK_FAMILIES.contains(&"PingFang SC"));
    }

    #[test]
    fn font_config_effective_family() {
        // 未设置 → gpui 系统字体特殊族名（跨平台由渲染栈解析）。
        assert_eq!(FontConfig::system().effective_family(), ".SystemUIFont");
        // 显式族名透传（gallery 视觉基准注入 Noto 即走这里）。
        let c = FontConfig {
            family: Some("Noto Sans CJK SC".into()),
            ..FontConfig::system()
        };
        assert_eq!(c.effective_family(), "Noto Sans CJK SC");
    }

    #[test]
    fn font_config_line_height_preference() {
        let metrics = TextMetrics::fallback();
        // 显式行高优先。
        let c = FontConfig {
            line_height: Some(26.0),
            ..FontConfig::system()
        };
        assert_eq!(c.effective_line_height(&metrics), 26.0);
        // 未设置 → 度量/回退值。
        assert_eq!(FontConfig::system().effective_line_height(&metrics), 24.0);
    }
}
