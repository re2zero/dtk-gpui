//! DTK 选择器族（T12）——DSwitchButton/DCheckBox/DRadioButton/DSlider。
//!
//! 真值来源：
//! - 开关：`dtkdeclarative/src/qml/FlowStyle.qml` switchButton——轨道 50×24（紧凑
//!   40×20，取 dstyle.cpp CT_SwitchButton 的 DSizeModeHelper 值），柄 30×24
//!   （紧凑 24×20）；轨道色 light rgba(50,50,50,.2) / dark #1A1A1A；柄色 checked
//!   = Highlight，未选 = #8C8C8C / #444444（QML handle palette；C++ dstyle.cpp
//!   为 ButtonText 角色，两代视觉略有差异，取 QML v23 真值），柄带 window 色 2px 环。
//! - 复选/单选：FlowStyle.qml checkBox indicator 16×16（focusRadius 4）、radioButton
//!   indicator 16、spacing 8；禁用 opacity 0.4（CheckBox.qml）。选中 = Highlight
//!   底 + 高亮文本对勾；单选中 = Highlight 环 + 内点。
//! - 滑条：FlowStyle.qml slider——groove 高 4，handle 20×24；行为内核用 gpui-kit
//!   `Slider`/`SliderState`（拖拽/键盘），DTK 配色经 theme_json 主题映射。

use std::rc::Rc;

use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, ClickEvent, ElementId, Entity, IntoElement, RenderOnce, SharedString, Window,
};

use icons::DtkIcon;
use theme::color::DtkColor;
use theme::state::SizeMode;
use theme::ActiveDtkTheme;

// ---------------------------------------------------------------------------
// 几何真值（纯函数，单测锚点）
// ---------------------------------------------------------------------------

/// 开关轨道尺寸（FlowStyle switchButton.indicator，宽=柄宽×5/3）。
pub fn switch_groove_size_for(mode: SizeMode) -> (f64, f64) {
    crate::sizemode::switch_button_groove_size(mode)
}

/// 开关柄尺寸（FlowStyle switchButton.handle）。
pub fn switch_handle_size_for(mode: SizeMode) -> (f64, f64) {
    crate::sizemode::switch_button_handle_size(mode)
}

/// 开关轨道色（FlowStyle switchButton.background：light rgba(50,50,50,.2)、dark #1A1A1A）。
pub fn switch_groove_color(dark: bool) -> DtkColor {
    if dark {
        DtkColor::from_hex("#1A1A1A").unwrap()
    } else {
        DtkColor::rgba(50.0 / 255.0, 50.0 / 255.0, 50.0 / 255.0, 0.2)
    }
}

/// 开关柄色未选中态（FlowStyle switchButton.handle：#8C8C8C / #444444）。
pub fn switch_handle_off_color(dark: bool) -> DtkColor {
    if dark {
        DtkColor::from_hex("#444444").unwrap()
    } else {
        DtkColor::from_hex("#8C8C8C").unwrap()
    }
}

/// 复选框指示器尺寸（FlowStyle checkBox.indicator 16×16）。
pub const CHECKBOX_INDICATOR_SIZE: f64 = 16.0;

/// 单选指示器尺寸（FlowStyle radioButton.indicatorSize 16）。
pub const RADIO_INDICATOR_SIZE: f64 = 16.0;

/// 单选/复选与文本间距（FlowStyle radioButton.spacing 8）。
pub const SELECTOR_SPACING: f64 = 8.0;

/// 禁用态透明度（dtkdeclarative CheckBox.qml：DisabledState → 0.4）。
pub const SELECTOR_DISABLED_OPACITY: f32 = 0.4;

/// 滑条槽高（FlowStyle slider.groove.height 4）。
pub const SLIDER_GROOVE_HEIGHT: f64 = 4.0;

/// 滑条柄尺寸（FlowStyle slider.handle 20×24）。
pub fn slider_handle_size() -> (f64, f64) {
    (20.0, 24.0)
}

/// 滑条柄尺寸（PM_SliderLength × PM_SliderControlThickness）：
/// 紧凑 16×20 / 普通 20×24（dstyle.cpp:2245-2249）。
pub fn slider_handle_size_for(mode: SizeMode) -> (f64, f64) {
    crate::sizemode::slider_handle_size(mode)
}

/// 滑条值→填充比例（线性，[min,max] 截断）。
pub fn slider_ratio(value: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        return 0.0;
    }
    (value.clamp(min, max) - min) / (max - min)
}

/// 刻度位置（相对 0..1）：从 min 到 max 每 `interval` 一个刻度，含两端。
pub fn slider_tick_positions(min: f64, max: f64, interval: f64) -> Vec<f64> {
    if interval <= 0.0 || max <= min {
        return vec![0.0];
    }
    let n = ((max - min) / interval).floor() as usize;
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..=n {
        out.push(i as f64 * interval / (max - min));
    }
    if *out.last().unwrap() < 1.0 {
        out.push(1.0);
    }
    out
}

/// 吸附到最近刻度值（DSlider 未按住 Shift 的拖拽语义近似）。
pub fn slider_snap(value: f64, min: f64, max: f64, interval: f64) -> f64 {
    if interval <= 0.0 || max <= min {
        return value.clamp(min, max);
    }
    let n = ((value - min) / interval).round();
    (min + n * interval).clamp(min, max)
}

// ---------------------------------------------------------------------------
// SwitchButton（DSwitchButton）
// ---------------------------------------------------------------------------

/// `DSwitchButton`：受控开关。checked 由调用方持有，`on_change` 回传新值。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct SwitchButton {
    id: ElementId,
    checked: bool,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
}

impl SwitchButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), checked: false, disabled: false, on_change: None }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SwitchButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let p = cx.dtk_palette().clone();
        let highlight = p.highlight();
        let mode = cx.dtk_theme().size_mode();
        let (gw, gh) = switch_groove_size_for(mode);
        let (hw, hh) = switch_handle_size_for(mode);
        // PE_SwitchButtonGroove/Handle 都用 PM_FrameRadius
        let radius = crate::sizemode::frame_radius(mode);
        let checked = self.checked;

        let groove_color = switch_groove_color(dark);
        let handle_color = if checked {
            highlight
        } else {
            switch_handle_off_color(dark)
        };
        // 柄 x：选中贴右（留 2px），未选贴左（留 2px）；垂直居中
        let off_x = 2.0;
        let on_x = gw - hw - 2.0;
        let hx = if checked { on_x } else { off_x };

        div()
            .id(self.id)
            .flex()
            .items_center()
            .w(px(gw as f32))
            .h(px(gh as f32))
            .rounded(px(radius as f32))
            .bg(groove_color.to_hsla())
            .opacity(if self.disabled { SELECTOR_DISABLED_OPACITY } else { 1.0 })
            .when(self.disabled, |d| d.cursor_default())
            .when(!self.disabled, |d| {
                d.cursor_pointer()
                    .when_some(self.on_change, |d, cb| {
                        d.on_click(move |_, w, cx| cb(&!checked, w, cx))
                    })
            })
            .child(
                div()
                    .absolute()
                    .left(px(hx as f32))
                    .top(px(((gh - hh) / 2.0) as f32))
                    .w(px(hw as f32))
                    .h(px(hh as f32))
                    .rounded(px(radius as f32))
                    .bg(handle_color.to_hsla())
                    .border_2()
                    .border_color(p.window().to_hsla()),
            )
    }
}

// ---------------------------------------------------------------------------
// CheckBox（DCheckBox）
// ---------------------------------------------------------------------------

/// `DCheckBox`：受控复选框（16×16 指示器 + 可选文本）。三态用 [`TriState`]。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct CheckBox {
    id: ElementId,
    label: Option<SharedString>,
    state: TriState,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
}

/// 复选三态（QCheckBox checkState）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TriState {
    #[default]
    Unchecked,
    Checked,
    /// 半选（所有子项部分选中；UI 呈"-"样式）。
    PartiallyChecked,
}

impl CheckBox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            state: TriState::Unchecked,
            disabled: false,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn checked(mut self, state: impl Into<TriState>) -> Self {
        self.state = state.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl From<bool> for TriState {
    fn from(v: bool) -> Self {
        if v { TriState::Checked } else { TriState::Unchecked }
    }
}

impl RenderOnce for CheckBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let checked = self.state == TriState::Checked;
        let partial = self.state == TriState::PartiallyChecked;
        let side = CHECKBOX_INDICATOR_SIZE;
        let fg = p.highlighted_text().to_hsla();

        let indicator = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(side as f32))
            .rounded(px(4.0))
            .when(checked, |d| d.bg(p.highlight().to_hsla()))
            .when(!checked, |d| {
                d.bg(p.base().to_hsla())
                    .border_1()
                    .border_color(p.frame_shadow_border().to_hsla())
            })
            .child(if checked {
                div().text_size(px(12.)).text_color(fg).child("✓").into_any_element()
            } else if partial {
                div().w(px(8.0)).h(px(2.0)).rounded(px(1.0)).bg(p.highlight().to_hsla()).into_any_element()
            } else {
                div().into_any_element()
            });

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(SELECTOR_SPACING as f32))
            .opacity(if self.disabled { SELECTOR_DISABLED_OPACITY } else { 1.0 })
            .when(self.disabled, |d| d.cursor_default())
            .when(!self.disabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.opacity(0.8))
                    .when_some(self.on_change, |d, cb| {
                        d.on_click(move |_, w, cx| cb(&!checked, w, cx))
                    })
            })
            .child(indicator)
            .children(self.label.map(|l| {
                div().text_size(px(14.)).text_color(p.window_text().to_hsla()).child(l)
            }))
    }
}

// ---------------------------------------------------------------------------
// RadioButton（DRadioButton）
// ---------------------------------------------------------------------------

/// `DRadioButton`：受控单选（16 圆指示器 + 可选文本）；选中回传 `on_change(&true)`。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct RadioButton {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
}

impl RadioButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), label: None, checked: false, disabled: false, on_change: None }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RadioButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let side = RADIO_INDICATOR_SIZE;

        let indicator = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(side as f32))
            .rounded_full()
            .when(self.checked, |d| {
                d.border_1().border_color(p.highlight().to_hsla())
            })
            .when(!self.checked, |d| {
                d.border_1().border_color(p.frame_shadow_border().to_hsla())
            })
            .when(self.checked, |d| {
                d.child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(p.highlight().to_hsla()),
                )
            });

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(SELECTOR_SPACING as f32))
            .opacity(if self.disabled { SELECTOR_DISABLED_OPACITY } else { 1.0 })
            .when(self.disabled, |d| d.cursor_default())
            .when(!self.disabled, |d| {
                d.cursor_pointer()
                    .when_some(self.on_change, |d, cb| {
                        d.on_click(move |_, w, cx| cb(&true, w, cx))
                    })
            })
            .child(indicator)
            .children(self.label.map(|l| {
                div().text_size(px(14.)).text_color(p.window_text().to_hsla()).child(l)
            }))
    }
}

// ---------------------------------------------------------------------------
// Slider（DSlider，gpui-kit 行为内核 + 刻度）
// ---------------------------------------------------------------------------

/// `DSlider`：滑条。state 由调用方持有（`SliderState::new().min().max().step()`）。
///
/// `ticks`：刻度间隔（None 不绘刻度）。gpui-kit Slider 负责拖拽/键盘，配色走
/// DTK 主题映射；柄形为 gpui-kit 圆点（DTK 20×24 竖椭圆待后续像素级对齐）。
pub fn slider(state: &Entity<SliderState>, cx: &App, ticks: Option<f64>) -> gpui_kit::AnyElement {
    let groove_h = SLIDER_GROOVE_HEIGHT;
    // 柄厚随尺寸模式：紧凑 20 / 普通 24（gpui-kit 柄形本身仍为圆点，见模块注释）
    let handle_h = slider_handle_size_for(cx.dtk_theme().size_mode()).1;
    let row = div()
        .flex()
        .items_center()
        .w(px(200.))
        .h(px(handle_h as f32))
        .child(Slider::new(state));
    if let Some(interval) = ticks {
        let positions = slider_tick_positions(
            f64::from(state.read(cx).min_value()),
            f64::from(state.read(cx).max_value()),
            interval,
        );
        let tick_row = div()
            .absolute()
            .left_0()
            .bottom(px(-(groove_h as f32 + 4.0)))
            .w_full()
            .flex()
            .justify_between()
            .children(positions.into_iter().map(|pos| {
                div().w(px(2.0)).h(px(4.0)).rounded(px(1.0)).bg(
                    cx.dtk_palette().frame_shadow_border().to_hsla(),
                )
            }));
        return div()
            .relative()
            .w(px(200.))
            .h(px(30.))
            .child(row)
            .child(tick_row)
            .into_any_element();
    }
    row.into_any_element()
}

/// 图标引用标记（DtkIcon 在本模块暂未直接使用；保留导入一致性）。
#[allow(dead_code)]
fn _icon_marker(_: DtkIcon) {}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_geometry_matches_flow_style() {
        // 普通轨道 50×24 / 柄 30×24；紧凑 40×20 / 24×20
        assert_eq!(switch_groove_size_for(SizeMode::Normal), (50.0, 24.0));
        assert_eq!(switch_handle_size_for(SizeMode::Normal), (30.0, 24.0));
        assert_eq!(switch_groove_size_for(SizeMode::Compact), (40.0, 20.0));
        assert_eq!(switch_handle_size_for(SizeMode::Compact), (24.0, 20.0));
        // 轨道宽 = 柄宽 × 5/3（dstyle.cpp CT_SwitchButton 同值）
        let (gw, _) = switch_groove_size_for(SizeMode::Normal);
        let (hw, _) = switch_handle_size_for(SizeMode::Normal);
        assert!((gw - hw * 5.0 / 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn switch_colors_truth() {
        // 轨道：light rgba(50,50,50,.2)，dark #1A1A1A
        let light = switch_groove_color(false);
        assert_eq!(light.to_hex(), "#32323233"); // alpha 0.2 → 51/255 = 0x33

        let dark = switch_groove_color(true);
        assert_eq!(DtkColor::from_hex("#1A1A1A").unwrap(), dark);
        // 柄未选中：#8C8C8C / #444444
        assert_eq!(switch_handle_off_color(false).to_hex(), "#8C8C8C");
        assert_eq!(switch_handle_off_color(true).to_hex(), "#444444");
    }

    #[test]
    fn selector_indicator_sizes() {
        assert_eq!(CHECKBOX_INDICATOR_SIZE, 16.0);
        assert_eq!(RADIO_INDICATOR_SIZE, 16.0);
        assert_eq!(SELECTOR_SPACING, 8.0);
        assert_eq!(CHECKBOX_INDICATOR_SIZE, RADIO_INDICATOR_SIZE);
    }

    #[test]
    fn slider_metrics() {
        assert_eq!(SLIDER_GROOVE_HEIGHT, 4.0);
        assert_eq!(slider_handle_size(), (20.0, 24.0));
        // PM_SliderLength / PM_SliderControlThickness 随尺寸模式
        assert_eq!(slider_handle_size_for(SizeMode::Compact), (16.0, 20.0));
        assert_eq!(slider_handle_size_for(SizeMode::Normal), (20.0, 24.0));
    }

    #[test]
    fn slider_ratio_mapping() {
        // 线性映射与截断
        assert_eq!(slider_ratio(0.0, 0.0, 100.0), 0.0);
        assert_eq!(slider_ratio(50.0, 0.0, 100.0), 0.5);
        assert_eq!(slider_ratio(100.0, 0.0, 100.0), 1.0);
        assert_eq!(slider_ratio(150.0, 0.0, 100.0), 1.0);
        assert_eq!(slider_ratio(-10.0, 0.0, 100.0), 0.0);
        // 退化区间
        assert_eq!(slider_ratio(5.0, 5.0, 5.0), 0.0);
    }

    #[test]
    fn slider_tick_positions_include_ends() {
        // [0,100] 步 25 → 5 个刻度含两端
        let ticks = slider_tick_positions(0.0, 100.0, 25.0);
        assert_eq!(ticks, vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        // [0,100] 步 30 → 30/60/90 + 终点 1.0
        let ticks = slider_tick_positions(0.0, 100.0, 30.0);
        assert_eq!(ticks.len(), 5);
        assert_eq!(*ticks.last().unwrap(), 1.0);
        // 非法间隔退化
        assert_eq!(slider_tick_positions(0.0, 100.0, 0.0), vec![0.0]);
    }

    #[test]
    fn slider_snap_to_ticks() {
        assert_eq!(slider_snap(47.0, 0.0, 100.0, 25.0), 50.0);
        assert_eq!(slider_snap(12.0, 0.0, 100.0, 25.0), 0.0);
        assert_eq!(slider_snap(120.0, 0.0, 100.0, 25.0), 100.0);
        assert_eq!(slider_snap(47.0, 0.0, 100.0, 0.0), 47.0); // 无刻度不吸附
    }

    #[test]
    fn tri_state_roundtrip() {
        // QCheckBox checkState 三态 + bool 转换
        assert_eq!(TriState::from(true), TriState::Checked);
        assert_eq!(TriState::from(false), TriState::Unchecked);
        assert_ne!(TriState::PartiallyChecked, TriState::Checked);
        assert_eq!(TriState::default(), TriState::Unchecked);
    }

    #[test]
    fn icon_marker_compiles() {
        // 依赖方向 sanity（icons crate 可用）
        let icon = DtkIcon::from_theme("search");
        assert_eq!(f64::from(icon.icon_size()), 16.0);
    }
}
