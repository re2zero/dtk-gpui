//! gallery 页面组件：每页一个模块（collections 16 页 + gallery 9 个补充页）。

use crate::prelude::*;

pub(crate) mod buttons;
pub(crate) mod dialog;
pub(crate) mod drawer;
pub(crate) mod edit;
pub(crate) mod edits;
pub(crate) mod effects;
pub(crate) mod filedialog;
pub(crate) mod icons;
pub(crate) mod imageviewer;
pub(crate) mod layout;
pub(crate) mod lcdnumber;
pub(crate) mod listview;
pub(crate) mod menu;
pub(crate) mod message;
pub(crate) mod progress;
pub(crate) mod rubberband;
pub(crate) mod scrollbar;
pub(crate) mod selectors;
pub(crate) mod sizemode;
pub(crate) mod spinner;
pub(crate) mod tabbar;
pub(crate) mod tooltip;
pub(crate) mod tree;
pub(crate) mod widget;
pub(crate) mod window;

pub(crate) use buttons::build_buttons_page;
pub(crate) use dialog::build_dialog_page;
pub(crate) use drawer::build_drawer_page;
pub(crate) use edit::build_edit_page;
pub(crate) use edits::build_edits_page;
pub(crate) use effects::build_effects_page;
pub(crate) use filedialog::build_filedialog_page;
pub(crate) use icons::build_icons_page;
pub(crate) use imageviewer::build_imageviewer_page;
pub(crate) use layout::build_layout_page;
pub(crate) use lcdnumber::build_lcdnumber_page;
pub(crate) use listview::build_listview_page;
pub(crate) use menu::build_menu_page;
pub(crate) use message::build_message_page;
pub(crate) use progress::build_progress_page;
pub(crate) use rubberband::build_rubberband_page;
pub(crate) use scrollbar::build_scrollbar_page;
pub(crate) use selectors::build_selectors_page;
pub(crate) use sizemode::build_sizemode_page;
pub(crate) use spinner::build_spinner_page;
pub(crate) use tabbar::build_tabbar_page;
pub(crate) use tooltip::build_tooltip_page;
pub(crate) use tree::build_tree_page;
pub(crate) use widget::build_widget_page;
pub(crate) use window::build_window_page;

/// 与 Qt collections 侧边栏一致的 16 页。
pub(crate) const PAGES: [&str; 16] = [
    "Button", "Edit", "Slider", "Menu", "ListView", "Window", "ToolTip", "Spinner", "Dialog",
    "ProgressBar", "Layout", "ScrollBar", "RubberBand", "Widget", "LCDNumber", "ImageViewer",
];

/// gallery 额外页：系统图标陈列、树视图族、标签条、浮动消息、抽屉族、进度特效族、
/// 编辑族、文件对话框、尺寸模式（不属于 Qt collections 的 16 页回归范围）。
pub(crate) const EXTRA_PAGES: [&str; 9] = [
    "Icons", "Tree", "TabBar", "Message", "Drawer", "Effects", "Edits", "FileDialog", "SizeMode",
];

/// 进度特效页在 `PAGES + EXTRA_PAGES` 全表中的序号（Effects 是 EXTRA 第 6 项）。
pub(crate) const EFFECTS_PAGE: usize = PAGES.len() + 5;

/// ImageViewer 页序号（PAGES 第 16 项，索引 15）——GIF 播放的页面门控用。
pub(crate) const IMAGEVIEWER_PAGE: usize = 15;

pub(crate) fn build_placeholder_page(sel: usize, p: &theme::Palette) -> gpui_kit::AnyElement {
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
