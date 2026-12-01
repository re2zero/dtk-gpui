//! gallery 页面公用小组件：控件标签、分组标题。
//!
//! 本模块故意不依赖 `crate::prelude`（prelude 反过来 re-export 这里的
//! `label_caption` / `section`，避免 glob 循环）。

use gpui_kit::{px, IntoElement, ParentElement};

/// 陈列项下方的小字说明。
pub(crate) fn label_caption(text: &str, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};
    div().text_size(px(9.)).text_color(p.text_tips().to_hsla()).child(text.to_string()).into_any_element()
}

pub(crate) fn section<T: IntoElement>(
    title: &str,
    cells: Vec<T>,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::Styled;
    gpui_kit::div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            gpui_kit::div()
                .text_size(px(14.))
                .text_color(p.text().to_hsla())
                .child(title.to_string()),
        )
        .child(
            gpui_kit::div()
                .flex()
                .flex_wrap()
                .gap(px(4.))
                .children(cells),
        )
        .into_any_element()
}
