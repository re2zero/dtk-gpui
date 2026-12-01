//! drawer 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;

/// Drawer 页：DDrawer / DHeaderLine / DSwitchLineExpand / DArrowLineDrawer /
/// DDrawerGroup（T22）。
///
/// 视觉对照 `/tmp/drawer-oracle/drawer-{light,dark}.png`（本机 DTK 6.7，
/// 480 宽）：卡片 Base 底 + 1px FrameBorder + 圆角 8；标题 16px/24 行高、
/// WindowText 70%、左 10 右 14；分隔线 3px（10% 前景）；header 30（无内容）/
/// 38（带内容）；DSwitchButton 槽 58×32（可见轨道 50×24）；箭头 12×12。
pub(crate) fn build_drawer_page(
    g: &mut Gallery,
    cx: &gpui_kit::App,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let text16 = |text: &'static str| {
        div()
            .text_size(px(16.))
            .line_height(px(24.))
            .text_color(p.text().to_hsla())
            .child(text)
    };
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
                    .max_w(px(720.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(p.text_tips().to_hsla())
                    .child(hint.to_string()),
            )
    };
    let stage = || {
        div()
            .w(px(480.))
            .rounded(px(8.))
            .bg(p.base().to_hsla())
            .border_1()
            .border_color(p.frame_border().to_hsla())
    };

    // ---- DHeaderLine：无内容（30 高）/ 带开关内容（38 高） -----------------
    let header_switch = SwitchButton::new("drawer-header-switch")
        .checked(g.header_switch_on)
        .on_change({
            let h = g.handle.clone();
            move |checked, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.header_switch_on = *checked;
                    cx.notify();
                });
            }
        });
    // DSwitchButton sizeHint = 可见 50×24 + 四周 4px focusRect = 58×32。
    let header_switch_slot = div()
        .w(px(58.))
        .h(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(header_switch);
    let header_samples = stage()
        .flex()
        .flex_col()
        .py(px(8.))
        .child(HeaderLine::new(
            "drawer-header-title-only",
            "基础设置（无内容控件 · 高 30）",
        ))
        .child(
            HeaderLine::new(
                "drawer-header-with-content",
                "启用功能（DSwitchButton 内容 · 高 38）",
            )
            .content(header_switch_slot),
        );

    // ---- DDrawer：自定义 header + 内容 ------------------------------------
    let generic_content = || {
        div()
            .h(px(68.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .child(text16("抽屉内容：标签一"))
            .child(text16("第二行内容：点击标题可收起"))
    };
    let generic_toggle = g.drawer_generic.clone();
    let generic_header = HeaderLine::new("drawer-generic-header", "高级选项（自定义 header）")
        .on_title_click(move |_, cx| widgets::toggle_expand(&generic_toggle, cx));
    let generic = Drawer::new("drawer-generic", &g.drawer_generic)
        .header(generic_header)
        .content(generic_content())
        .content_height(68.);
    let generic_btn = |id: &'static str, label: &'static str, expand: bool| {
        let st = g.drawer_generic.clone();
        div().flex().w(px(88.)).child(
            PushButton::new(id, label)
                .on_click(move |_, _, cx| widgets::set_expand(&st, expand, cx))
                .stretch(),
        )
    };

    // ---- DSwitchLineExpand -------------------------------------------------
    let switch_line = SwitchLineExpand::new(
        "drawer-switch",
        "开关抽屉（DSwitchLineExpand）",
        &g.drawer_switch,
    )
    .content(
        div()
            .h(px(36.))
            .px(px(10.))
            .py(px(6.))
            .child(text16("开关控制的内容")),
    )
    .content_height(36.);

    // ---- DArrowLineDrawer --------------------------------------------------
    let arrow_line = ArrowLineDrawer::new(
        "drawer-arrow",
        "箭头抽屉（DArrowLineDrawer）",
        &g.drawer_arrow,
    )
    .content(
        div()
            .h(px(36.))
            .px(px(10.))
            .py(px(6.))
            .child(text16("箭头控制的内容")),
    )
    .content_height(36.);

    // ---- DDrawerGroup：同一时间仅一个展开 ----------------------------------
    let group_line = |id: &'static str, title: &'static str, st: &gpui_kit::Entity<widgets::DrawerState>| {
        SwitchLineExpand::new(id, title, st)
            .content(
                div()
                    .h(px(36.))
                    .px(px(10.))
                    .py(px(6.))
                    .child(text16("组内内容：展开另一个会收起本项")),
            )
            .content_height(36.)
    };
    let group_a = group_line("drawer-group-a", "常规设置（组 A）", &g.drawer_group_a);
    let group_b = group_line("drawer-group-b", "隐私设置（组 B）", &g.drawer_group_b);
    let checked = match g.drawer_group.read(cx).checked_id() {
        Some(0) => "组 A",
        Some(1) => "组 B",
        _ => "无",
    };

    div()
        .id("drawer-page")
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
                        .child("Drawer"),
                )
                .child(
                    div()
                        .max_w(px(760.))
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(p.text_tips().to_hsla())
                        .child(
                            "DDrawer：标题栏（DHeaderLine）+ 可展开内容。DFrame 底 = Base、\
                             1px FrameBorder 描边、圆角 8/6；分隔线 3px（10% 前景）；\
                             展开动画 400ms InQuad（内容高度由调用方显式给出）。",
                        ),
                )
                .child(section(
                    "DHeaderLine（DBaseLine）",
                    "左标题（16px / 行高 24 / WindowText 70%，左边距 10）+ 右内容（右边距 14）；\
                     无内容控件高 30，带内容控件高 38。",
                ))
                .child(header_samples)
                .child(section(
                    "DDrawer · 自定义 header + 内容",
                    "点击标题展开/收起；header 30（无内容控件）+ 分隔线 + 内容 68 + 底分隔线。",
                ))
                .child(generic)
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(generic_btn("drawer-btn-expand", "展开", true))
                        .child(generic_btn("drawer-btn-collapse", "收起", false))
                        .child(label_caption(
                            "点击标题或按钮切换；400ms InQuad（t²）。",
                            p,
                        )),
                )
                .child(section(
                    "DSwitchLineExpand（DSwitchHeaderLine）",
                    "标题 + DSwitchButton；点击标题或开关切换。开关槽 58×32（可见轨道 50×24），header 38。",
                ))
                .child(switch_line)
                .child(section(
                    "DArrowLineDrawer（ArrowHeaderLine）",
                    "标题 + 12×12 go-down（收起）/ go-up（展开）箭头，右边距 14；header 30。",
                ))
                .child(arrow_line)
                .child(section(
                    "DDrawerGroup · 同一时间仅一个展开",
                    "两个 DSwitchLineExpand 登记进同一组：展开任意一个，组内其余自动收起。",
                ))
                .child(group_a)
                .child(group_b)
                .child(label_caption(
                    &format!("当前展开：{checked}（DDrawerGroup::checkedId 对应值）"),
                    p,
                )),
        )
        .into_any_element()
}
