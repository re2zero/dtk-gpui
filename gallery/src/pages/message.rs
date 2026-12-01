//! message 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;

/// Message 页：DFloatingWidget / DFloatingMessage / DMessageManager（T21）。
///
/// 对照 Qt collections 的 DMessageManager 示例：两个按钮分别发送临时消息
/// （4s 自动消失）与常驻消息（带「重新载入」动作 + 关闭钮）；另加堆叠演示
/// 与滑入动画开关。消息层铺满页面、底部对齐，旧消息在下、新消息在上。
pub(crate) fn build_message_page(
    g: &mut Gallery,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let state = g.message_state.clone();
    let animated = state.read(cx).is_animated();

    let send_transient = PushButton::new("msg-send-transient", "点击按钮呼出自动消失的提示信息")
        .on_click({
            let st = state.clone();
            move |_, _, cx| {
                widgets::send_message_with_cap(
                    &st,
                    widgets::MessageSpec::transient("成功添加到\"校园民谣\"")
                        .icon("dialog-warning"),
                    cx,
                );
            }
        });
    let send_resident = PushButton::new(
        "msg-send-resident",
        "点击按钮呼出不会自动消失的提示信息",
    )
    .on_click({
        let st = state.clone();
        move |_, _, cx| {
            widgets::send_message(
                &st,
                widgets::MessageSpec::resident("磁盘中的原文件已被修改，是否重新输入？")
                    .icon("dialog-warning")
                    .action("重新载入"),
                cx,
            );
        }
    });
    let send_stack = PushButton::new("msg-send-stack", "连续发送 3 条（堆叠顺序）").on_click({
        let st = state.clone();
        move |_, _, cx| {
            // 临时消息上限 3：先清空再发，保证每次都看到完整堆叠。
            widgets::clear_messages(&st, cx);
            for (i, text) in ["第一条消息", "第二条消息消息", "第三条"].into_iter().enumerate() {
                widgets::send_message_with_cap(
                    &st,
                    widgets::MessageSpec::transient(text)
                        .icon("dialog-warning")
                        .duration(8000 + i as i64 * 1000),
                    cx,
                );
            }
        }
    });
    let clear = PushButton::new("msg-clear", "清空消息").on_click({
        let st = state.clone();
        move |_, _, cx| widgets::clear_messages(&st, cx)
    });
    let animation_switch = SwitchButton::new("msg-animation")
        .checked(animated)
        .on_change({
            let st = state.clone();
            move |checked, _, cx| {
                st.update(cx, |s, cx| {
                    s.set_animated(*checked);
                    cx.notify();
                });
            }
        });

    let button = |b: PushButton| div().flex().w(px(320.)).child(b.stretch());

    // 页面根不设内边距：消息层按页面矩形贴底（Qt 的 par->rect()），
    // 内边距放在内容列上。
    div()
        .id("message-page")
        .relative()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .p(px(16.))
                .child(
                    div()
                        .text_size(px(20.))
                        .text_color(p.text_title().to_hsla())
                        .child("DMessageManager"),
                )
                .child(
                    div().text_size(px(13.)).text_color(p.text_tips().to_hsla()).child(
                        "DFloatingWidget：Window 底 + 18px 圆角 + 阴影（blur 8/4 / 偏移 4/2 / \
                         rgba(0,0,0,.25)）；DFloatingMessage：图标 30/20、关闭 32/20、\
                         动作按钮高 36/24（紧凑/普通）、行内边距 8、间距 5、\
                         临时消息 4s 自毁，常驻消息带动作按钮与关闭钮；DMessageManager \
                         底部对齐、旧消息在下、新消息在上，左右 margin 20。",
                    ),
                )
                .child(button(send_transient))
                .child(button(send_resident))
                .child(button(send_stack))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(animation_switch)
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(p.text_tips().to_hsla())
                                .child("滑入动画（400ms OutCubic，DTK 动画开启时的行为；本机缺省关闭）"),
                        ),
                )
                .child(button(clear))
                .child(label_caption(
                    "消息贴页面底部居中；临时消息最多同时 3 条，超出的快捷发送被忽略。",
                    p,
                )),
        )
        .child(widgets::MessageManager::new("message-manager", &state))
        .into_any_element()
}
