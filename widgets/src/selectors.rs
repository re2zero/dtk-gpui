//! DTK 选择器族（T12/T39）——DSwitchButton/DCheckBox/DRadioButton/DSlider。
//!
//! 真值来源（T39 C++ 探针 `tools/probe/t39_slider.cpp` + 源码）：
//! - 开关：`dtkwidget/src/widgets/dstyle.cpp` CE_SwitchButton（静态动画路径，本机
//!   `HasAnimations=0` 实测）：sizeHint 58×32（轨道 50×24 + 四周 4px focus 预留），
//!   轨道 = 黑/白 20% 圆角 8，柄 = 轨道宽/2 × 高（25×24，紧凑 20×20）圆角 8，
//!   选中 Highlight、未选 ButtonText（70% 前景），禁用取 Disabled 组色。
//!   （动画开启时 DCI switch_on/off 图柄宽 30，属另一路径，本机不触发。）
//! - 复选/单选：`chameleonstyle.cpp` PE_IndicatorCheckBox/RadioButton。指示器 16
//!   （行高 28、左偏 4、文本间距 9，文本 16px WindowText 70%）；勾选态 = 18×18
//!   Highlight 圆角盒（半径 4）+ 白/黑对勾（探针实测），未选 = 16×16 半径 2、
//!   1px WindowText 描边，半选另加 8×2 TextTitle 横线。单选选中 = 16 圆环（外圆
//!   Highlight 实心 + 内圆 8 白/黑），未选 = 1px WindowText 描边圆（内缩 1px）。
//! - 滑条：`chameleonstyle.cpp` CC_Slider / DSlider 布局。轨道 = 4px 粗虚线
//!   （2 on / 1 off，FlatCap），轨道色 = adjustColor(ObviousBackground, +15)；
//!   滑块左侧（垂直为下侧）段用 Highlight，右侧段恒灰；带刻度时两段全灰。
//!   柄 = 20×24（垂直 24×20），圆角 PM_FrameRadius(8)，无刻度为圆角矩形、
//!   有刻度为尖角（圆角上半 + 三角尖）；刻度线在柄下滑条下方 33px 条带内，
//!   1px 宽 11px 高，色 = adjustColor(ObviousBackground, +20)。
//!   左右图标 16×16（#455A64 圆 + 白 −/+），DIconButton flat 居中。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::slider::SliderState;
use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, fill, point, px, quad, App, BorderStyle, Bounds, Context, Corners, DragMoveEvent,
    Edges, ElementId, Empty, Entity, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, PathBuilder, Pixels, Point, Render, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Window,
};

use theme::color::{adjust_color, DtkColor};
use theme::palette::{ColorGroup, DRole, Palette, Role};
use theme::state::SizeMode;
use theme::ActiveDtkTheme;

use crate::a11y::{self, A11yExt as _};

// ---------------------------------------------------------------------------
// 几何真值（纯函数，单测锚点）
// ---------------------------------------------------------------------------

/// 开关四周的 focus 预留（dstyle.cpp CT_SwitchButton：`size += QSize(8, 8)`）。
pub const SWITCH_FOCUS_RESERVE: f64 = 4.0;

/// 开关轨道尺寸（dstyle.cpp PM_SwitchButtonHandleWidth*5/3 × PM_SwithcButtonHandleHeight）。
pub fn switch_groove_size_for(mode: SizeMode) -> (f64, f64) {
    crate::sizemode::switch_button_groove_size(mode)
}

/// 开关可见手柄尺寸（静态绘制路径 `SE_SwitchButtonHandle`：宽 = 轨道宽/2、高 = 轨道高）。
///
/// 注意与 `sizemode::switch_button_handle_size`（PM 度量 30×24）区分：PM 值只参与
/// sizeHint/尺寸模式表，实际静态绘制用轨道的一半；动画 DCI 路径才是 30 宽。
pub fn switch_handle_size_for(mode: SizeMode) -> (f64, f64) {
    let (gw, gh) = switch_groove_size_for(mode);
    (gw / 2.0, gh)
}

/// 开关控件整体尺寸（轨道 + 四周 4px）。
pub fn switch_button_size_for(mode: SizeMode) -> (f64, f64) {
    let (gw, gh) = switch_groove_size_for(mode);
    (gw + SWITCH_FOCUS_RESERVE * 2.0, gh + SWITCH_FOCUS_RESERVE * 2.0)
}

/// 开关轨道色（dstyle.cpp PE_SwitchButtonGroove：light 黑 20% / dark 白 20%）。
pub fn switch_groove_color(dark: bool) -> DtkColor {
    if dark {
        DtkColor::rgba(1.0, 1.0, 1.0, 0.2)
    } else {
        DtkColor::rgba(0.0, 0.0, 0.0, 0.2)
    }
}

/// 开关柄未选中态（PE_SwitchButtonHandle：QPalette::ButtonText）。
pub fn switch_handle_off_color(dark: bool) -> DtkColor {
    if dark {
        DtkColor::from_rgba8(255, 255, 255, 178)
    } else {
        DtkColor::from_rgba8(0, 0, 0, 178)
    }
}

/// 复选框指示器标称尺寸（PM_IndicatorWidth/Height = 16）。
pub const CHECKBOX_INDICATOR_SIZE: f64 = 16.0;
/// 勾选态图标外框（Qt 在 16 指示器外扩 1px 画 18×18 对勾图标）。
pub const CHECKBOX_CHECKED_SIZE: f64 = 18.0;
/// 勾选态圆角盒半径（图标实测 ~4）。
pub const CHECKBOX_CHECKED_RADIUS: f64 = 4.0;
/// 单选指示器尺寸（PM_ExclusiveIndicatorWidth = 16）。
pub const RADIO_INDICATOR_SIZE: f64 = 16.0;
/// 选择器行高（QCheckBox/QRadioButton sizeHint 高 28）。
pub const SELECTOR_ROW_HEIGHT: f64 = 28.0;
/// 指示器到文本的间距（探针：指示器 4..19，文本墨迹 29 起）。
pub const SELECTOR_SPACING: f64 = 9.0;
/// 指示器左偏（焦点框预留 4px）。
pub const SELECTOR_LEFT_INSET: f64 = 4.0;
/// 禁用态透明度（保留给非调色板场景；选择器实际走 Disabled 调色板组）。
pub const SELECTOR_DISABLED_OPACITY: f32 = 0.4;

/// 滑条轨道线宽（chameleon pen width 4）。
pub const SLIDER_GROOVE_HEIGHT: f64 = 4.0;
/// 滑条行高（DSlider sizeHint 高 32）。
pub const SLIDER_ROW_HEIGHT: f64 = 32.0;
/// 滑条两端留白 / 焦点预留（chameleon `margin = FocusBorderWidth + FocusBorderSpacing`）。
pub const SLIDER_MARGIN: f64 = 4.0;
/// 手柄沿线长度（PM_SliderLength 普通 20）。
pub const SLIDER_HANDLE_LENGTH: f64 = 20.0;
/// 手柄横向厚度（PM_SliderControlThickness 普通 24）。
pub const SLIDER_HANDLE_THICKNESS: f64 = 24.0;
/// 刻度条带高度（SliderStrip sizeHint = fontMetrics.height()*1.5 ≈ 33）。
pub const SLIDER_TICK_STRIP_HEIGHT: f64 = 33.0;
/// 刻度线高度（fontMetrics.height()/2 = 11）。
pub const SLIDER_TICK_LENGTH: f64 = 11.0;
/// 滑条左右图标尺寸（DIconButton flat + iconSize 16）。
pub const SLIDER_ICON_SIZE: f64 = 16.0;
/// 滑条左右图标颜色（Papirus/bloom emblem-remove/added 圆色，两主题一致）。
pub const SLIDER_ICON_COLOR: (u8, u8, u8) = (0x45, 0x5A, 0x64);

/// 滑条柄尺寸（FlowStyle slider.handle 20×24）。
pub fn slider_handle_size() -> (f64, f64) {
    (SLIDER_HANDLE_LENGTH, SLIDER_HANDLE_THICKNESS)
}

/// 滑条柄尺寸（PM_SliderLength × PM_SliderControlThickness）：
/// 紧凑 16×20 / 普通 20×24（dstyle.cpp:2245-2249）。
pub fn slider_handle_size_for(mode: SizeMode) -> (f64, f64) {
    crate::sizemode::slider_handle_size(mode)
}

/// 滑条几何（随尺寸模式）：柄长/厚 + 行高。
///
/// T59 探针真值：`DSlider` 水平 sizeHint 高 32（普通）/ 28（紧凑），
/// 垂直宽 32 / 28；柄 = PM_SliderLength × PM_SliderControlThickness 20×24 / 16×20。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderMetrics {
    /// 手柄沿线长度（水平 = 宽，垂直 = 高）。
    pub handle_len: f64,
    /// 手柄横向厚度。
    pub thickness: f64,
    /// 滑条行高（cross 轴）。
    pub row_height: f64,
}

impl SliderMetrics {
    pub fn for_mode(mode: SizeMode) -> Self {
        let (handle_len, thickness) = crate::sizemode::slider_handle_size(mode);
        Self { handle_len, thickness, row_height: crate::sizemode::slider_row_height(mode) }
    }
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

/// 手柄在滑条内的沿线偏移（含 4px 边距；垂直方向 min 在下）。
pub fn slider_handle_offset(ratio: f64, length: f64, vertical: bool) -> f64 {
    slider_handle_offset_for(ratio, length, vertical, SLIDER_HANDLE_LENGTH)
}

/// [`slider_handle_offset`] 的可变柄长版本（尺寸模式切换柄长）。
pub fn slider_handle_offset_for(
    ratio: f64,
    length: f64,
    vertical: bool,
    handle_len: f64,
) -> f64 {
    let travel = (length - SLIDER_MARGIN * 2.0 - handle_len).max(0.0);
    let r = ratio.clamp(0.0, 1.0);
    let t = if vertical { 1.0 - r } else { r };
    SLIDER_MARGIN + (t * travel).round()
}

/// 刻度线 x 位置（相对滑条左缘；Qt SliderStrip：起点 14、段距 (w-28)/(n-1)）。
pub fn slider_tick_x(index: usize, count: usize, length: f64) -> f64 {
    if count <= 1 {
        return 14.0;
    }
    let step = (length - 28.0) / (count - 1) as f64;
    (14.0 + index as f64 * step).floor()
}

// ---------------------------------------------------------------------------
// 调色板辅助
// ---------------------------------------------------------------------------

fn role_color(p: &Palette, disabled: bool, role: Role) -> DtkColor {
    if disabled {
        p.q(ColorGroup::Disabled, role)
    } else {
        p.q(ColorGroup::Normal, role)
    }
}

fn ext_color(p: &Palette, disabled: bool, role: DRole) -> DtkColor {
    if disabled {
        p.d(ColorGroup::Disabled, role)
    } else {
        p.d(ColorGroup::Normal, role)
    }
}

/// 滑条轨道灰（adjustColor(ObviousBackground, alpha +15)）。
fn slider_track_color(p: &Palette, disabled: bool) -> DtkColor {
    adjust_color(ext_color(p, disabled, DRole::ObviousBackground), 0, 0, 0, 0, 0, 0, 15)
}

/// 刻度线色（adjustColor(ObviousBackground, alpha +20)）。
fn slider_tick_color(p: &Palette, disabled: bool) -> DtkColor {
    adjust_color(ext_color(p, disabled, DRole::ObviousBackground), 0, 0, 0, 0, 0, 0, 20)
}

fn slider_accent(p: &Palette, disabled: bool) -> DtkColor {
    role_color(p, disabled, Role::Highlight)
}

// ---------------------------------------------------------------------------
// SwitchButton（DSwitchButton）
// ---------------------------------------------------------------------------

/// `DSwitchButton`：受控开关。checked 由调用方持有，`on_change` 回传新值。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct SwitchButton {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
}

impl SwitchButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), label: None, checked: false, disabled: false, on_change: None }
    }

    /// 可访问名（DSwitchButton 无可见文本；缺省用 `dtk.a11y.switch`）。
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

impl RenderOnce for SwitchButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let (gw, gh) = switch_groove_size_for(mode);
        let (hw, hh) = switch_handle_size_for(mode);
        let radius = crate::sizemode::frame_radius(mode);
        let checked = self.checked;

        let groove_color = switch_groove_color(dark);
        let handle_color = if self.disabled {
            role_color(&p, true, if checked { Role::Highlight } else { Role::ButtonText })
        } else if checked {
            p.highlight()
        } else {
            switch_handle_off_color(dark)
        };
        // 静态绘制：未选贴轨道左缘，选中贴右缘（SE_SwitchButtonHandle moveLeft/moveRight）
        let hx = if checked { gw - hw } else { 0.0 };
        let a11y_id = a11y::id("switch", &self.id.to_string());
        let label = self
            .label
            .clone()
            .unwrap_or_else(|| a11y::label(a11y::KEY_SWITCH));

        div()
            .id(self.id)
            .a11y_role(a11y::Role::Switch)
            .a11y_id(a11y_id)
            .a11y_label(label)
            .a11y_toggled(checked)
            .relative()
            .w(px((gw + SWITCH_FOCUS_RESERVE * 2.0) as f32))
            .h(px((gh + SWITCH_FOCUS_RESERVE * 2.0) as f32))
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
                    .left(px(SWITCH_FOCUS_RESERVE as f32))
                    .top(px(SWITCH_FOCUS_RESERVE as f32))
                    .w(px(gw as f32))
                    .h(px(gh as f32))
                    .rounded(px(radius as f32))
                    .bg(groove_color.to_hsla()),
            )
            .child(
                div()
                    .absolute()
                    .left(px((SWITCH_FOCUS_RESERVE + hx) as f32))
                    .top(px(SWITCH_FOCUS_RESERVE as f32))
                    .w(px(hw as f32))
                    .h(px(hh as f32))
                    .rounded(px(radius as f32))
                    .bg(handle_color.to_hsla()),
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

/// 复选未选/半选边框色（Qt 1px AA 双描边实测值，探针 t39）。
///
/// chameleon 的未选指示器是 `drawBorder(WindowText, 1, 2)`：1px 笔宽对称落在
/// 设备像素边界上，左右各占 50% 覆盖；实测两张描边叠加后呈 2px 视觉边框。
/// 这里用内/外两层 1px 描边复现同样的覆盖：外层实测量纲同 `α=0.83` 覆盖率。
fn checkbox_border_color(dark: bool, disabled: bool, inner: bool) -> DtkColor {
    let alpha = match (dark, disabled, inner) {
        (false, false, _) => 147,
        (false, true, _) => 60,
        (true, false, false) => 147,
        (true, false, true) => 103,
        (true, true, false) => 42,
        (true, true, true) => 22,
    };
    if dark {
        DtkColor::from_rgba8(255, 255, 255, alpha)
    } else {
        DtkColor::from_rgba8(0, 0, 0, alpha)
    }
}

/// 复选框未选/半选指示器（16×16 圆角 2、双 1px 描边、半选 8×2 TextTitle 横线）。
fn checkbox_plain_indicator(
    p: &Palette,
    dark: bool,
    disabled: bool,
    partial: bool,
) -> impl IntoElement {
    let outer = checkbox_border_color(dark, disabled, false);
    let inner = checkbox_border_color(dark, disabled, true);
    let fill = if dark {
        DtkColor::rgba(0.0, 0.0, 0.0, 0.5)
    } else {
        DtkColor::rgba(0.0, 0.0, 0.0, 0.0)
    };
    let line = ext_color(p, disabled, DRole::TextTitle);
    let size = CHECKBOX_CHECKED_SIZE; // 18 画布：16 指示器 + 1px 外扩

    canvas(
        move |_, _, _| (),
        move |bounds, _, window, _| {
            let o = bounds.origin;
            // 深色主题内圈黑 50% 填充（chameleon drawRoundedRect adjusted(1,1,-1,-1)）
            window.paint_quad(quad(
                Bounds::new(
                    point(o.x + px(1.), o.y + px(1.)),
                    gpui_kit::size(px(CHECKBOX_INDICATOR_SIZE as f32), px(CHECKBOX_INDICATOR_SIZE as f32)),
                ),
                Corners::all(px(2.)),
                fill.to_hsla(),
                Edges::all(px(0.)),
                DtkColor::rgba(0., 0., 0., 0.).to_hsla(),
                BorderStyle::default(),
            ));
            // 外层 1px
            window.paint_quad(quad(
                Bounds::new(
                    point(o.x + px(1.), o.y + px(1.)),
                    gpui_kit::size(px(CHECKBOX_INDICATOR_SIZE as f32), px(CHECKBOX_INDICATOR_SIZE as f32)),
                ),
                Corners::all(px(2.)),
                DtkColor::rgba(0., 0., 0., 0.).to_hsla(),
                Edges::all(px(1.)),
                outer.to_hsla(),
                BorderStyle::default(),
            ));
            // 内层 1px（与 Qt 双描边覆盖叠加后等价 2px）
            window.paint_quad(quad(
                Bounds::new(
                    point(o.x + px(2.), o.y + px(2.)),
                    gpui_kit::size(px(14.), px(14.)),
                ),
                Corners::all(px(1.5)),
                DtkColor::rgba(0., 0., 0., 0.).to_hsla(),
                Edges::all(px(1.)),
                inner.to_hsla(),
                BorderStyle::default(),
            ));
            if partial {
                // 8×2 横线居中（探针实测 x=5..12、y=8..9）
                window.paint_quad(quad(
                    Bounds::new(point(o.x + px(5.), o.y + px(8.)), gpui_kit::size(px(8.), px(2.))),
                    Corners::all(px(0.)),
                    line.to_hsla(),
                    Edges::all(px(0.)),
                    DtkColor::rgba(0., 0., 0., 0.).to_hsla(),
                    BorderStyle::default(),
                ));
            }
        },
    )
    .size(px(size as f32))
}

/// 复选框勾选态 18×18 图标（Highlight 圆角盒 + 白/黑对勾）。
///
/// 真值：主题 `checked` DCI 图标（20×20 蒙版）按 18×18 平滑缩放绘制，圆角盒
/// 视觉上仅占 16×16（画布内偏 1px、半径 3），对勾尾部越出盒顶到右上角；
/// 描边 1.7px、浅色主题白 88% / 深色主题黑，盒色 = Highlight（禁用取 Disabled 组）。
fn checkbox_checked_indicator(p: &Palette, dark: bool, disabled: bool) -> impl IntoElement {
    let accent = slider_accent(p, disabled);
    let mark = if dark {
        DtkColor::from_rgba8(0, 0, 0, 240)
    } else {
        DtkColor::from_rgba8(255, 255, 255, 225)
    };
    let size = CHECKBOX_CHECKED_SIZE;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let o = bounds.origin;
            // DCI 图标按 20→18 平滑缩放，盒体实际约 17×17 @ (0,0.5)，半径 4；
            // 用 path 填充（quad 的圆角在 18px 尺寸下几乎不外扩，path 才有真 AA）。
            let bx = o.x + px(0.5);
            let by = o.y + px(0.5);
            let (bw, bh, br) = (px(17.), px(17.), px(5.));
            let mut box_path = PathBuilder::fill();
            box_path.move_to(point(bx + br, by));
            box_path.line_to(point(bx + bw - br, by));
            box_path.arc_to(point(br, br), px(0.), false, true, point(bx + bw, by + br));
            box_path.line_to(point(bx + bw, by + bh - br));
            box_path.arc_to(point(br, br), px(0.), false, true, point(bx + bw - br, by + bh));
            box_path.line_to(point(bx + br, by + bh));
            box_path.arc_to(point(br, br), px(0.), false, true, point(bx, by + bh - br));
            box_path.line_to(point(bx, by + br));
            box_path.arc_to(point(br, br), px(0.), false, true, point(bx + br, by));
            box_path.close();
            if let Ok(path) = box_path.build() {
                window.paint_path(path, accent.to_hsla());
            }
            let mut path = PathBuilder::stroke(px(1.6));
            path.move_to(point(o.x + px(3.5), o.y + px(9.0)));
            path.line_to(point(o.x + px(6.5), o.y + px(12.5)));
            path.line_to(point(o.x + px(15.5), o.y + px(0.5)));
            if let Ok(path) = path.build() {
                window.paint_path(path, mark.to_hsla());
            }
        },
    )
    .size(px(size as f32))
}

impl RenderOnce for CheckBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let p = cx.dtk_palette().clone();
        let checked = self.state == TriState::Checked;
        let partial = self.state == TriState::PartiallyChecked;
        let disabled = self.disabled;

        let indicator = div()
            .relative()
            .size(px(CHECKBOX_CHECKED_SIZE as f32))
            .child(if checked {
                checkbox_checked_indicator(&p, dark, disabled).into_any_element()
            } else {
                checkbox_plain_indicator(&p, dark, disabled, partial).into_any_element()
            });

        let text_color = role_color(&p, disabled, Role::WindowText);
        let toggled = match self.state {
            TriState::Checked => a11y::Toggled::True,
            TriState::PartiallyChecked => a11y::Toggled::Mixed,
            TriState::Unchecked => a11y::Toggled::False,
        };
        let a11y_id = a11y::id("checkbox", &self.id.to_string());
        let label = self.label.clone();
        let a11y_label = label
            .clone()
            .unwrap_or_else(|| a11y::label(a11y::KEY_CHECKBOX));

        div()
            .id(self.id)
            .a11y_role(a11y::Role::CheckBox)
            .a11y_id(a11y_id)
            .a11y_label(a11y_label)
            .aria_toggled(toggled)
            .flex()
            .items_center()
            .h(px(SELECTOR_ROW_HEIGHT as f32))
            .pl(px((SELECTOR_LEFT_INSET - 1.0) as f32))
            .when(disabled, |d| d.cursor_default())
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .when_some(self.on_change, |d, cb| {
                        d.on_click(move |_, w, cx| cb(&!checked, w, cx))
                    })
            })
            .child(indicator)
            .children(label.map(|l| {
                div()
                    .ml(px((SELECTOR_SPACING - 2.0) as f32))
                    .text_size(px(16.))
                    .text_color(text_color.to_hsla())
                    .child(l)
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

/// 单选指示器：选中 = 16 实心圆环（内圆 8 白/黑）；未选 = 1px WindowText 圆环。
fn radio_indicator(p: &Palette, dark: bool, disabled: bool, checked: bool) -> impl IntoElement {
    let accent = slider_accent(p, disabled);
    // 禁用圆环实测（探针 t39）：1px 笔宽 50% 覆盖下 light 需 α120、dark 需 α42，
    // 与 Disabled 组 WindowText 的合成结果不同（Qt 侧 alpha 处理见 known-issues）。
    let border = if disabled {
        if dark {
            DtkColor::from_rgba8(255, 255, 255, 42)
        } else {
            DtkColor::from_rgba8(0, 0, 0, 120)
        }
    } else {
        role_color(p, disabled, Role::WindowText)
    };
    let inner = if dark {
        DtkColor::rgba(0.0, 0.0, 0.0, 1.0)
    } else {
        DtkColor::rgba(1.0, 1.0, 1.0, 1.0)
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let o = bounds.origin;
            let c = (RADIO_INDICATOR_SIZE / 2.0) as f32;
            let center = point(o.x + px(c), o.y + px(c));
            if checked {
                // 外圆 Highlight 实心（padding = ceil(16/2/2) = 4 → 内圆 8）
                let mut outer = PathBuilder::fill();
                outer.move_to(point(center.x - px(8.), center.y));
                outer.arc_to(point(px(8.), px(8.)), px(0.), false, true, point(center.x + px(8.), center.y));
                outer.arc_to(point(px(8.), px(8.)), px(0.), false, true, point(center.x - px(8.), center.y));
                outer.close();
                if let Ok(path) = outer.build() {
                    window.paint_path(path, accent.to_hsla());
                }
                let mut hole = PathBuilder::fill();
                hole.move_to(point(center.x - px(4.), center.y));
                hole.arc_to(point(px(4.), px(4.)), px(0.), false, true, point(center.x + px(4.), center.y));
                hole.arc_to(point(px(4.), px(4.)), px(0.), false, true, point(center.x - px(4.), center.y));
                hole.close();
                if let Ok(path) = hole.build() {
                    window.paint_path(path, inner.to_hsla());
                }
            } else {
                // 内圆填充（dark 黑 50%），再画 1px WindowText 圆环（内缩 1px，半径 7）
                let fill = if dark {
                    DtkColor::rgba(0.0, 0.0, 0.0, 0.5)
                } else {
                    DtkColor::rgba(0.0, 0.0, 0.0, 0.0)
                };
                let mut disc = PathBuilder::fill();
                disc.move_to(point(center.x - px(7.), center.y));
                disc.arc_to(point(px(7.), px(7.)), px(0.), false, true, point(center.x + px(7.), center.y));
                disc.arc_to(point(px(7.), px(7.)), px(0.), false, true, point(center.x - px(7.), center.y));
                disc.close();
                if let Ok(path) = disc.build() {
                    window.paint_path(path, fill.to_hsla());
                }
                let mut ring = PathBuilder::stroke(px(1.));
                ring.move_to(point(center.x - px(7.), center.y));
                ring.arc_to(point(px(7.), px(7.)), px(0.), false, true, point(center.x + px(7.), center.y));
                ring.arc_to(point(px(7.), px(7.)), px(0.), false, true, point(center.x - px(7.), center.y));
                ring.close();
                if let Ok(path) = ring.build() {
                    window.paint_path(path, border.to_hsla());
                }
            }
        },
    )
    .size(px(RADIO_INDICATOR_SIZE as f32))
}

impl RenderOnce for RadioButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let p = cx.dtk_palette().clone();
        let disabled = self.disabled;
        let text_color = role_color(&p, disabled, Role::WindowText);

        let indicator = radio_indicator(&p, dark, disabled, self.checked);
        let checked = self.checked;
        let a11y_id = a11y::id("radio", &self.id.to_string());
        let label = self.label.clone();
        let a11y_label = label
            .clone()
            .unwrap_or_else(|| a11y::label(a11y::KEY_RADIO));

        div()
            .id(self.id)
            .a11y_role(a11y::Role::RadioButton)
            .a11y_id(a11y_id)
            .a11y_label(a11y_label)
            .a11y_toggled(checked)
            .flex()
            .items_center()
            .h(px(SELECTOR_ROW_HEIGHT as f32))
            .pl(px(SELECTOR_LEFT_INSET as f32))
            .when(disabled, |d| d.cursor_default())
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .when_some(self.on_change, |d, cb| {
                        d.on_click(move |_, w, cx| cb(&true, w, cx))
                    })
            })
            .child(indicator)
            .children(label.map(|l| {
                div()
                    .ml(px((SELECTOR_SPACING - 1.0) as f32))
                    .text_size(px(16.))
                    .text_color(text_color.to_hsla())
                    .child(l)
            }))
    }
}

// ---------------------------------------------------------------------------
// Slider（DSlider，自绘：虚线槽 + 圆角/尖角柄 + 刻度 + 左右图标）
// ---------------------------------------------------------------------------

/// 滑条方向。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SliderOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// 拖拽载荷（gpui 拖动需要 Render 视图作载荷）。
#[derive(Clone)]
struct SliderDrag(ElementId);

impl Render for SliderDrag {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

/// `DSlider`：滑条（自绘 DTK 视觉；行为 = 按下/拖拽绝对定位）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct Slider {
    id: ElementId,
    state: Entity<SliderState>,
    label: Option<SharedString>,
    orientation: SliderOrientation,
    length: f64,
    ticks: usize,
    icons: bool,
    disabled: bool,
}

impl Slider {
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            id: ElementId::from(("dtk-slider", state.entity_id())),
            state: state.clone(),
            label: None,
            orientation: SliderOrientation::Horizontal,
            length: 200.0,
            ticks: 0,
            icons: false,
            disabled: false,
        }
    }

    /// 可访问名（滑条无可见文本；缺省用 `dtk.a11y.slider`）。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn vertical(mut self) -> Self {
        self.orientation = SliderOrientation::Vertical;
        self
    }

    /// 滑条行程区长度（水平 = 宽，垂直 = 高；不含左右图标）。
    pub fn length(mut self, length: f64) -> Self {
        self.length = length;
        self
    }

    /// 下方/右侧刻度线条数（0 = 无刻度；DSlider::setBelowTicks 的 7 档）。
    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = count;
        self
    }

    /// 水平滑条左右各加一个 16px 图标按钮（emblem-remove / emblem-added）。
    pub fn icons(mut self, icons: bool) -> Self {
        self.icons = icons;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn handle_along(&self, ratio: f64, metrics: SliderMetrics) -> f64 {
        slider_handle_offset_for(
            ratio,
            self.length,
            self.orientation == SliderOrientation::Vertical,
            metrics.handle_len,
        )
    }

    /// 控件整体尺寸（含左右图标 / 刻度条带），普通模式。
    pub fn outer_size(&self) -> (f64, f64) {
        self.outer_size_for(SizeMode::Normal)
    }

    /// 控件整体尺寸（含左右图标 / 刻度条带），按尺寸模式取行高。
    pub fn outer_size_for(&self, mode: SizeMode) -> (f64, f64) {
        let row_height = crate::sizemode::slider_row_height(mode);
        match self.orientation {
            SliderOrientation::Horizontal => {
                let icons = if self.icons { SLIDER_ICON_SIZE * 2.0 } else { 0.0 };
                let strip = if self.ticks > 0 { SLIDER_TICK_STRIP_HEIGHT } else { 0.0 };
                (self.length + icons, row_height + strip)
            }
            SliderOrientation::Vertical => (row_height, self.length),
        }
    }
}

impl RenderOnce for Slider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let metrics = SliderMetrics::for_mode(mode);
        let disabled = self.disabled;
        let vertical = self.orientation == SliderOrientation::Vertical;
        let ratio = self.state.read(cx).percentage().end.clamp(0.0, 1.0) as f64;
        let handle_along = self.handle_along(ratio, metrics);
        let length = self.length;
        let has_ticks = self.ticks > 0;
        let has_icons = self.icons && !vertical;
        // 行程区起点 = 左侧一个图标宽（16）；外框两侧各一个图标（outer_size 已加 32）。
        let icons_w = if has_icons { SLIDER_ICON_SIZE } else { 0.0 };
        let (outer_w, outer_h) = self.outer_size_for(mode);

        let shade = slider_track_color(&p, disabled);
        let accent = slider_accent(&p, disabled);
        let tick_color = slider_tick_color(&p, disabled);
        let tick_count = self.ticks;
        let icon_color = DtkColor::from_rgba8(
            SLIDER_ICON_COLOR.0,
            SLIDER_ICON_COLOR.1,
            SLIDER_ICON_COLOR.2,
            255,
        );

        // 拖拽/点击坐标映射用的行程区 bounds（prepaint 记录）
        let area_bounds: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
        let area_bounds_prepaint = area_bounds.clone();
        let area_bounds_down = area_bounds.clone();
        let area_bounds_move = area_bounds.clone();
        let state_down = self.state.clone();
        let state_move = self.state.clone();
        // 拖拽载荷 id 必须逐实例唯一（含方向/行程/刻度/图标）：gpui 的
        // DragMoveEvent 会派发给全部同型 handler（非光标命中式），同 state
        // 的多根滑条（gallery 里 plain/icons 共用、ticks/vertical 共用）若共用
        // id，拖 A 时 B 的 handler 也会按自己的轴映射写共享 state——表现为
        // 「垂直滑条水平拖也会动」。区域 id（area-*）本就逐实例唯一，直接复用。
        let drag_id = ElementId::from((
            self.id.clone(),
            SharedString::from(format!(
                "drag-{:?}-{}-{}-{}",
                self.orientation, length as i32, self.ticks, self.icons
            )),
        ));
        let drag_id_move = drag_id.clone();

        let a11y_id = a11y::id("slider", &self.id.to_string());
        let a11y_label = self
            .label
            .clone()
            .unwrap_or_else(|| a11y::label(a11y::KEY_SLIDER));
        let (value, min, max) = {
            let state = self.state.read(cx);
            (
                f64::from(state.value().end()),
                f64::from(state.min_value()),
                f64::from(state.max_value()),
            )
        };

        let mut area = div()
            .id(ElementId::from((
                self.id.clone(),
                SharedString::from(format!(
                    "area-{:?}-{}-{}-{}",
                    self.orientation, length as i32, self.ticks, self.icons
                )),
            )))
            .a11y_role(a11y::Role::Slider)
            .a11y_id(a11y_id)
            .a11y_label(a11y_label)
            .aria_orientation(if vertical {
                gpui_kit::Orientation::Vertical
            } else {
                gpui_kit::Orientation::Horizontal
            })
            .aria_numeric_value(value)
            .aria_min_numeric_value(min)
            .aria_max_numeric_value(max)
            .relative()
            .w(px(if vertical { metrics.row_height } else { length } as f32))
            .h(px(if vertical { length } else { metrics.row_height } as f32))
            .child(
                canvas(
                    move |bounds, _, _| {
                        area_bounds_prepaint.set(bounds);
                    },
                    move |bounds, _, window, _| {
                        let o = bounds.origin;
                        let colored = !has_ticks;
                        let center = handle_along + metrics.handle_len / 2.0;
                        // 槽两端各让出柄长/2（chameleon CC_Slider：实色段起点 =
                        // groove.left + rectHandle.width/2，灰段终点 = groove.right −
                        // rectHandle.width/2；T63 官方示例垂直柄实测：灰段顶 =
                        // groove.top + 10、柄下无槽）。
                        let half = metrics.handle_len / 2.0;
                        if vertical {
                            // 下段（min 端，锚定底部）highlight；上段（锚定顶部）灰；
                            // 带刻度时下段也灰（chameleon `_d_dtk_sldier_across` 分支）。
                            paint_groove_segment(
                                window,
                                o,
                                center,
                                length - SLIDER_MARGIN - half,
                                true,
                                true,
                                metrics.row_height,
                                if colored { accent } else { shade },
                            );
                            paint_groove_segment(
                                window,
                                o,
                                SLIDER_MARGIN + half,
                                center,
                                true,
                                false,
                                metrics.row_height,
                                shade,
                            );
                        } else {
                            paint_groove_segment(
                                window,
                                o,
                                SLIDER_MARGIN + half,
                                center,
                                false,
                                false,
                                metrics.row_height,
                                if colored { accent } else { shade },
                            );
                            paint_groove_segment(
                                window,
                                o,
                                center,
                                length - SLIDER_MARGIN - half,
                                false,
                                true,
                                metrics.row_height,
                                shade,
                            );
                        }
                        paint_handle(window, o, handle_along, vertical, has_ticks, accent, metrics);
                    },
                )
                .absolute()
                .left_0()
                .top_0()
                .size_full(),
            );

        if !disabled {
            let orientation = self.orientation;
            area = area
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                    update_slider_from_position(
                        &state_down,
                        orientation,
                        length,
                        metrics.handle_len,
                        event.position,
                        area_bounds_down.get(),
                        window,
                        cx,
                    );
                })
                .on_drag(SliderDrag(drag_id.clone()), |drag, _, _, cx| {
                    cx.stop_propagation();
                    cx.new(|_| drag.clone())
                })
                .on_drag_move(move |event: &DragMoveEvent<SliderDrag>, window, cx| {
                    if event.drag(cx).0 != drag_id_move {
                        return;
                    }
                    let bounds = area_bounds_move.get();
                    update_slider_from_position(
                        &state_move,
                        orientation,
                        length,
                        metrics.handle_len,
                        event.event.position,
                        bounds,
                        window,
                        cx,
                    );
                });
        }

        // 刻度条带（水平下方 33px，垂直右侧未实现——collections 只用水平刻度）
        let ticks_layer = (has_ticks && !vertical).then(|| {
            div()
                .absolute()
                .left_0()
                .top(px(metrics.row_height as f32))
                .w(px(length as f32))
                .h(px(SLIDER_TICK_STRIP_HEIGHT as f32))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let o = bounds.origin;
                            for i in 0..tick_count {
                                let x = slider_tick_x(i, tick_count, length);
                                let b = Bounds::new(
                                    point(o.x + px(x as f32), o.y),
                                    gpui_kit::size(px(1.), px(SLIDER_TICK_LENGTH as f32)),
                                );
                                window.paint_quad(fill(b, tick_color.to_hsla()));
                            }
                        },
                    )
                    .size_full(),
                )
        });

        let icon = |kind: i32, left: bool| {
            let state = self.state.clone();
            let disabled = self.disabled;
            let step = (self.state.read(cx).max_value() - self.state.read(cx).min_value()) / 10.0;
            div()
                .id(ElementId::from((
                    self.id.clone(),
                    SharedString::from(if left { "icon-left" } else { "icon-right" }),
                )))
                .absolute()
                .left(px(if left { 0.0 } else { (outer_w - SLIDER_ICON_SIZE) as f32 }))
                .top(px(((metrics.row_height - SLIDER_ICON_SIZE) / 2.0) as f32))
                .size(px(SLIDER_ICON_SIZE as f32))
                .when(!disabled, |d| {
                    d.cursor_pointer().on_click(move |_, window, cx| {
                        let current = state.read(cx).value().end();
                        let next = current + step * kind as f32;
                        state.update(cx, |s, cx| s.set_value(next, window, cx));
                    })
                })
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let o = bounds.origin;
                            let c = SLIDER_ICON_SIZE / 2.0;
                            let center = point(o.x + px(c as f32), o.y + px(c as f32));
                            let r = 7.0f32;
                            let mut circ = PathBuilder::fill();
                            circ.move_to(point(center.x - px(r), center.y));
                            circ.arc_to(point(px(r), px(r)), px(0.), false, true, point(center.x + px(r), center.y));
                            circ.arc_to(point(px(r), px(r)), px(0.), false, true, point(center.x - px(r), center.y));
                            circ.close();
                            if let Ok(path) = circ.build() {
                                window.paint_path(path, icon_color.to_hsla());
                            }
                            let white = DtkColor::rgba(1.0, 1.0, 1.0, 1.0).to_hsla();
                            // 横杠 8×2（y 7..9）
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(center.x - px(4.), center.y - px(1.)),
                                    gpui_kit::size(px(8.), px(2.)),
                                ),
                                white,
                            ));
                            if kind > 0 {
                                // 竖杠 2×8（x 7..9）
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(center.x - px(1.), center.y - px(4.)),
                                        gpui_kit::size(px(2.), px(8.)),
                                    ),
                                    white,
                                ));
                            }
                        },
                    )
                    .size_full(),
                )
        };

        div()
            .relative()
            .w(px(outer_w as f32))
            .h(px(outer_h as f32))
            .child(
                div()
                    .absolute()
                    .left(px(icons_w as f32))
                    .top_0()
                    .child(area),
            )
            .when_some(ticks_layer, |d, layer| {
                d.child(
                    div()
                        .absolute()
                        .left(px(icons_w as f32))
                        .top_0()
                        .child(layer),
                )
            })
            .when(has_icons, |d| d.child(icon(-1, true)).child(icon(1, false)))
            .into_any_element()
    }
}

/// 画一段虚线轨道（a→b 沿主轴；`from_right` 时锚定 b 端）。
fn paint_groove_segment(
    window: &mut Window,
    origin: Point<Pixels>,
    a: f64,
    b: f64,
    vertical: bool,
    from_right: bool,
    row_height: f64,
    color: DtkColor,
) {
    if b <= a {
        return;
    }
    let thick = SLIDER_GROOVE_HEIGHT;
    // 水平槽真值行 14..17；垂直槽列 13..16（Qt 垂直绘制少 1px 取整）。
    let cross = row_height / 2.0 - thick / 2.0 - if vertical { 1.0 } else { 0.0 };
    // 虚线相位锚定：右侧段从 b 往下，左侧段从 a 往上（T39 修：原 p=b 导致
    // from_right=false 的分段永不绘制，垂直上段/水平左段全丢）。
    let mut p = if from_right { b } else { a };
    loop {
        let (s, e) = if from_right { (p - 2.0, p) } else { (p, p + 2.0) };
        let s = s.max(a);
        let e = e.min(b);
        if e > s {
            let bounds = if vertical {
                Bounds::new(
                    point(origin.x + px(cross as f32), origin.y + px(s as f32)),
                    gpui_kit::size(px(thick as f32), px((e - s) as f32)),
                )
            } else {
                Bounds::new(
                    point(origin.x + px(s as f32), origin.y + px(cross as f32)),
                    gpui_kit::size(px((e - s) as f32), px(thick as f32)),
                )
            };
            window.paint_quad(fill(bounds, color.to_hsla()));
        }
        if from_right {
            if p - 3.0 < a {
                break;
            }
            p -= 3.0;
        } else {
            if p + 3.0 > b {
                break;
            }
            p += 3.0;
        }
    }
}

/// 画手柄（圆角矩形 / 带刻度尖角）。
fn paint_handle(
    window: &mut Window,
    origin: Point<Pixels>,
    along: f64,
    vertical: bool,
    ticks: bool,
    color: DtkColor,
    metrics: SliderMetrics,
) {
    let len = metrics.handle_len;
    let thick = metrics.thickness;
    let radius = 8.0;
    // 垂直柄 24 宽 × 20 高（水平 20×24 互换），水平方向留 margin 4。
    let (left, top, w, h) = if vertical {
        (SLIDER_MARGIN, along, thick, len)
    } else {
        (along, SLIDER_MARGIN, len, thick)
    };
    let x = origin.x + px(left as f32);
    let y = origin.y + px(top as f32);

    if !ticks || vertical {
        window.paint_quad(quad(
            Bounds::new(point(x, y), gpui_kit::size(px(w as f32), px(h as f32))),
            Corners::all(px(radius as f32)),
            color.to_hsla(),
            Edges::all(px(0.)),
            DtkColor::rgba(0., 0., 0., 0.).to_hsla(),
            BorderStyle::default(),
        ));
        return;
    }

    // 水平尖角柄（刻度在下方）：上半 2r 圆角矩形 + 底部收口三角。
    // chameleonstyle drawSliderHandle TicksBelow 多边形：直边段 = top+r .. thick−r，
    // 尖点在 (center.x, thick)——收口从 thick−r 起（T63 官方示例 4x 放大逐像素复核：
    // 直边长、尖尾短；原实现自 y+r 收口导致柄圆钝、尾巴过长）。
    let taper_top = thick - radius;
    window.paint_quad(quad(
        Bounds::new(point(x, y), gpui_kit::size(px(len as f32), px((radius * 2.0) as f32))),
        Corners {
            top_left: px(radius as f32),
            top_right: px(radius as f32),
            bottom_left: px(0.),
            bottom_right: px(0.),
        },
        color.to_hsla(),
        Edges::all(px(0.)),
        DtkColor::rgba(0., 0., 0., 0.).to_hsla(),
        BorderStyle::default(),
    ));
    let mut tri = PathBuilder::fill();
    tri.move_to(point(x, y + px(taper_top as f32)));
    tri.line_to(point(x + px(len as f32), y + px(taper_top as f32)));
    tri.line_to(point(x + px((len / 2.0) as f32), y + px(thick as f32)));
    tri.close();
    if let Ok(path) = tri.build() {
        window.paint_path(path, color.to_hsla());
    }
}

/// 由窗口坐标更新滑条值（Qt：柄心行程 [margin+len/2, length-margin-len/2]）。
fn update_slider_from_position(
    state: &Entity<SliderState>,
    orientation: SliderOrientation,
    length: f64,
    handle_len: f64,
    position: Point<Pixels>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let travel = (length - SLIDER_MARGIN * 2.0 - handle_len).max(1.0);
    let ratio = match orientation {
        SliderOrientation::Horizontal => {
            (f64::from(position.x - bounds.origin.x) - (SLIDER_MARGIN + handle_len / 2.0)) / travel
        }
        SliderOrientation::Vertical => {
            ((length - SLIDER_MARGIN - handle_len / 2.0)
                - f64::from(position.y - bounds.origin.y))
                / travel
        }
    }
    .clamp(0.0, 1.0);
    state.update(cx, |s, cx| {
        let min = s.min_value();
        let max = s.max_value();
        let step = s.step_value();
        let mut value = min + (max - min) * ratio as f32;
        if step > 0.0 && step.is_finite() {
            value = min + ((value - min) / step).round() * step;
        }
        s.set_value(value, window, cx);
    });
}

/// 水平滑条的便捷构造（旧 API 兼容）。
pub fn slider(state: &Entity<SliderState>) -> Slider {
    Slider::new(state)
}

/// 图标引用标记（DtkIcon 在本模块暂未直接使用；保留导入一致性）。
#[allow(dead_code)]
fn _icon_marker(_: icons::DtkIcon) {}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_geometry_matches_qt_static_path() {
        // 普通轨道 50×24 / 可见柄 25×24；紧凑 40×20 / 20×20
        assert_eq!(switch_groove_size_for(SizeMode::Normal), (50.0, 24.0));
        assert_eq!(switch_handle_size_for(SizeMode::Normal), (25.0, 24.0));
        assert_eq!(switch_groove_size_for(SizeMode::Compact), (40.0, 20.0));
        assert_eq!(switch_handle_size_for(SizeMode::Compact), (20.0, 20.0));
        // 整体 = 轨道 + 4px focus 预留
        assert_eq!(switch_button_size_for(SizeMode::Normal), (58.0, 32.0));
        // 轨道宽 = PM 柄宽 × 5/3
        let (gw, _) = switch_groove_size_for(SizeMode::Normal);
        let (pm_w, _) = crate::sizemode::switch_button_handle_size(SizeMode::Normal);
        assert!((gw - pm_w * 5.0 / 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn switch_colors_truth() {
        // 轨道：light 黑 20% / dark 白 20%
        assert_eq!(switch_groove_color(false).to_hex(), "#00000033");
        assert_eq!(switch_groove_color(true).to_hex(), "#FFFFFF33");
        // 柄未选中：ButtonText 70%
        assert_eq!(switch_handle_off_color(false).to_hex(), "#000000B2");
        assert_eq!(switch_handle_off_color(true).to_hex(), "#FFFFFFB2");
    }

    #[test]
    fn selector_indicator_sizes() {
        assert_eq!(CHECKBOX_INDICATOR_SIZE, 16.0);
        assert_eq!(RADIO_INDICATOR_SIZE, 16.0);
        assert_eq!(CHECKBOX_CHECKED_SIZE, 18.0);
        assert_eq!(SELECTOR_ROW_HEIGHT, 28.0);
        assert_eq!(SELECTOR_SPACING, 9.0);
        assert_eq!(SELECTOR_LEFT_INSET, 4.0);
    }

    #[test]
    fn slider_metrics() {
        assert_eq!(SLIDER_GROOVE_HEIGHT, 4.0);
        assert_eq!(slider_handle_size(), (20.0, 24.0));
        assert_eq!(SLIDER_ROW_HEIGHT, 32.0);
        // PM_SliderLength / PM_SliderControlThickness 随尺寸模式
        assert_eq!(slider_handle_size_for(SizeMode::Compact), (16.0, 20.0));
        assert_eq!(slider_handle_size_for(SizeMode::Normal), (20.0, 24.0));
    }

    #[test]
    fn slider_handle_offset_matches_qt() {
        // 479 宽、值 0 → 偏移 4；值 1 → 4 + (479-28)
        assert_eq!(slider_handle_offset(0.0, 479.0, false), 4.0);
        assert_eq!(slider_handle_offset(1.0, 479.0, false), 455.0);
        // 垂直：值 0 在底部（283 - 28）
        assert_eq!(slider_handle_offset(0.0, 283.0, true), 259.0);
        assert_eq!(slider_handle_offset(1.0, 283.0, true), 4.0);
        // 50% → round(0.5*451)=226 → 230（Qt 探针 232 用 max=99 的 50/99）
        assert_eq!(slider_handle_offset(0.5, 479.0, false), 230.0);
    }

    #[test]
    fn slider_tick_positions_match_qt_strip() {
        // 507 宽 7 档：14, 93, 173, 253, 333, 413, 493（Qt 非 AA 线取 floor）
        assert_eq!(slider_tick_x(0, 7, 507.0), 14.0);
        assert_eq!(slider_tick_x(1, 7, 507.0), 93.0);
        assert_eq!(slider_tick_x(2, 7, 507.0), 173.0);
        assert_eq!(slider_tick_x(3, 7, 507.0), 253.0);
        assert_eq!(slider_tick_x(4, 7, 507.0), 333.0);
        assert_eq!(slider_tick_x(5, 7, 507.0), 413.0);
        assert_eq!(slider_tick_x(6, 7, 507.0), 493.0);
    }

    #[test]
    fn slider_ratio_mapping() {
        assert_eq!(slider_ratio(0.0, 0.0, 100.0), 0.0);
        assert_eq!(slider_ratio(50.0, 0.0, 100.0), 0.5);
        assert_eq!(slider_ratio(100.0, 0.0, 100.0), 1.0);
        assert_eq!(slider_ratio(150.0, 0.0, 100.0), 1.0);
        assert_eq!(slider_ratio(-10.0, 0.0, 100.0), 0.0);
        assert_eq!(slider_ratio(5.0, 5.0, 5.0), 0.0);
    }

    #[test]
    fn slider_tick_positions_include_ends() {
        let ticks = slider_tick_positions(0.0, 100.0, 25.0);
        assert_eq!(ticks, vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        let ticks = slider_tick_positions(0.0, 100.0, 30.0);
        assert_eq!(ticks.len(), 5);
        assert_eq!(*ticks.last().unwrap(), 1.0);
        assert_eq!(slider_tick_positions(0.0, 100.0, 0.0), vec![0.0]);
    }

    #[test]
    fn slider_snap_to_ticks() {
        assert_eq!(slider_snap(47.0, 0.0, 100.0, 25.0), 50.0);
        assert_eq!(slider_snap(12.0, 0.0, 100.0, 25.0), 0.0);
        assert_eq!(slider_snap(120.0, 0.0, 100.0, 25.0), 100.0);
        assert_eq!(slider_snap(47.0, 0.0, 100.0, 0.0), 47.0);
    }

    #[test]
    fn tri_state_roundtrip() {
        assert_eq!(TriState::from(true), TriState::Checked);
        assert_eq!(TriState::from(false), TriState::Unchecked);
        assert_ne!(TriState::PartiallyChecked, TriState::Checked);
        assert_eq!(TriState::default(), TriState::Unchecked);
    }

    #[test]
    fn icon_marker_compiles() {
        let icon = icons::DtkIcon::from_theme("search");
        assert_eq!(f64::from(icon.icon_size()), 16.0);
    }
}
