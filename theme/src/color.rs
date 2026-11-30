//! DTK 颜色算法 —— 与 dtkgui `dguiapplicationhelper.cpp` 逐行对齐。
//!
//! 真值来源（本仓库 `.reference/dtkgui/src/kernel/dguiapplicationhelper.cpp`）：
//! - `adjustColorValue` L640：`inc>0 ? (max-base)*inc/100.0+base : base*(1+inc/100.0)`，
//!   C++ 双精度计算后隐式转 int（向零截断）——Rust 侧同样 `as i32` 截断以保持逐位一致。
//! - `adjustColor` L712：RGB 规格的颜色先 adjustRGB（含 alpha），再 adjustHSL（不含 alpha，
//!   且 H==0 时不调整色调）。
//! - `blendColor` L776：上层 alpha 加权混到下层，结果 alpha 取下层。
//! - `toColorType` L1445：`Y = 0.299R + 0.587G + 0.114B`，`qRound(Y*255) > 191` → Light。

use gpui_kit::Hsla;

/// 主题类型（对应 `DGuiApplicationHelper::ColorType`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColorType {
    #[default]
    Unknown,
    Light,
    Dark,
}

impl ColorType {
    pub fn is_dark(self) -> bool {
        matches!(self, ColorType::Dark)
    }
}

/// 直角 RGBA 颜色（straight alpha，各分量 0.0–1.0，f64 保持算法精度）。
///
/// 只作算法层表示；进 GPUI 渲染用 [`DtkColor::to_hsla`]。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DtkColor {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl DtkColor {
    pub const fn rgb(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f64 / 255.0,
            g: g as f64 / 255.0,
            b: b as f64 / 255.0,
            a: a as f64 / 255.0,
        }
    }

    /// `#RRGGBB` / `#RRGGBBAA`。
    pub fn from_hex(hex: &str) -> Option<Self> {
        let h = hex.trim().trim_start_matches('#');
        let two = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
        match h.len() {
            6 => Some(Self::from_rgba8(two(0)?, two(2)?, two(4)?, 255)),
            8 => Some(Self::from_rgba8(two(0)?, two(2)?, two(4)?, two(6)?)),
            _ => None,
        }
    }

    /// 8 位大写 hex；alpha 不足 255 时输出 `#RRGGBBAA`，否则 `#RRGGBB`。
    pub fn to_hex(&self) -> String {
        let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let (r, g, b, a) = (c(self.r), c(self.g), c(self.b), c(self.a));
        if a == 255 {
            format!("#{r:02X}{g:02X}{b:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        }
    }

    /// 亮度（YUV 的 Y），0.0–1.0。
    pub fn luminance(&self) -> f64 {
        0.299 * self.r + 0.587 * self.g + 0.114 * self.b
    }

    pub fn to_hsla(self) -> Hsla {
        Hsla::from(self.to_rgba())
    }

    pub fn to_rgba(self) -> gpui_kit::Rgba {
        gpui_kit::Rgba {
            r: self.r as f32,
            g: self.g as f32,
            b: self.b as f32,
            a: self.a as f32,
        }
    }

    /// Qt `QColor::getHsl` 语义：H 0–359（无彩色时 −1）、S/L 0–255、A 0–255。
    ///
    /// 非 Hsl 规格先走 `toHsl()`：16 位定点存储 `qRound(x * 65535)`（色相 `qRound(deg * 100)`），
    /// 读回时 H = 存储值/100（整除）、S/L = `qt_div_257`（含 +128 取整）。整除后的色相
    /// 等价于 `floor(deg + 0.005)`——注意不是 `round(deg / 360 * 359)`（后者在色相 >181°
    /// 时会偏 1°，如 335° → 334；T37 以 t37_hsl 探针实测校准）。
    fn get_hsl(self) -> (i32, i32, i32, i32) {
        let (r, g, b) = (self.r, self.g, self.b);
        let max = r.max(g.max(b));
        let min = r.min(g.min(b));
        let delta = max - min;
        let mut h = 0.0;
        let s = if max == min {
            0.0
        } else {
            let d = delta;
            if max == r {
                let x = (g - b) / d;
                let x = if g < b { x + 6.0 } else { x };
                h = x * 60.0;
            } else if max == g {
                h = ((b - r) / d + 2.0) * 60.0;
            } else {
                h = ((r - g) / d + 4.0) * 60.0;
            }
            // Qt getHsl: S = delta / (1 - |2L - 1|)，L 为 (max+min)/2
            let l = (max + min) / 2.0;
            let denom = if l <= 0.5 { max + min } else { 2.0 - max - min };
            (d / denom).clamp(0.0, 1.0)
        };
        let l = (max + min) / 2.0;
        // 无彩色时 Qt 存 USHRT_MAX → 返回 −1；有色相时 floor(deg + 0.005)（见上注）
        let h_i = if s == 0.0 { -1 } else { ((h + 0.005).floor() as i32).min(359) };
        (
            h_i,
            (s * 255.0).round().clamp(0.0, 255.0) as i32,
            (l * 255.0).round().clamp(0.0, 255.0) as i32,
            (self.a * 255.0).round().clamp(0.0, 255.0) as i32,
        )
    }

    /// Qt `QColor::fromHsl(H, S, L, A)` 语义（H 0–359，S/L/A 0–255）。
    fn from_hsl(h: i32, s: i32, l: i32, a: i32) -> Self {
        let (h, s, l) = (h as f64, s as f64 / 255.0, l as f64 / 255.0);
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let hp = h / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r1, g1, b1) = match hp as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        Self {
            r: (r1 + m).clamp(0.0, 1.0),
            g: (g1 + m).clamp(0.0, 1.0),
            b: (b1 + m).clamp(0.0, 1.0),
            a: a as f64 / 255.0,
        }
    }
}

/// `adjustColorValue`（dguiapplicationhelper.cpp L640）——含 C++ 隐式转 int 的向零截断。
pub fn adjust_color_value(base: i32, increment: i8, max: i32) -> i32 {
    let v = if increment > 0 {
        (max - base) as f64 * increment as f64 / 100.0 + base as f64
    } else {
        base as f64 * (1.0 + increment as f64 / 100.0)
    };
    v as i32
}

/// `adjustHSLColor`（L660）：H（仅 H>0 时调整，max 359）、S、L；alpha 不动。
fn adjust_hsl(base: DtkColor, hue: i8, saturation: i8, lightness: i8) -> DtkColor {
    if hue == 0 && saturation == 0 && lightness == 0 {
        return base;
    }
    let (h, s, l, a) = base.get_hsl();
    let h = if h > 0 { adjust_color_value(h, hue, 359) } else { h };
    let s = adjust_color_value(s, saturation, 255);
    let l = adjust_color_value(l, lightness, 255);
    DtkColor::from_hsl(h, s, l, a)
}

/// `adjustRGBColor`（L678）：R/G/B/A 四通道各 ±100。
fn adjust_rgb(base: DtkColor, red: i8, green: i8, blue: i8, alpha: i8) -> DtkColor {
    if red == 0 && green == 0 && blue == 0 && alpha == 0 {
        return base;
    }
    let ch = |v: f64, inc: i8| {
        let b = (v * 255.0).round().clamp(0.0, 255.0) as i32;
        adjust_color_value(b, inc, 255) as f64 / 255.0
    };
    DtkColor {
        r: ch(base.r, red),
        g: ch(base.g, green),
        b: ch(base.b, blue),
        a: ch(base.a, alpha),
    }
}

/// `DGuiApplicationHelper::adjustColor`（L712）——RGB 规格路径：先 RGB（含 alpha），后 HSL。
///
/// 各参数取值 −100–100；alpha 负值变透明、正值变不透明。
#[allow(clippy::too_many_arguments)]
pub fn adjust_color(
    base: DtkColor,
    hue: i8,
    saturation: i8,
    lightness: i8,
    red: i8,
    green: i8,
    blue: i8,
    alpha: i8,
) -> DtkColor {
    let c = adjust_rgb(base, red, green, blue, alpha);
    adjust_hsl(c, hue, saturation, lightness)
}

/// 仅亮度微调的便捷封装（hover/press 常用）。
pub fn adjust_lightness(base: DtkColor, lightness: i8) -> DtkColor {
    adjust_color(base, 0, 0, lightness, 0, 0, 0, 0)
}

/// `DGuiApplicationHelper::blendColor`（L776）：上层 alpha 加权混入下层，结果取下层 alpha。
pub fn blend_color(substrate: DtkColor, superstratum: DtkColor) -> DtkColor {
    if superstratum.a >= 1.0 {
        return superstratum;
    }
    let w = 1.0 - superstratum.a;
    let mix = |under: f64, over: f64| -> f64 {
        // C++: int r = w*c1 + a*c2（0–255 域，向零截断）
        let u = (under * 255.0).round().clamp(0.0, 255.0) as i32;
        let o = (over * 255.0).round().clamp(0.0, 255.0) as i32;
        (w * u as f64 + superstratum.a * o as f64) as i32 as f64 / 255.0
    };
    DtkColor {
        r: mix(substrate.r, superstratum.r),
        g: mix(substrate.g, superstratum.g),
        b: mix(substrate.b, superstratum.b),
        a: substrate.a,
    }
}

/// `DGuiApplicationHelper::toColorType`（L1445）：亮度 >191（qRound 后）为浅色。
pub fn to_color_type(color: DtkColor) -> ColorType {
    // qRound：四舍五入（Qt 对 .5 向远离零取整）
    let y = (color.luminance() * 255.0 + 0.5).floor();
    if y > 191.0 {
        ColorType::Light
    } else {
        ColorType::Dark
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex8(r: u8, g: u8, b: u8, a: u8) -> String {
        DtkColor::from_rgba8(r, g, b, a).to_hex()
    }

    #[test]
    fn adjust_color_value_matches_cpp() {
        assert_eq!(adjust_color_value(128, -60, 255), 51); // 51.2 → 51（截断）
        assert_eq!(adjust_color_value(255, -100, 255), 0);
        assert_eq!(adjust_color_value(0, 100, 255), 255);
        assert_eq!(adjust_color_value(10, 50, 255), 132); // (245)*0.5+10 = 132.5 → 132
        assert_eq!(adjust_color_value(0, 50, 359), 179); // hue 半程
        assert_eq!(adjust_color_value(100, 0, 255), 100); // 0 不变
    }

    #[test]
    fn adjust_alpha_channel() {
        // Text Disabled 规则：adjustColor(color, alpha=-60)
        let c = DtkColor::from_rgba8(0, 0, 0, 178);
        let out = adjust_color(c, 0, 0, 0, 0, 0, 0, -60);
        assert_eq!(out.to_hex(), "#00000047"); // 178*0.4 = 71.2 → 71
    }

    #[test]
    fn adjust_hue_only_when_h_positive() {
        let black = DtkColor::from_rgba8(0, 0, 0, 255);
        let out = adjust_color(black, 50, 0, 0, 0, 0, 0, 0);
        assert_eq!(out.to_hex(), "#000000"); // H==0 不调
        let white = DtkColor::from_rgba8(255, 255, 255, 255);
        let out = adjust_color(white, 50, 0, 0, 0, 0, 0, 0);
        assert_eq!(out.to_hex(), "#FFFFFF"); // S==0 无彩色不调
    }

    #[test]
    fn hover_lightness_rules() {
        // generatedBrush: Button hover，light 主题 L-10。
        // 走 HSL 域：#E5E5E5 的 L=229，229*0.9=206.1 → 206 → #CECECE（变深）
        let button = DtkColor::from_hex("#E5E5E5").unwrap();
        assert_eq!(adjust_lightness(button, -10).to_hex(), "#CECECE");
        // Highlight hover：L+20（127*1.2=152.4 → 152，蓝但更亮）
        let hl = DtkColor::from_hex("#0081FF").unwrap();
        let out = adjust_lightness(hl, 20);
        assert_eq!(out.a, 1.0);
        assert_ne!(out.to_hex(), "#0081FF");
    }

    #[test]
    fn blend_color_weighted() {
        // light Disabled Button：blend(button #E5E5E5, window #F8F8F8 α0.6)
        let button = DtkColor::from_hex("#E5E5E5").unwrap();
        let mask = DtkColor::rgba(248.0 / 255.0, 248.0 / 255.0, 248.0 / 255.0, 0.6);
        let out = blend_color(button, mask);
        assert_eq!(out.to_hex(), "#F0F0F0"); // 0.4*229 + 0.6*248 = 240.4 → 240
        assert_eq!(out.a, 1.0); // 结果 alpha 取下层
    }

    #[test]
    fn blend_opaque_over_returns_over() {
        let out = blend_color(
            DtkColor::from_hex("#000000").unwrap(),
            DtkColor::from_hex("#FFFFFF").unwrap(),
        );
        assert_eq!(out.to_hex(), "#FFFFFF");
    }

    #[test]
    fn theme_type_by_luminance() {
        assert_eq!(to_color_type(DtkColor::from_hex("#F8F8F8").unwrap()), ColorType::Light);
        assert_eq!(to_color_type(DtkColor::from_hex("#252525").unwrap()), ColorType::Dark);
        assert_eq!(to_color_type(DtkColor::from_hex("#0081FF").unwrap()), ColorType::Dark);
        assert_eq!(to_color_type(DtkColor::from_hex("#FFFFFF").unwrap()), ColorType::Light);
    }

    #[test]
    fn hex_roundtrip() {
        assert_eq!(DtkColor::from_hex("#0081ff").unwrap().to_hex(), "#0081FF");
        assert_eq!(hex8(0, 0, 0, 178), "#000000B2");
        assert_eq!(DtkColor::from_hex("#000000B2").unwrap().a, 178.0 / 255.0);
    }

    #[test]
    fn to_hsla_conversion() {
        let h = DtkColor::from_hex("#FF0000").unwrap().to_hsla();
        assert!((h.h - 0.0).abs() < 0.01 || (h.h - 1.0).abs() < 0.01);
        assert!(h.s > 0.99);
        assert!((h.l - 0.5).abs() < 0.01);
    }
}
