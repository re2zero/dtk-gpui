//! DTK 浮动控件族（T21）——DFloatingWidget / DFloatingMessage /
//! DMessageManager 的 GPUI 版本。
//!
//! 真值来源：`dfloatingwidget.cpp` / `dfloatingmessage.cpp` /
//! `dmessagemanager.cpp` / `dstyle.cpp`（PE_FloatingWidget / CT_FloatingWidget /
//! SE_FloatingWidget）+ 本机 DTK 6.7 oracle（`QWidget::grab()` 逐像素采样，
//! light/dark；`DISPLAY=:0` 与 offscreen 两套默认字体）。
//!
//! - **DFloatingWidget**（PE_FloatingWidget）：body 圆角 PM_FloatingWidgetRadius
//!   = PM_TopLevelWindowRadius = 18，底色 QPalette::Window（light `#f8f8f8` /
//!   dark `#252525`），阴影 blur PM_FloatingWidgetShadowRadius（4/8）、
//!   Y 偏移（2/4）、rgba(0,0,0,.25)，阴影边距 = (radius+max(0,offset))/2（3/6）。
//!   sizeHint（CT_FloatingWidget）= 内容 + 2×margins，宽再取
//!   `max(2r, content+radius)`。发行版构建 `ENABLE_ANIMATIONS=0`（DConfig
//!   `enableDtkAnimations`）时 **不画 1px 描边**；动画开启时描边 light 黑 12% /
//!   dark 白 10%。
//! - **DFloatingMessage**：布局 8px 内边距、5px 间距（动画开启 10px）、图标
//!   DIconButton 30×30（`WA_TransparentForMouseEvents`）、QLabel 默认字体
//!   （本机 12pt→16px、行高 24、Text 70%）、ResidentType 追加
//!   DDialogCloseButton 32×32（`window-close_round` 图标：白/深灰圆 + 小 X）。
//!   消息 body 宽度 = 内容自然宽 + 18（CT_FloatingWidget 的 radius 余量，
//!   QBoxLayout 把它分给第一个可伸展项）+ 2×margins；高度 = 最大子项高
//!   + 2×8 + 2×margins（oracle：临时 201×58、常驻 519×64 @16px 字体）。
//! - **DMessageManager**：内容容器左右 margin 20、居中、底部对齐；布局
//!   BottomToTop —— **旧消息在下、新消息在上**（oracle：第一条 y=174 …
//!   第四条 y=0）。`TRANSIENT` 上限 3 条（仅 `sendMessage(icon,text)` 快捷
//!   接口），默认 4000ms 自毁；ResidentType 无定时器、有关闭钮。
//!   动画开启时内容底边 = 父底 − 50（MESSGAE_HEIGHT），400ms OutCubic 从
//!   父底中心 0×0 放大到目标矩形（源码用快照 QLabel 缩放；gpui 无 transform，
//!   用宽高 + opacity 近似，见 `MessageManager`）。
//!
//! 已知简化：消息文本按单行测量（DTK 的 MessageLabel 会按最大宽度换行）；
//! Resident 的自定义控件只支持按钮标签（DTK `setWidget` 可塞任意 QWidget，
//! 自由布局场景请直接用 [`FloatingWidget`]）。

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, BoxShadow, ClickEvent, ElementId, Entity, Hsla,
    IntoElement, RenderOnce, SharedString, Window, div, point, px, relative,
};

use icons::DtkIcon;
use theme::ActiveDtkTheme;
use theme::color::DtkColor;
use theme::palette::Palette;
use theme::state::SizeMode;

use crate::buttons::{PushButton, child_id};
use crate::tabbar::measure_text_width;

// ---------------------------------------------------------------------------
// DFloatingWidget 规格
// ---------------------------------------------------------------------------

/// PM_TopLevelWindowRadius（dstyle.cpp）：PM_FloatingWidgetRadius 的缺省值。
pub const FLOATING_WINDOW_RADIUS: f64 = 18.0;
/// 动画开启模式的 1px 描边：light 黑 12% / dark 白 10%（PE_FloatingWidget）。
pub const FLOATING_BORDER_ALPHA_LIGHT: u8 = (0.12 * 255.0) as u8; // 30
pub const FLOATING_BORDER_ALPHA_DARK: u8 = (0.10 * 255.0) as u8; // 25

/// PM_FloatingWidgetShadowRadius（紧凑 4 / 普通 8）。
pub fn floating_shadow_radius_for(mode: SizeMode) -> f64 {
    crate::sizemode::floating_widget_shadow_radius(mode)
}

/// PM_FloatingWidgetShadowVOffset（紧凑 2 / 普通 4）。
pub fn floating_shadow_offset_y_for(mode: SizeMode) -> f64 {
    crate::sizemode::floating_widget_shadow_offset_y(mode)
}

/// PM_FloatingWidgetShadowMargins = `(radius + max(hOffset, vOffset)) / 2`
/// （紧凑 3 / 普通 6）。
pub fn floating_shadow_margins_for(mode: SizeMode) -> f64 {
    crate::sizemode::floating_widget_shadow_margins(mode)
}

/// PM_FloatingWidgetRadius（缺省 TopLevelWindowRadius 18；本控件不做 dpi 模式
/// 区分，DTK 该 metric 与 SizeMode 无关）。
pub fn floating_frame_radius_for(_mode: SizeMode) -> f64 {
    FLOATING_WINDOW_RADIUS
}

/// CT_FloatingWidget：`(2m + max(2r, content_w + r), 2m + max(2r, content_h))`。
pub fn floating_size_for(
    content_width: f64,
    content_height: f64,
    radius: f64,
    margins: f64,
) -> (f64, f64) {
    let width = 2.0 * margins + (2.0 * radius).max(content_width + radius);
    let height = 2.0 * margins + (2.0 * radius).max(content_height);
    (width, height)
}

/// PE_FloatingWidget 阴影（DDrawUtils::drawShadow(0,0,0,.25, blur, offset)）。
pub fn floating_box_shadow(mode: SizeMode) -> BoxShadow {
    BoxShadow {
        color: DtkColor::rgba(0.0, 0.0, 0.0, 0.25).to_hsla(),
        offset: point(px(0.), px(floating_shadow_offset_y_for(mode) as f32)),
        blur_radius: px(floating_shadow_radius_for(mode) as f32),
        spread_radius: px(0.),
        inset: false,
    }
}

/// 动画模式的 1px 描边色（PE_FloatingWidget）。
pub fn floating_border_color(p: &Palette) -> Hsla {
    match p.color_type {
        theme::ColorType::Dark => {
            DtkColor::from_rgba8(255, 255, 255, FLOATING_BORDER_ALPHA_DARK).to_hsla()
        }
        _ => DtkColor::from_rgba8(0, 0, 0, FLOATING_BORDER_ALPHA_LIGHT).to_hsla(),
    }
}

// ---------------------------------------------------------------------------
// DFloatingMessage 规格
// ---------------------------------------------------------------------------

/// 图标按钮尺寸（DSizeModeHelper::element(20,20 / 30,30)，普通 30）。
pub const MESSAGE_ICON_SIZE: f64 = 30.0;
/// DDialogCloseButton 尺寸（DIconButton iconSize 32）。
pub const MESSAGE_CLOSE_SIZE: f64 = 32.0;
/// ResidentType 自定义控件的按钮高度（DPushButton 36）。
pub const MESSAGE_ACTION_HEIGHT: f64 = 36.0;

/// 图标按钮尺寸：紧凑 20 / 普通 30（dfloatingmessage.cpp:56）。
pub fn message_icon_size_for(mode: SizeMode) -> f64 {
    crate::sizemode::message_icon_size(mode)
}

/// DDialogCloseButton 图标尺寸：紧凑 20 / 普通 32（dfloatingmessage.cpp:80）。
pub fn message_close_size_for(mode: SizeMode) -> f64 {
    crate::sizemode::message_close_size(mode)
}

/// 动作按钮高（DPushButton = PM_ButtonMinimizedSize）：紧凑 24 / 普通 36。
pub fn message_action_height_for(mode: SizeMode) -> f64 {
    crate::sizemode::message_action_height(mode)
}
/// 布局边距（QHBoxLayout default contentsMargins = 8）。
pub const MESSAGE_PADDING: f64 = 8.0;
/// 布局间距（动画关闭时 QHBoxLayout default spacing = 5）。
pub const MESSAGE_SPACING: f64 = 5.0;
/// 动画开启时 icon 与 label 之间追加的 addSpacing(10)。
pub const MESSAGE_ANIMATED_SPACING: f64 = 10.0;
/// CT_FloatingWidget 追加给内容的 radius 余量（18，oracle 实测）。
pub const MESSAGE_EXTRA_TEXT_WIDTH: f64 = FLOATING_WINDOW_RADIUS;
/// 消息文本字号：QLabel 默认字体（本机 12pt = 16px，oracle fmH=24）。
pub const MESSAGE_FONT_SIZE: f64 = 16.0;
/// 行高 = QFontMetrics::height（16px Source Han Sans SC = 24）。
pub const MESSAGE_LINE_HEIGHT: f64 = 24.0;
/// QLabel 默认字体族（gallery 的全局字体，与 Qt 本机一致）。
pub const MESSAGE_FONT_FAMILY: &str = "Noto Sans CJK SC";
/// TransientType 缺省时长（QTimer interval 4000ms）。
pub const MESSAGE_TIMER_MS: i64 = 4000;
/// TransientType 同时显示上限（sendMessage_helper）。
pub const MESSAGE_MAX_TRANSIENT: usize = 3;
/// 内容容器左右边距（dmessagemanager.cpp MARGIN = 20）。
pub const MESSAGE_CONTENT_MARGIN: f64 = 20.0;
/// 动画模式内容底边距（MESSGAE_HEIGHT = 50）。
pub const MESSAGE_BOTTOM_GAP_ANIMATED: f64 = 50.0;
/// 滑入/滑出动画时长（ANIMATION_DURATION = 400）。
pub const MESSAGE_ANIMATION_MS: u64 = 400;

/// 消息布局间距：动画关闭 5，开启 10（QHBoxLayout spacing / addSpacing）。
pub fn message_spacing_for(animated: bool) -> f64 {
    if animated {
        MESSAGE_ANIMATED_SPACING
    } else {
        MESSAGE_SPACING
    }
}

/// 消息内容行高 = 最大子项（图标/文本行高/动作按钮/关闭钮）+ 2×8。
pub fn message_content_height_for(mode: SizeMode, has_action: bool, has_close: bool) -> f64 {
    let mut content = message_icon_size_for(mode).max(MESSAGE_LINE_HEIGHT);
    if has_action {
        content = content.max(message_action_height_for(mode));
    }
    if has_close {
        content = content.max(message_close_size_for(mode));
    }
    content + 2.0 * MESSAGE_PADDING
}

/// 消息控件高度（body + 2×shadow margins）。
pub fn message_height_for(mode: SizeMode, has_action: bool, has_close: bool) -> f64 {
    message_content_height_for(mode, has_action, has_close)
        + 2.0 * floating_shadow_margins_for(mode)
}

/// 消息控件宽度：icon + text + 18（radius 余量）+ 动作/关闭 + 间距
/// + 2×8 padding + 2×shadow margins。
pub fn message_width_for(
    mode: SizeMode,
    text_width: f64,
    action_width: Option<f64>,
    has_close: bool,
    spacing: f64,
) -> f64 {
    let mut width = message_icon_size_for(mode) + text_width + MESSAGE_EXTRA_TEXT_WIDTH;
    if let Some(action_width) = action_width {
        width += spacing + action_width;
    }
    if has_close {
        width += spacing + message_close_size_for(mode);
    }
    width + spacing + 2.0 * MESSAGE_PADDING + 2.0 * floating_shadow_margins_for(mode)
}

/// 自定义动作按钮宽度（DPushButton 文本 + 2×PM_ButtonMini 左右 padding 10）。
pub fn message_action_width_for(text_width: f64) -> f64 {
    text_width + 2.0 * 10.0
}

/// 内容容器宽 = 最宽消息 + 2×MARGIN。
pub fn manager_content_width_for(max_message_width: f64) -> f64 {
    max_message_width + 2.0 * MESSAGE_CONTENT_MARGIN
}

/// 动画模式内容底边 = 父底 − 50；非动画模式贴底。
pub fn manager_bottom_offset_for(animated: bool) -> f64 {
    if animated {
        MESSAGE_BOTTOM_GAP_ANIMATED
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// 状态与 API
// ---------------------------------------------------------------------------

/// DFloatingMessage::MessageType。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageType {
    /// 临时消息：默认 4s 后自动消失。
    #[default]
    Transient,
    /// 常驻消息：带关闭钮，不会自动消失。
    Resident,
}

/// 一条消息的规格（DFloatingMessage 的 icon/message/widget/duration）。
#[derive(Clone, Debug)]
pub struct MessageSpec {
    pub message_type: MessageType,
    pub icon: Option<SharedString>,
    pub message: SharedString,
    /// ResidentType 的自定义控件（本项目用动作按钮标签近似）。
    pub action: Option<SharedString>,
    /// TransientType 显示时长；< 0 表示不自动关闭。
    pub duration_ms: i64,
}

impl MessageSpec {
    /// TransientType（缺省 4000ms）。
    pub fn transient(message: impl Into<SharedString>) -> Self {
        Self {
            message_type: MessageType::Transient,
            icon: None,
            message: message.into(),
            action: None,
            duration_ms: MESSAGE_TIMER_MS,
        }
    }

    /// ResidentType（无定时器）。
    pub fn resident(message: impl Into<SharedString>) -> Self {
        Self {
            message_type: MessageType::Resident,
            icon: None,
            message: message.into(),
            action: None,
            duration_ms: -1,
        }
    }

    /// `DFloatingMessage::setIcon`（主题图标名）。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// `DFloatingMessage::setWidget`（动作按钮标签）。
    pub fn action(mut self, label: impl Into<SharedString>) -> Self {
        self.action = Some(label.into());
        self
    }

    /// `DFloatingMessage::setDuration`。
    pub fn duration(mut self, msec: i64) -> Self {
        self.duration_ms = msec;
        self
    }
}

/// 消息条目（内部使用；`leaving` 驱动滑出动画）。
#[derive(Clone, Debug)]
pub struct MessageEntry {
    pub id: u64,
    pub spec: MessageSpec,
    pub leaving: bool,
}

/// DMessageManager 的消息栈状态（调用方持有 `Entity<MessageManagerState>`）。
#[derive(Clone, Debug)]
pub struct MessageManagerState {
    entries: Vec<MessageEntry>,
    next_id: u64,
    animated: bool,
    content_margin: f64,
}

impl Default for MessageManagerState {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 0,
            animated: false,
            content_margin: MESSAGE_CONTENT_MARGIN,
        }
    }
}

impl MessageManagerState {
    pub fn new() -> Self {
        Self::default()
    }

    /// 是否启用滑入/滑出动画（DTK 由 `enableDtkAnimations` 环境决定；本机
    /// 发行版缺省关闭，故缺省 false）。
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    pub fn set_animated(&mut self, animated: bool) {
        self.animated = animated;
    }

    pub fn is_animated(&self) -> bool {
        self.animated
    }

    /// `DMessageManager::setContentMargens`（左右边距）。
    pub fn with_content_margin(mut self, margin: f64) -> Self {
        self.content_margin = margin;
        self
    }

    pub fn content_margin(&self) -> f64 {
        self.content_margin
    }

    /// 消息栈（旧 → 新）。
    pub fn entries(&self) -> &[MessageEntry] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn transient_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| e.spec.message_type == MessageType::Transient)
            .count()
    }

    pub fn contains(&self, id: u64) -> bool {
        self.entries.iter().any(|e| e.id == id)
    }

    /// 关闭一条消息；返回是否需要播放滑出动画（此时调用方 400ms 后移除）。
    fn begin_close(&mut self, id: u64) -> bool {
        let animated = self.animated;
        if animated {
            if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
                entry.leaving = true;
                true
            } else {
                false
            }
        } else {
            self.entries.retain(|e| e.id != id);
            false
        }
    }

    fn push(&mut self, spec: MessageSpec) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.entries.push(MessageEntry {
            id,
            spec,
            leaving: false,
        });
        id
    }
}

/// TransientType 上限判定（sendMessage_helper：已有 3 条临时消息则忽略）。
pub fn message_cap_allows(transient_count: usize, message_type: MessageType) -> bool {
    message_type != MessageType::Transient || transient_count < MESSAGE_MAX_TRANSIENT
}

/// `DMessageManager::sendMessage(par, floMsg)`：入栈并（临时消息）启动定时器。
///
/// 返回消息 id；调用方可用 [`close_message`] / [`remove_message`] 手动关闭。
pub fn send_message(state: &Entity<MessageManagerState>, spec: MessageSpec, cx: &mut App) -> u64 {
    let duration = spec.duration_ms;
    let transient = spec.message_type == MessageType::Transient;
    let id = state.update(cx, |state, cx| {
        let id = state.push(spec);
        cx.notify();
        id
    });
    if transient && duration >= 0 {
        schedule_auto_close(state, id, duration, cx);
    }
    id
}

/// `sendMessage(par, icon, message)` 快捷接口：TransientType + 3 条上限。
pub fn send_message_with_cap(
    state: &Entity<MessageManagerState>,
    spec: MessageSpec,
    cx: &mut App,
) -> Option<u64> {
    let count = state.read(cx).transient_count();
    if !message_cap_allows(count, spec.message_type) {
        return None;
    }
    Some(send_message(state, spec, cx))
}

fn schedule_auto_close(
    state: &Entity<MessageManagerState>,
    id: u64,
    duration_ms: i64,
    cx: &mut App,
) {
    let state = state.clone();
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(duration_ms as u64))
            .await;
        let animated = state.update(cx, |state, cx| {
            let animated = state.begin_close(id);
            cx.notify();
            animated
        });
        if animated {
            cx.background_executor()
                .timer(Duration::from_millis(MESSAGE_ANIMATION_MS))
                .await;
            let _ = state.update(cx, |state, cx| {
                state.entries.retain(|e| e.id != id);
                cx.notify();
            });
        }
    })
    .detach();
}

/// `DFloatingMessage::close()`：关闭消息；动画开启时先滑出再移除。
pub fn close_message(state: &Entity<MessageManagerState>, id: u64, cx: &mut App) {
    let animated = state.update(cx, |state, cx| {
        let animated = state.begin_close(id);
        cx.notify();
        animated
    });
    if !animated {
        return;
    }
    let state = state.clone();
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(MESSAGE_ANIMATION_MS))
            .await;
        let _ = state.update(cx, |state, cx| {
            state.entries.retain(|e| e.id != id);
            cx.notify();
        });
    })
    .detach();
}

/// 立即移除（不播动画）。
pub fn remove_message(state: &Entity<MessageManagerState>, id: u64, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.entries.retain(|e| e.id != id);
        cx.notify();
    });
}

/// 清空消息栈（演示/收尾用）。
pub fn clear_messages(state: &Entity<MessageManagerState>, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.entries.clear();
        cx.notify();
    });
}

// ---------------------------------------------------------------------------
// DFloatingWidget / DFloatingMessage 元素
// ---------------------------------------------------------------------------

/// `DFloatingWidget`：Window 底 + 18px 圆角 + 6px 阴影边距的浮层容器。
///
/// 外层 padding 6 + `overflow_hidden` 模拟 Qt 控件矩形对阴影的裁切；
/// 动画模式可加 1px 描边（PE_FloatingWidget 动画分支）。
#[derive(gpui_kit::IntoElement)]
pub struct FloatingWidget {
    id: ElementId,
    radius: f64,
    width: Option<f64>,
    height: Option<f64>,
    body_padding: f64,
    border: Option<Hsla>,
    child: Option<AnyElement>,
}

impl FloatingWidget {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            radius: FLOATING_WINDOW_RADIUS,
            width: None,
            height: None,
            body_padding: 0.0,
            border: None,
            child: None,
        }
    }

    /// `DFloatingWidget::setFramRadius`。
    pub fn radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    /// 控件总尺寸（含 2×shadow margins）。
    pub fn size(mut self, width: f64, height: f64) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    pub fn body_padding(mut self, padding: f64) -> Self {
        self.body_padding = padding;
        self
    }

    /// 1px 描边（动画开启的 DFloatingMessage 才有）。
    pub fn border(mut self, color: Hsla) -> Self {
        self.border = Some(color);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

impl RenderOnce for FloatingWidget {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let margins = floating_shadow_margins_for(mode);
        let body_width = self.width.map(|w| (w - 2.0 * margins).max(0.0));
        let body_height = self.height.map(|h| (h - 2.0 * margins).max(0.0));

        let mut body = div()
            .w_full()
            .h_full()
            .rounded(px(self.radius as f32))
            .bg(p.window().to_hsla())
            .shadow(vec![floating_box_shadow(mode)])
            .p(px(self.body_padding as f32));
        if let Some(color) = self.border {
            body = body.border_1().border_color(color);
        }
        if let Some(width) = body_width {
            body = body.w(px(width as f32));
        }
        if let Some(height) = body_height {
            body = body.h(px(height as f32));
        }
        if let Some(child) = self.child {
            body = body.child(child);
        }

        div()
            .id(self.id)
            .p(px(margins as f32))
            .overflow_hidden()
            .when_some(self.width, |d, width| d.w(px(width as f32)))
            .when_some(self.height, |d, height| d.h(px(height as f32)))
            .child(body)
    }
}

/// `DDialogCloseButton`：32×32 的圆形关闭钮（`window-close_round` 图标）。
#[derive(gpui_kit::IntoElement)]
struct MessageCloseButton {
    id: ElementId,
    state: Entity<MessageManagerState>,
    message_id: u64,
}

impl RenderOnce for MessageCloseButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let close_size = message_close_size_for(cx.dtk_theme().size_mode());
        // window-close_round_30px.svg：30px 画布内 circle r=11.5（translate 4）、
        // X 路径约 7px；按 32px 图标尺寸等比（圆 24、X 7.2），紧凑 20/32 同比缩。
        let ratio = close_size / MESSAGE_CLOSE_SIZE;
        let (fill, border, glyph, shadow) = if dark {
            (
                DtkColor::from_rgba8(0x6E, 0x6E, 0x6E, 255),
                DtkColor::from_rgba8(255, 255, 255, 8),
                DtkColor::from_rgba8(0xC0, 0xC6, 0xD4, 255),
                DtkColor::rgba(0.0, 0.0, 0.0, 0.05),
            )
        } else {
            (
                DtkColor::from_rgba8(255, 255, 255, 255),
                DtkColor::from_rgba8(0, 0, 0, 13),
                DtkColor::from_rgba8(0x53, 0x60, 0x76, 255),
                DtkColor::rgba(0.0, 0.0, 0.0, 0.05),
            )
        };
        let circle = 24.0_f32 * ratio as f32;
        let glyph_size = 7.2_f32 * ratio as f32;
        let state = self.state.clone();
        let message_id = self.message_id;

        div()
            .id(self.id)
            .w(px(close_size as f32))
            .h(px(close_size as f32))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                close_message(&state, message_id, cx);
            })
            .child(
                div()
                    .w(px(circle))
                    .h(px(circle))
                    .rounded_full()
                    .bg(fill.to_hsla())
                    .border_1()
                    .border_color(border.to_hsla())
                    .shadow(vec![BoxShadow {
                        color: shadow.to_hsla(),
                        offset: point(px(0.), px(2.)),
                        blur_radius: px(3.),
                        spread_radius: px(2.),
                        inset: false,
                    }])
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div().w(px(glyph_size)).h(px(glyph_size)).child(
                            gpui_kit::canvas(
                                move |_, _, _| (),
                                move |bounds, _, window, _| {
                                    let (x0, y0) = (bounds.origin.x, bounds.origin.y);
                                    let (x1, y1) = (
                                        bounds.origin.x + px(glyph_size),
                                        bounds.origin.y + px(glyph_size),
                                    );
                                    let mut path = gpui_kit::PathBuilder::stroke(px(1.2));
                                    path.move_to(gpui_kit::point(x0, y0));
                                    path.line_to(gpui_kit::point(x1, y1));
                                    path.move_to(gpui_kit::point(x1, y0));
                                    path.line_to(gpui_kit::point(x0, y1));
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, glyph.to_hsla());
                                    }
                                },
                            )
                            .w(px(glyph_size))
                            .h(px(glyph_size)),
                        ),
                    ),
            )
    }
}

/// 单条 `DFloatingMessage`：icon(30) + text + [动作按钮] + [关闭钮]。
#[derive(gpui_kit::IntoElement)]
struct MessageCard {
    id: u64,
    spec: MessageSpec,
    width: f64,
    height: f64,
    text_width: f64,
    action_width: Option<f64>,
    spacing: f64,
    animated: bool,
    state: Entity<MessageManagerState>,
}

impl MessageCard {
    fn measure(
        id: u64,
        spec: MessageSpec,
        animated: bool,
        state: Entity<MessageManagerState>,
        mode: SizeMode,
        window: &mut Window,
    ) -> Self {
        let spacing = message_spacing_for(animated);
        let text_width = measure_text_width(
            window,
            &spec.message,
            MESSAGE_FONT_FAMILY,
            MESSAGE_FONT_SIZE,
        );
        let action_width = spec.action.as_ref().map(|label| {
            message_action_width_for(measure_text_width(
                window,
                label,
                MESSAGE_FONT_FAMILY,
                MESSAGE_FONT_SIZE,
            ))
        });
        let has_close = spec.message_type == MessageType::Resident;
        let width = message_width_for(mode, text_width, action_width, has_close, spacing);
        let height = message_height_for(mode, action_width.is_some(), has_close);
        Self {
            id,
            spec,
            width,
            height,
            text_width,
            action_width,
            spacing,
            animated,
            state,
        }
    }
}

impl RenderOnce for MessageCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
        let mode = cx.dtk_theme().size_mode();
        let gap = px(self.spacing as f32);
        let has_close = self.spec.message_type == MessageType::Resident;
        let icon_size = message_icon_size_for(mode);

        let mut icon_box = div()
            .w(px(icon_size as f32))
            .h(px(icon_size as f32))
            .flex_shrink_0();
        if let Some(icon) = &self.spec.icon {
            icon_box = icon_box
                .child(DtkIcon::from_theme(icon.clone()).size(px(icon_size as f32)));
        }

        let label = div()
            .w(px((self.text_width + MESSAGE_EXTRA_TEXT_WIDTH) as f32))
            .h_full()
            .flex()
            .items_center()
            .text_size(px(MESSAGE_FONT_SIZE as f32))
            .line_height(relative(1.5))
            .text_color(p.text().to_hsla())
            .child(self.spec.message.clone());

        let mut body = div()
            .flex()
            .flex_row()
            .items_center()
            .h_full()
            .w_full()
            .child(icon_box)
            .child(div().w(gap))
            .child(label);
        if let Some(action) = &self.spec.action {
            body = body.child(div().w(gap)).child(
                PushButton::new(
                    child_id(
                        &ElementId::Name("message-action".into()),
                        format!("action-{}", self.id),
                    ),
                    action.clone(),
                )
                .font_size(MESSAGE_FONT_SIZE),
            );
        }
        if has_close {
            body = body.child(div().w(gap)).child(MessageCloseButton {
                id: child_id(
                    &ElementId::Name("message-close".into()),
                    format!("close-{}", self.id),
                ),
                state: self.state.clone(),
                message_id: self.id,
            });
        }

        let row = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h_full()
            .child(body);

        let mut card = FloatingWidget::new(child_id(
            &ElementId::Name("message-card".into()),
            format!("card-{}", self.id),
        ))
        .size(self.width, self.height)
        .body_padding(MESSAGE_PADDING)
        .child(row);
        if self.animated {
            card = card.border(floating_border_color(&p));
        }
        let _ = dark;
        card
    }
}

/// OutCubic：`1 − (1 − t)³`（QEasingCurve::OutCubic）。
pub fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t;
    1.0 - inv * inv * inv
}

/// `DMessageManager` 的消息层：铺满父级（父级需 `relative`），底部对齐；
/// 旧消息在下、新消息在上（QBoxLayout::BottomToTop）。
#[derive(gpui_kit::IntoElement)]
pub struct MessageManager {
    id: ElementId,
    state: Entity<MessageManagerState>,
}

impl MessageManager {
    pub fn new(id: impl Into<ElementId>, state: &Entity<MessageManagerState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
        }
    }
}

impl RenderOnce for MessageManager {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let animated = state.is_animated();
        // 布局 BottomToTop：vec 末尾最新 → 视觉最上，故反序渲染。
        let entries: Vec<MessageEntry> = state.entries().iter().rev().cloned().collect();
        let state_entity = self.state.clone();
        let manager_id = self.id.clone();

        let mut column = div()
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .justify_end()
            .items_center()
            .when(animated, |d| d.pb(px(MESSAGE_BOTTOM_GAP_ANIMATED as f32)));

        for entry in entries {
            let card = MessageCard::measure(
                entry.id,
                entry.spec,
                animated,
                state_entity.clone(),
                cx.dtk_theme().size_mode(),
                window,
            );
            let (width, height) = (card.width, card.height);
            let card = card.into_any_element();
            if !animated {
                column = column.child(card);
                continue;
            }
            // 滑入/滑出：400ms OutCubic，宽高 0↔目标 + opacity 0↔1。
            // 源码为父底中心 0×0 起点的快照缩放；gpui 无 transform，
            // 用 flex 居中的宽高动画 + 裁切近似（中心/底边不动）。
            let leaving = entry.leaving;
            let anim_id = child_id(
                &manager_id,
                format!("msg-{}-{}", entry.id, if leaving { "out" } else { "in" }),
            );
            column = column.child(
                div()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .flex()
                    .justify_center()
                    .items_center()
                    .with_animation(
                        anim_id,
                        Animation::new(Duration::from_millis(MESSAGE_ANIMATION_MS))
                            .with_easing(ease_out_cubic),
                        move |el, t| {
                            let t = if leaving { 1.0 - t } else { t };
                            el.w(px((width * t as f64) as f32))
                                .h(px((height * t as f64) as f32))
                                .opacity(t)
                        },
                    )
                    .child(
                        div()
                            .w(px(width as f32))
                            .h(px(height as f32))
                            .flex_shrink_0()
                            .child(card),
                    ),
            );
        }

        column
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floating_geometry_matches_oracle_transient() {
        // oracle（offscreen 9pt）：内容 171×46 → 控件 201×58。
        assert_eq!(floating_size_for(171.0, 46.0, 18.0, 6.0), (201.0, 58.0));
    }

    #[test]
    fn floating_geometry_matches_oracle_resident() {
        // oracle（:0 12pt）：内容 489×52 → 控件 519×64。
        assert_eq!(floating_size_for(489.0, 52.0, 18.0, 6.0), (519.0, 64.0));
    }

    #[test]
    fn floating_size_clamps_to_window_radius() {
        // 内容很小时宽 = 2m + 2r，高 = 2m + 2r（CT_FloatingWidget）。
        assert_eq!(floating_size_for(2.0, 2.0, 18.0, 6.0), (48.0, 48.0));
    }

    #[test]
    fn floating_shadow_metrics_follow_size_mode() {
        assert_eq!(floating_shadow_radius_for(SizeMode::Compact), 4.0);
        assert_eq!(floating_shadow_radius_for(SizeMode::Normal), 8.0);
        assert_eq!(floating_shadow_offset_y_for(SizeMode::Compact), 2.0);
        assert_eq!(floating_shadow_offset_y_for(SizeMode::Normal), 4.0);
        assert_eq!(floating_shadow_margins_for(SizeMode::Compact), 3.0);
        assert_eq!(floating_shadow_margins_for(SizeMode::Normal), 6.0);
        assert_eq!(floating_frame_radius_for(SizeMode::Normal), 18.0);
    }

    #[test]
    fn message_width_matches_oracle_transient() {
        // oracle：标签 120 → 消息 201（120 + 81）。
        assert_eq!(message_width_for(SizeMode::Normal, 120.0, None, false, 5.0), 201.0);
        // 动画模式间距 10：icon/label 间 +5。
        assert_eq!(message_width_for(SizeMode::Normal, 120.0, None, false, 10.0), 206.0);
    }

    #[test]
    fn message_width_matches_oracle_resident() {
        // oracle（:0）：标签 304 + 按钮 92 + 123 = 519。
        assert_eq!(
            message_width_for(SizeMode::Normal, 304.0, Some(92.0), true, 5.0),
            519.0
        );
    }

    #[test]
    fn message_height_matches_oracle() {
        // 临时：30 图标 + 16 padding + 12 margins = 58。
        assert_eq!(message_height_for(SizeMode::Normal, false, false), 58.0);
        // 常驻：36 按钮 + 16 + 12 = 64。
        assert_eq!(message_height_for(SizeMode::Normal, true, true), 64.0);
        // 仅关闭钮（无动作）：32 + 16 + 12 = 60。
        assert_eq!(message_height_for(SizeMode::Normal, false, true), 60.0);
    }

    #[test]
    fn message_metrics_follow_size_mode() {
        // 紧凑：icon 20 / close 20 / 动作按钮 24，shadow margins 3
        assert_eq!(message_icon_size_for(SizeMode::Compact), 20.0);
        assert_eq!(message_close_size_for(SizeMode::Compact), 20.0);
        assert_eq!(message_action_height_for(SizeMode::Compact), 24.0);
        // 临时消息：max(20 icon, 24 line)=24 + 16 + 6 = 46
        assert_eq!(message_height_for(SizeMode::Compact, false, false), 46.0);
        // 常驻：max(24 line, 24 action, 20 close)=24 + 16 + 6 = 46
        assert_eq!(message_height_for(SizeMode::Compact, true, true), 46.0);
        // 宽度：icon 20 + text + 18 + close 20 + gap 5 + padding 16 + margins 6
        assert_eq!(
            message_width_for(SizeMode::Compact, 120.0, None, true, 5.0),
            20.0 + 120.0 + 18.0 + 5.0 + 20.0 + 5.0 + 16.0 + 6.0
        );
    }

    #[test]
    fn message_spacing_switch() {
        assert_eq!(message_spacing_for(false), 5.0);
        assert_eq!(message_spacing_for(true), 10.0);
    }

    #[test]
    fn manager_offsets_and_width() {
        assert_eq!(manager_bottom_offset_for(false), 0.0);
        assert_eq!(manager_bottom_offset_for(true), 50.0);
        assert_eq!(manager_content_width_for(201.0), 241.0);
    }

    #[test]
    fn message_spec_defaults() {
        let t = MessageSpec::transient("成功");
        assert_eq!(t.message_type, MessageType::Transient);
        assert_eq!(t.duration_ms, MESSAGE_TIMER_MS);
        let r = MessageSpec::resident("常驻").action("重新载入");
        assert_eq!(r.message_type, MessageType::Resident);
        assert_eq!(r.duration_ms, -1);
        assert_eq!(r.action.as_deref(), Some("重新载入"));
        assert_eq!(MessageSpec::transient("x").duration(8000).duration_ms, 8000);
    }

    #[test]
    fn transient_cap_is_three() {
        assert!(message_cap_allows(0, MessageType::Transient));
        assert!(message_cap_allows(2, MessageType::Transient));
        assert!(!message_cap_allows(3, MessageType::Transient));
        assert!(message_cap_allows(9, MessageType::Resident));
    }

    #[test]
    fn state_push_and_close_without_animation() {
        let mut state = MessageManagerState::new();
        let a = state.push(MessageSpec::transient("a"));
        let b = state.push(MessageSpec::resident("b"));
        assert_eq!(state.entries().len(), 2);
        assert_eq!(state.transient_count(), 1);
        assert!(state.contains(a) && state.contains(b));
        // 非动画：立即移除。
        assert!(!state.begin_close(a));
        assert!(!state.contains(a));
        assert_eq!(state.entries().len(), 1);
        assert!(!state.begin_close(999));
    }

    #[test]
    fn state_close_with_animation_marks_leaving() {
        let mut state = MessageManagerState::new().animated(true);
        let a = state.push(MessageSpec::transient("a"));
        assert!(state.begin_close(a));
        assert!(state.entries()[0].leaving);
        // 再次 close 仍返回 true（已 leaving），移除由定时器完成。
        assert!(state.begin_close(a));
    }

    #[test]
    fn out_cubic_endpoints() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!((ease_out_cubic(0.5) - 0.875).abs() < 1e-6);
    }

    #[test]
    fn action_width_includes_button_padding() {
        assert_eq!(message_action_width_for(64.0), 84.0);
    }
}
