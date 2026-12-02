//! DSegmentedControl 分段控件（M14/T10）——互斥分段 + 滑动选中指示。
//!
//! 真值来源：`dtkwidget/src/widgets/dsegmentedcontrol.cpp`（DTK 5 已废弃，
//! 6.x 起用 DButtonBox 替代；本模块按 5.x 视觉实现，供老界面回归对照）。
//!
//! 像素/行为规格（源码 + `docs/images/segmentedcontrol.png` 实测）：
//! - 外层圆角 4（`resizeEvent` 里 `addRoundedRect(…, 4, 4)` 裁剪整个控件）；
//! - 段间 1px 间隔（`hLayout->setSpacing(1)`），各段 Expanding → 等宽；
//! - 高度 = 普通按钮高 36；文字 16px 居中；
//! - 未选中段 = 普通按钮面板色（`PE_PanelButtonCommand` 系）；选中段 =
//!   Highlight 底色 + HighlightedText 文字；
//! - 选中高亮由独立绘制层承载，切段时滑动（源码 100ms InCubic；本实现用
//!   [`crate::motion::SelectionIndicator`] 的快速弹簧，reduce_motion 直接落位）；
//! - `setCurrentIndex` 把选中段 `setEnabled(false)`：本实现即「选中段不响应
//!   重复点击/hover」。
//!
//! 基础版范围：纯文本段、单选、水平方向；不含图标段、增删段的运行时 API
//! （段列表在状态构造时给定）、垂直分段。

use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, Context, ElementId, Entity, FocusHandle, IntoElement, KeyDownEvent, MouseButton,
    RenderOnce, SharedString, Window,
};

use theme::font::DtkThemeFontExt;
use theme::ActiveDtkTheme;

use crate::a11y::{self, A11yExt as _};
use crate::buttons::{BrushState, ButtonKind, resolve_button_colors};
use crate::motion::{IndicatorRect, SelectionIndicator};
use crate::tabbar::measure_text_width;

/// 控件高度（普通按钮 / QToolButton 行高）。
pub const SEGMENT_HEIGHT: f64 = 36.0;
/// 外层圆角（源码 `addRoundedRect(…, 4, 4)`）。
pub const SEGMENT_RADIUS: f64 = 4.0;
/// 段间隔（`hLayout->setSpacing(1)`）。
pub const SEGMENT_GAP: f64 = 1.0;
/// 单段最小宽度（保证单字标题也有可点击面积）。
pub const SEGMENT_MIN_WIDTH: f64 = 64.0;
/// 文本左右内边距之和（宽度 hint = 文本宽 + 该值，与下限取大）。
pub const SEGMENT_TEXT_PADDING: f64 = 32.0;

/// 分段纯状态机（不依赖窗口，可直接单测）。
#[derive(Clone, Debug)]
pub struct SegmentedModel {
    labels: Vec<SharedString>,
    selected: Option<usize>,
}

impl SegmentedModel {
    /// 构造并选中第 0 段（对应源码 `insertSegmented` 在 currentIndex == -1
    /// 时 `setCurrentIndex(0)`）。
    pub fn new<I: Into<SharedString>>(labels: Vec<I>) -> Self {
        let labels = labels.into_iter().map(Into::into).collect::<Vec<_>>();
        let selected = (!labels.is_empty()).then_some(0);
        Self { labels, selected }
    }

    /// 全部分段标题。
    pub fn labels(&self) -> &[SharedString] {
        &self.labels
    }

    /// 分段数量。
    pub fn count(&self) -> usize {
        self.labels.len()
    }

    /// 当前选中段；空控件为 `None`。
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// 当前选中段标题。
    pub fn selected_label(&self) -> Option<SharedString> {
        self.selected.and_then(|i| self.labels.get(i).cloned())
    }

    /// 替换分段列表：空列表清空选中，非空则钳制当前选中（源码 clear 后
    /// 再 add 会重新选中第 0 段）。
    pub fn set_labels<I: Into<SharedString>>(&mut self, labels: Vec<I>) -> bool {
        let labels = labels.into_iter().map(Into::into).collect::<Vec<_>>();
        if self.labels == labels {
            return false;
        }
        self.labels = labels;
        self.selected = if self.labels.is_empty() {
            None
        } else {
            Some(self.selected.unwrap_or(0).min(self.labels.len() - 1))
        };
        true
    }

    /// 选中指定段（越界或空控件返回 false；源码同样 qErrnoWarning 后拒绝）。
    pub fn set_selected(&mut self, index: usize) -> bool {
        if index >= self.labels.len() || self.selected == Some(index) {
            return false;
        }
        self.selected = Some(index);
        true
    }

    /// 选中下一段（循环）。
    pub fn select_next(&mut self) -> bool {
        let count = self.labels.len();
        if count == 0 {
            return false;
        }
        let next = self.selected.map_or(0, |i| (i + 1) % count);
        self.set_selected(next)
    }

    /// 选中上一段（循环）。
    pub fn select_prev(&mut self) -> bool {
        let count = self.labels.len();
        if count == 0 {
            return false;
        }
        let prev = self.selected.map_or(0, |i| (i + count - 1) % count);
        self.set_selected(prev)
    }

    /// 键盘路由（焦点在控件上时）：Left/Up 上一段、Right/Down 下一段
    /// （Qt 焦点链在组内循环）、Home/End 首尾。返回是否发生变化。
    pub fn handle_key(&mut self, key: &str) -> bool {
        match key {
            "left" | "up" => self.select_prev(),
            "right" | "down" => self.select_next(),
            "home" => self.set_selected(0),
            "end" => self.labels.len().checked_sub(1).is_some_and(|i| self.set_selected(i)),
            _ => false,
        }
    }
}

/// 分段控件状态（模型 + 焦点）；窗口级保留，重建视图不丢选中与焦点。
pub struct SegmentedControlState {
    model: SegmentedModel,
    focus: FocusHandle,
}

impl SegmentedControlState {
    /// 以给定标题构造，默认选中第 0 段。
    pub fn new<I: Into<SharedString>>(labels: Vec<I>, cx: &mut App) -> Self {
        Self {
            model: SegmentedModel::new(labels),
            focus: cx.focus_handle(),
        }
    }

    /// 只读模型。
    pub fn model(&self) -> &SegmentedModel {
        &self.model
    }

    /// 可变模型（调用方改选中后需 `cx.notify()`）。
    pub fn model_mut(&mut self) -> &mut SegmentedModel {
        &mut self.model
    }

    /// 焦点句柄（控件根 `track_focus` 用）。
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// 键盘：左右/上下切换选中段。
    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.model.handle_key(event.keystroke.key.as_str()) {
            cx.notify();
        }
    }
}

/// DSegmentedControl：等宽分段 + 滑动高亮。
#[derive(gpui_kit::IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    state: Entity<SegmentedControlState>,
    width: Option<f64>,
    disabled: bool,
    label: Option<SharedString>,
}

impl SegmentedControl {
    /// `id` 在当前视图内必须唯一（指示条/各段 id 均按它派生）。
    pub fn new(id: impl Into<ElementId>, state: &Entity<SegmentedControlState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            width: None,
            disabled: false,
            label: None,
        }
    }

    /// 总宽度（默认按各段文本 hint 求和）。
    pub fn width(mut self, width: f64) -> Self {
        self.width = Some(width);
        self
    }

    /// 禁用态（沿用按钮 Disabled 色组，整组不可点/不可聚焦）。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 可访问名（默认取各段标题拼接）。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

fn child_id(base: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::from((base.clone(), name.into()))
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (labels, selected, focus) = {
            let s = self.state.read(cx);
            (
                s.model().labels().to_vec(),
                s.model().selected(),
                s.focus_handle(),
            )
        };
        let count = labels.len();
        if count == 0 {
            return div().into_any_element();
        }

        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
        let family = cx.dtk_font().effective_family();
        let normal = resolve_button_colors(ButtonKind::Push, BrushState::Normal, &p, dark);
        let disabled = resolve_button_colors(ButtonKind::Push, BrushState::Disabled, &p, dark);
        let fill = if self.disabled { disabled.bg } else { normal.bg };
        let text_color = if self.disabled {
            disabled.fg
        } else {
            p.window_text().to_hsla()
        };
        let selected_color = p.highlight().to_hsla();
        let selected_text = p.highlighted_text().to_hsla();

        // 各段等宽：总宽 = max(显式宽度, 文本 hint 求和)。
        let gaps = SEGMENT_GAP * (count.saturating_sub(1)) as f64;
        let hint = labels
            .iter()
            .map(|t| (measure_text_width(window, t, &family, 16.0) + SEGMENT_TEXT_PADDING).max(SEGMENT_MIN_WIDTH))
            .sum::<f64>()
            + gaps;
        let total = self.width.map_or(hint, |w| w.max(count as f64 * SEGMENT_MIN_WIDTH + gaps));
        let seg_w = ((total - gaps) / count as f64).max(0.0);

        let id = self.id.clone();
        let a11y_label = self
            .label
            .clone()
            .unwrap_or_else(|| SharedString::from(labels.iter().map(|s| s.as_ref()).collect::<Vec<_>>().join(" / ")));
        let a11y_id = a11y::id("segmented", &id.to_string());
        let a11y_highlight_id = child_id(&id, "highlight");

        let rects = (0..count)
            .map(|i| {
                IndicatorRect::new(
                    i as f32 * (seg_w as f32 + SEGMENT_GAP as f32),
                    0.0,
                    seg_w as f32,
                    SEGMENT_HEIGHT as f32,
                )
            })
            .collect::<Vec<_>>();

        // 底层：未选中段面板色（选中段被指示条覆盖）。
        let background = div()
            .absolute()
            .inset_0()
            .flex()
            .gap(px(SEGMENT_GAP as f32))
            .children((0..count).map(|_| {
                div()
                    .w(px(seg_w as f32))
                    .h(px(SEGMENT_HEIGHT as f32))
                    .bg(fill)
            }));

        // 指示条：位于底色之上、文字层之下。
        let indicator = selected.and_then(|i| rects.get(i).copied()).map(|rect| {
            SelectionIndicator::new(a11y_highlight_id.clone(), rect, selected_color)
                .radius(SEGMENT_RADIUS as f32)
        });

        // 文字/交互层：每段独立 id + a11y Tab 语义。
        let state = self.state.clone();
        let focus_click = focus.clone();
        let segments = (0..count).map(|i| {
            let is_sel = selected == Some(i);
            let state = state.clone();
            let focus_click = focus_click.clone();
            let seg_id = child_id(&id, SharedString::from(format!("segment-{i}")));
            let label = labels[i].clone();
            div()
                .id(seg_id)
                .a11y_role(a11y::Role::Tab)
                .a11y_id(a11y::id("segmented_item", &format!("{id}-{i}")))
                .a11y_label(label.clone())
                .a11y_selected(is_sel)
                .aria_position_in_set(i + 1)
                .aria_size_of_set(count)
                .w(px(seg_w as f32))
                .h(px(SEGMENT_HEIGHT as f32))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(16.))
                .text_color(if is_sel { selected_text } else { text_color })
                .when(!self.disabled, |d| d.cursor_pointer())
                .child(label)
                .when(!self.disabled, |d| {
                    d.on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                        focus_click.focus(window, cx);
                        state.update(cx, |s, cx| {
                            if s.model_mut().set_selected(i) {
                                cx.notify();
                            }
                        });
                    })
                })
        });

        div()
            .id(id.clone())
            .a11y_role(a11y::Role::TabList)
            .a11y_id(a11y_id)
            .a11y_label(a11y_label)
            .relative()
            .w(px(total as f32))
            .h(px(SEGMENT_HEIGHT as f32))
            .rounded(px(SEGMENT_RADIUS as f32))
            .overflow_hidden()
            .track_focus(&focus)
            .on_key_down(window.listener_for(&self.state, SegmentedControlState::on_key_down))
            .child(background)
            .children(indicator)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .gap(px(SEGMENT_GAP as f32))
                    .children(segments),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(labels: &[&str]) -> SegmentedModel {
        SegmentedModel::new(labels.to_vec())
    }

    #[test]
    fn segmented_initial_selection() {
        let m = model(&["无", "手动", "自动"]);
        assert_eq!(m.count(), 3);
        assert_eq!(m.selected(), Some(0));
        assert_eq!(m.selected_label().as_deref(), Some("无"));
        // 空控件不选中任何段
        let empty = model(&[]);
        assert_eq!(empty.selected(), None);
        assert_eq!(empty.selected_label(), None);
    }

    #[test]
    fn segmented_set_selected_bounds_and_noop() {
        let mut m = model(&["a", "b"]);
        assert!(m.set_selected(1));
        assert_eq!(m.selected(), Some(1));
        // 重复选中 / 越界都返回 false
        assert!(!m.set_selected(1));
        assert!(!m.set_selected(2));
        assert_eq!(m.selected(), Some(1));
    }

    #[test]
    fn segmented_next_prev_wrap() {
        let mut m = model(&["a", "b", "c"]);
        assert!(m.select_next());
        assert_eq!(m.selected(), Some(1));
        assert!(m.select_next());
        assert!(m.select_next());
        assert_eq!(m.selected(), Some(0)); // 尾段回卷
        assert!(m.select_prev());
        assert_eq!(m.selected(), Some(2));
        let mut empty = model(&[]);
        assert!(!empty.select_next());
        assert!(!empty.select_prev());
    }

    #[test]
    fn segmented_keyboard_home_end_arrows() {
        let mut m = model(&["a", "b", "c"]);
        assert!(m.handle_key("end"));
        assert_eq!(m.selected(), Some(2));
        assert!(m.handle_key("home"));
        assert_eq!(m.selected(), Some(0));
        assert!(m.handle_key("right"));
        assert_eq!(m.selected(), Some(1));
        assert!(m.handle_key("down"));
        assert_eq!(m.selected(), Some(2));
        assert!(m.handle_key("left"));
        assert_eq!(m.selected(), Some(1));
        assert!(m.handle_key("up"));
        assert_eq!(m.selected(), Some(0));
        // 无关键不改变状态
        assert!(!m.handle_key("enter"));
        assert!(!m.handle_key("space"));
    }

    #[test]
    fn segmented_set_labels_clamps_and_resets() {
        let mut m = model(&["a", "b", "c"]);
        m.set_selected(2);
        assert!(m.set_labels(vec!["x", "y"]));
        assert_eq!(m.selected(), Some(1)); // 钳制到末段
        assert!(m.set_labels(Vec::<&str>::new()));
        assert_eq!(m.selected(), None);
        assert_eq!(m.count(), 0);
        assert!(m.set_labels(vec!["only"]));
        assert_eq!(m.selected(), Some(0));
        // 相同列表不触发变化
        assert!(!m.set_labels(vec!["only"]));
    }

    #[test]
    fn segmented_single_segment_is_stable() {
        let mut m = model(&["唯一"]);
        assert_eq!(m.selected(), Some(0));
        // 单段：前后移动/首尾都回到原位，不报告变化。
        assert!(!m.select_next());
        assert!(!m.select_prev());
        for key in ["left", "right", "up", "down", "home", "end"] {
            assert!(!m.handle_key(key), "单段键 {key} 不应产生变化");
        }
        assert!(!m.set_selected(0));
        assert_eq!(m.selected(), Some(0));
    }

    #[test]
    fn segmented_empty_keyboard_is_noop() {
        let mut m = model(&[]);
        for key in ["left", "right", "up", "down", "home", "end", "enter", "space"] {
            assert!(!m.handle_key(key), "空控件键 {key} 不应产生变化");
        }
        assert!(!m.set_selected(0));
        assert_eq!(m.selected(), None);
    }

    #[test]
    fn segmented_selection_survives_relabel() {
        let mut m = model(&["a", "b"]);
        m.set_selected(1);
        m.set_labels(vec!["a", "b", "c"]);
        assert_eq!(m.selected(), Some(1));
        assert_eq!(m.selected_label().as_deref(), Some("b"));
    }
}
