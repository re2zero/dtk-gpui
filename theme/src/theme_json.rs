//! DTK 调色板 → gpui-kit Theme JSON 映射。
//!
//! 双层取色的第一层：把 DTK 四张色表映射到 gpui-kit `ThemeConfig` 的语义键，
//! 让 gpui-kit 自带组件（菜单/弹层/滚动条/输入框）也呈现 DTK 观感。
//! DPalette 扩展角色（ItemBackground/TextTips/FrameBorder…）经
//! [`crate::state::ActiveDtkTheme`] 第二层直接取值，不进此映射。
//!
//! 交互态颜色按 `DStyle::generatedBrush`（dstyle.cpp）规则用本 crate 的
//! 颜色算法现场计算，不是猜测值：
//! - hover：Button/Light/Dark → L±10（dark +10 / light -10）；Highlight → L+20
//! - press：Button → adjust(L-20, B+20) 再混 Highlight(α0.1)

use std::rc::Rc;

use gpui_kit::component::theme::{Theme, ThemeConfig, ThemeMode};
use gpui_kit::App;

use crate::color::{adjust_color, adjust_lightness, blend_color, ColorType, DtkColor};
use crate::palette::standard_palette;
use crate::state::SizeMode;

/// 按钮的 hover/press 色（generatedBrush 规则）。
fn button_hover(button: DtkColor, dark: bool) -> DtkColor {
    adjust_lightness(button, if dark { 10 } else { -10 })
}

fn button_press(button: DtkColor, highlight: DtkColor) -> DtkColor {
    let c = adjust_color(button, 0, 0, -20, 0, 0, 20, 0);
    blend_color(c, DtkColor { a: 0.1, ..highlight })
}

fn primary_hover(highlight: DtkColor) -> DtkColor {
    adjust_lightness(highlight, 20)
}

fn primary_press(highlight: DtkColor) -> DtkColor {
    adjust_lightness(highlight, -20)
}

/// 聚焦描边（T38 探针实测：PE_PanelLineEdit 聚焦 = 2px adjustColor(Highlight, −10L)，
/// light (22,98,212)、dark (2,70,180)；内容不位移由常驻隐形边框实现）。
///
/// T5：gpui-component 的 ring 是「外扩 3px、宽 3px、α0.5」的 halo（styled.rs
/// FOCUS_RING_WIDTH/OPACITY 私有常量不可调）。α0.5 的 3px 外圈 + 1px 实边视觉 ≈ Qt
/// 2px 实边偏淡——此处把 ring 色做成 α0.9 近似补足（gpui Hsla a 字段写入会保留）。
fn focus_border(highlight: DtkColor) -> DtkColor {
    DtkColor { a: 0.9, ..adjust_lightness(highlight, -10) }
}

/// 生成 DTK 主题的 gpui-kit `ThemeConfig` JSON。
///
/// `radius` 取 `PM_FrameRadius`：紧凑 6 / 普通 8（dstyle.cpp:1659），
/// 让 gpui-kit 自带组件（Input/Menu…）的圆角随尺寸模式切换。
pub fn config_json(color_type: ColorType, size_mode: SizeMode) -> String {
    let p = standard_palette(color_type);
    let dark = matches!(color_type, ColorType::Dark);
    let radius = size_mode.frame_radius() as u64;
    let c = |v: serde_json::Value| v;
    let hex = |col: DtkColor| serde_json::Value::String(col.to_hex());
    let _ = c;

    let v = serde_json::json!({
        "name": if dark { "DTK Dark" } else { "DTK Light" },
        "mode": if dark { "dark" } else { "light" },
        "radius": radius,     // PM_FrameRadius（尺寸模式相关：6/8）
        "radius.lg": radius,
        "window.radius": 18,  // PM_TopLevelWindowRadius
        "colors": {
            // 基面
            "background": hex(p.window()),
            "foreground": hex(p.text()),
            "border": hex(p.frame_border()),
            "secondary": hex(p.button()),
            "secondary.foreground": hex(p.q(crate::palette::ColorGroup::Normal, crate::palette::Role::ButtonText)),
            "muted": hex(p.item_background()),
            "muted.foreground": hex(p.text_tips()),
            "accent": hex(p.item_background()),       // hover 背景（MenuItem/ListItem）
            "accent.foreground": hex(p.text_title()),
            "title_bar.background": hex(p.window()),
            "sidebar.background": hex(p.window()),
            "popover.background": hex(p.base()),
            "input.background": hex(p.base()),
            "input.foreground": hex(p.text()),
            // T38：Qt 未聚焦 LineEdit 无描边（Button 填充即边框色，隐形常驻保内容不位移）
            "input.border": hex(p.button()),
            // 聚焦描边 = adjustColor(Highlight, −10L)（gpui-component ring/focus 染边）
            "ring": hex(focus_border(p.highlight())),
            "link": hex(p.q(crate::palette::ColorGroup::Normal, crate::palette::Role::Link)),
            // 主按钮（Highlight）
            "primary": hex(p.highlight()),
            "primary.foreground": hex(p.highlighted_text()),
            "button.primary.background": hex(p.highlight()),
            "button.primary.foreground": hex(p.highlighted_text()),
            "button.primary.hover.background": hex(primary_hover(p.highlight())),
            "button.primary.active.background": hex(primary_press(p.highlight())),
            // 普通按钮（Button）
            "button.background": hex(p.button()),
            "button.foreground": hex(p.q(crate::palette::ColorGroup::Normal, crate::palette::Role::ButtonText)),
            "button.hover.background": hex(button_hover(p.button(), dark)),
            "button.active.background": hex(button_press(p.button(), p.highlight())),
            // 次要按钮同普通按钮
            "button.secondary.background": hex(p.button()),
            "button.secondary.foreground": hex(p.q(crate::palette::ColorGroup::Normal, crate::palette::Role::ButtonText)),
            "button.secondary.hover.background": hex(button_hover(p.button(), dark)),
            "button.secondary.active.background": hex(button_press(p.button(), p.highlight())),
            // 警告（TextWarning）
            "danger": hex(p.text_warning()),
            "danger.foreground": serde_json::Value::String("#FFFFFF".into()),
            "button.danger.background": hex(p.text_warning()),
            "button.danger.foreground": serde_json::Value::String("#FFFFFF".into()),
            "button.danger.hover.background": hex(primary_hover(p.text_warning())),
            "button.danger.active.background": hex(primary_press(p.text_warning())),
        }
    });
    v.to_string()
}

/// 解析为 gpui-kit ThemeConfig（验证 JSON 合法性）。
pub fn load_config(color_type: ColorType, size_mode: SizeMode) -> ThemeConfig {
    serde_json::from_str::<ThemeConfig>(&config_json(color_type, size_mode))
        .expect("dtk theme config json must be valid")
}

/// 应用 DTK 主题到 gpui-kit 全局 Theme（切换亮暗/尺寸模式时调用）。
pub fn apply(cx: &mut App, color_type: ColorType, size_mode: SizeMode) {
    let cfg = Rc::new(load_config(color_type, size_mode));
    let mode = if color_type.is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::update(cx, |theme| {
        theme.mode = mode;
        theme.apply_config(&cfg);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_config_json_valid_and_keyed() {
        let cfg = load_config(ColorType::Light, SizeMode::Normal);
        assert_eq!(cfg.name.to_string(), "DTK Light");
        let v: serde_json::Value =
            serde_json::from_str(&config_json(ColorType::Light, SizeMode::Normal)).unwrap();
        assert_eq!(v["colors"]["background"], "#F8F8F8");
        assert_eq!(v["colors"]["primary"], "#1F6EE7"); // T37 accent 覆盖
        assert_eq!(v["colors"]["foreground"], "#000000B2");
        assert_eq!(v["colors"]["danger"], "#FF5736");
        assert_eq!(v["window.radius"], 18);
        // PM_FrameRadius 普通 8
        assert_eq!(v["radius"], 8);
        // hover 是按 generatedBrush 计算的具体值，不等于基色
        assert_ne!(v["colors"]["button.hover.background"], "#E5E5E5");
    }

    #[test]
    fn compact_config_uses_frame_radius_6() {
        let v: serde_json::Value =
            serde_json::from_str(&config_json(ColorType::Light, SizeMode::Compact)).unwrap();
        assert_eq!(v["radius"], 6);
        assert_eq!(v["radius.lg"], 6);
        // 顶窗圆角与尺寸模式无关
        assert_eq!(v["window.radius"], 18);
        let _ = load_config(ColorType::Dark, SizeMode::Compact);
    }

    #[test]
    fn dark_config_valid() {
        let v: serde_json::Value =
            serde_json::from_str(&config_json(ColorType::Dark, SizeMode::Normal)).unwrap();
        assert_eq!(v["colors"]["background"], "#252525");
        assert_eq!(v["colors"]["primary"], "#024CCA");
        assert_eq!(v["colors"]["danger"], "#E43F2E");
    }

    #[test]
    fn button_press_blends_highlight() {
        let button = DtkColor::from_hex("#E5E5E5").unwrap();
        let out = button_press(button, DtkColor::from_hex("#0081FF").unwrap());
        // L-20 → 0xD1；B+20 → 0xE5；再混 highlight α0.1 → R,G 变蓝移
        assert_ne!(out.to_hex(), "#E5E5E5");
        assert_eq!(out.a, 1.0);
    }
}
