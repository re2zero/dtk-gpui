//! tabbar 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;

/// TabBar 页：DTabBar 基础（T18）——closable/movable/添加钮/拖入遮罩与闪烁。
pub(crate) fn build_tabbar_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let state = g.tabbar_state.clone();
    let bar = TabBar::new("tabbar-demo", &state)
        .closable(true)
        .movable(true);

    let sim_drag = PushButton::new("tb-sim-drag", "模拟拖入").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                let idx = s.current().map(|i| i + 1).unwrap_or(0).min(s.tabs.len());
                let n = s.tabs.len() + 1;
                s.insert_tab_from_drag(idx, TabItem::new(format!("拖入标签 {n}")));
                cx.notify();
            });
        }
    });
    let toggle_mask = PushButton::new("tb-mask", "切换拖入遮罩").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                s.set_drag_from_other(!s.mask);
                cx.notify();
            });
        }
    });
    let close_current = PushButton::new("tb-close-current", "关闭当前").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                if let Some(i) = s.current() {
                    s.remove_tab(i);
                    cx.notify();
                }
            });
        }
    });
    let add_tab = PushButton::new("tb-add", "添加标签").on_click({
        let st = state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                let n = s.tabs.len() + 1;
                s.add_tab(TabItem::new(format!("新标签 {n}")));
                s.select(s.tabs.len() - 1);
                cx.notify();
            });
        }
    });

    let button = |b: PushButton| div().flex().w(px(120.)).child(b.stretch());

    div()
        .id("tabbar-page")
        .h_full()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("TabBar"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child(
                "DTabBar（chameleon CE_TabBarTab）：条高 40、tab 绘制 34 高/圆角 8、宽 = 文本 + 50（closable +10，16px 字体），选中 Highlight / hover 10% 前景 / 常态 ItemBackground；关闭钮 22 槽仅当前标签（文字右端淡出）；添加钮 36×36 渐变；拖拽 >10px 重排；拖入遮罩/闪烁 rgba(0,0,255,125)（500ms×3）。",
            ),
        )
        .child(bar)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(button(add_tab))
                .child(button(sim_drag))
                .child(button(toggle_mask))
                .child(button(close_current)),
        )
        .child(label_caption(
            "拖动标签可重排；× 关闭（选中/hover 显示）；＋ 追加；模拟拖入插入并闪烁。",
            p,
        ))
        .into_any_element()
}
