//! 主题全局状态：亮暗类型、尺寸模式（紧凑/普通）与调色板入口。
//!
//! 对应 `DGuiApplicationHelper`（单例职责）+ `DSizeModeHelper`。
//! 平台侧的亮暗检测（DConfig org.deepin.dtk.preference / 窗口属性）由应用层
//! 决定后调 [`set_color_type`] 注入；本 crate 不做平台探测。

use gpui_kit::{App, Global};

use crate::color::ColorType;
use crate::palette::{standard_palette, Palette};
use crate::theme_json;

/// 尺寸模式（`DGuiApplicationHelper::SizeMode`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SizeMode {
    #[default]
    Normal,
    Compact,
}

/// 全局主题状态。
pub struct DtkTheme {
    color_type: ColorType,
    size_mode: SizeMode,
    palette: Palette,
}

impl Global for DtkTheme {}

impl DtkTheme {
    /// 初始化全局主题（应用启动时调用一次）。
    pub fn init(cx: &mut App, color_type: ColorType) {
        let t = color_type.max_light();
        cx.set_global(Self {
            color_type: t,
            size_mode: SizeMode::Normal,
            palette: standard_palette(t),
        });
        theme_json::apply(cx, t);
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
    pub fn set_color_type(cx: &mut App, color_type: ColorType) {
        let t = color_type.max_light();
        {
            let g = cx.global_mut::<Self>();
            g.color_type = t;
            g.palette = standard_palette(t);
        }
        theme_json::apply(cx, t);
    }

    pub fn set_size_mode(cx: &mut App, mode: SizeMode) {
        cx.global_mut::<Self>().size_mode = mode;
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
}
