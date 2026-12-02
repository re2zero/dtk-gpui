//! imageviewer 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;

/// ImageViewer 页：DImageViewer（T18）——fit/zoom/rotate/pan/crop。
pub(crate) fn build_imageviewer_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let viewer = g.viewer_state.clone();
    // T47：按钮列 1:1 复刻 collections 示例（QVBoxLayout 拉伸到最宽 sizeHint
    // 108×36；示例页可用高度下相邻按钮净距 16 = golden 实测）。
    let button = |id: &'static str, label: &'static str, action: Box<dyn Fn(&mut widgets::ImageViewerState)>| {
        let st = viewer.clone();
        div().flex().w(px(108.)).child(
            PushButton::new(id, label)
                .stretch()
                .on_click(move |_, _, cx| {
                    st.update(cx, |s, cx| {
                        action(s);
                        cx.notify();
                    });
                }),
        )
    };

    // 文案与 collections imageviewerexample.cpp 逐字一致（第 4 个按钮上游也写
    // 「顺时针旋转」，实际连的是 rotateCounterclockwise——示例 bug 照搬）。
    let buttons = vec![
        button("iv-fit", "适应窗口", Box::new(|s| s.fit_to_widget())),
        button("iv-normal", "1:1视图", Box::new(|s| s.fit_normal_size())),
        button("iv-cw", "顺时针旋转", Box::new(|s| s.rotate_clockwise())),
        button("iv-ccw", "顺时针旋转", Box::new(|s| s.rotate_counterclockwise())),
        button("iv-crop-begin", "开始裁剪", Box::new(|s| s.begin_crop())),
        button("iv-crop-end", "结束裁剪", Box::new(|s| s.end_crop())),
        button("iv-reset", "复位", Box::new(|s| s.reset_all())),
    ];

    // GIF 动图（T8）：现场生成 3 帧演示 GIF，避免仓库塞二进制；播放/暂停用于
    // 验证页面门控（切走停表）、循环与裁剪暂停语义。
    let gif_bytes = crate::assets::demo_gif_bytes();
    let load_gif = button(
        "iv-gif-load",
        "载入动图（GIF）",
        Box::new(move |s| {
            let _ = s.set_gif_bytes(&gif_bytes);
        }),
    );
    let play_gif = {
        let st = viewer.clone();
        div().flex().w(px(108.)).child(
            PushButton::new("iv-gif-play", "播放动图")
                .stretch()
                .on_click(move |_, _, cx| {
                    widgets::start_gif_animation(&st, cx);
                }),
        )
    };
    let pause_gif = {
        let st = viewer.clone();
        div().flex().w(px(108.)).child(
            PushButton::new("iv-gif-pause", "暂停动图")
                .stretch()
                .on_click(move |_, _, cx| {
                    widgets::stop_gif_animation(&st, cx);
                }),
        )
    };
    let buttons = buttons
        .into_iter()
        .chain([load_gif, play_gif, pause_gif])
        .collect::<Vec<_>>();

    div()
        .id("imageviewer-page")
        .h_full()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("ImageViewer"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child("图片浏览控件，提供图片展示、旋转及裁剪功能"),
        )
        .child(
            div()
                .flex()
                .gap(px(20.))
                .child(div().flex().flex_col().gap(px(16.)).children(buttons))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            ImageViewer::new("image-viewer", &g.viewer_state)
                                .size(550., 350.),
                        )
                        .child(label_caption(
                            "DImageViewer 550×350：滚轮缩放（1.2^角度/240，锚点不动）/ 拖动平移 / ±90° 旋转 / 裁剪；\
                             载入动图后按 250ms/帧循环（切页停表，裁剪时暂停）。",
                            p,
                        )),
                ),
        )
        .into_any_element()
}
