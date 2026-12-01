//! spinner 页（控件陈列）。

use crate::prelude::*;
use crate::capture::SCREENSHOT_MODE;

/// Spinner 页：DSpinner 16/32/48 + DIndeterminateProgressbar 300×35（T13/T41）。
///
/// `--screenshot` 模式冻结动画相位（菊 rotation 14° = Qt 首 tick、滑块 phase 0.25
/// → x=75，均与探针真值同相位），保证回归截图逐像素可复现；交互模式保持运行。
pub(crate) fn build_spinner_page(p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let frozen = SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed);
    let spin_cell = |size: SpinnerSize, name: &str, p: &theme::Palette| {
        let mut spinner = Spinner::new(SharedString::from(format!("spin-{name}"))).size_class(size);
        if frozen {
            spinner = spinner.rotation_deg(14.0);
        }
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .child(spinner)
            .child(label_caption(name, p))
    };

    let spins = vec![
        spin_cell(SpinnerSize::Small, "DSpinner 16", p),
        spin_cell(SpinnerSize::Medium, "DSpinner 32", p),
        spin_cell(SpinnerSize::Large, "DSpinner 48", p),
    ];

    let mut indeter = IndeterminateProgressBar::new("indeter-main").width(300.0);
    if frozen {
        indeter = indeter.phase(0.25);
    }

    div()
        .id("spinner-page")
        .h_full()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Spinner"))
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("菊 3 组 × 9 档拖尾（14°/30ms，771ms/圈）；模糊进度 300×35（滑块 150，200px/s，本机无光斑）。"),
        )
        .child(section("DSpinner（16/32/48）", spins, p))
        .child(section(
            "DIndeterminateProgressbar",
            vec![div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(indeter)
                .child(label_caption("300×35（滑块 150，200px/s）", p))],
            p,
        ))
        .into_any_element()
}
