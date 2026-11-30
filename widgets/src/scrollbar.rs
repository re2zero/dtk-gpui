//! DTK 滚动条族（T17）——DScrollBar / DScrollArea 定制样式。
//!
//! 真值来源（dtkdeclarative ScrollBar.qml + FlowStyle scrollBar 组 L761-789）：
//! - 尺寸：padding 2、把手宽 4、hover/按下 12（states 隐式宽切换无过渡——
//!   QML 仅 hide 有 transition，宽度变化即状态切换瞬间生效）。
//! - 自动隐藏：hide 状态 opacity=0；离开时先停 450ms（hidePauseDuration），
//!   再 1500ms（hideDuration）渐隐；无头截图链路无定时器，本移植按
//!   AlwaysOn 语义常显，active 标志承载 hover/pressed 宽度档。
//! - 外观：药丸圆角（radius = 宽/2）；背景 D.Palette——浅 rgba(0,0,0,.5)、
//!   深 rgba(1,1,1,.3)，hover 浅 .7/深 .7，pressed 浅 .4/深 .3；
//!   内描边 浅 rgba(0,0,0,.05)/深 rgba(1,1,1,.05)；外描边
//!   浅 rgba(1,1,1,.1)/深 rgba(0,0,0,.1)（均 1px，InsideBoxBorder/OutsideBoxBorder）。
//! - ScrollView.qml：竖条贴内容区右缘（x=width-width）、高=可用高，
//!   横条贴底；竖横 active 互链（一方激活另一方同步显示）。
//! - 把手几何（Qt QScrollBar 语义）：length = 视口占比 × 槽长，下限 16px
//!   （4×width，QQuickScrollBar 最小把手近似），offset ∈ [0, 槽长-length]。

use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, AnyElement, App, ElementId, Entity, IntoElement, RenderOnce, Window,
};

use theme::ActiveDtkTheme;

use crate::buttons::child_id;

// ---------------------------------------------------------------------------
// 真值纯函数（单测锚点）
// ---------------------------------------------------------------------------

/// 把手留白（FlowStyle scrollBar.padding）。
pub const SCROLLBAR_PADDING: f64 = 2.0;
/// 把手宽（FlowStyle scrollBar.width）。
pub const SCROLLBAR_WIDTH: f64 = 4.0;
/// hover/按下把手宽（scrollBar.activeWidth）。
pub const SCROLLBAR_ACTIVE_WIDTH: f64 = 12.0;
/// 隐藏后透明度（scrollBar.hideOpacity）。
pub const SCROLLBAR_HIDE_OPACITY: f32 = 0.0;
/// 隐藏前停顿（scrollBar.hidePauseDuration）。
pub const SCROLLBAR_HIDE_PAUSE_MS: u64 = 450;
/// 渐隐时长（scrollBar.hideDuration）。
pub const SCROLLBAR_HIDE_DURATION_MS: u64 = 1500;
/// 把手最小长度（4×width 近似 QQuickScrollBar 最小把手）。
pub const SCROLLBAR_MIN_HANDLE: f64 = SCROLLBAR_WIDTH * 4.0;

/// 滚动条视觉状态（QML states normal/hover/active 语义收敛）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ScrollBarPhase {
    #[default]
    Normal,
    Hover,
    Pressed,
}

/// 把手背景色（D.Palette：浅 rgba(0,0,0,.5)/深 rgba(1,1,1,.3)；
/// hover .7/.7；pressed .4/.3）。
pub fn scrollbar_bg(dark: bool, phase: ScrollBarPhase) -> gpui_kit::Hsla {
    let (a_light, a_dark) = match phase {
        ScrollBarPhase::Normal => (0.5, 0.3),
        ScrollBarPhase::Hover => (0.7, 0.7),
        ScrollBarPhase::Pressed => (0.4, 0.3),
    };
    let a = if dark { a_dark } else { a_light };
    let l = if dark { 1.0 } else { 0.0 };
    gpui_kit::hsla(0.0, 0.0, l as f32, a as f32)
}

/// 内描边色（浅 rgba(0,0,0,.05)/深 rgba(1,1,1,.05)）。
pub fn scrollbar_inside_border(dark: bool) -> gpui_kit::Hsla {
    let l = if dark { 1.0 } else { 0.0 };
    gpui_kit::hsla(0.0, 0.0, l as f32, 0.05)
}

/// 外描边色（浅 rgba(1,1,1,.1)/深 rgba(0,0,0,.1)）。
pub fn scrollbar_outside_border(dark: bool) -> gpui_kit::Hsla {
    let l = if dark { 0.0 } else { 1.0 };
    gpui_kit::hsla(0.0, 0.0, l as f32, 0.1)
}

/// 把手长度（视口占比 × 槽长，下限 [`SCROLLBAR_MIN_HANDLE`]；ratio≥1 占满槽）。
pub fn handle_length(view_ratio: f64, trough: f64) -> f64 {
    if view_ratio >= 1.0 {
        return trough;
    }
    (view_ratio * trough).max(SCROLLBAR_MIN_HANDLE.min(trough))
}

/// 把手偏移（pos ∈ [0,1] 映射到 [0, 槽长-把手长]）。
pub fn handle_offset(pos: f64, view_ratio: f64, trough: f64) -> f64 {
    let len = handle_length(view_ratio, trough);
    let max = (trough - len).max(0.0);
    pos.clamp(0.0, 1.0) * max
}

/// 滚动条总宽（把手宽 + 前后 padding）。
pub fn scrollbar_total_width(active: bool) -> f64 {
    let w = if active { SCROLLBAR_ACTIVE_WIDTH } else { SCROLLBAR_WIDTH };
    w + SCROLLBAR_PADDING * 2.0
}

/// 由滚动偏移换算把手位置比例 [0,1]。
pub fn pos_ratio(offset: f64, content_h: f64, view_h: f64) -> f64 {
    let max = (content_h - view_h).max(0.0);
    if max <= 0.0 {
        return 0.0;
    }
    (offset / max).clamp(0.0, 1.0)
}

/// 视口占比 [0,1]（内容不超过视口时为 1 → 把手占满槽）。
pub fn view_ratio(content_h: f64, view_h: f64) -> f64 {
    if content_h <= 0.0 {
        return 1.0;
    }
    (view_h / content_h).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// DScrollArea 状态
// ---------------------------------------------------------------------------

/// 滚动区状态（调用方持有；滚轮事件分发期不能建 keyed state，同 `ListViewState` 模式）。
#[derive(Clone, Debug, Default)]
pub struct ScrollAreaState {
    /// 滚动偏移 [0, content_h - view_h]。
    pub offset: f64,
}

// ---------------------------------------------------------------------------
// DScrollBar
// ---------------------------------------------------------------------------

/// `DScrollBar`：药丸把手（宽 4，active 12——QML states 瞬切）+ 1px 内描边
/// （InsideBoxBorder；OutsideBoxBorder 0.1 α 外圈与内描边近似合并）。
#[derive(gpui_kit::IntoElement)]
pub struct ScrollBar {
    id: ElementId,
    /// 内容总量（高或宽）。
    content: f64,
    /// 视口量（=槽长）。
    viewport: f64,
    /// 当前偏移。
    offset: f64,
    /// 横向。
    horizontal: bool,
    /// hover/pressed 档（宽 12 + hover 色）。
    active: bool,
}

impl ScrollBar {
    pub fn new(id: impl Into<ElementId>, content: f64, viewport: f64, offset: f64) -> Self {
        Self {
            id: id.into(),
            content,
            viewport,
            offset,
            horizontal: false,
            active: false,
        }
    }

    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// hover/pressed 档（把手 12px + hover 背景）。
    pub fn active(mut self, on: bool) -> Self {
        self.active = on;
        self
    }
}

impl RenderOnce for ScrollBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let id = self.id.clone();
        let trough = self.viewport;
        let view_r = view_ratio(self.content, self.viewport);
        let off = handle_offset(pos_ratio(self.offset, self.content, self.viewport), view_r, trough);
        let len = handle_length(view_r, trough);

        let handle_w0 = if self.active { SCROLLBAR_ACTIVE_WIDTH } else { SCROLLBAR_WIDTH };
        let (bar_w, bar_h) = if self.horizontal {
            (trough, scrollbar_total_width(self.active))
        } else {
            (scrollbar_total_width(self.active), trough)
        };
        let (handle_w, handle_h) = if self.horizontal { (len, handle_w0) } else { (handle_w0, len) };
        let phase = if self.active { ScrollBarPhase::Hover } else { ScrollBarPhase::Normal };
        let bg = scrollbar_bg(dark, phase);
        let radius = handle_w0 / 2.0;

        let mut handle = div()
            .absolute()
            .bg(bg)
            .rounded(px(radius as f32))
            .border_1()
            .border_color(scrollbar_inside_border(dark));
        // 把手定位（竖条纵向偏移 / 横条横向偏移）
        handle = if self.horizontal {
            handle
                .left(px(off as f32))
                .top(px(SCROLLBAR_PADDING as f32))
                .w(px(handle_w as f32))
                .h(px(handle_h as f32))
        } else {
            handle
                .left(px(SCROLLBAR_PADDING as f32))
                .top(px(off as f32))
                .w(px(handle_w as f32))
                .h(px(handle_h as f32))
        };

        div()
            .id(id)
            .w(px(bar_w as f32))
            .h(px(bar_h as f32))
            .relative()
            .child(handle)
    }
}

// ---------------------------------------------------------------------------
// DScrollArea
// ---------------------------------------------------------------------------

/// `DScrollArea`：视口 + 右缘竖向 DScrollBar（ScrollView.qml：贴右缘、高=可用高，
/// 覆盖在内容上）；滚轮滚动；鼠标悬停时滚动条进 active 档（宽 12）。
#[derive(gpui_kit::IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    children: Vec<AnyElement>,
    state: Entity<ScrollAreaState>,
    width: f64,
    view_height: f64,
    content_height: f64,
}

impl ScrollArea {
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<ScrollAreaState>,
        view_height: f64,
        content_height: f64,
    ) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            state: state.clone(),
            width: 280.0,
            view_height,
            content_height,
        }
    }

    pub fn width(mut self, w: f64) -> Self {
        self.width = w;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 批量子项。
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children.extend(children.into_iter().map(|c| c.into_any_element()));
        self
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let st = self.state.read(cx);
        let offset = st.offset;
        let state = self.state.clone();
        let max_offset = (self.content_height - self.view_height).max(0.0);
        let dark_for_hover = cx.dtk_is_dark();
        let hover_bg = crate::listview::item_background_hover(
            cx.dtk_palette().item_background(),
            dark_for_hover,
        )
        .to_hsla();

        // 视口：滚轮驱动 offset；hover 态仅为视觉反馈（DTK 滚动条 active 由
        // ScrollView 互链驱动，此处以视口 hover 近似）
        let viewport = div()
            .id(child_id(&id, "viewport"))
            .relative()
            .w_full()
            .h_full()
            .overflow_hidden()
            .on_scroll_wheel(move |event, _window, cx| {
                let dy = match event.delta {
                    gpui_kit::ScrollDelta::Pixels(pt) => f64::from(pt.y),
                    gpui_kit::ScrollDelta::Lines(lines) => f64::from(lines.y) * 40.0,
                };
                state.update(cx, |s, cx| {
                    s.offset = (s.offset - dy).clamp(0.0, max_offset);
                    cx.notify();
                });
            })
            .child(
                div().mt(px(-(offset as f32))).flex().flex_col().children(self.children),
            );

        // 竖条贴右缘（ScrollView.qml：x=width-width，覆盖内容；hover 进 active 档）
        let bar = div()
            .id(child_id(&id, "bar"))
            .absolute()
            .right(px(0.))
            .top(px(0.))
            .h_full()
            .hover(move |s| s.bg(hover_bg))
            .child(
                ScrollBar::new(
                    child_id(&id, "vbar"),
                    self.content_height,
                    self.view_height,
                    offset,
                )
                .active(false),
            );

        div()
            .id(id)
            .relative()
            .w(px(self.width as f32))
            .h(px(self.view_height as f32))
            .child(viewport)
            .child(bar)
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollbar_metrics_truth() {
        // FlowStyle scrollBar：padding 2 / width 4 / activeWidth 12
        assert_eq!(SCROLLBAR_PADDING, 2.0);
        assert_eq!(SCROLLBAR_WIDTH, 4.0);
        assert_eq!(SCROLLBAR_ACTIVE_WIDTH, 12.0);
        // 隐藏链路：停 450ms 后 1500ms 渐隐至透明
        assert_eq!(SCROLLBAR_HIDE_PAUSE_MS, 450);
        assert_eq!(SCROLLBAR_HIDE_DURATION_MS, 1500);
        assert_eq!(SCROLLBAR_HIDE_OPACITY, 0.0);
        // 总宽 = 把手 + 2×padding（normal 8 / active 16）
        assert_eq!(scrollbar_total_width(false), 8.0);
        assert_eq!(scrollbar_total_width(true), 16.0);
    }

    #[test]
    fn scrollbar_palette_truth() {
        // 背景：浅 rgba(0,0,0,.5)/深 rgba(1,1,1,.3)；hover .7/.7；pressed .4/.3
        let n_l = scrollbar_bg(false, ScrollBarPhase::Normal);
        let n_d = scrollbar_bg(true, ScrollBarPhase::Normal);
        assert_eq!(n_l.l, 0.0);
        assert_eq!(n_l.a, 0.5);
        assert_eq!(n_d.l, 1.0);
        assert_eq!(n_d.a, 0.3);
        assert_eq!(scrollbar_bg(false, ScrollBarPhase::Hover).a, 0.7);
        assert_eq!(scrollbar_bg(true, ScrollBarPhase::Hover).a, 0.7);
        assert_eq!(scrollbar_bg(false, ScrollBarPhase::Pressed).a, 0.4);
        assert_eq!(scrollbar_bg(true, ScrollBarPhase::Pressed).a, 0.3);
        // 描边：内 浅黑/深白 .05；外 浅白/深黑 .1
        assert_eq!(scrollbar_inside_border(false).a, 0.05);
        assert_eq!(scrollbar_inside_border(false).l, 0.0);
        assert_eq!(scrollbar_inside_border(true).l, 1.0);
        assert_eq!(scrollbar_outside_border(false).l, 1.0);
        assert_eq!(scrollbar_outside_border(false).a, 0.1);
        assert_eq!(scrollbar_outside_border(true).l, 0.0);
    }

    #[test]
    fn handle_geometry_truth() {
        let trough = 160.0;
        // 视口占比 × 槽长：160 内容 / 160 视口 → 占满
        assert_eq!(handle_length(view_ratio(160.0, 160.0), trough), 160.0);
        // 50% 视口 → 80px 把手
        assert_eq!(handle_length(0.5, trough), 80.0);
        // 极小视口占比 → 下限 16（4×width）
        assert_eq!(handle_length(0.01, trough), 16.0);
        // 下限不超槽长
        assert_eq!(handle_length(0.01, 8.0), 8.0);
        // 偏移映射 [0, 槽长-把手]
        assert_eq!(handle_offset(0.0, 0.5, trough), 0.0);
        assert_eq!(handle_offset(1.0, 0.5, trough), 80.0);
        assert_eq!(handle_offset(0.5, 0.5, trough), 40.0);
        // pos 越界截断
        assert_eq!(handle_offset(1.5, 0.5, trough), 80.0);
        assert_eq!(handle_offset(-0.5, 0.5, trough), 0.0);
    }

    #[test]
    fn pos_and_view_ratio_truth() {
        // offset → pos：120/(300-180)=1.0
        assert_eq!(pos_ratio(120.0, 300.0, 180.0), 1.0);
        assert_eq!(pos_ratio(60.0, 300.0, 180.0), 0.5);
        // 内容不足视口：pos=0、view_ratio=1
        assert_eq!(pos_ratio(50.0, 100.0, 180.0), 0.0);
        assert_eq!(view_ratio(100.0, 180.0), 1.0);
        // 视口占比 clamp
        assert_eq!(view_ratio(300.0, 180.0), 0.6);
    }
}
