//! DTK 调色板真值与派生规则。
//!
//! 真值来源：`dguiapplicationhelper.cpp` L793-867 四张静态表
//! （light_qpalette / dark_qpalette / light_dpalette / dark_dpalette）；
//! 派生规则：`generatePaletteColor_helper` L1000-1033（Disabled/Inactive 组加工）。
//!
//! 注意 alpha 整数都镜像 C++ 的 double→int 截断：`0.7*255 → 178`（非 179）。

use crate::color::{blend_color, adjust_color, ColorType, DtkColor};

/// QPalette 角色（DTK 标准表覆盖的 20 个）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Role {
    WindowText = 0,
    Button,
    Light,
    Midlight,
    Dark,
    Mid,
    Text,
    BrightText,
    ButtonText,
    Base,
    Window,
    Shadow,
    Highlight,
    HighlightedText,
    Link,
    LinkVisited,
    AlternateBase,
    NoRole,
    ToolTipBase,
    ToolTipText,
}

pub const N_ROLES: usize = 20;

/// DPalette 扩展角色（`dpalette.h` ColorType 枚举，去掉 NoType）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum DRole {
    ItemBackground = 0,
    TextTitle,
    TextTips,
    TextWarning,
    TextLively,
    LightLively,
    DarkLively,
    FrameBorder,
    PlaceholderText,
    FrameShadowBorder,
    ObviousBackground,
}

pub const N_DROLES: usize = 11;

/// 调色板分组（对应 QPalette::ColorGroup）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorGroup {
    Normal,
    Disabled,
    Inactive,
}

pub type RoleTable = [DtkColor; N_ROLES];
pub type DRoleTable = [DtkColor; N_DROLES];

/// 标准调色板：Normal 组为真值表，Disabled/Inactive 按规则派生。
#[derive(Clone, Debug)]
pub struct Palette {
    pub color_type: ColorType,
    pub normal: RoleTable,
    pub disabled: RoleTable,
    pub inactive: RoleTable,
    pub ext_normal: DRoleTable,
    pub ext_disabled: DRoleTable,
    pub ext_inactive: DRoleTable,
}

impl Palette {
    pub fn q(&self, group: ColorGroup, role: Role) -> DtkColor {
        let t = match group {
            ColorGroup::Normal => &self.normal,
            ColorGroup::Disabled => &self.disabled,
            ColorGroup::Inactive => &self.inactive,
        };
        t[role as usize]
    }

    pub fn d(&self, group: ColorGroup, role: DRole) -> DtkColor {
        let t = match group {
            ColorGroup::Normal => &self.ext_normal,
            ColorGroup::Disabled => &self.ext_disabled,
            ColorGroup::Inactive => &self.ext_inactive,
        };
        t[role as usize]
    }

    // —— 常用 Normal 组便捷访问 ——
    pub fn window(&self) -> DtkColor {
        self.normal[Role::Window as usize]
    }
    pub fn base(&self) -> DtkColor {
        self.normal[Role::Base as usize]
    }
    pub fn button(&self) -> DtkColor {
        self.normal[Role::Button as usize]
    }
    pub fn text(&self) -> DtkColor {
        self.normal[Role::Text as usize]
    }
    pub fn window_text(&self) -> DtkColor {
        self.normal[Role::WindowText as usize]
    }
    pub fn button_text(&self) -> DtkColor {
        self.normal[Role::ButtonText as usize]
    }
    pub fn highlight(&self) -> DtkColor {
        self.normal[Role::Highlight as usize]
    }
    pub fn highlighted_text(&self) -> DtkColor {
        self.normal[Role::HighlightedText as usize]
    }
    pub fn placeholder_text(&self) -> DtkColor {
        self.ext_normal[DRole::PlaceholderText as usize]
    }
    pub fn text_tips(&self) -> DtkColor {
        self.ext_normal[DRole::TextTips as usize]
    }
    pub fn text_title(&self) -> DtkColor {
        self.ext_normal[DRole::TextTitle as usize]
    }
    pub fn text_warning(&self) -> DtkColor {
        self.ext_normal[DRole::TextWarning as usize]
    }
    pub fn item_background(&self) -> DtkColor {
        self.ext_normal[DRole::ItemBackground as usize]
    }
    pub fn frame_border(&self) -> DtkColor {
        self.ext_normal[DRole::FrameBorder as usize]
    }
    pub fn frame_shadow_border(&self) -> DtkColor {
        self.ext_normal[DRole::FrameShadowBorder as usize]
    }
    pub fn obvious_background(&self) -> DtkColor {
        self.ext_normal[DRole::ObviousBackground as usize]
    }
}

/// `standardPalette(type)`（L875 起）：四张静态表原值。
fn light_qpalette() -> RoleTable {
    let t = 178.0 / 255.0; // 0.7*255 → 178
    [
        DtkColor::rgba(0.0, 0.0, 0.0, t),           // WindowText
        DtkColor::from_hex("#E5E5E5").unwrap(),     // Button
        DtkColor::from_hex("#E6E6E6").unwrap(),     // Light
        DtkColor::from_hex("#E5E5E5").unwrap(),     // Midlight
        DtkColor::from_hex("#E3E3E3").unwrap(),     // Dark
        DtkColor::from_hex("#E4E4E4").unwrap(),     // Mid
        DtkColor::rgba(0.0, 0.0, 0.0, t),           // Text
        DtkColor::from_hex("#000000").unwrap(),     // BrightText
        DtkColor::rgba(0.0, 0.0, 0.0, t),           // ButtonText
        DtkColor::from_hex("#FFFFFF").unwrap(),     // Base
        DtkColor::from_hex("#F8F8F8").unwrap(),     // Window
        DtkColor::rgba(0.0, 0.0, 0.0, 12.0 / 255.0), // Shadow
        DtkColor::from_hex("#0081FF").unwrap(),     // Highlight
        DtkColor::from_hex("#FFFFFF").unwrap(),     // HighlightedText
        DtkColor::from_hex("#0082FA").unwrap(),     // Link
        DtkColor::from_hex("#AD4579").unwrap(),     // LinkVisited
        DtkColor::rgba(0.0, 0.0, 0.0, 7.0 / 255.0), // AlternateBase
        DtkColor::from_hex("#FFFFFF").unwrap(),     // NoRole
        DtkColor::rgba(1.0, 1.0, 1.0, 204.0 / 255.0), // ToolTipBase
        DtkColor::rgba(0.0, 0.0, 0.0, 216.0 / 255.0), // ToolTipText
    ]
}

fn dark_qpalette() -> RoleTable {
    let t = 178.0 / 255.0;
    [
        DtkColor::rgba(1.0, 1.0, 1.0, t),           // WindowText
        DtkColor::from_hex("#444444").unwrap(),     // Button
        DtkColor::from_hex("#484848").unwrap(),     // Light
        DtkColor::from_hex("#474747").unwrap(),     // Midlight
        DtkColor::from_hex("#414141").unwrap(),     // Dark
        DtkColor::from_hex("#434343").unwrap(),     // Mid
        DtkColor::rgba(1.0, 1.0, 1.0, t),           // Text
        DtkColor::from_hex("#FFFFFF").unwrap(),     // BrightText
        DtkColor::rgba(1.0, 1.0, 1.0, t),           // ButtonText
        DtkColor::from_hex("#282828").unwrap(),     // Base
        DtkColor::from_hex("#252525").unwrap(),     // Window
        DtkColor::rgba(0.0, 0.0, 0.0, 12.0 / 255.0), // Shadow
        DtkColor::from_hex("#024CCA").unwrap(),     // Highlight
        DtkColor::from_hex("#F1F6FF").unwrap(),     // HighlightedText
        DtkColor::from_hex("#0082FA").unwrap(),     // Link
        DtkColor::from_hex("#AD4579").unwrap(),     // LinkVisited
        DtkColor::rgba(0.0, 0.0, 0.0, 12.0 / 255.0), // AlternateBase
        DtkColor::from_hex("#000000").unwrap(),     // NoRole
        DtkColor::rgba(45.0 / 255.0, 45.0 / 255.0, 45.0 / 255.0, 204.0 / 255.0), // ToolTipBase
        DtkColor::rgba(1.0, 1.0, 1.0, 216.0 / 255.0), // ToolTipText
    ]
}

fn light_dpalette() -> DRoleTable {
    [
        DtkColor::rgba(0.0, 0.0, 0.0, 7.0 / 255.0),   // ItemBackground
        DtkColor::rgba(0.0, 0.0, 0.0, 216.0 / 255.0), // TextTitle
        DtkColor::rgba(0.0, 0.0, 0.0, 153.0 / 255.0), // TextTips
        DtkColor::from_hex("#FF5736").unwrap(),       // TextWarning
        DtkColor::from_hex("#000000").unwrap(),       // TextLively
        DtkColor::from_hex("#0081FF").unwrap(),       // LightLively
        DtkColor::from_hex("#0081FF").unwrap(),       // DarkLively
        DtkColor::rgba(0.0, 0.0, 0.0, 12.0 / 255.0),  // FrameBorder
        DtkColor::rgba(85.0 / 255.0, 85.0 / 255.0, 85.0 / 255.0, 102.0 / 255.0), // PlaceholderText
        DtkColor::rgba(0.0, 0.0, 0.0, 25.0 / 255.0),  // FrameShadowBorder
        DtkColor::rgba(0.0, 0.0, 0.0, 25.0 / 255.0),  // ObviousBackground
    ]
}

fn dark_dpalette() -> DRoleTable {
    [
        DtkColor::rgba(1.0, 1.0, 1.0, 12.0 / 255.0),  // ItemBackground
        DtkColor::rgba(1.0, 1.0, 1.0, 216.0 / 255.0), // TextTitle
        DtkColor::rgba(1.0, 1.0, 1.0, 153.0 / 255.0), // TextTips
        DtkColor::from_hex("#E43F2E").unwrap(),       // TextWarning
        DtkColor::from_hex("#FFFFFF").unwrap(),       // TextLively
        DtkColor::from_hex("#0059D2").unwrap(),       // LightLively
        DtkColor::from_hex("#0059D2").unwrap(),       // DarkLively
        DtkColor::rgba(1.0, 1.0, 1.0, 25.0 / 255.0),  // FrameBorder
        DtkColor::rgba(192.0 / 255.0, 198.0 / 255.0, 212.0 / 255.0, 102.0 / 255.0), // PlaceholderText
        DtkColor::rgba(0.0, 0.0, 0.0, 204.0 / 255.0), // FrameShadowBorder
        DtkColor::rgba(1.0, 1.0, 1.0, 25.0 / 255.0),  // ObviousBackground
    ]
}

/// `generatePaletteColor_helper`（L1000-1033）：
/// - mask = Window 色改 alpha（light .6/.4，dark .7/.6）
/// - Disabled = blendColor(原色, mask)；Text 角色例外：adjustColor(原色, alpha=-60)
/// - Window 角色例外（L1045）：Disabled/Inactive = 原色
/// - Inactive = blendColor(原色, mask)（UseInactiveColorGroup 默认开）
fn derive(normal: &RoleTable, dark: bool) -> (RoleTable, RoleTable) {
    let window = normal[Role::Window as usize];
    let (da, ia) = if dark { (0.7, 0.6) } else { (0.6, 0.4) };
    let mask = |a: f64| DtkColor { a, ..window };
    let disable_mask = mask(da);
    let inactive_mask = mask(ia);
    let mut disabled = *normal;
    let mut inactive = *normal;
    for r in 0..N_ROLES {
        let role: Role = unsafe { core::mem::transmute(r) };
        if role == Role::Window {
            continue; // L1045：Window 不派生
        }
        let c = normal[r];
        disabled[r] = blend_color(c, disable_mask);
        if role == Role::Text {
            // L1024：disable text color only -60% alpha
            disabled[r] = adjust_color(c, 0, 0, 0, 0, 0, 0, -60);
        }
        inactive[r] = blend_color(c, inactive_mask);
    }
    (disabled, inactive)
}

fn derive_ext(ext: &DRoleTable, dark: bool) -> (DRoleTable, DRoleTable) {
    // 扩展角色走同一 helper（generatePaletteColor 的 DPalette::ColorType 重载，
    // 无 Window/Text 特例），全部 blend 派生。
    let window = if dark {
        dark_qpalette()[Role::Window as usize]
    } else {
        light_qpalette()[Role::Window as usize]
    };
    let (da, ia) = if dark { (0.7, 0.6) } else { (0.6, 0.4) };
    let disable_mask = DtkColor { a: da, ..window };
    let inactive_mask = DtkColor { a: ia, ..window };
    let mut disabled = *ext;
    let mut inactive = *ext;
    for i in 0..N_DROLES {
        disabled[i] = blend_color(ext[i], disable_mask);
        inactive[i] = blend_color(ext[i], inactive_mask);
    }
    (disabled, inactive)
}

/// 运行时平台 accent（T37 探针实测）：light 下 DGuiApplicationHelper 运行时
/// Highlight = 系统 accent `#1F6EE7`（dtkgui 表默认 #0081FF 只是无 accent 时的
/// 兜底；deepin 运行时被 DConfig accent 覆盖），dark = #024CCA 与表一致。
/// 库内不可读 DConfig → 默认取本机 Qt 实测值，`DTK_ACCENT` env 可覆盖。
fn runtime_accent(dark: bool) -> Option<DtkColor> {
    if let Ok(v) = std::env::var("DTK_ACCENT") {
        if let Some(c) = DtkColor::from_hex(&v) {
            return Some(c);
        }
    }
    if dark {
        None
    } else {
        Some(DtkColor::from_hex("#1F6EE7").unwrap())
    }
}

/// `DGuiApplicationHelper::standardPalette(type)` + 运行时 accent 覆盖。
pub fn standard_palette(color_type: ColorType) -> Palette {
    standard_palette_with_accent(color_type, None)
}

/// 同 [`standard_palette`]，但 `accent`（Some = 应用注入的高亮色）优先于运行时
/// accent（env/默认值）。应用层经 `DtkTheme::set_accent` 注入宿主自己的
/// accent 语义（如宿主配置里用户选中的高亮色）；`None` 回到平台真值。
/// 覆盖同样发生在 Disabled/Inactive 派生之前（Qt 同序）。
pub fn standard_palette_with_accent(color_type: ColorType, accent: Option<DtkColor>) -> Palette {
    let dark = matches!(color_type, ColorType::Dark);
    let mut normal = if dark { dark_qpalette() } else { light_qpalette() };
    let ext = if dark { dark_dpalette() } else { light_dpalette() };
    // accent 覆盖要在 Disabled/Inactive 派生之前（Qt 同序：运行时调色板整体派生）
    if let Some(a) = accent.or_else(|| runtime_accent(dark)) {
        normal[Role::Highlight as usize] = a;
    }
    let (disabled, inactive) = derive(&normal, dark);
    let (ext_disabled, ext_inactive) = derive_ext(&ext, dark);
    Palette {
        color_type,
        normal,
        disabled,
        inactive,
        ext_normal: ext,
        ext_disabled,
        ext_inactive,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_table_truth() {
        let p = standard_palette(ColorType::Light);
        assert_eq!(p.window().to_hex(), "#F8F8F8");
        assert_eq!(p.base().to_hex(), "#FFFFFF");
        assert_eq!(p.button().to_hex(), "#E5E5E5");
        // T37：运行时 light Highlight = 平台 accent（dtkgui 表默认 #0081FF 被 DConfig 覆盖）
        assert_eq!(p.highlight().to_hex(), "#1F6EE7");
        assert_eq!(p.highlighted_text().to_hex(), "#FFFFFF");
        assert_eq!(p.text().to_hex(), "#000000B2"); // 0.7*255 → 178
        assert_eq!(p.text_warning().to_hex(), "#FF5736");
        assert_eq!(p.item_background().to_hex(), "#00000007");
        assert_eq!(p.text_tips().to_hex(), "#00000099");
        assert_eq!(p.frame_border().to_hex(), "#0000000C");
        assert_eq!(p.placeholder_text().to_hex(), "#55555566");
        assert_eq!(p.frame_shadow_border().to_hex(), "#00000019");
    }

    #[test]
    fn dark_table_truth() {
        let p = standard_palette(ColorType::Dark);
        assert_eq!(p.window().to_hex(), "#252525");
        assert_eq!(p.base().to_hex(), "#282828");
        assert_eq!(p.button().to_hex(), "#444444");
        assert_eq!(p.highlight().to_hex(), "#024CCA");
        assert_eq!(p.highlighted_text().to_hex(), "#F1F6FF");
        assert_eq!(p.text().to_hex(), "#FFFFFFB2");
        assert_eq!(p.text_warning().to_hex(), "#E43F2E");
        assert_eq!(p.item_background().to_hex(), "#FFFFFF0C");
        assert_eq!(p.placeholder_text().to_hex(), "#C0C6D466");
        assert_eq!(p.frame_shadow_border().to_hex(), "#000000CC");
    }

    #[test]
    fn app_accent_overrides_runtime_accent() {
        let red = DtkColor::from_hex("#FF0000").unwrap();
        let p = standard_palette_with_accent(ColorType::Light, Some(red));
        assert_eq!(p.highlight(), red);
        // Disabled/Inactive 从覆盖后的 Highlight 派生（Qt 同序），不落在表值上。
        assert_ne!(p.q(ColorGroup::Disabled, Role::Highlight), red);
        // None 回到平台真值（与不带覆盖的 standard_palette 一致）。
        assert_eq!(
            standard_palette(ColorType::Light).highlight(),
            standard_palette_with_accent(ColorType::Light, None).highlight()
        );
        // dark 同样接受覆盖（平台 dark 无运行时 accent，本从表值）。
        let dark = standard_palette_with_accent(ColorType::Dark, Some(red));
        assert_eq!(dark.highlight(), red);
    }

    #[test]
    fn derived_groups_light() {
        let p = standard_palette(ColorType::Light);
        // Disabled Button = blend(#E5E5E5, #F8F8F8 α0.6) = #F0F0F0
        assert_eq!(p.q(ColorGroup::Disabled, Role::Button).to_hex(), "#F0F0F0");
        // Disabled Text = adjustColor(text, alpha -60)：178*0.4 = 71.2 → 71 = 0x47
        assert_eq!(p.q(ColorGroup::Disabled, Role::Text).to_hex(), "#00000047");
        // Inactive Button = blend(#E5E5E5, #F8F8F8 α0.4)：0.6*229+0.4*248 = 236.6 → 236
        assert_eq!(p.q(ColorGroup::Inactive, Role::Button).to_hex(), "#ECECEC");
        // Window 不派生（L1045）
        assert_eq!(p.q(ColorGroup::Disabled, Role::Window), p.window());
        assert_eq!(p.q(ColorGroup::Inactive, Role::Window), p.window());
    }

    #[test]
    fn derived_groups_dark() {
        let p = standard_palette(ColorType::Dark);
        // Disabled Button = blend(#444444, #252525 α0.7)：0.3*68+0.7*37 = 46.1 → 46
        assert_eq!(p.q(ColorGroup::Disabled, Role::Button).to_hex(), "#2E2E2E");
        // Disabled Highlight = blend(#024CCA, #252525 α0.7)：0.3*2+0.7*37 = 26.5 → 26
        //                                    0.3*76+0.7*37 = 48.7 → 48
        //                                    0.3*202+0.7*37 = 86.5 → 86
        assert_eq!(p.q(ColorGroup::Disabled, Role::Highlight).to_hex(), "#1A3056");
    }
}
