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
//!   **T51 阴影标定**：Qt 的 DDrawUtils::drawShadow 在内部把 α0.25 再乘 0.3 并做
//!   大半径模糊，落在控件 6px 边距里的可见环峰值只有 **α4/255**（light 环剖面
//!   自控件边 248,247,246,245,244,244；dark 37,37,37,37,36,36）。gpui 的
//!   BoxShadow 没有这层内部衰减，旧实现 α0.25 直画 → 环峰值 Δ29（重 7 倍）。
//!   这里用 [`FLOATING_SHADOW_ALPHA`]（换算好的等效 α）直接交给 BoxShadow。
//! - **DFloatingMessage**：普通态布局 8px 内边距、5px 间距；紧凑态随
//!   `PM_Layout*Margin/Spacing` 收缩为 6px / 2px（T1 t62 探针）。图标
//!   DIconButton 30×30（紧凑 20，`WA_TransparentForMouseEvents`）、QLabel 默认字体
//!   （本机 12pt→16px、行高 24、Text 70%）、ResidentType 追加
//!   DDialogCloseButton 32×32（紧凑 20；`window-close_round` 图标：白/深灰圆 + 小 X）。
//!   **radius 余量 18 的归属**（CT_FloatingWidget 的 `content+radius`，QBoxLayout
//!   把多出的宽度分给可伸展项）：有动作按钮 → 给按钮（DPushButton sizeHint 92 →
//!   拉伸 110，紧凑 88 → 106）；没有 → 给文本（临时 QLabel 160 → 178）。文本与
//!   按钮间距恒为布局 spacing。卡高 = 阴影边距×2 + `max(2×radius, 内容高)`，
//!   内容高 = 边距×2 + max(图标/行高/按钮/关闭钮)；故普通 519×64 = 6+8+30+5+304+
//!   5+110+5+32+8+6，紧凑常驻 474×46（行高 28 = 按钮高，内容 6+28+6 = 40）；
//!   临时 241×58（普通）/ 218×42（紧凑，内容 6+24+6 = 36 = 2×radius 恰好触底）。
//!   动画开启时 icon/label 之间 addSpacing(10)（+布局 spacing），其余间距不变。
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

/// PE_FloatingWidget 阴影的**等效** α（T51 标定）。
///
/// Qt 调用 `DDrawUtils::drawShadow(..., QColor(0,0,0,.25), blur, (0,offset))`，
/// 其内部 `dropShadow` 再乘 0.3、并做 8px 模糊；窗口 6px 阴影边距里能看到的
/// 只是模糊尾巴，环峰值实测 α≈4/255（light 244 on 248，dark 36 on 37）。
/// gpui 的 BoxShadow 直接按 α 绘制、没有内部衰减，故这里用换算后的等效值：
/// `0.25 × 4/29 ≈ 0.034`（旧实现 α0.25 → 环峰值 Δ29，重约 7 倍）。
pub const FLOATING_SHADOW_ALPHA: f64 = 0.034;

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
///
/// α 用 [`FLOATING_SHADOW_ALPHA`]（等效值，见常量文档）；blur/offset 沿用
/// PM_FloatingWidgetShadowRadius / VOffset。
pub fn floating_box_shadow(mode: SizeMode) -> BoxShadow {
    BoxShadow {
        color: DtkColor::rgba(0.0, 0.0, 0.0, FLOATING_SHADOW_ALPHA).to_hsla(),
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
/// 动作按钮高（DPushButton：16px 字体下普通 36；紧凑 28，见
/// [`message_action_height_for`]）。
pub const MESSAGE_ACTION_HEIGHT: f64 = 36.0;

/// 图标按钮尺寸：紧凑 20 / 普通 30（dfloatingmessage.cpp:56）。
pub fn message_icon_size_for(mode: SizeMode) -> f64 {
    crate::sizemode::message_icon_size(mode)
}

/// DDialogCloseButton 图标尺寸：紧凑 20 / 普通 32（dfloatingmessage.cpp:80）。
pub fn message_close_size_for(mode: SizeMode) -> f64 {
    crate::sizemode::message_close_size(mode)
}

/// 动作按钮高（DPushButton sizeHint）：紧凑 **28** / 普通 36。
///
/// `PM_ButtonMinimizedSize`（24/36）是最小高；16px 应用字体下实际高
/// `max(最小值, 行高 + 4)`（T1 t62 探针：紧凑 88×28）。
pub fn message_action_height_for(mode: SizeMode) -> f64 {
    crate::sizemode::push_button_height(mode, MESSAGE_LINE_HEIGHT)
}
/// 布局边距（QHBoxLayout 默认 contentsMargins = PM_Layout*Margin）：普通 8。
pub const MESSAGE_PADDING: f64 = 8.0;
/// 紧凑布局边距（PM_Layout*Margin = 6；T1 t62 探针紧凑消息真值）。
pub const MESSAGE_PADDING_COMPACT: f64 = 6.0;
/// 布局间距（DFloatingMessage 的 QHBoxLayout spacing = PM_LayoutHorizontalSpacing）：
/// 普通 5（T51 探针实测：图标 30@8 → 文本 @43、文本宽 304 → 按钮 @352、
/// 按钮 110 → 关闭钮 @467）。
pub const MESSAGE_SPACING: f64 = 5.0;
/// 紧凑布局间距（PM_LayoutHorizontalSpacing = 2；T1 t62 探针：图标 20@6 →
/// 文本 @28）。
pub const MESSAGE_SPACING_COMPACT: f64 = 2.0;
/// 动画开启时 icon 与 label 之间追加的 addSpacing(10)（另外仍有一份布局
/// spacing，故总间距见 [`message_icon_gap_for`]）。
pub const MESSAGE_ANIMATED_SPACING: f64 = 10.0;
/// CT_FloatingWidget 追加给内容宽度的 radius 余量（18，oracle 实测）。
///
/// QBoxLayout 把它分给可伸展项：有动作按钮时给按钮，否则给文本
/// （[`message_radius_extra_allocation`]）。
pub const MESSAGE_RADIUS_EXTRA: f64 = FLOATING_WINDOW_RADIUS;
/// 旧名（T21）：radius 余量总是加在文本上，T51 已按 Qt 实际归属修正。
pub const MESSAGE_EXTRA_TEXT_WIDTH: f64 = MESSAGE_RADIUS_EXTRA;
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

/// 内容布局边距：紧凑 6 / 普通 8（PM_LayoutLeftMargin 随 size_mode）。
pub fn message_padding_for(mode: SizeMode) -> f64 {
    match mode {
        SizeMode::Compact => MESSAGE_PADDING_COMPACT,
        SizeMode::Normal => MESSAGE_PADDING,
    }
}

/// 通用布局间距（文本↔按钮↔关闭钮）：紧凑 2 / 普通 5
/// （PM_LayoutHorizontalSpacing，动画开关不影响）。
pub fn message_spacing_for(mode: SizeMode) -> f64 {
    match mode {
        SizeMode::Compact => MESSAGE_SPACING_COMPACT,
        SizeMode::Normal => MESSAGE_SPACING,
    }
}

/// icon → 文本的间距：动画关闭 = 布局 spacing；开启时 `addSpacing(10)` + spacing。
///
/// （QBoxLayout 在 spacer 与相邻项之间仍留 spacing；offscreen Fusion 的
/// 默认 spacing 是 6 → 16，DTK 主题为 5 → 15，紧凑 2 → 12，见 T51/T1 探针。）
pub fn message_icon_gap_for(mode: SizeMode, animated: bool) -> f64 {
    if animated {
        MESSAGE_ANIMATED_SPACING + message_spacing_for(mode)
    } else {
        message_spacing_for(mode)
    }
}

/// 消息内容行高 = 最大子项（图标/文本行高/动作按钮/关闭钮）+ 2×布局边距。
pub fn message_content_height_for(mode: SizeMode, has_action: bool, has_close: bool) -> f64 {
    let mut content = message_icon_size_for(mode).max(MESSAGE_LINE_HEIGHT);
    if has_action {
        content = content.max(message_action_height_for(mode));
    }
    if has_close {
        content = content.max(message_close_size_for(mode));
    }
    content + 2.0 * message_padding_for(mode)
}

/// 消息控件高度 = 阴影边距×2 + max(2×radius, 内容高)（CT_FloatingWidget）。
///
/// T1 t62 探针：紧凑临时消息内容高 36 = 2×radius 恰好触底（卡 42），
/// 紧凑常驻内容高 40（卡 46）。
pub fn message_height_for(mode: SizeMode, has_action: bool, has_close: bool) -> f64 {
    let content = message_content_height_for(mode, has_action, has_close);
    let body = content.max(2.0 * FLOATING_WINDOW_RADIUS);
    body + 2.0 * floating_shadow_margins_for(mode)
}

/// radius 余量归属：有动作按钮 → `(label = 文本宽, Some(按钮宽+18))`；
/// 否则 `(label = 文本宽+18, None)`（T51 探针真值，两模式相同）。
pub fn message_radius_extra_allocation(
    text_width: f64,
    action_width: Option<f64>,
) -> (f64, Option<f64>) {
    match action_width {
        Some(action_width) => (text_width, Some(action_width + MESSAGE_RADIUS_EXTRA)),
        None => (text_width + MESSAGE_RADIUS_EXTRA, None),
    }
}

/// 消息控件宽度：icon + icon_gap + label + [间距 + 动作] + [间距 + 关闭]
/// + 2×布局边距 + 2×阴影边距。
///
/// `label_width` 应是分配过 radius 余量后的文本宽度（[`message_radius_extra_allocation`]）。
pub fn message_width_for(
    mode: SizeMode,
    label_width: f64,
    action_width: Option<f64>,
    has_close: bool,
    icon_gap: f64,
) -> f64 {
    let spacing = message_spacing_for(mode);
    let mut width = message_icon_size_for(mode) + icon_gap + label_width;
    if let Some(action_width) = action_width {
        width += spacing + action_width;
    }
    if has_close {
        width += spacing + message_close_size_for(mode);
    }
    width + 2.0 * message_padding_for(mode) + 2.0 * floating_shadow_margins_for(mode)
}

/// 自定义动作按钮的 sizeHint 宽（DPushButton = 文本 advance + 2×水平内边距，
/// PM_ButtonMargin 随 size_mode：普通 14 → 92，紧凑 12 → 88；T37/T1 真值）。
pub fn message_action_width_for(mode: SizeMode, text_width: f64) -> f64 {
    text_width + 2.0 * crate::sizemode::push_button_h_padding(mode)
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
///
/// 真值 = `.reference/dtkgui/src/util/icons/icons/{light,dark}/window-close_round_30px.svg`
/// （30px 画布，按 32px 图标尺寸 ×32/30）：
/// - **light**：白圆 r=11.5 + 1px 黑 5% 描边（fill 白到 r≈11.7，外缘 r≈12.8），
///   圈外另有 1px 阴影环（实测 241 on 248 → α≈.028，roi 1px）；
/// - **dark**：黑 8% 圆 r=11（渐变圆外露约 0.5px）+ r=10.5 圆**竖向渐变**
///   #7A7A7A→#626262 + 1px 白 3% 描边（外缘 123 → 底缘 99）；
/// - **X = 填充路径**（30 画布内宽 6.7、约 1.05px 粗、圆头），light #536076 /
///   dark #C0C6D4；32px 下实测墨迹 8×8、核心覆盖 0.94（混合值 93/187）。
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
        // 32px 基准 → 紧凑 20 时整体 ×0.625。
        let s = (close_size / MESSAGE_CLOSE_SIZE) as f32;
        let glyph = if dark {
            DtkColor::from_rgba8(0xC0, 0xC6, 0xD4, 255)
        } else {
            DtkColor::from_rgba8(0x53, 0x60, 0x76, 255)
        };
        let state = self.state.clone();
        let message_id = self.message_id;

        // 绝对定位的居中圆片（relative 根内）。
        let disc = |diameter: f32| {
            let left = (close_size as f32 - diameter) / 2.0;
            div()
                .absolute()
                .left(px(left))
                .top(px(left))
                .w(px(diameter))
                .h(px(diameter))
                .rounded_full()
        };

        let mut root = div()
            .id(self.id)
            .relative()
            .w(px(close_size as f32))
            .h(px(close_size as f32))
            .cursor_pointer()
            .on_click(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                close_message(&state, message_id, cx);
            });

        if dark {
            // 黑 8% 底圆 r=11（SVG `<use fill=#000 opacity=.08>`）+ 外阴影。
            root = root.child(
                disc(23.5 * s)
                    .bg(DtkColor::rgba(0.0, 0.0, 0.0, 0.08).to_hsla())
                    .shadow(vec![close_shadow(dark, s)]),
            );
            // 渐变圆 r=10.5 + 1px 白 3% 描边（inside border 等价居中描边）。
            root = root.child(
                disc(22.4 * s)
                    .bg(gpui_kit::linear_gradient(
                        180.0,
                        gpui_kit::linear_color_stop(
                            DtkColor::from_rgba8(0x7A, 0x7A, 0x7A, 255).to_hsla(),
                            0.0,
                        ),
                        gpui_kit::linear_color_stop(
                            DtkColor::from_rgba8(0x62, 0x62, 0x62, 255).to_hsla(),
                            0.95653,
                        ),
                    ))
                    .border_1()
                    .border_color(DtkColor::rgba(1.0, 1.0, 1.0, 0.03).to_hsla()),
            );
        } else {
            // 白圆 r=11.5 + 1px 黑 5% 描边；div 25.6 = 外缘 2×12.8。
            root = root.child(
                disc(25.6 * s)
                    .bg(DtkColor::from_rgba8(255, 255, 255, 255).to_hsla())
                    .border_1()
                    .border_color(DtkColor::rgba(0.0, 0.0, 0.0, 0.05).to_hsla())
                    .shadow(vec![close_shadow(dark, s)]),
            );
        }

        // X：两段圆头 45° 线（32 基准坐标系，中心线 12.96..19.04、粗 1.05）。
        let glyph_color = glyph.to_hsla();
        root.child(
            gpui_kit::canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let sc = f32::from(bounds.size.width) / 32.0;
                    let (x0, y0) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let w = 1.05 * sc;
                    let (a, b) = (12.96 * sc, 19.04 * sc);
                    let mut path = gpui_kit::PathBuilder::stroke(px(w)).with_style(
                        gpui_kit::PathStyle::Stroke(gpui_kit::StrokeOptions {
                            line_width: w,
                            line_cap: gpui_kit::LineCap::Round,
                            line_join: gpui_kit::LineJoin::Round,
                            ..Default::default()
                        }),
                    );
                    path.move_to(point(px(x0 + a), px(y0 + a)));
                    path.line_to(point(px(x0 + b), px(y0 + b)));
                    path.move_to(point(px(x0 + b), px(y0 + a)));
                    path.line_to(point(px(x0 + a), px(y0 + b)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, glyph_color);
                    }
                },
            )
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w(px(close_size as f32))
            .h(px(close_size as f32)),
        )
    }
}

/// `window-close_round` 的圆外阴影：SVG 里是 dilate 1 / dy 4 / σ3 / α5%，
/// 但 composite-out + 32px 裁切后可见的只有圆外约 1px 的环（实测 241 on 248，
/// 环外 1px 即回到底色）。gpui BoxShadow 直接画，用 `blur .7 / spread .7 / α.05`
/// （dark `.7 / .3`）逼近：环峰 238–242、外扩 1px（v1 的 blur1.8/spread1 会外扩 4px）。
fn close_shadow(dark: bool, scale: f32) -> BoxShadow {
    let (blur, spread) = if dark { (0.7, 0.3) } else { (0.7, 0.7) };
    BoxShadow {
        color: DtkColor::rgba(0.0, 0.0, 0.0, 0.05).to_hsla(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(blur * scale),
        spread_radius: px(spread * scale),
        inset: false,
    }
}

/// 单条 `DFloatingMessage`：icon(30) + text + [动作按钮] + [关闭钮]。
#[derive(gpui_kit::IntoElement)]
struct MessageCard {
    id: u64,
    spec: MessageSpec,
    width: f64,
    height: f64,
    /// 文本盒宽（已含 radius 余量的归属结果）。
    label_width: f64,
    /// 动作按钮总宽（已含 radius 余量）；None = 没有动作按钮。
    action_width: Option<f64>,
    /// icon → 文本间距（动画关闭 5 / 开启 15）。
    icon_gap: f64,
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
        let icon_gap = message_icon_gap_for(mode, animated);
        let text_width = measure_text_width(
            window,
            &spec.message,
            MESSAGE_FONT_FAMILY,
            MESSAGE_FONT_SIZE,
        );
        let action_size_hint = spec.action.as_ref().map(|label| {
            message_action_width_for(
                mode,
                measure_text_width(window, label, MESSAGE_FONT_FAMILY, MESSAGE_FONT_SIZE),
            )
        });
        let (label_width, action_width) =
            message_radius_extra_allocation(text_width, action_size_hint);
        let has_close = spec.message_type == MessageType::Resident;
        let width = message_width_for(mode, label_width, action_width, has_close, icon_gap);
        let height = message_height_for(mode, action_width.is_some(), has_close);
        Self {
            id,
            spec,
            width,
            height,
            label_width,
            action_width,
            icon_gap,
            animated,
            state,
        }
    }
}

impl RenderOnce for MessageCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let gap = px(message_spacing_for(mode) as f32);
        let icon_gap = px(self.icon_gap as f32);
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
            .w(px(self.label_width as f32))
            .h_full()
            .flex_shrink_0()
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
            .child(div().w(icon_gap))
            .child(label);
        if let Some(action) = &self.spec.action {
            if let Some(action_width) = self.action_width {
                body = body.child(div().w(gap)).child(
                    div().w(px(action_width as f32)).flex().child(
                        PushButton::new(
                            child_id(
                                &ElementId::Name("message-action".into()),
                                format!("action-{}", self.id),
                            ),
                            action.clone(),
                        )
                        .font_size(MESSAGE_FONT_SIZE)
                        .stretch(),
                    ),
                );
            }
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
        .body_padding(message_padding_for(mode))
        .child(row);
        if self.animated {
            card = card.border(floating_border_color(&p));
        }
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
        // T51 探针：临时消息 label = 文本 160 + 18（radius 余量给文本）→ 241 宽。
        let (label, action) = message_radius_extra_allocation(160.0, None);
        assert_eq!((label, action), (178.0, None));
        assert_eq!(message_width_for(SizeMode::Normal, label, action, false, 5.0), 241.0);
        // 动画开启：icon/label 间距 10(AddSpacing)+5(布局 spacing) = 15 → +10。
        assert_eq!(message_width_for(SizeMode::Normal, label, action, false, 15.0), 251.0);
    }

    #[test]
    fn message_width_matches_oracle_resident() {
        // T51 探针：标签 304 + 按钮 sizeHint 92（+18 radius 余量 = 110）+ 关闭 32
        // → 6+8+30+5+304+5+110+5+32+8+6 = 519。
        let (label, action) = message_radius_extra_allocation(304.0, Some(92.0));
        assert_eq!((label, action), (304.0, Some(110.0)));
        assert_eq!(
            message_width_for(SizeMode::Normal, label, action, true, 5.0),
            519.0
        );
    }

    #[test]
    fn message_radius_extra_goes_to_action_else_text() {
        // 无按钮：18 全给文本。
        assert_eq!(message_radius_extra_allocation(120.0, None), (138.0, None));
        // 有按钮：18 全给按钮，文本保持 sizeHint。
        assert_eq!(
            message_radius_extra_allocation(304.0, Some(92.0)),
            (304.0, Some(110.0))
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
        // 紧凑：icon 20 / close 20 / 动作按钮 28（行高 24 + 4），padding 6 / spacing 2，
        // shadow margins 3（T1 t62 探针）。
        assert_eq!(message_icon_size_for(SizeMode::Compact), 20.0);
        assert_eq!(message_close_size_for(SizeMode::Compact), 20.0);
        assert_eq!(message_action_height_for(SizeMode::Compact), 28.0);
        assert_eq!(message_padding_for(SizeMode::Compact), 6.0);
        assert_eq!(message_spacing_for(SizeMode::Compact), 2.0);
        // 临时：max(20 icon, 24 line)=24 + 12 = 36 = 2×radius → 36 + 6 = 42。
        assert_eq!(message_height_for(SizeMode::Compact, false, false), 42.0);
        // 常驻：max(24 line, 28 action, 20 close)=28 + 12 = 40 → 40 + 6 = 46。
        assert_eq!(message_height_for(SizeMode::Compact, true, true), 46.0);
        // 宽度：icon 20 + 2 + (文本 120+18) + 2 + close 20 + 12 + 6。
        let (label, action) = message_radius_extra_allocation(120.0, None);
        assert_eq!(
            message_width_for(SizeMode::Compact, label, action, true, 2.0),
            20.0 + 2.0 + 138.0 + 2.0 + 20.0 + 12.0 + 6.0
        );
    }

    #[test]
    fn message_compact_matches_t62_oracle() {
        // T1 t62 探针（DTK 6.7.47）：紧凑临时文本 advance 160 → 卡 218×42，
        // 内容 6+20+2+178+6 = 212，body max(36,36)=36；label 拿到 18 余量。
        let (label, action) = message_radius_extra_allocation(160.0, None);
        assert_eq!((label, action), (178.0, None));
        assert_eq!(
            message_width_for(SizeMode::Compact, label, action, false, 2.0),
            218.0
        );
        assert_eq!(message_height_for(SizeMode::Compact, false, false), 42.0);
        // 常驻：文本 304 + 按钮 sizeHint 88（advance 64 + 2×12）+ 关闭 20
        // → 余量 18 给按钮 = 106，卡 474×46。
        let (label, action) = message_radius_extra_allocation(304.0, Some(88.0));
        assert_eq!((label, action), (304.0, Some(106.0)));
        assert_eq!(
            message_width_for(SizeMode::Compact, label, action, true, 2.0),
            474.0
        );
        assert_eq!(message_height_for(SizeMode::Compact, true, true), 46.0);
    }

    #[test]
    fn message_spacing_switch() {
        // 布局间距随 size_mode（普通 5 / 紧凑 2）；动画只在 icon→label 之间
        // 追加 addSpacing(10)。
        assert_eq!(message_spacing_for(SizeMode::Normal), 5.0);
        assert_eq!(message_spacing_for(SizeMode::Compact), 2.0);
        assert_eq!(message_icon_gap_for(SizeMode::Normal, false), 5.0);
        assert_eq!(message_icon_gap_for(SizeMode::Normal, true), 15.0);
        assert_eq!(message_icon_gap_for(SizeMode::Compact, false), 2.0);
        assert_eq!(message_icon_gap_for(SizeMode::Compact, true), 12.0);
    }

    #[test]
    fn floating_shadow_alpha_is_calibrated() {
        // T51：Qt 可见环峰值 α≈4/255；旧 α0.25 重 7 倍。
        assert!(FLOATING_SHADOW_ALPHA > 0.02 && FLOATING_SHADOW_ALPHA < 0.05);
        let s = floating_box_shadow(SizeMode::Normal);
        assert!((s.color.a - FLOATING_SHADOW_ALPHA as f32).abs() < 1e-6);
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
        // DPushButton sizeHint = advance + 2×PM_ButtonMargin（普通 14 / 紧凑 12）。
        // T37 t37_metrics：四字 64 → 92；T1 t62：紧凑四字 64 → 88。
        assert_eq!(message_action_width_for(SizeMode::Normal, 64.0), 92.0);
        assert_eq!(message_action_width_for(SizeMode::Compact, 64.0), 88.0);
    }
}
