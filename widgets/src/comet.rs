//! 慧光进度条（CometProgress）——彗尾流光式自绘进度控件。
//!
//! 非 DTK 原生控件：视觉方案从 Romus 播放区设计稿的「彗尾流光」提取，做成可
//! 复用组件。未播放段是等距光点，已播放段是一条深色→强调色→浅色的细光带，
//! 播放头带多层辉光与圆环，左侧拖出随时间衰减、带重力的粒子尾迹。
//!
//! 交互与状态：
//! - [`CometProgressState`] 保存 value（0..1）、播放/拖拽标记与动画相位；
//!   [`start_comet_progress`] 以 16ms 定时器推进相位，[`stop_comet_progress`]
//!   冻结在当前帧。
//! - 点击/拖拽会先更新 state.value（即时预览），再回调 [`CometProgress::on_seek`]；
//!   调用方可直接用它 seek，也可忽略预览、等真实播放位置回写。
//! - 所有几何都有纯函数（[`comet_playhead_x`]、[`comet_ratio_at`]、
//!   [`comet_particle`]），便于在无窗口环境测试。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, ElementId, Entity, Hsla, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, RenderOnce, Window, canvas,
    div, point, px, quad, size,
};

use theme::ActiveDtkTheme;

use crate::a11y::{self, A11yExt as _};

/// 动画定时器间隔：60fps。
pub const COMET_TIMER_MS: u64 = 16;

/// 默认控件高度。
pub const COMET_DEFAULT_HEIGHT: f32 = 32.0;

/// 默认控件宽度。
pub const COMET_DEFAULT_WIDTH: f32 = 480.0;

/// 轨道左右留白占高度的比例（32px 高 → 4px）。
pub const COMET_TRACK_INSET_RATIO: f32 = 0.125;

/// 正常播放时每秒发射的粒子数。
pub const COMET_PARTICLES_PER_SECOND: f32 = 90.0;

/// 拖拽时每秒发射的粒子数。
pub const COMET_DRAG_PARTICLES_PER_SECOND: f32 = 240.0;

/// 同时存在的粒子上限（与设计稿一致）。
pub const COMET_MAX_PARTICLES: usize = 170;

/// 未播放光点的间距（32px 高时）。
pub const COMET_DOT_GAP: f32 = 7.0;

/// 轨道左右内缩量。
pub fn comet_track_inset(height: f32) -> f32 {
    (height * COMET_TRACK_INSET_RATIO).clamp(2.0, 8.0)
}

/// 播放头 x（控件局部坐标，像素）。
pub fn comet_playhead_x(width: f32, height: f32, value: f32) -> f32 {
    let inset = comet_track_inset(height);
    inset + (width - inset * 2.0).max(0.0) * value.clamp(0.0, 1.0)
}

/// 鼠标 x → value（0..1）；超出轨道时夹到两端。
pub fn comet_ratio_at(x: f32, width: f32, height: f32) -> f32 {
    let inset = comet_track_inset(height);
    let span = (width - inset * 2.0).max(1.0);
    ((x - inset) / span).clamp(0.0, 1.0)
}

/// 当前应绘制的粒子数：按发射率与平均寿命折算，并受上限约束。
pub fn comet_particle_count(dragging: bool) -> usize {
    let rate = if dragging {
        COMET_DRAG_PARTICLES_PER_SECOND
    } else {
        COMET_PARTICLES_PER_SECOND
    };
    ((rate * 1.2) as usize).min(COMET_MAX_PARTICLES)
}

/// 一个粒子的当前帧。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CometParticle {
    /// 控件局部 x。
    pub x: f32,
    /// 控件局部 y。
    pub y: f32,
    /// 核心半径。
    pub radius: f32,
    /// 不透明度（已含生命周期衰减）。
    pub alpha: f32,
    /// 是否为更亮的高温粒子。
    pub hot: bool,
}

/// 稳定的伪随机数（0..1）：同一 index 每帧一致，避免粒子闪烁。
fn hash01(n: u32) -> f32 {
    let mut n = n;
    n ^= n >> 16;
    n = n.wrapping_add(n << 3);
    n ^= n >> 4;
    n = n.wrapping_mul(0x27d4_eb2d);
    n ^= n >> 15;
    (n & 0x00ff_ffff) as f32 / 16_777_215.0
}

/// 第 `index` 个粒子在 `elapsed` 秒时的位置/大小/透明度。
///
/// 每个粒子有独立的寿命（0.55..1.5s）、水平速度（−10..−60px/s）、垂直速度
/// （±15px/s）与重力；生命周期按 index 均匀错开，形成连续尾迹。粒子只会在
/// 播放头左侧出现。
pub fn comet_particle(
    index: usize,
    count: usize,
    elapsed: f32,
    playhead_x: f32,
    center_y: f32,
) -> CometParticle {
    let count = count.max(1);
    let i = index as u32;
    let life = 0.55 + 0.95 * hash01(i.wrapping_mul(4).wrapping_add(1));
    let phase = elapsed.max(0.0) / life + index as f32 / count as f32;
    let age = (phase.fract() * life).clamp(0.0, life);
    let life_left = 1.0 - age / life;

    let vx = -(10.0 + 50.0 * hash01(i.wrapping_mul(4).wrapping_add(2)));
    let vy = (hash01(i.wrapping_mul(4).wrapping_add(3)) - 0.5) * 30.0;
    let initial_y = (hash01(i.wrapping_mul(4).wrapping_add(4)) - 0.5) * 4.0;

    CometParticle {
        x: playhead_x + vx * age,
        y: center_y + initial_y + vy * age + 3.0 * age * age,
        radius: (0.8 + 1.8 * hash01(i.wrapping_mul(4).wrapping_add(5))) * (0.6 + 0.4 * life_left),
        alpha: life_left.powf(1.6) * (0.55 + 0.45 * hash01(i.wrapping_mul(4).wrapping_add(6))),
        hot: hash01(i.wrapping_mul(4).wrapping_add(7)) > 0.66,
    }
}

/// 慧光进度状态。
pub struct CometProgressState {
    value: f32,
    playing: bool,
    dragging: bool,
    elapsed_ms: f64,
    epoch: u64,
}

impl CometProgressState {
    /// value 0、未播放。
    pub fn new() -> Self {
        Self {
            value: 0.0,
            playing: false,
            dragging: false,
            elapsed_ms: 0.0,
            epoch: 0,
        }
    }

    /// 设置初始 value（0..1，越界夹取；NaN 归零）。
    pub fn with_value(mut self, value: f32) -> Self {
        self.value = sanitize_value(value);
        self
    }

    /// 固定动画相位（毫秒），用于静态陈列/可复现截图；不会自行推进。
    pub fn with_elapsed_ms(mut self, ms: f64) -> Self {
        self.elapsed_ms = ms.max(0.0);
        self
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub fn elapsed_ms(&self) -> f64 {
        self.elapsed_ms
    }

    /// 更新 value（0..1，越界夹取；NaN 归零）；不自动刷新，由调用方 `cx.notify()`。
    pub fn set_value(&mut self, value: f32) {
        self.value = sanitize_value(value);
    }

    /// 拖拽标记：拖拽时粒子发射率提高到 240/s。
    pub fn set_dragging(&mut self, dragging: bool) {
        self.dragging = dragging;
    }
}

impl Default for CometProgressState {
    fn default() -> Self {
        Self::new()
    }
}

fn sanitize_value(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn end_drag(state: &Entity<CometProgressState>, cx: &mut App) {
    state.update(cx, |s, cx| {
        if s.is_dragging() {
            s.set_dragging(false);
            cx.notify();
        }
    });
}

/// 启动动画：每 16ms 推进相位并刷新。
pub fn start_comet_progress(state: &Entity<CometProgressState>, cx: &mut App) {
    // 每次启动都换 epoch：若旧循环还在，它会在下一拍发现 epoch 不匹配后退出，
    // 避免重复启动导致相位推进速度翻倍。
    let epoch = state.update(cx, |s, cx| {
        s.playing = true;
        s.epoch = s.epoch.wrapping_add(1);
        cx.notify();
        s.epoch
    });
    let state = state.clone();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(COMET_TIMER_MS))
                .await;
            let keep = state.update(cx, |s, cx| {
                if !s.playing || s.epoch != epoch {
                    return false;
                }
                s.elapsed_ms += COMET_TIMER_MS as f64;
                cx.notify();
                true
            });
            if !keep {
                break;
            }
        }
    })
    .detach();
}

/// 停止动画：冻结当前相位。
pub fn stop_comet_progress(state: &Entity<CometProgressState>, cx: &mut App) {
    state.update(cx, |s, cx| {
        s.playing = false;
        s.epoch = s.epoch.wrapping_add(1);
        cx.notify();
    });
}

/// 慧光进度条。
///
/// `value` 由 [`CometProgressState`] 提供；点击/拖拽会更新它并回调 `on_seek`。
/// 本组件不持有订阅：调用方需 `cx.observe(&state, …)`（或在上层重绘时）让
/// 每帧的状态变化反映到界面。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct CometProgress {
    id: ElementId,
    state: Entity<CometProgressState>,
    width: f32,
    height: f32,
    accent: Option<Hsla>,
    on_seek: Option<CometSeekCallback>,
}

type CometSeekCallback = Rc<dyn Fn(f32, &mut Window, &mut App)>;

impl CometProgress {
    pub fn new(id: impl Into<ElementId>, state: Entity<CometProgressState>) -> Self {
        Self {
            id: id.into(),
            state,
            width: COMET_DEFAULT_WIDTH,
            height: COMET_DEFAULT_HEIGHT,
            accent: None,
            on_seek: None,
        }
    }

    /// 控件尺寸；高度同时决定轨道留白与线宽。
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(1.0);
        self.height = height.max(1.0);
        self
    }

    /// 覆盖默认强调色（默认取 `Palette::highlight`）。
    pub fn accent(mut self, color: Hsla) -> Self {
        self.accent = Some(color);
        self
    }

    /// 点击/拖拽回调；参数为 0..1 的目标位置。
    pub fn on_seek(mut self, on_seek: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_seek = Some(Rc::new(on_seek));
        self
    }
}

impl RenderOnce for CometProgress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette();
        let (value, playing, dragging, elapsed) = {
            let s = self.state.read(cx);
            (
                s.value(),
                s.is_playing(),
                s.is_dragging(),
                s.elapsed_ms() as f32 / 1000.0,
            )
        };
        let accent = self.accent.unwrap_or_else(|| p.highlight().to_hsla());
        let dot = Hsla {
            a: 0.34,
            ..p.text_tips().to_hsla()
        };
        let id = self.id.clone();
        let a11y_id = a11y::id("comet-progress", &id.to_string());
        let width = self.width;
        let height = self.height;
        let bounds_cell = Rc::new(Cell::new(Bounds::default()));

        let state_down = self.state.clone();
        let state_move = self.state.clone();
        let state_up = self.state.clone();
        let state_up_out = self.state.clone();
        let seek_down = self.on_seek.clone();
        let seek_move = self.on_seek.clone();
        let bounds_down = bounds_cell.clone();
        let bounds_move = bounds_cell.clone();
        let finish = move |_event: &MouseUpEvent, _window: &mut Window, cx: &mut App| {
            end_drag(&state_up, cx);
        };
        let finish_out = move |_event: &MouseUpEvent, _window: &mut Window, cx: &mut App| {
            end_drag(&state_up_out, cx);
        };

        let on_down = move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
            let b = bounds_down.get();
            let x = f32::from(event.position.x) - f32::from(b.origin.x);
            let value = comet_ratio_at(x, f32::from(b.size.width), f32::from(b.size.height));
            state_down.update(cx, |s, cx| {
                s.set_value(value);
                s.set_dragging(true);
                cx.notify();
            });
            if let Some(cb) = seek_down.as_ref() {
                cb(value, window, cx);
            }
        };
        let on_move = move |event: &MouseMoveEvent, window: &mut Window, cx: &mut App| {
            if !state_move.read(cx).is_dragging() {
                return;
            }
            let b = bounds_move.get();
            let x = f32::from(event.position.x) - f32::from(b.origin.x);
            let value = comet_ratio_at(x, f32::from(b.size.width), f32::from(b.size.height));
            let changed = state_move.update(cx, |s, cx| {
                let changed = (s.value() - value).abs() > f32::EPSILON;
                if changed {
                    s.set_value(value);
                    cx.notify();
                }
                changed
            });
            if changed && let Some(cb) = seek_move.as_ref() {
                cb(value, window, cx);
            }
        };
        div()
            .id(id)
            .a11y_role(a11y::Role::ProgressIndicator)
            .a11y_id(a11y_id)
            .a11y_label(a11y::label(a11y::KEY_PROGRESS))
            .aria_numeric_value((value * 100.0) as f64)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(100.0)
            .relative()
            .w(px(width))
            .h(px(height))
            .flex_shrink_0()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, on_down)
            .on_mouse_move(on_move)
            .on_mouse_up(MouseButton::Left, finish)
            .on_mouse_up_out(MouseButton::Left, finish_out)
            .child(
                canvas(
                    move |bounds, _, _| bounds_cell.set(bounds),
                    move |bounds, _, window, _| {
                        paint_comet(
                            window, bounds, value, elapsed, playing, dragging, accent, dot,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}

// ---------------------------------------------------------------------------
// 绘制
// ---------------------------------------------------------------------------

fn with_alpha(color: Hsla, alpha: f32) -> Hsla {
    Hsla {
        a: alpha.clamp(0.0, 1.0),
        ..color
    }
}

fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    Hsla {
        h: a.h,
        s: a.s + (b.s - a.s) * t,
        l: a.l + (b.l - a.l) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn fill_rect(window: &mut Window, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Hsla) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.001 {
        return;
    }
    window.paint_quad(quad(
        Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
        Corners::all(px(radius.max(0.0))),
        color,
        Edges::all(px(0.0)),
        Hsla::default(),
        BorderStyle::default(),
    ));
}

fn fill_circle(window: &mut Window, cx: f32, cy: f32, radius: f32, color: Hsla) {
    fill_rect(
        window,
        cx - radius,
        cy - radius,
        radius * 2.0,
        radius * 2.0,
        radius,
        color,
    );
}

fn stroke_circle(window: &mut Window, cx: f32, cy: f32, radius: f32, width: f32, color: Hsla) {
    if radius <= 0.0 || color.a <= 0.001 {
        return;
    }
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(point(px(cx + radius), px(cy)));
    path.arc_to(
        point(px(radius), px(radius)),
        px(0.),
        false,
        true,
        point(px(cx - radius), px(cy)),
    );
    path.arc_to(
        point(px(radius), px(radius)),
        px(0.),
        false,
        true,
        point(px(cx + radius), px(cy)),
    );
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_comet(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    value: f32,
    elapsed: f32,
    playing: bool,
    dragging: bool,
    accent: Hsla,
    dot: Hsla,
) {
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let scale = (height / COMET_DEFAULT_HEIGHT).clamp(0.6, 2.0);
    let inset = comet_track_inset(height);
    let track_left = ox + inset;
    let track_right = ox + width - inset;
    let cy = oy + height / 2.0;
    let head_x = track_left + (track_right - track_left).max(0.0) * value.clamp(0.0, 1.0);

    let deep = Hsla {
        l: (accent.l * 0.72).max(0.08),
        ..accent
    };
    let light = Hsla {
        l: accent.l + (1.0 - accent.l) * 0.38,
        ..accent
    };
    let dot_radius = 1.1 * scale;

    // 未播放段：等距光点。
    let mut dx = head_x + COMET_DOT_GAP * scale;
    while dx < track_right {
        fill_circle(window, dx, cy, dot_radius, dot);
        dx += COMET_DOT_GAP * scale;
    }

    // 已播放段：深→亮→浅的分段光带（无线性渐变 API，用 48 段实色拼接）。
    if head_x > track_left {
        let span = head_x - track_left;
        let segments = 48;
        let seg_w = span / segments as f32;
        for i in 0..segments {
            let t0 = i as f32 / segments as f32;
            let color = if t0 < 0.58 {
                mix(deep, accent, t0 / 0.58)
            } else {
                mix(accent, light, (t0 - 0.58) / 0.42)
            };
            let x = track_left + span * t0;
            fill_rect(
                window,
                x,
                cy - scale,
                seg_w + 0.5,
                2.0 * scale,
                scale,
                color,
            );
        }
        fill_circle(window, track_left, cy, 1.2 * scale, deep);
        fill_circle(window, head_x, cy, 1.2 * scale, light);
    }

    // 播放头下方的 76px 渐隐辉光：外宽内窄两层，模拟径向衰减。
    let glow_w = 76.0 * scale;
    let bands = 38;
    for i in 0..bands {
        let t = i as f32 / bands as f32;
        let x = head_x - (i as f32 + 0.5) * (glow_w / bands as f32);
        if x < track_left {
            continue;
        }
        let strength = (1.0 - t).powi(2);
        let band_w = (glow_w / bands as f32) + 0.6;
        fill_rect(
            window,
            x,
            cy - 6.0 * scale,
            band_w,
            12.0 * scale,
            6.0 * scale,
            with_alpha(accent, 0.035 * strength),
        );
        fill_rect(
            window,
            x,
            cy - 2.5 * scale,
            band_w,
            5.0 * scale,
            2.5 * scale,
            with_alpha(accent, 0.11 * strength),
        );
    }

    // 粒子尾迹：播放、拖拽或已冻结的相位（暂停/截图）都保留当前帧。
    if playing || dragging || elapsed > 0.0 {
        let count = comet_particle_count(dragging);
        for i in 0..count {
            let p = comet_particle(i, count, elapsed, head_x, cy);
            if p.x < track_left || p.alpha <= 0.01 {
                continue;
            }
            let color = if p.hot {
                mix(accent, light, 0.65)
            } else {
                accent
            };
            fill_circle(
                window,
                p.x,
                p.y,
                p.radius * 2.6,
                with_alpha(color, p.alpha * 0.14),
            );
            fill_circle(window, p.x, p.y, p.radius, with_alpha(color, p.alpha * 0.9));
        }
    }

    // 播放头：多层径向辉光 + 圆环 + 白色内核。
    for i in 0..6 {
        let radius = (22.0 - i as f32 * 3.0) * scale;
        let alpha = 0.035 + i as f32 * 0.045;
        fill_circle(window, head_x, cy, radius, with_alpha(accent, alpha));
    }
    stroke_circle(
        window,
        head_x,
        cy,
        6.2 * scale,
        1.2 * scale,
        with_alpha(light, 0.85),
    );
    fill_circle(window, head_x, cy, 3.6 * scale, gpui_kit::white());
    fill_circle(
        window,
        head_x - 0.8 * scale,
        cy - 0.8 * scale,
        1.6 * scale,
        gpui_kit::white(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comet_geometry_clamps_ratio() {
        assert_eq!(comet_track_inset(32.0), 4.0);
        assert_eq!(comet_playhead_x(400.0, 32.0, 0.0), 4.0);
        assert_eq!(comet_playhead_x(400.0, 32.0, 1.0), 396.0);
        assert_eq!(comet_playhead_x(400.0, 32.0, 0.5), 200.0);
        assert_eq!(comet_playhead_x(400.0, 32.0, 2.0), 396.0);

        assert_eq!(comet_ratio_at(4.0, 400.0, 32.0), 0.0);
        assert_eq!(comet_ratio_at(396.0, 400.0, 32.0), 1.0);
        assert!((comet_ratio_at(200.0, 400.0, 32.0) - 0.5).abs() < 1e-6);
        assert_eq!(comet_ratio_at(-50.0, 400.0, 32.0), 0.0);
        assert_eq!(comet_ratio_at(9999.0, 400.0, 32.0), 1.0);
        // 极窄控件不会除零。
        assert!(comet_ratio_at(5.0, 4.0, 32.0).is_finite());
    }

    #[test]
    fn comet_particle_count_respects_rate_and_cap() {
        assert_eq!(comet_particle_count(false), 108);
        assert_eq!(comet_particle_count(true), COMET_MAX_PARTICLES);
    }

    #[test]
    fn comet_particles_stay_left_of_playhead_and_fade() {
        let count = 64;
        let playhead = 300.0;
        let center = 16.0;
        for i in 0..count {
            for step in 0..20 {
                let t = step as f32 * 0.1;
                let p = comet_particle(i, count, t, playhead, center);
                assert!(p.x <= playhead + 1e-3, "particle {i} at {t}s x={}", p.x);
                assert!(p.alpha >= 0.0 && p.alpha <= 1.0);
                assert!(p.radius > 0.0);
                assert!(p.y.is_finite());
            }
        }
    }

    #[test]
    fn comet_particles_spread_over_lifetime() {
        // 同一时刻，不同 index 应覆盖多个生命周期阶段而不是同相闪烁。
        let count = 108;
        let xs: Vec<f32> = (0..count)
            .map(|i| comet_particle(i, count, 0.0, 300.0, 16.0).x)
            .collect();
        let min = xs.iter().copied().fold(f32::MAX, f32::min);
        let max = xs.iter().copied().fold(f32::MIN, f32::max);
        assert!(max - min > 20.0, "spread too small: {min}..{max}");
    }

    #[test]
    fn comet_state_clamps_value_and_tracks_flags() {
        let mut s = CometProgressState::new()
            .with_value(0.4)
            .with_elapsed_ms(1200.0);
        assert!((s.value() - 0.4).abs() < 1e-6);
        assert_eq!(s.elapsed_ms(), 1200.0);
        assert!(!s.is_playing());
        assert!(!s.is_dragging());

        s.set_value(2.0);
        assert_eq!(s.value(), 1.0);
        s.set_value(-1.0);
        assert_eq!(s.value(), 0.0);
        s.set_dragging(true);
        assert!(s.is_dragging());

        let s = CometProgressState::new().with_value(f32::NAN);
        assert_eq!(s.value(), 0.0);
    }
}
