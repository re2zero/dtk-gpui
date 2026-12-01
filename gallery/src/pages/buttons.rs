//! buttons 页（控件陈列）。

use crate::prelude::*;

/// Button 页：8 种 DTK 按钮陈列（T10）。
pub(crate) fn build_buttons_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let noop = |_: &gpui_kit::ClickEvent, _: &mut gpui_kit::Window, _: &mut gpui_kit::App| {};

    let push_row = vec![
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::new("btn-push", "普通按钮").on_click(noop))
            .child(label_caption("DPushButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::suggest("btn-suggest", "建议操作").on_click(noop))
            .child(label_caption("DSuggestButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::warning("btn-warning", "危险操作").on_click(noop))
            .child(label_caption("DWarningButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(PushButton::new("btn-disabled", "禁用按钮").disabled(true))
            .child(label_caption("Disabled", p)),
    ];

    let icon_row = vec![
        div().flex().flex_col().items_center().gap(px(4.))
            .child(IconButton::new("icon-flat", DtkIcon::from_theme("search")))
            .child(label_caption("DIconButton flat", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(IconButton::new("icon-panel", DtkIcon::from_theme("view-list-icons")).flat(false))
            .child(label_caption("DIconButton panel", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(IconButton::new("icon-off", DtkIcon::from_theme("search")).disabled(true))
            .child(label_caption("Disabled", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(ToolButton::new("tool-btn", "工具按钮").icon(DtkIcon::from_theme("search")).on_click(noop))
            .child(label_caption("DToolButton", p)),
    ];

    let box_row = vec![
        div().flex().flex_col().items_center().gap(px(4.))
            .child(ButtonBox::new(
                "box-demo",
                vec![
                    ButtonBoxButton::new("b1", DtkIcon::from_theme("search")),
                    ButtonBoxButton::new("b2", DtkIcon::from_theme("view-list-icons")),
                    ButtonBoxButton::new("b3", DtkIcon::from_theme("media-eject-symbolic")),
                ],
            )
            .selected(0)
            .on_change(|_, _, _| {}))
            .child(label_caption("DButtonBox", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(FloatingButton::new("float-btn", DtkIcon::from_theme("search")).on_click(noop))
            .child(label_caption("DFloatingButton", p)),
        div().flex().flex_col().items_center().gap(px(4.))
            .child(CommandLinkButton::new("cmd-link", "打开链接").on_click(noop))
            .child(label_caption("DCommandLinkButton", p)),
    ];

    div()
        .id("buttons-page")
        .h_full()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Button"),
        )
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("generatedBrush 等价 hover/press 特征色：hover L±10、press adjust(L-20,B+20)+blend highlight α0.1。"),
        )
        .child(section("DPushButton / DSuggestButton / DWarningButton", push_row, p))
        .child(section("DIconButton / DToolButton", icon_row, p))
        .child(section("DButtonBox / DFloatingButton / DCommandLinkButton", box_row, p))
        .into_any_element()
}
