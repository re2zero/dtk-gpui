//! effects 页（控件陈列）。

use crate::prelude::*;
use crate::capture::SCREENSHOT_MODE;
use crate::app::Gallery;
use theme::font::DtkThemeFontExt;

/// Effects 页：水波进度 / 圆环进度（可点击）/ 跑马灯（T23）。
pub(crate) fn build_effects_page(
    g: &mut Gallery,
    window: &mut Window,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let section = |title: &str, hint: &str| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(p.text_title().to_hsla())
                    .child(title.to_string()),
            )
            .child(
                div()
                    .max_w(px(760.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(p.text_tips().to_hsla())
                    .child(hint.to_string()),
            )
    };
    let cell = |w: gpui_kit::AnyElement, name: &str| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .child(w)
            .child(label_caption(name, p))
    };

    // ---- DCircleProgress：默认 / 可点击 / 粗线双标签 ------------------------
    let circle_default = CircleProgress::new("circle-default").size(100., 100.);
    let circle_value = g.circle_value;
    let circle_click = CircleProgress::new("circle-click")
        .size(120., 120.)
        .value(circle_value)
        .line_width(6.)
        .chunk_color(p.highlight().to_hsla())
        .background_color(p.obvious_background().to_hsla())
        .text(format!("{circle_value}%"))
        .on_click({
            let h = g.handle.clone();
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.circle_value = if g.circle_value >= 100 {
                        0
                    } else {
                        g.circle_value + 10
                    };
                    cx.notify();
                });
            }
        });
    let circle_thick = CircleProgress::new("circle-thick")
        .size(100., 100.)
        .value(30)
        .line_width(8.)
        .chunk_color(p.text_warning().to_hsla())
        .background_color(p.obvious_background().to_hsla())
        .text("30%")
        .bottom_text("下载中")
        .text_size(13.);

    // ---- DWaterProgress：运行 / 冻结相位 / 100% ---------------------------
    let playing = g.water_state.read(cx).is_playing();
    let water_value = g.water_state.read(cx).value();
    let water_main = widgets::water_progress(&g.water_state, 150., 150., cx);
    let water_frozen = widgets::water_progress(&g.water_frozen, 120., 120., cx);
    let water_done = widgets::water_progress(&g.water_done, 100., 100., cx);

    let water_toggle = PushButton::new(
        "water-toggle",
        if playing { "停止水波" } else { "开始水波" },
    )
    .on_click({
        let st = g.water_state.clone();
        move |_, _, cx| {
            if st.read(cx).is_playing() {
                widgets::stop_water_progress(&st, cx);
            } else {
                widgets::start_water_progress(&st, cx);
            }
        }
    });
    let water_plus = PushButton::new("water-plus", "值 +10").on_click({
        let st = g.water_state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                let v = s.value();
                s.set_value(if v >= 100 { 0 } else { v + 10 });
                cx.notify();
            });
        }
    });

    // ---- CometProgress：慧光进度条（自绘粒子尾迹 + 可拖拽 seek） ----------
    let comet_value = g.comet_state.read(cx).value();
    let comet_playing = g.comet_state.read(cx).is_playing();
    let comet = widgets::CometProgress::new("effects-comet", g.comet_state.clone())
        .size(720., 32.)
        .on_seek({
            let st = g.comet_state.clone();
            move |value, _, cx| {
                st.update(cx, |s, cx| {
                    s.set_value(value);
                    cx.notify();
                });
            }
        });
    let comet_toggle = PushButton::new(
        "comet-toggle",
        if comet_playing { "暂停慧光" } else { "播放慧光" },
    )
    .on_click({
        let st = g.comet_state.clone();
        move |_, _, cx| {
            if st.read(cx).is_playing() {
                widgets::stop_comet_progress(&st, cx);
            } else {
                widgets::start_comet_progress(&st, cx);
            }
        }
    });
    let comet_minus = PushButton::new("comet-minus", "−10%").on_click({
        let st = g.comet_state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                s.set_value(s.value() - 0.1);
                cx.notify();
            });
        }
    });
    let comet_plus = PushButton::new("comet-plus", "+10%").on_click({
        let st = g.comet_state.clone();
        move |_, _, cx| {
            st.update(cx, |s, cx| {
                s.set_value(s.value() + 0.1);
                cx.notify();
            });
        }
    });

    // ---- DTickEffect：360×32 视口，两份副本循环平移 ------------------------
    let tick_playing = g.tick_playing;
    let tick_direction = g.tick_direction;
    let tick_text_color = p.text().to_hsla();
    let tick_bg = p.item_background().to_hsla();
    // Qt 的动画长度 = 内容 widget 的自然宽度（可超出视口，如 MPRIS 长标题）。
    // 文本按 Medium 500 渲染，measure_text_width 用默认字重 → 留 12px 余量。
    const TICK_TEXT: &str = "DTickEffect 跑马灯：内容按 30px/s 循环滚动，两份副本首尾相接。";
    let tick_family = cx.dtk_font().effective_family();
    let tick_len = widgets::measure_text_width(window, TICK_TEXT, &tick_family, 14.0)
        .ceil()
        + 20.0
        + 12.0;
    let mut tick = TickEffect::new("tick-demo", move || {
        div()
            .size_full()
            .flex()
            .items_center()
            .px(px(10.))
            .bg(tick_bg)
            .text_size(px(14.))
            .text_color(tick_text_color)
            .child(TICK_TEXT)
            .into_any_element()
    })
    .size(360., 32.)
    .direction(tick_direction)
    .playing(tick_playing);
    // content_length 是**滚动轴方向**的自然长度：水平用文本宽；垂直若也传
    // 宽度（≈430px），副本会变成 430px 高、文本居中在视口外——跑马灯条整条
    // 空白。垂直不传，回落到视口高（32px，Qt 内容等于视口时的默认）。
    if tick_direction.is_horizontal() {
        tick = tick.content_length(tick_len);
    }
    // 截图模式固定相位（t=0.4 → 主副本 144px），与 C++ 探针的位移规则同源。
    if SCREENSHOT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        tick = tick.phase(0.4);
    }

    let tick_toggle = PushButton::new(
        "tick-toggle",
        if tick_playing { "暂停" } else { "播放" },
    )
    .on_click({
        let h = g.handle.clone();
        move |_, _, cx| {
            let _ = h.update(cx, |g, cx| {
                g.tick_playing = !g.tick_playing;
                cx.notify();
            });
        }
    });
    let tick_dir = PushButton::new(
        "tick-dir",
        format!("方向：{}", tick_direction.label()),
    )
    .on_click({
        let h = g.handle.clone();
        move |_, _, cx| {
            let _ = h.update(cx, |g, cx| {
                g.tick_direction = g.tick_direction.next();
                cx.notify();
            });
        }
    });

    // ---- M13 动效语义：presence / collapse / animated_number / selection_indicator
    let motion_present = g.motion_present;
    let motion_expanded = g.motion_expanded;
    let motion_value = g.motion_value;
    let motion_selected = g.motion_selected.min(2);

    let presence_card = div()
        .w(px(180.))
        .h(px(72.))
        .rounded(px(8.))
        .bg(p.highlight().to_hsla())
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(14.))
        .text_color(p.highlighted_text().to_hsla())
        .child("在场内容");
    let presence_demo = div().w(px(180.)).h(px(72.)).child(widgets::Presence::new(
        "effects-presence",
        motion_present,
        presence_card,
    ));
    let presence_toggle =
        PushButton::new("motion-presence-toggle", if motion_present { "隐藏" } else { "显示" })
            .on_click({
                let h = g.handle.clone();
                move |_, _, cx| {
                    let _ = h.update(cx, |g, cx| {
                        g.motion_present = !g.motion_present;
                        cx.notify();
                    });
                }
            });

    let collapse_content = div()
        .w(px(220.))
        .h(px(64.))
        .rounded(px(8.))
        .bg(p.obvious_background().to_hsla())
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(13.))
        .text_color(p.text().to_hsla())
        .child("可展开内容（64px）");
    let collapse_demo = div().w(px(220.)).child(widgets::Collapse::new(
        "effects-collapse",
        motion_expanded,
        64.0,
        collapse_content,
    ));
    let collapse_toggle =
        PushButton::new("motion-collapse-toggle", if motion_expanded { "收起" } else { "展开" })
            .on_click({
                let h = g.handle.clone();
                move |_, _, cx| {
                    let _ = h.update(cx, |g, cx| {
                        g.motion_expanded = !g.motion_expanded;
                        cx.notify();
                    });
                }
            });

    let number_bg = p.obvious_background().to_hsla();
    let number_fg = p.highlight().to_hsla();
    let number_text = p.text().to_hsla();
    let number_demo =
        widgets::AnimatedNumber::new("effects-number", motion_value as f32).render_with(
            move |value| {
                let ratio = (value / 100.0).clamp(0.0, 1.0);
                div()
                    .w(px(200.))
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(140.))
                            .h(px(8.))
                            .rounded_full()
                            .bg(number_bg)
                            .child(div().h_full().w(px(140.0 * ratio)).rounded_full().bg(number_fg)),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .text_size(px(13.))
                            .text_color(number_text)
                            .child(format!("{value:.0}%")),
                    )
                    .into_any_element()
            },
        );
    let number_plus = PushButton::new("motion-number-plus", "+10").on_click({
        let h = g.handle.clone();
        move |_, _, cx| {
            let _ = h.update(cx, |g, cx| {
                g.motion_value = (g.motion_value + 10).min(100);
                cx.notify();
            });
        }
    });
    let number_minus = PushButton::new("motion-number-minus", "-10").on_click({
        let h = g.handle.clone();
        move |_, _, cx| {
            let _ = h.update(cx, |g, cx| {
                g.motion_value = (g.motion_value - 10).max(0);
                cx.notify();
            });
        }
    });

    const SEG_W: f32 = 72.0;
    const SEG_GAP: f32 = 4.0;
    let seg_text = p.text().to_hsla();
    let seg_text_sel = p.highlighted_text().to_hsla();
    let segments = (0..3).map(move |i| {
        let h = g.handle.clone();
        let selected = motion_selected == i;
        div()
            .id(("motion-segment", i))
            .absolute()
            .left(px(i as f32 * (SEG_W + SEG_GAP)))
            .top(px(2.))
            .w(px(SEG_W))
            .h(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(px(13.))
            .text_color(if selected { seg_text_sel } else { seg_text })
            .child(format!("选项 {}", i + 1))
            .on_click(move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.motion_selected = i;
                    cx.notify();
                });
            })
    });
    let indicator_demo = div()
        .relative()
        .w(px(3.0 * SEG_W + 2.0 * SEG_GAP))
        .h(px(32.))
        .child(
            widgets::SelectionIndicator::new(
                "effects-selection-indicator",
                widgets::IndicatorRect::new(
                    motion_selected as f32 * (SEG_W + SEG_GAP),
                    2.0,
                    SEG_W,
                    28.0,
                ),
                p.highlight().to_hsla(),
            )
            .radius(6.0),
        )
        .children(segments);

    let motion_row = div()
        .flex()
        .items_end()
        .flex_wrap()
        .gap(px(28.))
        .child(cell(presence_demo.into_any_element(), "Presence（淡入 / 退场后卸载）"))
        .child(cell(collapse_demo.into_any_element(), "Collapse（高度弹簧）"))
        .child(cell(number_demo.into_any_element(), "AnimatedNumber（数值弹簧）"))
        .child(cell(indicator_demo.into_any_element(), "SelectionIndicator（滑动选中底）"));
    let motion_controls = div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(8.))
        .child(presence_toggle)
        .child(collapse_toggle)
        .child(number_minus)
        .child(number_plus)
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.text_tips().to_hsla())
                .child(format!("目标值 {motion_value}%")),
        );

    div()
        .id("effects-page")
        .flex_1()
        // 显式高度：gpui 的 scroll 容器在 auto 交叉轴高度下不产生可滚动区域。
        .h_full()
        .w_full()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(16.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text_title().to_hsla())
                        .child("Effects"),
                )
                .child(
                    div()
                        .max_w(px(760.))
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(p.text_tips().to_hsla())
                        .child(
                            "DWaterProgress：33ms 定时器推进的水波进度（渐变圆 + back/front 波层 + \
                             气泡 + 白色百分比）；DCircleProgress：12 点顺时针圆环，点击发 clicked；\
                             CometProgress：彗尾流光进度，粒子尾迹 + 点击/拖拽 seek；\
                             DTickEffect：把内容画两份并按 int(长/30)×1000ms 循环平移。",
                        ),
                )
                .child(section(
                    "DCircleProgress（圆环进度）",
                    "默认 value 40 / lineWidth 3 / Qt::cyan + Qt::darkCyan；弧从 12 点顺时针；\
                     背景弧从 12 点逆时针补足；点击圆环值 +10（可点击）。",
                ))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(28.))
                        .child(cell(circle_default.into_any_element(), "默认（cyan/darkCyan）"))
                        .child(cell(circle_click.into_any_element(), "可点击：点击 +10%"))
                        .child(cell(circle_thick.into_any_element(), "lineWidth 8 + 双标签")),
                )
                .child(section(
                    "DWaterProgress（水波进度）",
                    "最小 100×100；水面 y=(100−value−10)%×h；back/front 波层 60%/40% 速度循环，\
                     front 越过 −4w、back 越过 5w 回卷；value>30 显示 3 个上浮气泡；\
                     水波贴图 500% 宽 × 110% 高；投影 rgba(1,153,248,.25) offset (0,6) blur 12。",
                ))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(28.))
                        .child(cell(water_main, &format!("运行中（{water_value}%）")))
                        .child(cell(water_frozen, "冻结相位（99%）"))
                        .child(cell(water_done, "value 100（35% 字号）")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(water_toggle)
                        .child(water_plus)
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(p.text_tips().to_hsla())
                                .child(format!("当前值 {water_value}%")),
                        ),
                )
                .child(section(
                    "CometProgress（慧光进度条）",
                    "Romus 播放区设计稿提取的自绘进度：未播放段是等距光点，已播放段是\
                     深→亮→浅的分段光带；播放头带多层辉光/圆环，拖出带重力衰减的粒子尾迹；\
                     点击或拖拽可 seek（拖拽时粒子发射率 90/s → 240/s）。",
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(comet)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(comet_toggle)
                                .child(comet_minus)
                                .child(comet_plus)
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(p.text_tips().to_hsla())
                                        .child(format!("当前值 {:.0}%", comet_value * 100.0)),
                                ),
                        ),
                )
                .child(section(
                    "DTickEffect（跑马灯）",
                    "QGraphicsEffect：内容快照画两份，主副本 0→±长、副副本落后一个长；\
                     时长 = int(内容长/fixPixel)×1000ms（默认 30px/s），无限循环；\
                     支持 LeftToRight/RightToLeft/TopToBottom/BottomToTop 与播放/暂停。",
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(tick)
                        .child(tick_toggle)
                        .child(tick_dir),
                )
                .child(section(
                    "M13 动效语义（motion）",
                    "统一由 gpui spring / with_animation 驱动：过渡期才请求帧，收敛即停；\
                     目标中途变化直接重定向（保留速度）；reduce_motion / --screenshot 下\
                     直接落到终态。Presence 退场播完才卸载，Collapse 高度 0↔内容高，\
                     AnimatedNumber 把插值值交给自定义绘制，SelectionIndicator 四维滑动。",
                ))
                .child(motion_row)
                .child(motion_controls)
                .into_any_element(),
        )
        .into_any_element()
}
