//! listview 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;

/// ListView 页：委托三背景型 + 可滚动回弹列表（T15）。
pub(crate) fn build_listview_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let items: Vec<SharedString> = (1..=8)
        .map(|i| SharedString::from(format!("列表项 {i}")))
        .collect();
    let select_at = |i: usize| -> Option<usize> { Some(i) };
    let _ = select_at;

    // 可滚动列表：视口 160（4 行），8 行内容 → 越界回弹（DBounceAnimation）
    let scroll_list = ListView::new("list-scroll", items.clone())
        .selected(g.list_sel)
        .background_type(BackgroundType::ClipCornerBackground)
        .width(204.0)
        .view_height(160.0)
        .state(&g.list_state)
        .on_select({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.list_sel = select_at(i);
                    cx.notify();
                });
            }
        });

    let rounded_list = ListView::new("list-rounded", items.clone())
        .selected(g.list_sel)
        .background_type(BackgroundType::RoundedBackground)
        .width(204.0)
        .on_select({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.list_sel = select_at(i);
                    cx.notify();
                });
            }
        });

    let plain_list = ListView::new("list-plain", items.clone())
        .selected(g.list_sel)
        .background_type(BackgroundType::NoBackground)
        .width(204.0)
        .on_select({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.list_sel = select_at(i);
                    cx.notify();
                });
            }
        });
    div()
        .id("listview-page")
        .h_full()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ListView"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("委托背景三型（ClipCorner 首末圆角/Rounded 全圆角/NoBackground）、行高 40、背景带 30+行距 10、文本 t9 16px；可滚动列表越界回弹（位移 Δ/16，100ms InQuart 往返）。"),
        )
        .child(
            div().flex().gap(px(16.))
                .child(div().flex().flex_col().gap(px(4.)).w(px(204.))
                    .child(scroll_list)
                    .child(label_caption("ClipCornerBackground（视口 160，滚轮滚动+边界回弹）", p)))
                .child(div().flex().flex_col().gap(px(4.)).w(px(204.))
                    .child(rounded_list)
                    .child(label_caption("RoundedBackground（默认型）", p)))
                .child(div().flex().flex_col().gap(px(4.)).w(px(204.))
                    .child(plain_list)
                    .child(label_caption("NoBackground", p))),
        )
        .into_any_element()
}
