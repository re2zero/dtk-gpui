//! DTK 进度与加载族（T13）——DProgressBar/DColoredProgressBar/DIndeterminateProgressBar/DSpinner。
//!
//! 真值来源：
//! - 进度条：`dtkdeclarative/src/qml/FlowStyle.qml` progressBar——宽 300×高 36、
//!   圆角 control.radius 8；底色 rgba(0,0,0,.1)（浅深同值，ProgressBarPanel.qml）；
//!   填充 = Highlight → handleGradientColor（Highlight hue(-10) sat(+40) light(+20)）
//!   水平渐变（ProgressBarImpl.qml BoxShadow rotation -90：填充尾段 1/pos 渐变，
//!   QML 三停靠点简化为两停靠点）；填充发光阴影 offset y+4 blur 6、色 Highlight
//!   alpha(-60)；格式文本填充外 ButtonText/填充内 HighlightedText，禁用文本 opacity .4。
//!   （C++ dstyle PE_ProgressBar 为 widgets 代差异，此处取 QML v23 真值。）
//! - 阈值变色（DColoredProgressBar）：dcoloredprogressbar.cpp——按值取不大于它的
//!   最大阈值笔刷替换 Highlight；语义上就是 QProgressBar，故以类型别名暴露。
//! - 不确定进度（DIndeterminateProgressbar）：dindeterminateprogressbar.cpp——
//!   底 rgba(0,0,0,.1)/dark rgba(255,255,255,.1) + 1px 同色描边，圆角 min(h/2, 8)；
//!   滑块 150×h Highlight 填充，描边 dark L+10 / light L-20 alpha-20；
//!   光斑 200 宽 Highlight→adjust(α+30,L+30)→Highlight 水平渐变，裁切于滑块内；
//!   滑块往返 2px/10ms（=200px/s），光斑 InQuad 3000ms 从 -200 扫到右缘往复；
//!   陈列基准 500×35（examples/collections/progressbarexample.cpp）。
//! - 菊（DSpinner）：dspinner.cpp——3 组圆 × 各 9 档拖尾（alpha 100/30/15/10/5/4/3/2/1%），
//!   r = min(w,h)/2、indicatorRadius = r/4×1.1、轨道半径 r-indicatorRadius；
//!   角度 = rotation - 10°×j + (360/27)°×i；rotation 14°/30ms → 周期 771.43ms；
//!   色为 Highlight；三尺寸 16/32/48（dtkdeclarative exhibition Spinner.qml 16/32/48/64 取前三）。

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    div, hsla, linear_color_stop, linear_gradient, relative, Animation, AnimationExt as _, App,
    Background, BoxShadow, ElementId, IntoElement, RenderOnce, SharedString, Window, px,
};

use theme::color::{adjust_color, DtkColor};
use theme::ActiveDtkTheme;

// ---------------------------------------------------------------------------
// 几何/颜色真值（纯函数，单测锚点）
// ---------------------------------------------------------------------------

/// 进度条默认尺寸（FlowStyle progressBar.width/height）。
pub const PROGRESS_WIDTH: f64 = 300.0;
pub const PROGRESS_HEIGHT: f64 = 36.0;

/// 控件圆角（FlowStyle control.radius）。
pub const PROGRESS_RADIUS: f64 = 8.0;

/// 进度槽底色（ProgressBarPanel.qml：Qt.rgba(0,0,0,0.1)，浅深同值）。
pub fn progress_track_color(_dark: bool) -> DtkColor {
    DtkColor::rgba(0.0, 0.0, 0.0, 0.1)
}

/// 值→填充比例（QProgressBar minimum/maximum 语义，[min,max] 截断）。
pub fn progress_fill_ratio(value: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        return 0.0;
    }
    (value.clamp(min, max) - min) / (max - min)
}

/// 填充渐变尾色（FlowStyle progressBar.handleGradientColor：
/// Highlight hue(-10) saturation(+40) lightness(+20)）。
pub fn progress_gradient_color(highlight: DtkColor) -> DtkColor {
    adjust_color(highlight, -10, 40, 20, 0, 0, 0, 0)
}

/// 填充发光阴影色（FlowStyle progressBar.shadowColor：Highlight opacity(-60)）。
pub fn progress_shadow_color(highlight: DtkColor) -> DtkColor {
    adjust_color(highlight, 0, 0, 0, 0, 0, 0, -60)
}

/// 阈值→当前色（dcoloredprogressbar.cpp：取 ≤value 的最大阈值；无命中返回 None）。
pub fn colored_progress_color(value: f64, thresholds: &[(f64, DtkColor)]) -> Option<DtkColor> {
    thresholds
        .iter()
        .filter(|(t, _)| *t <= value)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, c)| *c)
}

/// 不确定进度条底色（dindeterminateprogressbar.cpp：light 黑 10% / dark 白 10%）。
pub fn indeterminate_track_color(dark: bool) -> DtkColor {
    if dark {
        DtkColor::rgba(1.0, 1.0, 1.0, 0.1)
    } else {
        DtkColor::rgba(0.0, 0.0, 0.0, 0.1)
    }
}

/// 不确定进度条滑块描边色（dark：Highlight L+10；light：L-20 且 alpha-20）。
pub fn indeterminate_block_border_color(highlight: DtkColor, dark: bool) -> DtkColor {
    if dark {
        adjust_color(highlight, 0, 0, 10, 0, 0, 0, 0)
    } else {
        adjust_color(highlight, 0, 0, -20, 0, 0, 0, -20)
    }
}

/// 光斑渐变中点色（adjustColor(Highlight, 0, +30, +30)：alpha+30、L+30）。
pub fn indeterminate_spot_color(highlight: DtkColor) -> DtkColor {
    adjust_color(highlight, 0, 30, 30, 0, 0, 0, 0)
}

/// 不确定进度条圆角（h ≤ 2×PM_FrameRadius 8 → h/2，否则 8）。
pub fn indeterminate_radius(height: f64) -> f64 {
    if height <= 2.0 * PROGRESS_RADIUS {
        height / 2.0
    } else {
        PROGRESS_RADIUS
    }
}

/// 滑块宽度（SPOT 之外另一常量：dindeterminateprogressbar.cpp m_sliderWidget 150）。
pub const INDETERMINATE_BLOCK_WIDTH: f64 = 150.0;
/// 光斑宽度（SPOT_WIDGET_WIDTH 200）。
pub const INDETERMINATE_SPOT_WIDTH: f64 = 200.0;
/// 滑块往返速度（timer 2px/10ms = 200px/s）。
pub const INDETERMINATE_SPEED: f64 = 200.0;
/// 光斑单程时长（QPropertyAnimation duration 3000ms）。
pub const INDETERMINATE_SPOT_MS: f64 = 3000.0;

/// 滑块往返位置（三角波；t∈[0,1) 为一个完整往返周期；宽度不足 150 时停 0）。
pub fn indeterminate_block_x(t: f64, width: f64) -> f64 {
    let travel = (width - INDETERMINATE_BLOCK_WIDTH).max(0.0);
    if travel <= 0.0 {
        return 0.0;
    }
    let phase = (t * 2.0) % 2.0;
    let d = if phase <= 1.0 { phase } else { 2.0 - phase };
    travel * d
}

/// 滑块往返动画周期（一个完整往返的毫秒数）。
pub fn indeterminate_block_cycle_ms(width: f64) -> f64 {
    let travel = (width - INDETERMINATE_BLOCK_WIDTH).max(0.0);
    2.0 * travel / INDETERMINATE_SPEED * 1000.0
}

/// 光斑位置（InQuad：x = -200 + (width+200)·t²；t=1 恰达右缘，随后重扫）。
pub fn indeterminate_spot_x(t: f64, width: f64) -> f64 {
    -INDETERMINATE_SPOT_WIDTH + (width + INDETERMINATE_SPOT_WIDTH) * t * t
}

// -- DSpinner ----------------------------------------------------------------

/// 拖尾透明度档位（createDefaultIndicatorColorList：100/30/15/10/5/4/3/2/1%）。
pub const SPINNER_TRAIL_OPACITIES: [f32; 9] =
    [1.0, 0.30, 0.15, 0.10, 0.05, 0.04, 0.03, 0.02, 0.01];

/// 三尺寸（exhibition Spinner.qml 16/32/48/64 取前三；`.size()` 可自定义）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SpinnerSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl SpinnerSize {
    pub fn px(self) -> f64 {
        match self {
            SpinnerSize::Small => 16.0,
            SpinnerSize::Medium => 32.0,
            SpinnerSize::Large => 48.0,
        }
    }
}

/// 菊几何（dspinner.cpp paintEvent）：（半径, 圆半径, 轨道半径）。
pub fn spinner_geometry(size: f64) -> (f64, f64, f64) {
    let radius = size / 2.0;
    let indicator_radius = radius / 2.0 / 2.0 * 1.1;
    (radius, indicator_radius, radius - indicator_radius)
}

/// 菠萝转一圈的毫秒数（timer 30ms、每次 +14°：360/14×30 = 771.43ms）。
pub fn spinner_cycle_ms() -> f64 {
    30.0 * 360.0 / 14.0
}

/// 27 个拖尾圆的位置（dspinner.cpp：deg = rotation - 10°×j + 120°×i——三组
/// 彗星互成 120°（360/count，count=3 组），组内拖尾每档回退 10°；屏幕坐标 y
/// 向下，角度增大即顺时针）。返回 (圆心 x, 圆心 y, 直径)。
pub fn spinner_circle_positions(size: f64, rotation_deg: f64) -> Vec<(f64, f64, f64)> {
    let (_, indicator_radius, orbit) = spinner_geometry(size);
    let center = size / 2.0;
    let n = SPINNER_TRAIL_OPACITIES.len();
    let delta = 360.0 / 3.0;
    let mut out = Vec::with_capacity(3 * n);
    for i in 0..3usize {
        for (j, _) in SPINNER_TRAIL_OPACITIES.iter().enumerate() {
            let deg = rotation_deg - (j as f64) * 10.0 + (i as f64) * delta;
            let (sin, cos) = (deg.to_radians()).sin_cos();
            let (dx, dy) = (cos, sin);
            out.push((
                center + orbit * dx,
                center + orbit * dy,
                indicator_radius * 2.0,
            ));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// ProgressBar（DProgressBar / DColoredProgressBar）
// ---------------------------------------------------------------------------

/// `DProgressBar`：DTK 进度条（QML v23：300×36 圆角 8、底 rgba(0,0,0,.1)、
/// Highlight→handleGradient 渐变填充 + 发光阴影、可选居中格式文本）。
///
/// `add_threshold` 后即为 `DColoredProgressBar`（别名 [`ColoredProgressBar`]）：
/// 命中阈值时以阈值色替换 Highlight 作为填充基色。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    value: f64,
    min: f64,
    max: f64,
    width: f64,
    height: f64,
    format_text: Option<SharedString>,
    thresholds: Vec<(f64, DtkColor)>,
    disabled: bool,
}

/// `DColoredProgressBar`：与 [`ProgressBar`] 同体，经 [`ProgressBar::add_threshold`]
/// 注入阈值色（dcoloredprogressbar.cpp 语义）。
pub type ColoredProgressBar = ProgressBar;

impl ProgressBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.0,
            min: 0.0,
            max: 100.0,
            width: PROGRESS_WIDTH,
            height: PROGRESS_HEIGHT,
            format_text: None,
            thresholds: Vec::new(),
            disabled: false,
        }
    }

    /// 当前值（[min,max] 域，默认 0–100）。
    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// 值域（QProgressBar minimum/maximum）。
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// 宽度（默认 DTK 300）。
    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    /// 高度（默认 DTK 36）。
    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    /// 居中格式文本（DProgressBar::setFormat；填充内 HighlightedText/外 ButtonText）。
    pub fn format(mut self, text: impl Into<SharedString>) -> Self {
        self.format_text = Some(text.into());
        self
    }

    /// 追加阈值色（DColoredProgressBar::addThreshold；同值覆盖）。
    pub fn add_threshold(mut self, threshold: f64, color: DtkColor) -> Self {
        if let Some(slot) = self.thresholds.iter_mut().find(|(t, _)| *t == threshold) {
            slot.1 = color;
        } else {
            self.thresholds.push((threshold, color));
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 填充比例。
    fn position(&self) -> f64 {
        progress_fill_ratio(self.value, self.min, self.max)
    }
}

/// 填充渐变（水平；两停靠点近似 QML 三停靠点：高光平台段→尾色）。
fn fill_gradient(base: DtkColor, position: f64) -> Background {
    let end = progress_gradient_color(base);
    // QML 停靠点 (1-1/pos, 1-0.28/pos)→Highlight、1→尾色；高光平台到 1-0.28/pos。
    let plateau = if position > 0.0 { 1.0 - 0.28 / position } else { 0.0 };
    let plateau = plateau.clamp(0.0, 1.0);
    linear_gradient(
        90.0,
        linear_color_stop(base.to_hsla(), plateau as f32),
        linear_color_stop(end.to_hsla(), 1.0),
    )
}

impl RenderOnce for ProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let p = cx.dtk_palette().clone();
        let highlight = p.highlight();
        let position = self.position();
        let id = self.id.clone();
        let w = self.width;
        let h = self.height;
        let radius = PROGRESS_RADIUS.min(h / 2.0).max(0.0);
        let (fill_w, track_color, gradient) = (
            position * w,
            progress_track_color(dark),
            if position > 0.0 {
                Some(fill_gradient(colored_progress_color(self.value, &self.thresholds)
                    .unwrap_or(highlight), position))
            } else {
                None
            },
        );
        let shadow = BoxShadow {
            blur_radius: px(6.0),
            ..BoxShadow::new(px(0.0), px(4.0), progress_shadow_color(highlight).to_hsla())
        };
        let (text, disabled) = (self.format_text.clone(), self.disabled);
        let button_text = p.button_text().to_hsla();
        let highlighted_text = p.highlighted_text().to_hsla();
        let text_opacity = if disabled { 0.4_f32 } else { 1.0 };

        let track = div()
            .id(id)
            .relative()
            .w(px(w as f32))
            .h(px(h as f32))
            .rounded(px(radius as f32))
            .bg(track_color.to_hsla())
            .when_some(gradient, |d, g| {
                d.child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .h_full()
                        .w(px(fill_w as f32))
                        .rounded(px(radius as f32))
                        .bg(g)
                        .shadow(vec![shadow]),
                )
            });

        // 格式文本：填充外 ButtonText 一层 + 填充内 HighlightedText 裁切层（QML 两层
        // ClippedText 的等价实现；position≈0 时无填充层）。
        let track = match text {
            Some(t) => {
                let outside = div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(button_text)
                    .opacity(text_opacity)
                    .child(t.clone());
                let inside = if position > 0.005 {
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .h_full()
                        .w(px(fill_w as f32))
                        .overflow_hidden()
                        .child(
                            div()
                                .w(relative((1.0 / position) as f32))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.))
                                .text_color(highlighted_text)
                                .opacity(text_opacity)
                                .child(t),
                        )
                        .into_any_element()
                } else {
                    div().into_any_element()
                };
                track.child(outside).child(inside)
            }
            None => track,
        };

        track
    }
}

// ---------------------------------------------------------------------------
// IndeterminateProgressBar（DIndeterminateProgressbar）
// ---------------------------------------------------------------------------

/// `DIndeterminateProgressbar`：模糊进度（dtkwidget C++ 真值：轨道 + 150 滑块
/// 往返 + 200 光斑 InQuad 扫掠；陈列基准 500×35）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct IndeterminateProgressBar {
    id: ElementId,
    width: f64,
    height: f64,
    running: bool,
}

impl IndeterminateProgressBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), width: 500.0, height: 35.0, running: true }
    }

    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }
}

impl RenderOnce for IndeterminateProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let p = cx.dtk_palette().clone();
        let highlight = p.highlight();
        let id = self.id.clone();
        let (w, h, running) = (self.width, self.height, self.running);
        let radius = indeterminate_radius(h);
        let track_color = indeterminate_track_color(dark);
        let block_border = indeterminate_block_border_color(highlight, dark);
        let spot = indeterminate_spot_color(highlight);

        // 光斑：InQuad 单程扫掠，裁切于滑块内缩 1px 的圆角容器（clipPath 等价）。
        // 渐变两停靠点上限 → 拆成去/回两段在 t=0.5 切换（近似 QML/C++ 三停靠点）。
        let spot_fwd = linear_gradient(
            90.0,
            linear_color_stop(highlight.to_hsla(), 0.0),
            linear_color_stop(spot.to_hsla(), 1.0),
        );
        let spot_back = linear_gradient(
            90.0,
            linear_color_stop(spot.to_hsla(), 0.0),
            linear_color_stop(highlight.to_hsla(), 1.0),
        );
        let spot_el = div()
            .absolute()
            .top_0()
            .h_full()
            .w(px(INDETERMINATE_SPOT_WIDTH as f32))
            .bg(spot_fwd);
        let spot_el = if running {
            spot_el
                .with_animation(
                    ElementId::from((id.clone(), SharedString::from("spot"))),
                    Animation::new(Duration::from_millis(INDETERMINATE_SPOT_MS as u64)).repeat(),
                    move |el, t| {
                        el.left(px(indeterminate_spot_x(t as f64, w) as f32))
                            .when(t < 0.5, |e| e.bg(spot_fwd))
                            .when(t >= 0.5, |e| e.bg(spot_back))
                    },
                )
                .into_any_element()
        } else {
            spot_el
                .left(px(
                    ((INDETERMINATE_BLOCK_WIDTH - INDETERMINATE_SPOT_WIDTH) / 2.0) as f32,
                ))
                .into_any_element()
        };
        let spot_clip = div()
            .absolute()
            .inset_1()
            .overflow_hidden()
            .rounded(px((radius - 1.0).max(0.0) as f32))
            .child(spot_el);

        // 滑块：三角波往返（200px/s）；reduce_motion / 未运行时静止于左端。
        let block_el = div()
            .absolute()
            .top_0()
            .h_full()
            .w(px(INDETERMINATE_BLOCK_WIDTH as f32))
            .rounded(px(radius as f32))
            .bg(highlight.to_hsla())
            .border_1()
            .border_color(block_border.to_hsla())
            .child(spot_clip);
        let block = if running {
            let cycle = (indeterminate_block_cycle_ms(w) as u64).max(1);
            block_el
                .with_animation(
                    ElementId::from((id.clone(), SharedString::from("block"))),
                    Animation::new(Duration::from_millis(cycle)).repeat(),
                    move |el, t| el.left(px(indeterminate_block_x(t as f64, w) as f32)),
                )
                .into_any_element()
        } else {
            block_el.left(px(0.)).into_any_element()
        };

        div()
            .id(id)
            .relative()
            .overflow_hidden()
            .w(px(w as f32))
            .h(px(h as f32))
            .rounded(px(radius as f32))
            .bg(track_color.to_hsla())
            .border_1()
            .border_color(track_color.to_hsla())
            .child(block)
    }
}

// ---------------------------------------------------------------------------
// Spinner（DSpinner）
// ---------------------------------------------------------------------------

/// 菊的 27 拖尾圆绘制层（rotation 由外层动画驱动；px 全已知，无 transform 依赖）。
#[derive(Clone, gpui_kit::IntoElement)]
struct SpinnerCircles {
    size: f64,
    color: gpui_kit::Hsla,
    rotation_deg: f32,
}

impl SpinnerCircles {
    fn rotated(mut self, rotation_deg: f32) -> Self {
        self.rotation_deg = rotation_deg;
        self
    }
}

impl RenderOnce for SpinnerCircles {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let size = self.size;
        div()
            .size(px(size as f32))
            .children(
                spinner_circle_positions(size, f64::from(self.rotation_deg))
                    .into_iter()
                    .zip(SPINNER_TRAIL_OPACITIES.iter().cycle())
                    .map(|((x, y, d), alpha)| {
                        div()
                            .absolute()
                            .left(px((x - d / 2.0) as f32))
                            .top(px((y - d / 2.0) as f32))
                            .w(px(d as f32))
                            .h(px(d as f32))
                            .rounded_full()
                            .bg(hsla(
                                self.color.h,
                                self.color.s,
                                self.color.l,
                                self.color.a * *alpha,
                            ))
                    })
                    .collect::<Vec<_>>(),
            )
    }
}

/// `DSpinner`：三拖尾菊（dspinner.cpp 真值；三尺寸 16/32/48）。
///
/// `running(false)` 时静止；reduce_motion 由 gpui 动画层自动退化为首帧。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct Spinner {
    id: ElementId,
    size: f64,
    running: bool,
}

impl Spinner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), size: SpinnerSize::default().px(), running: true }
    }

    /// 尺寸（默认 Medium 32；三尺寸经 [`SpinnerSize`]）。
    pub fn size_class(mut self, size: SpinnerSize) -> Self {
        self.size = size.px();
        self
    }

    /// 自定义边长（exhibition 支持 16–64 任意值）。
    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.dtk_palette().highlight().to_hsla();
        let circles = SpinnerCircles { size: self.size, color, rotation_deg: 0.0 };
        if !self.running {
            return circles.into_any_element();
        }
        circles
            .with_animation(
                self.id,
                Animation::new(Duration::from_millis(spinner_cycle_ms() as u64)).repeat(),
                |el, t| el.rotated(t * 360.0),
            )
            .into_any_element()
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use theme::palette::standard_palette;

    fn hl(dark: bool) -> DtkColor {
        if dark {
            standard_palette(theme::ColorType::Dark).highlight()
        } else {
            standard_palette(theme::ColorType::Light).highlight()
        }
    }

    #[test]
    fn progress_defaults_match_flow_style() {
        // QML v23：300×36、圆角 8；底色浅深同值 rgba(0,0,0,.1)
        assert_eq!(PROGRESS_WIDTH, 300.0);
        assert_eq!(PROGRESS_HEIGHT, 36.0);
        assert_eq!(PROGRESS_RADIUS, 8.0);
        assert_eq!(progress_track_color(false).to_hex(), "#0000001A");
        assert_eq!(progress_track_color(true).to_hex(), "#0000001A");
    }

    #[test]
    fn progress_fill_ratio_clamps() {
        assert_eq!(progress_fill_ratio(45.0, 0.0, 100.0), 0.45);
        assert_eq!(progress_fill_ratio(-5.0, 0.0, 100.0), 0.0);
        assert_eq!(progress_fill_ratio(150.0, 0.0, 100.0), 1.0);
        // 非 0 起点值域
        assert_eq!(progress_fill_ratio(50.0, 25.0, 75.0), 0.5);
        // 退化区间
        assert_eq!(progress_fill_ratio(10.0, 10.0, 10.0), 0.0);
    }

    #[test]
    fn progress_gradient_derivation() {
        // handleGradientColor：Highlight hue(-10) sat(+40) light(+20)
        let base = hl(false);
        assert_eq!(base.to_hex(), "#0081FF");
        let g = progress_gradient_color(base);
        // 亮度必增（lightness +20）
        assert!(g.luminance() > base.luminance());
        // 阴影色只降透明度：alpha 255→102（-60%）
        let shadow = progress_shadow_color(base);
        assert!((shadow.a - 0.4).abs() < 1e-6);
        assert_eq!(shadow.r, base.r);
        assert_eq!(shadow.g, base.g);
        assert_eq!(shadow.b, base.b);
    }

    #[test]
    fn colored_threshold_lookup() {
        let green = DtkColor::from_hex("#00B44A").unwrap();
        let orange = DtkColor::from_hex("#FFAA00").unwrap();
        let red = DtkColor::from_hex("#F04844").unwrap();
        let th = [(30.0, green), (60.0, orange), (90.0, red)];
        // 低于所有阈值 → 无替换
        assert_eq!(colored_progress_color(0.0, &th), None);
        assert_eq!(colored_progress_color(29.9, &th), None);
        // 命中即替换（≤value 的最大阈值）
        assert_eq!(colored_progress_color(30.0, &th), Some(green));
        assert_eq!(colored_progress_color(59.0, &th), Some(green));
        assert_eq!(colored_progress_color(60.0, &th), Some(orange));
        assert_eq!(colored_progress_color(100.0, &th), Some(red));
        // 无阈值 → 正常 Highlight
        assert_eq!(colored_progress_color(50.0, &[]), None);
    }

    #[test]
    fn indeterminate_colors_truth() {
        // 底：light 黑 10% / dark 白 10%
        assert_eq!(indeterminate_track_color(false).to_hex(), "#0000001A");
        assert_eq!(indeterminate_track_color(true).to_hex(), "#FFFFFF1A");
        // 滑块描边：dark L+10（不变 alpha）；light L-20 且 alpha-20
        let h = hl(false);
        let border_light = indeterminate_block_border_color(h, false);
        assert!(border_light.a < h.a);
        let h_dark = hl(true);
        let border_dark = indeterminate_block_border_color(h_dark, true);
        assert_eq!(border_dark.a, h_dark.a);
        assert!(border_dark.luminance() > h_dark.luminance());
        // 光斑中点：sat(+30)、L(+30)，alpha 不动
        let spot = indeterminate_spot_color(h);
        assert_eq!(spot.a, h.a);
        assert!(spot.luminance() > h.luminance());
    }

    #[test]
    fn indeterminate_geometry() {
        // 圆角：h ≤ 16 → h/2，否则 8（陈列 500×35 → 8）
        assert_eq!(indeterminate_radius(35.0), 8.0);
        assert_eq!(indeterminate_radius(16.0), 8.0);
        assert_eq!(indeterminate_radius(10.0), 5.0);
        assert_eq!(indeterminate_radius(20.0), 8.0);
        assert_eq!(INDETERMINATE_BLOCK_WIDTH, 150.0);
        assert_eq!(INDETERMINATE_SPOT_WIDTH, 200.0);
    }

    #[test]
    fn indeterminate_block_triangle_bounce() {
        // 500 宽 → 行程 350，一个周期内三角往返（200px/s → 周期 3500ms）
        assert_eq!(indeterminate_block_x(0.0, 500.0), 0.0);
        assert_eq!(indeterminate_block_x(0.25, 500.0), 175.0);
        assert_eq!(indeterminate_block_x(0.5, 500.0), 350.0);
        assert_eq!(indeterminate_block_x(0.75, 500.0), 175.0);
        assert_eq!(indeterminate_block_x(1.0, 500.0), 0.0);
        assert_eq!(indeterminate_block_cycle_ms(500.0), 3500.0);
        // 宽度不足 150 → 静止 0
        assert_eq!(indeterminate_block_x(0.5, 150.0), 0.0);
        assert_eq!(indeterminate_block_cycle_ms(150.0), 0.0);
    }

    #[test]
    fn indeterminate_spot_in_quad_sweep() {
        // x = -200 + (w+200)t²：t=0 左缘外 -200，t=1 恰达右缘
        assert_eq!(indeterminate_spot_x(0.0, 500.0), -200.0);
        assert_eq!(indeterminate_spot_x(0.5, 500.0), -25.0);
        assert_eq!(indeterminate_spot_x(1.0, 500.0), 500.0);
        assert_eq!(INDETERMINATE_SPOT_MS, 3000.0);
    }

    #[test]
    fn spinner_geometry_matches_dspinner() {
        // indicatorRadius = r/4×1.1；orbit = r - indicatorRadius（浮点比较）
        let approx = |(a, b, c): (f64, f64, f64), (x, y, z): (f64, f64, f64)| {
            (a - x).abs() < 1e-9 && (b - y).abs() < 1e-9 && (c - z).abs() < 1e-9
        };
        assert!(approx(spinner_geometry(16.0), (8.0, 2.2, 5.8)));
        assert!(approx(spinner_geometry(32.0), (16.0, 4.4, 11.6)));
        assert!(approx(spinner_geometry(48.0), (24.0, 6.6, 17.4)));
    }

    #[test]
    fn spinner_positions_truth() {
        // 3 组 × 9 档 = 27 圆；rotation 0 时首圆在正右方（0°）
        let pos = spinner_circle_positions(32.0, 0.0);
        assert_eq!(pos.len(), 27);
        let (x, y, d) = pos[0];
        assert!((x - (16.0 + 11.6)).abs() < 1e-9);
        assert!((y - 16.0).abs() < 1e-9);
        // 圆直径 = indicatorRadius×2 = 8.8（size 32）
        assert!((d - 8.8).abs() < 1e-9);
        // 组间角距 120°（360/3 组，dspinner.cpp indicatorDegreeDelta）
        let (x1, y1, _) = pos[9]; // i=1 j=0
        let deg = (y1 - 16.0).atan2(x1 - 16.0).to_degrees();
        assert!((deg - 120.0).abs() < 1e-6);
        // 拖尾沿 -10°/档 递推（j 增大逆时针回退）
        let (x2, y2, _) = pos[1]; // i=0 j=1 → -10°
        let deg2 = (y2 - 16.0).atan2(x2 - 16.0).to_degrees();
        assert!((deg2 + 10.0).abs() < 1e-6);
        // 整体旋转：rotation 90 → 首圆到正下方（y 向下屏幕系，顺时针）
        let (xr, yr, _) = spinner_circle_positions(32.0, 90.0)[0];
        assert!((xr - 16.0).abs() < 1e-9);
        assert!((yr - (16.0 + 11.6)).abs() < 1e-9);
    }

    #[test]
    fn spinner_sizes_and_cycle() {
        // 三尺寸 16/32/48；周期 360/14×30 ≈ 771.43ms
        assert_eq!(SpinnerSize::Small.px(), 16.0);
        assert_eq!(SpinnerSize::Medium.px(), 32.0);
        assert_eq!(SpinnerSize::Large.px(), 48.0);
        assert_eq!(SpinnerSize::default(), SpinnerSize::Medium);
        assert!((spinner_cycle_ms() - 771.43).abs() < 0.01);
        // 拖尾档位与 C++ 整数表一致
        let expected = [100, 30, 15, 10, 5, 4, 3, 2, 1];
        for (got, exp) in SPINNER_TRAIL_OPACITIES.iter().zip(expected.iter()) {
            assert!((*got * 100.0 - *exp as f32).abs() < 1e-4);
        }
    }

    #[test]
    fn progress_bar_builder_semantics() {
        // 阈值同值覆盖（addThreshold 语义）；值域/比例
        let green = DtkColor::from_hex("#00B44A").unwrap();
        let red = DtkColor::from_hex("#F04844").unwrap();
        let bar = ProgressBar::new("p")
            .value(45.0)
            .range(0.0, 200.0)
            .add_threshold(30.0, green)
            .add_threshold(30.0, red);
        assert_eq!(bar.thresholds, vec![(30.0, red)]);
        assert_eq!(bar.position(), 0.225);
        // 类型别名即 DColoredProgressBar
        let _: ColoredProgressBar = bar;
    }
}
