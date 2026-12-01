//! DTK 主题层：调色板真值、颜色算法、尺寸模式与 gpui-kit Theme 映射。
#![recursion_limit = "512"]
//!
//! 真值来源：`.reference/dtkgui/src/kernel/dguiapplicationhelper.cpp` L793-867
//! 四张颜色表与派生规则；交互态规则来自 `.reference/dtkwidget/src/widgets/dstyle.cpp`
//! 的 `generatedBrush`。
//!
//! - [`color`]：adjustColor / blendColor / toColorType（逐行对齐 C++，含截断语义）
//! - [`palette`]：四张色表 + Disabled/Inactive 派生（QPalette 20 角色 + DPalette 11 扩展角色）
//! - [`state`]：`DtkTheme` Global、`ActiveDtkTheme` 门面（`cx.dtk_palette()`）、SizeMode
//! - [`theme_json`]：DTK 调色板 → gpui-kit `ThemeConfig` JSON（双层取色第一层）

pub mod color;
pub mod font;
pub mod palette;
pub mod scale;
pub mod state;
pub mod theme_json;

pub use color::{adjust_color, adjust_lightness, blend_color, to_color_type, ColorType, DtkColor};
pub use font::{DtkThemeFontExt, FontConfig, TextMetrics};
pub use palette::{ColorGroup, DRole, Palette, Role};
pub use scale::{device_px, sanitize_dpr, snap_to_device};
pub use state::{ActiveDtkTheme, DtkTheme, SizeMode};
