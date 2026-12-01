//! tree 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;

/// Tree 页：树视图族陈列（T16）——DHeaderView/DTreeView/DBackgroundGroup/DGroupBox。
pub(crate) fn build_tree_page(g: &mut Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    // DHeaderView：段高 32、分隔线/底线 1px（#E5E5E5/#333333）、排序箭头不反画（SortUp→↑，T45 实测）
    let header = widgets::HeaderView::new("header-demo", sample_header_sections())
        .sorts(g.header_sorts.clone())
        .on_section_click({
            let h = g.handle.clone();
            move |i: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let i = *i;
                let _ = h.update(cx, |g, cx| {
                    g.header_sorts[i] = match g.header_sorts[i] {
                        widgets::SortIndicator::None => widgets::SortIndicator::Up,
                        widgets::SortIndicator::Up => widgets::SortIndicator::Down,
                        widgets::SortIndicator::Down => widgets::SortIndicator::None,
                    };
                    cx.notify();
                });
            }
        });

    // DTreeView：collections 示例同款（plain delegate：行 36、无边框、选中
    // 全行圆角 8；初始无焦点 = Inactive 组选中色，点行获焦切 Active 色）
    let tree = sample_tree();
    let tree_view = widgets::TreeView::new("tree-demo", tree, &g.tree_state)
        .width(280.0)
        .row_height(36.0)
        .frame(false)
        .on_select({
            let h = g.handle.clone();
            move |id: &usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                let id = *id;
                let _ = h.update(cx, |g, cx| {
                    g.tree_state.update(cx, |s, cx| {
                        s.selected = Some(id);
                        s.focused = true;
                        cx.notify();
                    });
                });
            }
        });

    // DBackgroundGroup：collections 示例同款（3 个空 frame 行高 36、
    // setBackgroundRole(Window)、itemMargins 0、setItemSpacing 1——
    // 首项上圆角/末项下圆角、中间直角，1px 白缝）
    let group_frame = || div().h(px(36.)).w_full();
    let group_v = widgets::BackgroundGroup::new(
        "group-v",
        vec![group_frame().into_any_element(), group_frame().into_any_element(), group_frame().into_any_element()],
    )
    .item_margins(0.0, 0.0, 0.0, 0.0)
    .item_spacing(1.0)
    .window_background()
    .width(280.0);
    // 水平方向语义陈列（DTK 水平段 = 首左圆角/末右圆角；示例页无此形态，
    // 保留三段圆角规则演示）
    let group_h = widgets::BackgroundGroup::new(
        "group-h",
        vec![
            group_frame().into_any_element(),
            group_frame().into_any_element(),
            group_frame().into_any_element(),
        ],
    )
    .horizontal()
    .item_margins(0.0, 0.0, 0.0, 0.0)
    .item_spacing(1.0)
    .window_background();

    // DGroupBox：window 色圆角底从标题半高起；标签 x=radius；内容 padding 10
    let groupbox = widgets::GroupBox::new("groupbox-demo", "网络")
        .content_padding(10.0)
        .width(280.0)
        .child(widgets::PushButton::new("gb-btn", "有线连接"))
        .child(widgets::PushButton::suggest("gb-btn2", "保存"));

    div()
        .id("tree-page")
        .h_full()
        .flex_1()
        .flex()
        .flex_col()
        // collections 示例内容区为纯白（palette Base），Window 色背景组卡才可辨
        .bg(p.base().to_hsla())
        .gap(px(16.))
        .p(px(16.))
        .min_h_0()
        .overflow_y_scroll()
        .child(div().text_size(px(20.)).text_color(p.text_title().to_hsla()).child("Tree"))
        .child(
            div().text_size(px(13.)).text_color(p.text_tips().to_hsla())
                .child("DBackgroundGroup（Window 色连续圆角卡：首上圆角/中直角/末下圆角、项距 1px）/ DGroupBox（window 色底从标题半高起，x=radius）/ DTreeView（缩进 20/级、行 36、无边框；常态无行带，hover Midlight 全行圆角 8，选中全行圆角 8——无焦点 Inactive 浅蓝、点行获焦变深蓝；文本左对齐 x=缩进+圆角）/ DHeaderView（段高 32，文本居中，排序箭头不反画：SortUp→↑ SortDown→↓）。点击表头段循环排序。"),
        )
        .child(
            div().flex().gap(px(24.))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(groupbox)
                    .child(label_caption("DGroupBox（GroupBox.qml：y=label/2、topPadding=label+6）", p)))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(group_v)
                    .child(label_caption("DBackgroundGroup 垂直", p))),
        )
        .child(
            div().flex().gap(px(24.))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(div().w(px(280.0)).child(group_h))
                    .child(label_caption("DBackgroundGroup 水平（首左圆角/末右圆角）", p)))
                .child(div().flex().flex_col().gap(px(4.))
                    .child(tree_view)
                    .child(label_caption("DTreeView（点分支展开/收起）", p))),
        )
        .child(
            div().flex().flex_col().gap(px(4.)).w(px(480.0))
                .child(header)
                .child(label_caption("DHeaderView（点击段循环 None→Up→Down；实测不反画）", p)),
        )
        .into_any_element()
}

/// Tree 页采样数据：文件管理器式表头段（名称/修改时间/类型/大小）。
fn sample_header_sections() -> Vec<(gpui_kit::SharedString, f64)> {
    vec![
        ("名称".into(), 150.0),
        ("修改时间".into(), 120.0),
        ("类型".into(), 100.0),
        ("大小".into(), 90.0),
    ]
}

/// Tree 页采样数据：三层联系人树（前序编号见 Gallery 构造处注释）。
fn sample_tree() -> Vec<widgets::TreeNode> {
    vec![
        widgets::TreeNode::leaf("新的朋友"),
        widgets::TreeNode::branch("群", vec![widgets::TreeNode::leaf("Deepin 开发群")]),
        widgets::TreeNode::branch(
            "好友",
            vec![
                widgets::TreeNode::leaf("张三"),
                widgets::TreeNode::leaf("安吉"),
                widgets::TreeNode::branch("工作", vec![widgets::TreeNode::leaf("Barbara")]),
            ],
        ),
        widgets::TreeNode::branch("同学", vec![widgets::TreeNode::leaf("Mae Atkins")]),
    ]
}
