//! DTK 抽屉族（T22）——DDrawer / DHeaderLine / DSwitchLineExpand /
//! DArrowLineDrawer / DDrawerGroup。
//!
//! 真值来源：`ddrawer.cpp` / `dbaseline.cpp` / `dheaderline.cpp` /
//! `dswitchlineexpand.cpp` / `darrowlinedrawer.cpp` / `dboxwidget.cpp` +
//! 本机 DTK 6.7 oracle（DApplication + `QWidget::grab()`，light/dark，12pt）。
//!
//! 结构（oracle 实测，宽 480）：
//! - **DDrawer** = DFrame（Base 底、1px FrameBorder 描边、圆角 8/6）+
//!   header + 3px 分隔线 + 内容（ContentBox）+ 3px 底分隔线（展开时显示）。
//!   header 30（无内容控件）或 38（DHeaderLine 带内容控件）。折叠高
//!   = 1+30+3+1 = 35；展开 68 内容时 = 106。
//! - **DHeaderLine**（DBaseLine）：左标题（16px / 行高 24 / WindowText 70%，
//!   左边距 10）+ 右内容（右边距 14）；无内容时高 30，带内容 38。
//! - **DSwitchLineExpand**：DSwitchHeaderLine（标题 + DSwitchButton）+ 内容；
//!   开关槽 58×32（可见轨道 50×24 内缩 4，即 focusRect 预留区），header 38。
//! - **DArrowLineDrawer**：ArrowHeaderLine（标题 + 12×12 go-up/go-down 图标，
//!   右边距 14）+ 内容；header 30。
//! - 展开动画 400ms `QEasingCurve::InQuad`（`t²`）；`D_DTK_DISABLE_ANIMATIONS`
//!   或控件不可见时直接切高度。gpui 无 sizeHint，内容高度由调用方显式给出
//!   （[`Drawer::content_height`]）；未给时直接按自然高度/0 切换、不做动画。
//!
//! 已知简化：DTK 的 ContentBox 高度由 DVBoxWidget sizeHint 自动测量，gpui
//! 侧要求显式高度；底分隔线默认仅在展开时显示（与源码 expandChange 连线一致）。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, Animation, AnimationExt as _, AnyElement, App, ElementId, Entity, IntoElement,
    RenderOnce, SharedString, Subscription, Window,
};

use theme::color::{blend_color, DtkColor};
use theme::palette::Palette;
use theme::state::SizeMode;
use theme::ActiveDtkTheme;

use icons::DtkIcon;

use crate::buttons::{child_id, frame_radius_for};
use crate::selectors::{switch_groove_size_for, SwitchButton};

// ---------------------------------------------------------------------------
// 规格常量（dconstants.h / ddrawer.cpp / dswitchlineexpand.cpp / oracle）
// ---------------------------------------------------------------------------

/// `EXPAND_HEADER_HEIGHT`：DHeaderLine 无内容控件时的高度。
pub const EXPAND_HEADER_HEIGHT: f64 = 30.0;
/// `CONTENT_HEADER_HEIGHT`：DHeaderLine 带内容控件 / DBaseLine 默认高度。
pub const CONTENT_HEADER_HEIGHT: f64 = 38.0;
/// `DBaseLine::m_leftMargin`：标题左边距。
pub const HEADER_LEFT_MARGIN: f64 = 10.0;
/// `HEADER_RIGHT_MARGIN`：右内容控件右边距。
pub const HEADER_RIGHT_MARGIN: f64 = 14.0;
/// `DHorizontalLine` 高度（QFrame HLine sizeHint = 3，线画在中间行）。
pub const DRAWER_SEPARATOR_HEIGHT: f64 = 3.0;
/// DFrame 边框宽度（1px FrameBorder 描边）。
pub const DRAWER_BORDER_WIDTH: f64 = 1.0;
/// 标题字号：QApplication 默认字体 12pt → 16px（oracle fmH=24）。
pub const DRAWER_HEADER_FONT_SIZE: f64 = 16.0;
/// 标题行高（Noto Sans CJK SC 16px → 24px）。
pub const DRAWER_HEADER_LINE_HEIGHT: f64 = 24.0;
/// ArrowHeaderLine 的 DIconButton 图标尺寸（12×12，oracle 实测）。
pub const DRAWER_ARROW_ICON_SIZE: f64 = 12.0;
/// 展开/收起动画时长（`m_animation->setDuration(400)`）。
pub const DRAWER_ANIMATION_MS: u64 = 400;
/// DSwitchButton 四周预留的 focusRect 区域（`option->rect.adjust(4,4,-4,-4)`）。
pub const SWITCH_FOCUS_MARGIN: f64 = 4.0;

/// 标题区高度：有内容控件时 38，否则 30（`DHeaderLine::setContent`）。
pub fn header_height_for(has_content: bool) -> f64 {
    if has_content {
        CONTENT_HEADER_HEIGHT
    } else {
        EXPAND_HEADER_HEIGHT
    }
}

/// DDrawer 总高：上下边框 + header + 上分隔线 + 内容 + 底分隔线。
///
/// oracle：header 30 / 内容 68 / 双分隔线 → 106；折叠 → 35；
/// DSwitchLineExpand（38+36）→ 82；DArrowLineDrawer（30+36）→ 74。
pub fn drawer_height(
    header_height: f64,
    content_height: f64,
    expanded: bool,
    separator_visible: bool,
    expanded_separator_visible: bool,
    border: f64,
) -> f64 {
    let mut h = border * 2.0 + header_height;
    if separator_visible {
        h += DRAWER_SEPARATOR_HEIGHT;
    }
    if expanded {
        h += content_height;
        if expanded_separator_visible {
            h += DRAWER_SEPARATOR_HEIGHT;
        }
    }
    h
}

/// `QEasingCurve::InQuad`：`t²`（dtkwidget 用 `QEasingCurve::InQuad`）。
pub fn ease_in_quad(t: f32) -> f32 {
    t * t
}

/// 动画中的内容可见高度：`full * progress`。
pub fn drawer_content_height(full: f64, progress: f32) -> f64 {
    full * progress.clamp(0.0, 1.0) as f64
}

/// DSwitchButton 的布局槽尺寸（可见轨道 + 四周 4px focusRect 预留）。
pub fn switch_slot_size(mode: SizeMode) -> (f64, f64) {
    let (w, h) = switch_groove_size_for(mode);
    (w + SWITCH_FOCUS_MARGIN * 2.0, h + SWITCH_FOCUS_MARGIN * 2.0)
}

/// DSwitchButton 在 header 中的 y（槽垂直居中；oracle 38 高 → 3）。
pub fn switch_slot_top(header_height: f64, mode: SizeMode) -> f64 {
    let (_, slot_h) = switch_slot_size(mode);
    ((header_height - slot_h) / 2.0).max(0.0)
}

/// 分隔线颜色：10% 前景色（oracle 白底 `#E5E5E5` / 深底 `#3E3E3E`）。
pub fn drawer_separator_color(p: &Palette) -> DtkColor {
    // 10% 前景色（qRound(0.1*255)=26，白底 → #E5E5E5 / 深底 → #3D3D3D）。
    match p.color_type {
        theme::ColorType::Dark => DtkColor::from_rgba8(255, 255, 255, 26),
        _ => DtkColor::from_rgba8(0, 0, 0, 26),
    }
}

/// 分隔线复合到 Base 上的实际颜色（供测试与视觉对照）。
pub fn drawer_separator_blended(p: &Palette) -> DtkColor {
    blend_color(p.base(), drawer_separator_color(p))
}

/// 卡片描边色 = DPalette FrameBorder（light 黑 5% / dark 白 10%）。
pub fn drawer_frame_color(p: &Palette) -> DtkColor {
    p.frame_border()
}

/// 卡片圆角 = PM_FrameRadius（紧凑 6 / 普通 8）。
pub fn drawer_radius_for(mode: SizeMode) -> f64 {
    frame_radius_for(mode)
}

// ---------------------------------------------------------------------------
// DrawerState
// ---------------------------------------------------------------------------

/// 抽屉展开状态（调用方以 `Entity<DrawerState>` 持有）。
#[derive(Clone, Debug)]
pub struct DrawerState {
    /// 目标展开状态（DDrawer::expand）。
    pub expanded: bool,
    /// 标题与内容之间的分隔线（`setSeparatorVisible`，默认显示）。
    pub separator_visible: bool,
    /// 内容下方的分隔线（`setExpandedSeparatorVisible`，默认仅展开时显示）。
    pub expanded_separator_visible: bool,
    /// 动画时长（`setAnimationDuration`，默认 400ms）。
    pub animation_ms: u64,
    /// 动画开关（`D_DTK_DISABLE_ANIMATIONS` / 不可见时关闭）。
    pub animation_enabled: bool,
    /// 动画代次：每次状态切换自增，作为 with_animation 的 key。
    pub animation_epoch: u64,
}

impl Default for DrawerState {
    fn default() -> Self {
        Self {
            expanded: false,
            separator_visible: true,
            expanded_separator_visible: true,
            animation_ms: DRAWER_ANIMATION_MS,
            animation_enabled: true,
            // 0 = 初始渲染不做动画（Qt 在不可见时 setExpand 直接切高度）。
            animation_epoch: 0,
        }
    }
}

impl DrawerState {
    pub fn new() -> Self {
        Self::default()
    }

    /// builder：初始展开状态。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn separator_visible(mut self, visible: bool) -> Self {
        self.separator_visible = visible;
        self
    }

    pub fn expanded_separator_visible(mut self, visible: bool) -> Self {
        self.expanded_separator_visible = visible;
        self
    }

    pub fn animation_enabled(mut self, enabled: bool) -> Self {
        self.animation_enabled = enabled;
        self
    }

    /// 纯状态转移：值变化时返回 true 并推进动画代次。
    pub fn apply_expand(&mut self, expanded: bool) -> bool {
        if self.expanded == expanded {
            return false;
        }
        self.expanded = expanded;
        self.animation_epoch = self.animation_epoch.wrapping_add(1);
        true
    }

    pub fn is_expanded(&self) -> bool {
        self.expanded
    }
}

/// `DDrawer::setExpand`：切换展开态（变化时触发 400ms InQuad 动画）。
pub fn set_expand(state: &Entity<DrawerState>, expanded: bool, cx: &mut App) {
    state.update(cx, |s, cx| {
        if s.apply_expand(expanded) {
            cx.notify();
        }
    });
}

/// 展开 ↔ 收起。
pub fn toggle_expand(state: &Entity<DrawerState>, cx: &mut App) {
    let expanded = !state.read(cx).expanded;
    set_expand(state, expanded, cx);
}

/// `setSeparatorVisible`：标题/内容之间的分隔线。
pub fn set_separator_visible(state: &Entity<DrawerState>, visible: bool, cx: &mut App) {
    state.update(cx, |s, cx| {
        if s.separator_visible != visible {
            s.separator_visible = visible;
            cx.notify();
        }
    });
}

/// `setExpandedSeparatorVisible`：内容下方分隔线（展开时是否显示）。
pub fn set_expanded_separator_visible(
    state: &Entity<DrawerState>,
    visible: bool,
    cx: &mut App,
) {
    state.update(cx, |s, cx| {
        if s.expanded_separator_visible != visible {
            s.expanded_separator_visible = visible;
            cx.notify();
        }
    });
}

/// `setAnimationDuration`。
pub fn set_animation_duration(state: &Entity<DrawerState>, ms: u64, cx: &mut App) {
    state.update(cx, |s, cx| {
        if s.animation_ms != ms {
            s.animation_ms = ms;
            cx.notify();
        }
    });
}

/// 开/关展开动画。
pub fn set_animation_enabled(state: &Entity<DrawerState>, enabled: bool, cx: &mut App) {
    state.update(cx, |s, cx| {
        if s.animation_enabled != enabled {
            s.animation_enabled = enabled;
            cx.notify();
        }
    });
}

// ---------------------------------------------------------------------------
// DHeaderLine（DBaseLine）
// ---------------------------------------------------------------------------

/// `DHeaderLine`：固定高度的标题行（左标题 + 可选右内容）。
///
/// 无内容控件高 30，带内容控件高 38（`DHeaderLine::setContent` 的行为）；
/// 标题 16px / 行高 24 / WindowText 70%，左边距 10、右边距 14。
#[derive(gpui_kit::IntoElement)]
pub struct HeaderLine {
    id: ElementId,
    title: SharedString,
    content: Option<AnyElement>,
    height: Option<f64>,
    left_margin: f64,
    right_margin: f64,
    on_title_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl HeaderLine {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            content: None,
            height: None,
            left_margin: HEADER_LEFT_MARGIN,
            right_margin: HEADER_RIGHT_MARGIN,
            on_title_click: None,
        }
    }

    /// 右侧内容控件（自动把高度切到 CONTENT_HEADER_HEIGHT=38）。
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// 显式高度（DBaseLine 默认 38；DHeaderLine 无内容时 30）。
    pub fn height(mut self, height: f64) -> Self {
        self.height = Some(height);
        self
    }

    pub fn left_margin(mut self, margin: f64) -> Self {
        self.left_margin = margin;
        self
    }

    pub fn right_margin(mut self, margin: f64) -> Self {
        self.right_margin = margin;
        self
    }

    /// 标题区点击回调（DSwitchHeaderLine / ArrowHeaderLine 用它切换展开）。
    pub fn on_title_click(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_title_click = Some(Rc::new(handler));
        self
    }

    pub fn title(&self) -> &SharedString {
        &self.title
    }
}

impl RenderOnce for HeaderLine {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let height = self
            .height
            .unwrap_or_else(|| header_height_for(self.content.is_some()));

        let mut title = div()
            .id(child_id(&self.id, "title"))
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .overflow_hidden();
        if let Some(handler) = self.on_title_click {
            title = title.cursor_pointer().on_click(move |_, w, cx| handler(w, cx));
        }

        div()
            .id(self.id)
            .w_full()
            .h(px(height as f32))
            .flex()
            .items_center()
            .pl(px(self.left_margin as f32))
            .pr(px(self.right_margin as f32))
            .child(title.child(
                div()
                    .text_size(px(DRAWER_HEADER_FONT_SIZE as f32))
                    .line_height(px(DRAWER_HEADER_LINE_HEIGHT as f32))
                    .text_color(p.text().to_hsla())
                    .child(self.title),
            ))
            .when_some(self.content, |d, content| d.child(content))
    }
}

// ---------------------------------------------------------------------------
// DDrawer
// ---------------------------------------------------------------------------

/// `DDrawer`：标题栏 + 可展开内容（Base 底、圆角 8/6、1px FrameBorder）。
///
/// header / content 由调用方提供；内容高度必须显式给出才能播放展开动画
/// （gpui 无 sizeHint，Qt 的 ContentBox 高度来自 DVBoxWidget 测量）。
#[derive(gpui_kit::IntoElement)]
pub struct Drawer {
    id: ElementId,
    state: Entity<DrawerState>,
    header: Option<AnyElement>,
    content: Option<AnyElement>,
    content_height: Option<f64>,
}

impl Drawer {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DrawerState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            header: None,
            content: None,
            content_height: None,
        }
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// 内容完整高度（展开态）；省略时无展开动画。
    pub fn content_height(mut self, height: f64) -> Self {
        self.content_height = Some(height);
        self
    }
}

impl RenderOnce for Drawer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let radius = drawer_radius_for(mode);
        let st = self.state.read(cx).clone();
        let separator = drawer_separator_color(&p);

        let sep = || {
            div()
                .w_full()
                .h(px(DRAWER_SEPARATOR_HEIGHT as f32))
                .flex_shrink_0()
                .flex()
                .items_center()
                .child(
                    div()
                        .w_full()
                        .h(px(1.))
                        .bg(separator.to_hsla()),
                )
        };

        let mut card = div()
            .id(self.id.clone())
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(radius as f32))
            .bg(p.base().to_hsla())
            .border_1()
            .border_color(drawer_frame_color(&p).to_hsla());

        if let Some(header) = self.header {
            card = card.child(header);
        }
        if st.separator_visible {
            card = card.child(sep());
        }

        if let Some(content) = self.content {
            let full = self.content_height;
            let expanded = st.expanded;
            if let Some(full) = full {
                let animate = st.animation_enabled && st.animation_epoch > 0;
                if animate {
                    let ms = st.animation_ms;
                    card = card.child(
                        div()
                            .w_full()
                            .overflow_hidden()
                            .child(content)
                            .with_animation(
                                child_id(&self.id, format!("body-{}", st.animation_epoch)),
                                Animation::new(Duration::from_millis(ms))
                                    .with_easing(ease_in_quad),
                                move |el, t| {
                                    let progress = if expanded { t } else { 1.0 - t };
                                    el.h(px(drawer_content_height(full, progress) as f32))
                                },
                            ),
                    );
                } else {
                    card = card.child(
                        div()
                            .w_full()
                            .overflow_hidden()
                            .h(px(if expanded { full } else { 0.0 } as f32))
                            .child(content),
                    );
                }
            } else {
                let body = div().w_full().overflow_hidden().child(content);
                card = card.child(if expanded { body } else { body.h(px(0.)) });
            }
        }

        if st.expanded && st.expanded_separator_visible {
            card = card.child(sep());
        }
        card
    }
}

// ---------------------------------------------------------------------------
// DSwitchLineExpand
// ---------------------------------------------------------------------------

/// `DSwitchLineExpand`：标题 + 右侧开关（DSwitchHeaderLine），整行可点击切换。
///
/// header 高 38（`DHeaderLine::setContent`）；开关槽 58×32（可见轨道 50×24
/// 居中，四周 4px focusRect 预留），右边距 14。
#[derive(gpui_kit::IntoElement)]
pub struct SwitchLineExpand {
    id: ElementId,
    state: Entity<DrawerState>,
    title: SharedString,
    content: Option<AnyElement>,
    content_height: Option<f64>,
}

impl SwitchLineExpand {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        state: &Entity<DrawerState>,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            title: title.into(),
            content: None,
            content_height: None,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn content_height(mut self, height: f64) -> Self {
        self.content_height = Some(height);
        self
    }
}

impl RenderOnce for SwitchLineExpand {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = cx.dtk_theme().size_mode();
        let (slot_w, slot_h) = switch_slot_size(mode);
        let expanded = self.state.read(cx).expanded;

        let switch = SwitchButton::new(child_id(&self.id, "switch"))
            .checked(expanded)
            .on_change({
                let st = self.state.clone();
                move |checked, _, cx| set_expand(&st, *checked, cx)
            });
        let slot = div()
            .w(px(slot_w as f32))
            .h(px(slot_h as f32))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(switch);

        let toggle_state = self.state.clone();
        let header = HeaderLine::new(child_id(&self.id, "header"), self.title.clone())
            .height(CONTENT_HEADER_HEIGHT)
            .content(slot)
            .on_title_click(move |_, cx| toggle_expand(&toggle_state, cx));

        Drawer::new(child_id(&self.id, "drawer"), &self.state)
            .header(header)
            .when_some(self.content, |d, content| d.content(content))
            .when_some(self.content_height, |d, h| d.content_height(h))
    }
}

// ---------------------------------------------------------------------------
// DArrowLineDrawer
// ---------------------------------------------------------------------------

/// `DArrowLineDrawer`：标题 + 右侧 12×12 go-down/go-up 箭头，整行点击切换。
#[derive(gpui_kit::IntoElement)]
pub struct ArrowLineDrawer {
    id: ElementId,
    state: Entity<DrawerState>,
    title: SharedString,
    content: Option<AnyElement>,
    content_height: Option<f64>,
}

impl ArrowLineDrawer {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        state: &Entity<DrawerState>,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            title: title.into(),
            content: None,
            content_height: None,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn content_height(mut self, height: f64) -> Self {
        self.content_height = Some(height);
        self
    }
}

/// ArrowHeaderLine 的图标：展开 go-up、收起 go-down（DStyle SP_ExpandElement /
/// SP_ReduceElement）。
pub fn arrow_icon_name(expanded: bool) -> &'static str {
    if expanded {
        "go-up"
    } else {
        "go-down"
    }
}

impl RenderOnce for ArrowLineDrawer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let expanded = self.state.read(cx).expanded;

        let toggle_icon_state = self.state.clone();
        let arrow = div()
            .id(child_id(&self.id, "arrow"))
            .w(px(DRAWER_ARROW_ICON_SIZE as f32))
            .h(px(DRAWER_ARROW_ICON_SIZE as f32))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(move |_, _, cx| toggle_expand(&toggle_icon_state, cx))
            .child(
                DtkIcon::from_theme(arrow_icon_name(expanded))
                    .size(px(DRAWER_ARROW_ICON_SIZE as f32)),
            );

        let toggle_state = self.state.clone();
        let header = HeaderLine::new(child_id(&self.id, "header"), self.title.clone())
            .height(EXPAND_HEADER_HEIGHT)
            .content(arrow)
            .on_title_click(move |_, cx| toggle_expand(&toggle_state, cx));

        Drawer::new(child_id(&self.id, "drawer"), &self.state)
            .header(header)
            .when_some(self.content, |d, content| d.content(content))
            .when_some(self.content_height, |d, h| d.content_height(h))
    }
}

// ---------------------------------------------------------------------------
// DDrawerGroup
// ---------------------------------------------------------------------------

/// 组内下一个自动 id：已有最大 id + 1（空组为 0，对应 C++ maxId=-1 + 1）。
pub fn next_expand_id(existing: &[i32]) -> i32 {
    existing
        .iter()
        .copied()
        .max()
        .map(|max| max + 1)
        .unwrap_or(0)
}

/// 新展开某个抽屉时需要收起的其他抽屉 id（同组只允许一个展开）。
pub fn collapse_targets(members: &[(i32, bool)], expanded_id: i32) -> Vec<i32> {
    members
        .iter()
        .filter(|(id, expanded)| *id != expanded_id && *expanded)
        .map(|(id, _)| *id)
        .collect()
}

/// `DDrawerGroup` 的 GPUI 版本：管理一组 DrawerState，同一时间仅一个展开。
///
/// 不是控件（与 C++ 一致）：调用方 `cx.new(|_| DrawerGroupState::new())` 持有，
/// 用 [`add_expand`] 登记抽屉；某个抽屉展开时自动收起其余抽屉。
#[derive(Default)]
pub struct DrawerGroupState {
    members: Vec<(i32, Entity<DrawerState>)>,
    checked: Option<i32>,
    subs: Vec<Subscription>,
}

impl DrawerGroupState {
    pub fn new() -> Self {
        Self::default()
    }

    /// 所有管理的抽屉（按 id 升序，对应 QMap 顺序）。
    pub fn expands(&self) -> Vec<(i32, Entity<DrawerState>)> {
        self.members.clone()
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// 最近展开的抽屉 id（C++ checkedMap.firstKey，无则 -1）。
    pub fn checked_id(&self) -> Option<i32> {
        self.checked
    }

    /// 最近展开的抽屉（C++ checkedExpand）。
    pub fn checked_expand(&self) -> Option<Entity<DrawerState>> {
        self.checked.and_then(|id| self.expand(id))
    }

    /// 指定 id 的抽屉。
    pub fn expand(&self, id: i32) -> Option<Entity<DrawerState>> {
        self.members
            .iter()
            .find(|(i, _)| *i == id)
            .map(|(_, d)| d.clone())
    }

    /// 指定抽屉的 id。
    pub fn id_of(&self, drawer: &Entity<DrawerState>) -> Option<i32> {
        let id = drawer.entity_id();
        self.members
            .iter()
            .find(|(_, d)| d.entity_id() == id)
            .map(|(i, _)| *i)
    }

    fn member(&self, id: i32) -> bool {
        self.members.iter().any(|(i, _)| *i == id)
    }
}

/// `addExpand`：登记抽屉；`id=None` 时取已有最大 id + 1。
pub fn add_expand(
    group: &Entity<DrawerGroupState>,
    drawer: &Entity<DrawerState>,
    id: Option<i32>,
    cx: &mut App,
) {
    group.update(cx, |g, cx| {
        if g.members.iter().any(|(_, d)| d.entity_id() == drawer.entity_id()) {
            return;
        }
        let id = id.unwrap_or_else(|| {
            next_expand_id(&g.members.iter().map(|(i, _)| *i).collect::<Vec<_>>())
        });
        g.members.push((id, drawer.clone()));
        g.members.sort_by_key(|(i, _)| *i);
        // 登记时已展开：直接记为 checked（Qt 信号已发出，checkedMap 会漏记）。
        if drawer.read(cx).expanded && g.checked.is_none() {
            g.checked = Some(id);
        }

        let sub = cx.observe(drawer, move |g, drawer, cx| {
            // 移除/重编号后的旧订阅直接忽略。
            if !g.member(id) || !drawer.read(cx).expanded {
                return;
            }
            if g.checked == Some(id) {
                return;
            }
            g.checked = Some(id);
            // 收集需要收起的抽屉，延迟到本轮 effect 之后执行（避免观察者重入）。
            let targets: Vec<Entity<DrawerState>> = g
                .members
                .iter()
                .filter(|(i, d)| *i != id && d.read(cx).expanded)
                .map(|(_, d)| d.clone())
                .collect();
            if targets.is_empty() {
                return;
            }
            cx.defer(move |cx| {
                for other in targets {
                    set_expand(&other, false, cx);
                }
            });
        });
        g.subs.push(sub);
    });
}

/// `setId`：给已登记的抽屉换 id。
pub fn set_id(
    group: &Entity<DrawerGroupState>,
    drawer: &Entity<DrawerState>,
    id: i32,
    cx: &mut App,
) {
    let drawer = drawer.clone();
    group.update(cx, |g, cx| {
        let Some(pos) = g
            .members
            .iter()
            .position(|(_, d)| d.entity_id() == drawer.entity_id())
        else {
            return;
        };
        g.members.remove(pos);
        // 换 id 不改变 checked 语义（C++ 先 remove 再 addExpand，checkedMap 不动）。
        g.members.push((id, drawer.clone()));
        g.members.sort_by_key(|(i, _)| *i);

        let sub = cx.observe(&drawer, move |g, drawer, cx| {
            if !g.member(id) || !drawer.read(cx).expanded || g.checked == Some(id) {
                return;
            }
            g.checked = Some(id);
            let targets: Vec<Entity<DrawerState>> = g
                .members
                .iter()
                .filter(|(i, d)| *i != id && d.read(cx).expanded)
                .map(|(_, d)| d.clone())
                .collect();
            if targets.is_empty() {
                return;
            }
            cx.defer(move |cx| {
                for other in targets {
                    set_expand(&other, false, cx);
                }
            });
        });
        g.subs.push(sub);
    });
}

/// `removeExpand`：移出管理列表。
pub fn remove_expand(
    group: &Entity<DrawerGroupState>,
    drawer: &Entity<DrawerState>,
    cx: &mut App,
) {
    let drawer_id = drawer.entity_id();
    group.update(cx, |g, cx| {
        let before = g.members.len();
        g.members.retain(|(_, d)| d.entity_id() != drawer_id);
        if g.members.len() != before {
            if let Some(checked) = g.checked {
                if !g.member(checked) {
                    g.checked = None;
                }
            }
            cx.notify();
        }
    });
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use theme::palette::standard_palette;

    #[test]
    fn drawer_header_heights_match_oracle() {
        // DHeaderLine 无内容控件 30；setContent 后 38（oracle 480 宽）。
        assert_eq!(header_height_for(false), EXPAND_HEADER_HEIGHT);
        assert_eq!(header_height_for(true), CONTENT_HEADER_HEIGHT);
        assert_eq!(EXPAND_HEADER_HEIGHT, 30.0);
        assert_eq!(CONTENT_HEADER_HEIGHT, 38.0);
    }

    #[test]
    fn drawer_header_metrics_match_oracle() {
        // DBaseLine：左 10 / 右 14；标题 16px、行高 24、WindowText 70%。
        assert_eq!(HEADER_LEFT_MARGIN, 10.0);
        assert_eq!(HEADER_RIGHT_MARGIN, 14.0);
        assert_eq!(DRAWER_HEADER_FONT_SIZE, 16.0);
        assert_eq!(DRAWER_HEADER_LINE_HEIGHT, 24.0);
        assert_eq!(DRAWER_SEPARATOR_HEIGHT, 3.0);
        assert_eq!(DRAWER_BORDER_WIDTH, 1.0);
        assert_eq!(DRAWER_ARROW_ICON_SIZE, 12.0);
    }

    #[test]
    fn drawer_height_matches_oracle_expanded() {
        // oracle D1：header 30 + 内容 68 + 双分隔线 + 双边框 = 106。
        assert_eq!(drawer_height(30.0, 68.0, true, true, true, 1.0), 106.0);
    }

    #[test]
    fn drawer_height_matches_oracle_collapsed() {
        // oracle D4：折叠 = 1 + 30 + 3 + 0 + 1 = 35（底分隔线隐藏）。
        assert_eq!(drawer_height(30.0, 68.0, false, true, true, 1.0), 35.0);
    }

    #[test]
    fn drawer_height_matches_oracle_switchline() {
        // DSwitchLineExpand：1 + 38 + 3 + 36 + 3 + 1 = 82。
        assert_eq!(drawer_height(38.0, 36.0, true, true, true, 1.0), 82.0);
    }

    #[test]
    fn drawer_height_matches_oracle_arrowline() {
        // DArrowLineDrawer：1 + 30 + 3 + 36 + 3 + 1 = 74。
        assert_eq!(drawer_height(30.0, 36.0, true, true, true, 1.0), 74.0);
    }

    #[test]
    fn drawer_height_honours_separator_flags() {
        // setSeparatorVisible(false)：去掉上方 3px。
        assert_eq!(drawer_height(30.0, 68.0, true, false, true, 1.0), 103.0);
        // setExpandedSeparatorVisible(false)：展开时也不画底部分隔线。
        assert_eq!(drawer_height(30.0, 68.0, true, false, false, 1.0), 100.0);
        assert_eq!(drawer_height(30.0, 68.0, false, true, false, 1.0), 35.0);
    }

    #[test]
    fn drawer_easing_is_in_quad() {
        // QEasingCurve::InQuad → t²
        assert_eq!(ease_in_quad(0.0), 0.0);
        assert_eq!(ease_in_quad(0.5), 0.25);
        assert_eq!(ease_in_quad(1.0), 1.0);
        assert!((ease_in_quad(0.25) - 0.0625).abs() < 1e-6);
    }

    #[test]
    fn drawer_content_height_interpolates() {
        assert_eq!(drawer_content_height(68.0, 0.0), 0.0);
        assert_eq!(drawer_content_height(68.0, 0.5), 34.0);
        assert_eq!(drawer_content_height(68.0, 1.0), 68.0);
        // progress 越界收敛。
        assert_eq!(drawer_content_height(68.0, 2.0), 68.0);
        assert_eq!(drawer_content_height(68.0, -1.0), 0.0);
    }

    #[test]
    fn drawer_state_defaults() {
        let s = DrawerState::new();
        assert!(!s.is_expanded());
        assert!(s.separator_visible);
        assert!(s.expanded_separator_visible);
        assert_eq!(s.animation_ms, DRAWER_ANIMATION_MS);
        assert!(s.animation_enabled);
        // 初始渲染不播动画（Qt 不可见时直接切高度）。
        assert_eq!(s.animation_epoch, 0);
    }

    #[test]
    fn drawer_apply_expand_advances_epoch_only_on_change() {
        let mut s = DrawerState::new();
        assert!(s.apply_expand(true));
        assert!(s.expanded);
        assert_eq!(s.animation_epoch, 1);
        // 同值重复设置：DDrawer::setExpand 直接返回。
        assert!(!s.apply_expand(true));
        assert_eq!(s.animation_epoch, 1);
        assert!(s.apply_expand(false));
        assert_eq!(s.animation_epoch, 2);
    }

    #[test]
    fn drawer_switch_slot_matches_oracle() {
        // 普通：50×24 可见轨道 + 8 = 58×32；紧凑：40×20 + 8 = 48×28。
        assert_eq!(switch_slot_size(SizeMode::Normal), (58.0, 32.0));
        assert_eq!(switch_slot_size(SizeMode::Compact), (48.0, 28.0));
        // 38 高 header 中槽顶 = (38-32)/2 = 3（oracle DSwitchButton y=3）。
        assert_eq!(switch_slot_top(CONTENT_HEADER_HEIGHT, SizeMode::Normal), 3.0);
        // 可见轨道再加 4px focusRect 偏移。
        assert_eq!(SWITCH_FOCUS_MARGIN, 4.0);
    }

    #[test]
    fn drawer_separator_and_frame_colors_match_oracle() {
        let light = standard_palette(theme::ColorType::Light);
        let dark = standard_palette(theme::ColorType::Dark);
        // 分隔线 10% 前景色复合到 Base：light #E5E5E5 / dark ≈#3D3D3D（oracle #3E）。
        assert_eq!(drawer_separator_blended(&light).to_hex(), "#E5E5E5");
        assert_eq!(drawer_separator_blended(&dark).to_hex(), "#3D3D3D");
        // 卡片描边 = FrameBorder：light rgba(0,0,0,.05)/dark rgba(255,255,255,.1)。
        assert_eq!(drawer_frame_color(&light).to_hex(), "#0000000C");
        assert_eq!(drawer_frame_color(&dark).to_hex(), "#FFFFFF19");
        // 圆角 PM_FrameRadius 6/8。
        assert_eq!(drawer_radius_for(SizeMode::Compact), 6.0);
        assert_eq!(drawer_radius_for(SizeMode::Normal), 8.0);
    }

    #[test]
    fn drawer_group_next_id() {
        // C++：maxId 从 -1 起 → 空组 id=0，其余 max+1。
        assert_eq!(next_expand_id(&[]), 0);
        assert_eq!(next_expand_id(&[0]), 1);
        assert_eq!(next_expand_id(&[0, 3, 1]), 4);
    }

    #[test]
    fn drawer_group_collapse_targets() {
        // 展开 id=2 时，收起其余已展开的抽屉（组内同一时间仅一个展开）。
        let members = [(0, true), (1, false), (2, true), (3, true)];
        assert_eq!(collapse_targets(&members, 2), vec![0, 3]);
        assert_eq!(collapse_targets(&members, 0), vec![2, 3]);
        assert!(collapse_targets(&[(0, false), (1, true)], 1).is_empty());
    }

    #[test]
    fn drawer_arrow_icon_follows_expand() {
        // SP_ExpandElement = go-up，SP_ReduceElement = go-down。
        assert_eq!(arrow_icon_name(true), "go-up");
        assert_eq!(arrow_icon_name(false), "go-down");
    }
}
