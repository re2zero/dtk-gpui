//! progress 页（控件陈列）。

use crate::prelude::*;
use crate::assets::{progress_picture};

/// ProgressBar 页：DProgressBar / DColoredProgressBar 陈列（T13/T40 逐控件校准）。
pub(crate) fn build_progress_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let bar = |el: ProgressBar| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(el)
    };
    let group = |title: &str, cells: Vec<gpui_kit::AnyElement>| {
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
            .child(gpui_kit::div().flex().flex_col().gap(px(10.)).children(cells))
            .into_any_element()
    };

    // DProgressBar：文本态 500×40 / 无文本 500×16（DProgressBar::sizeHint 真值）
    let bars = vec![
        bar(ProgressBar::new("p-0").value(0.0).width(500.0).format("0%").align_center())
            .child(label_caption("value 0（文本全在填充外：ButtonText）", p)),
        bar(
            ProgressBar::new("p-45")
                .value(45.0)
                .width(500.0)
                .format("已下载45%")
                .align_center(),
        )
        .child(label_caption("value 45（格式文本，填充边界处硬切色）", p)),
        bar(ProgressBar::new("p-62").value(62.0).width(500.0))
            .child(label_caption("value 62（setTextVisible(false)：高 16）", p)),
        bar(
            ProgressBar::new("p-100")
                .value(100.0)
                .width(500.0)
                .format("100%")
                .align_center(),
        )
        .child(label_caption("value 100（文本全在填充内：HighlightedText）", p)),
    ];

    let disabled_bars = vec![
        bar(
            ProgressBar::new("p-dis-text")
                .value(70.0)
                .width(500.0)
                .format("70%")
                .align_center()
                .disabled(true),
        )
        .child(label_caption("disabled + 文本（Disabled 组 Highlight/文本色）", p)),
        bar(
            ProgressBar::new("p-dis-notext")
                .value(70.0)
                .width(500.0)
                .disabled(true),
        )
        .child(label_caption("disabled + 无文本（槽 = 派生 ObviousBackground）", p)),
    ];

    // DColoredProgressBar：collections 的 10..90 阈值表（Qt::black/red/green/blue/cyan/
    // darkGray/black/green/magenta），500×35。
    let colored_bar = |id: &str, value: f64| {
        let mut b = ColoredProgressBar::new(id.to_string())
            .value(value)
            .width(500.0)
            .height(35.0)
            .format(format!("{value:.0}%"));
        for (t, hex) in [
            (10.0, "#000000"),
            (20.0, "#FF0000"),
            (30.0, "#00FF00"),
            (40.0, "#0000FF"),
            (50.0, "#00FFFF"),
            (60.0, "#A9A9A9"),
            (70.0, "#000000"),
            (80.0, "#00FF00"),
            (90.0, "#FF00FF"),
        ] {
            b = b.add_threshold(t, theme::DtkColor::from_hex(hex).expect("threshold color"));
        }
        b
    };
    let colored_bars = vec![
        bar(colored_bar("cp-20", 20.0)).child(label_caption("value 20 → red", p)),
        bar(colored_bar("cp-45", 45.0)).child(label_caption("value 45 → blue", p)),
        bar(colored_bar("cp-75", 75.0)).child(label_caption("value 75 → black", p)),
        bar(colored_bar("cp-95", 95.0)).child(label_caption("value 95 → magenta", p)),
    ];

    div()
        .id("progress-page")
        .h_full()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("ProgressBar"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("500×40 / 无文本 16；圆角 h/2；槽 ObviousBackground；填充 Highlight→L+30；文本内白外黑边界硬切。"),
        )
        .child(group(
            "DProgressBar（0/45/62/100）",
            bars.into_iter().map(|d| d.into_any_element()).collect(),
        ))
        .child(group(
            "DProgressBar（禁用）",
            disabled_bars.into_iter().map(|d| d.into_any_element()).collect(),
        ))
        .child(group(
            "DColoredProgressBar（阈值 10–90）",
            colored_bars.into_iter().map(|d| d.into_any_element()).collect(),
        ))
        .child(
            div().w_full().flex().justify_center().child(
                gpui_kit::img(progress_picture(0))
                    .w(px(550.))
                    .h(px(426.))
                    .object_fit(gpui_kit::ObjectFit::Fill),
            ),
        )
        .child(
            div().w_full().flex().justify_center().child(
                gpui_kit::img(progress_picture(1))
                    .w(px(550.))
                    .h(px(426.))
                    .object_fit(gpui_kit::ObjectFit::Fill),
            ),
        )
        .into_any_element()
}
