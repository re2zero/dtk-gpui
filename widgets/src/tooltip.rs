//! DTK 浮层族（T20）——DArrowRectangle 带尖角 popup + DToolTip 提示。
//!
//! 真值来源：
//! - `dtkwidget/src/widgets/darrowrectangle.cpp` + `private/darrowrectangle_p.h`
//! - `dtkwidget/src/widgets/dtooltip.cpp` / `dtiplabel.cpp` / `dstyle.cpp`
//!   （PM_FrameRadius / PM_ToolTipLabelWidth）
//! - 本机 DTK 6.7 oracle：collections DToolTip 页的两个样例都是
//!   `DArrowRectangle(ArrowBottom, FloatWidget)`（父窗口内子控件）：
//!   内容 90×40 → body 100×50 + 圆角箭头；内容 300×300 → body 310×310；
//!   content 相对 body 的偏移 = margin（箭头在 Bottom）。
//!   屏上 DToolTip 实际是 Qt 的 `QTipLabel`（`QToolTip::showText`）：
//!   应用字体 16px（不绑 DFontSizeManager）、TextTips 60%、宽 = advance + 6、
//!   高 = fontMetrics().height() + 4（实测 86×28 / 150×28），圆角 8/6、
//!   1px rgba(0,0,0,25) 描边与阴影由 dxcb 平台窗口绘制。
//!
//! 像素规格（默认值抄自 `darrowrectangle_p.h`）：
//! - 圆角 radius 3（`m_radius`，负数才回落到 PM_TopLevelWindowRadius 18）；
//! - 箭头 Top/Bottom 宽 12 × 高 8，Left/Right 16 × 16
//!   （构造函数按方向改 m_arrowWidth/Height）；圆角箭头样式改为 40 × 24；
//! - margin 5；边框 1px `QColor(0,0,0,255*0.1)` = rgba(0,0,0,25)；
//! - 阴影 blur 20、offset (0,5)、颜色 rgba(0,0,0,0.1)（FloatWidget 的
//!   QGraphicsDropShadowEffect 同值）；
//! - 四向路径：body 为圆角矩形，箭头侧挖出三角（`radiusArrowStyleEnable`
//!   时为三次贝塞尔圆角箭头，控制点抄自 C++）；Left/Right 只在远离箭头的
//!   两角做圆角，Top/Bottom 四角都圆。
//!
//! 实现取舍：
//! - FloatWidget 的阴影是控件内的 QGraphicsDropShadowEffect（高斯 blur 20，
//!   实测 σ≈blur/4、边缘可见 α≈color/2、~8px 衰减）；gpui 没有路径模糊 →
//!   用高斯 CDF 标定的分层描边近似（见 [`arrow_shadow_layers`]）。body 四周
//!   预留 [`ARROW_SHADOW_BLEED`] 透明边距容纳阴影（否则会被元素 content
//!   mask 裁掉）。
//! - 1px 描边：Qt 的笔居中于路径 → 相邻两像素各 50% 覆盖（边界像素 235）；
//!   gpui 的 1px 描边只染满一列 → 用有效 α 13 画（见
//!   [`ARROW_BORDER_ALPHA_EFFECTIVE`]）。
//! - `setLeftRightRadius`（左右箭头时的另一套圆角分支）未实现（DTK 默认关闭，
//!   collections 示例未用）。

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, point, px, AnyElement, App, ElementId, Entity, IntoElement,
    PathBuilder, RenderOnce, SharedString, TextAlign, Window,
};

use theme::color::DtkColor;
use theme::ActiveDtkTheme;

use crate::a11y::{self, A11yExt as _};
use crate::motion::Presence;
use crate::sizemode::tooltip_frame_radius;
use theme::SizeMode;

// ---------------------------------------------------------------------------
// 规格常量（darrowrectangle_p.h / dtooltip.cpp / dstyle.cpp）
// ---------------------------------------------------------------------------

/// `DArrowRectanglePrivate::m_radius` 默认值。
pub const ARROW_RADIUS: f64 = 3.0;
/// `m_margin` 默认值：内容到 body 边缘的内边距。
pub const ARROW_MARGIN: f64 = 5.0;
/// Top/Bottom 箭头底宽（`m_arrowWidth` 默认 12）。
pub const ARROW_WIDTH: f64 = 12.0;
/// 箭头伸出长度（`m_arrowHeight` 默认 8）。
pub const ARROW_HEIGHT: f64 = 8.0;
/// Left/Right 方向构造时 m_arrowWidth/Height 均改为 16。
pub const ARROW_SIDE_SIZE: f64 = 16.0;
/// `setRadiusArrowStyleEnable(true)` 的箭头底宽 40。
pub const ARROW_ROUND_STYLE_WIDTH: f64 = 40.0;
/// `setRadiusArrowStyleEnable(true)` 的箭头伸出 24。
pub const ARROW_ROUND_STYLE_HEIGHT: f64 = 24.0;
/// `m_borderWidth` 默认 1。
pub const ARROW_BORDER_WIDTH: f64 = 1.0;
/// 默认描边 rgba(0,0,0,25)（`QColor(0,0,0,255*0.1)`，C++ 对 double 取整）。
pub const ARROW_BORDER_ALPHA: u8 = 25;
/// 描边在屏幕上的**有效** alpha。
///
/// Qt 的 1px 笔居中于路径边界 → 相邻两像素各 50% 覆盖；探针 grab 实测
/// 边界像素 = 235（248 − 13），外侧像素 = 244（255 − 11）。gpui 的 1px
/// 描边在整数边界只染满一列，因此按 25/2 ≈ 13 画才与 Qt 观感一致
/// （T49 实测：旧值 25 画成 220，比 oracle 深 15 级）。
pub const ARROW_BORDER_ALPHA_EFFECTIVE: u8 = 13;
/// `m_shadowBlurRadius` 默认 20。
pub const ARROW_SHADOW_BLUR: f64 = 20.0;
/// `m_shadowYOffset` 默认 5（X 偏移 0）。
pub const ARROW_SHADOW_OFFSET_Y: f64 = 5.0;
/// 阴影色 alpha（QGraphicsDropShadowEffect：`QColor(0,0,0,0.1*255)`）。
pub const ARROW_SHADOW_ALPHA: u8 = 25;

/// 阴影预留边距 = blur + max(|offset|) = 20 + 5。
pub const ARROW_SHADOW_BLEED: f64 = ARROW_SHADOW_BLUR + ARROW_SHADOW_OFFSET_Y;

/// DTipLabel/ToolTip 实际字号。
///
/// T49 实测（QToolTip::showText → QTipLabel grab）：本机应用字体 12pt=16px，
/// 屏上 tooltip 直接使用它（QTipLabel 不绑 DFontSizeManager）；DTipLabel 类
/// 绑 T7 = 13 基准 + 字号差 2（16−T6 14）= 15，但 collections 的 setToolTip
/// 走的是 QTipLabel 路径 → 屏上真值 = **16px**。行高 = fontMetrics().height()
/// = 24（Noto Sans CJK 16px）。
pub const TOOLTIP_FONT_SIZE: f64 = 16.0;
/// QTipLabel 行高 = `fontMetrics().height()`（16px 字体实测 24）。
pub const TOOLTIP_LINE_HEIGHT: f64 = 24.0;
/// 提示框圆角（平台窗口实测 8；DTK PM_FrameRadius 紧凑 6）。
pub const TOOLTIP_FRAME_RADIUS: f64 = 8.0;
/// 文本左右内边距：QTipLabel = margin(1+PM_ToolTipLabelFrameWidth=1) + indent 1
/// = 3，宽度 = advance + 6（QTipLabel::updateSize 另加 1px）。
pub const TOOLTIP_PADDING_X: f64 = 3.0;
/// 文本上下内边距：高度 = fontMetrics.height + 2×(1+PM)= +4（实测 28）。
pub const TOOLTIP_PADDING_Y: f64 = 2.0;
/// 提示框阴影预留边距（平台阴影实测 ~8px + y 偏移 2）。
pub const TOOLTIP_SHADOW_BLEED: f64 = 10.0;
/// 提示框阴影模糊半径（按平台窗口阴影实测 α 曲线标定：边缘 7、~7px 衰减）。
pub const TOOLTIP_SHADOW_BLUR: f64 = 14.0;
/// 提示框阴影 Y 偏移（平台阴影略向下）。
pub const TOOLTIP_SHADOW_OFFSET_Y: f64 = 2.0;
/// 提示框阴影色 alpha（按实测边缘 7-8 级反推，峰值 ≈ A/2）。
pub const TOOLTIP_SHADOW_ALPHA: u8 = 20;
/// ToolTip 悬停延迟（DTK 文档：鼠标悬停 2 秒左右出现）。
pub const TOOLTIP_SHOW_DELAY_MS: u64 = 2000;
/// DToolTip 单行最大宽度（`PM_ToolTipLabelWidth` = 300，超出由
/// `wrapToolTipText` 折行）。
pub const TOOLTIP_MAX_WIDTH: f64 = 300.0;

/// 三次贝塞尔逼近四分之一圆弧的 kappa。
const KAPPA: f64 = 0.552_284_749_830_793_6;

// ---------------------------------------------------------------------------
// 方向与规格
// ---------------------------------------------------------------------------

/// `DArrowRectangle::ArrowDirection`：箭头指向。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowDirection {
    Left,
    Right,
    Top,
    Bottom,
}

impl ArrowDirection {
    /// 箭头是否在左右两侧（此时箭头尺寸为 16×16）。
    pub fn is_side(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    /// 箭头伸出的方向（单位向量，屏幕坐标 y 向下）。
    pub fn outward(self) -> (f64, f64) {
        match self {
            Self::Left => (-1.0, 0.0),
            Self::Right => (1.0, 0.0),
            Self::Top => (0.0, -1.0),
            Self::Bottom => (0.0, 1.0),
        }
    }
}

/// 箭头样式规格（DArrowRectangle 的可配置属性子集）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowSpec {
    /// 圆角半径（`setRadius`）。
    pub radius: f64,
    /// 箭头底宽（`setArrowWidth`）。
    pub arrow_width: f64,
    /// 箭头伸出长度（`setArrowHeight`）。
    pub arrow_height: f64,
    /// 内容内边距（`setMargin`）。
    pub margin: f64,
    /// 描边宽度（`setBorderWidth`）。
    pub border_width: f64,
    /// 阴影模糊半径（`setShadowBlurRadius`）。
    pub shadow_blur: f64,
    /// 阴影 Y 偏移（`setShadowYOffset`）。
    pub shadow_offset_y: f64,
    /// 圆角箭头样式（`setRadiusArrowStyleEnable`）。
    pub rounded_arrow: bool,
    /// 箭头在 body 内的 X 偏移（`setArrowX`；None 或 ≤0 表示居中，同 C++）。
    pub arrow_x: Option<f64>,
    /// 箭头在 body 内的 Y 偏移（`setArrowY`；None 或 ≤0 表示居中）。
    pub arrow_y: Option<f64>,
}

impl Default for ArrowSpec {
    fn default() -> Self {
        Self {
            radius: ARROW_RADIUS,
            arrow_width: ARROW_WIDTH,
            arrow_height: ARROW_HEIGHT,
            margin: ARROW_MARGIN,
            border_width: ARROW_BORDER_WIDTH,
            shadow_blur: ARROW_SHADOW_BLUR,
            shadow_offset_y: ARROW_SHADOW_OFFSET_Y,
            rounded_arrow: false,
            arrow_x: None,
            arrow_y: None,
        }
    }
}

impl ArrowSpec {
    /// 按方向取默认规格：Left/Right 箭头 16×16（构造函数行为）。
    pub fn for_direction(direction: ArrowDirection) -> Self {
        let mut spec = Self::default();
        if direction.is_side() {
            spec.arrow_width = ARROW_SIDE_SIZE;
            spec.arrow_height = ARROW_SIDE_SIZE;
        }
        spec
    }

    /// 开启圆角箭头样式（`setRadiusArrowStyleEnable(true)`：宽 40 高 24）。
    pub fn with_rounded_arrow(mut self, enable: bool) -> Self {
        self.rounded_arrow = enable;
        if enable {
            self.arrow_width = ARROW_ROUND_STYLE_WIDTH;
            self.arrow_height = ARROW_ROUND_STYLE_HEIGHT;
        }
        self
    }

    /// `setRadius`。
    pub fn with_radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    /// 阴影预留边距 = blur + |offset_y|。
    pub fn shadow_bleed(&self) -> f64 {
        self.shadow_blur + self.shadow_offset_y.abs()
    }
}

// ---------------------------------------------------------------------------
// 几何纯函数（单测锚点）
// ---------------------------------------------------------------------------

/// 控件整体尺寸（内容 + 2×margin + 箭头，箭头侧多出 arrow_height）。
///
/// 对应 C++ `DArrowRectangle::getFixedSize()` 在 DXcb/FloatWindow（带平台窗口
/// 句柄，delta=0）下的结果，也是 oracle 实测值。
pub fn arrow_size(
    direction: ArrowDirection,
    content_width: f64,
    content_height: f64,
    spec: &ArrowSpec,
) -> (f64, f64) {
    let w = content_width + 2.0 * spec.margin;
    let h = content_height + 2.0 * spec.margin;
    match direction {
        ArrowDirection::Left | ArrowDirection::Right => (w + spec.arrow_height, h),
        ArrowDirection::Top | ArrowDirection::Bottom => (w, h + spec.arrow_height),
    }
}

/// 内容在控件内的偏移（`setContent` 在 delta=0 时的 `move`：margin + 箭头）。
pub fn arrow_content_offset(direction: ArrowDirection, spec: &ArrowSpec) -> (f64, f64) {
    let m = spec.margin;
    let a = spec.arrow_height;
    match direction {
        ArrowDirection::Left => (a + m, m),
        ArrowDirection::Right => (m, m),
        ArrowDirection::Top => (m, a + m),
        ArrowDirection::Bottom => (m, m),
    }
}

/// 箭头尖点在控件坐标系的坐标（body 边缘中点，可被 arrow_x/y 偏移）。
pub fn arrow_tip(direction: ArrowDirection, width: f64, height: f64, spec: &ArrowSpec) -> (f64, f64) {
    let cross = arrow_cross(direction, width, height, spec);
    match direction {
        ArrowDirection::Left => (0.0, cross),
        ArrowDirection::Right => (width, cross),
        ArrowDirection::Top => (cross, 0.0),
        ArrowDirection::Bottom => (cross, height),
    }
}

/// 箭头尖点在 body 边上的另一轴坐标（Left/Right → y，Top/Bottom → x）。
///
/// C++：`m_arrowX > 0 ? m_arrowX : center`（arrow_y 同理）。
pub fn arrow_cross(direction: ArrowDirection, width: f64, height: f64, spec: &ArrowSpec) -> f64 {
    match direction {
        ArrowDirection::Left | ArrowDirection::Right => {
            if let Some(y) = spec.arrow_y.filter(|v| *v > 0.0) {
                y
            } else {
                height / 2.0
            }
        }
        ArrowDirection::Top | ArrowDirection::Bottom => {
            if let Some(x) = spec.arrow_x.filter(|v| *v > 0.0) {
                x
            } else {
                width / 2.0
            }
        }
    }
}

/// 路径命令（body 局部坐标，供渲染与单测复用）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathCmd {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    /// 两个控制点 + 终点。
    CubicTo(f64, f64, f64, f64, f64, f64),
    Close,
}

/// 四向 body 路径（含箭头缺口），坐标原点 = body 左上角。
///
/// 路径逐条对照 `DArrowRectanglePrivate::get{Left,Right,Top,Bottom}CornerPath`：
/// 圆角用三次贝塞尔（kappa 0.5523）逼近 QPainterPath 的象限圆弧。
pub fn arrow_path(
    direction: ArrowDirection,
    width: f64,
    height: f64,
    spec: &ArrowSpec,
) -> Vec<PathCmd> {
    let mut out = Vec::new();
    match direction {
        ArrowDirection::Left => path_left(&mut out, width, height, spec),
        ArrowDirection::Right => path_right(&mut out, width, height, spec),
        ArrowDirection::Top => path_top(&mut out, width, height, spec),
        ArrowDirection::Bottom => path_bottom(&mut out, width, height, spec),
    }
    out
}

fn clamp_radius(radius: f64, max: f64) -> f64 {
    radius.clamp(0.0, max.max(0.0))
}

fn push_move(out: &mut Vec<PathCmd>, x: f64, y: f64) {
    out.push(PathCmd::MoveTo(x, y));
}

fn push_line(out: &mut Vec<PathCmd>, x: f64, y: f64) {
    out.push(PathCmd::LineTo(x, y));
}

#[allow(clippy::too_many_arguments)]
fn push_cubic(out: &mut Vec<PathCmd>, c1: (f64, f64), c2: (f64, f64), end: (f64, f64)) {
    out.push(PathCmd::CubicTo(c1.0, c1.1, c2.0, c2.1, end.0, end.1));
}

/// 右上角圆弧：当前点 (right-r, top) → (right, top+r)。
fn corner_tr(out: &mut Vec<PathCmd>, right: f64, top: f64, r: f64) {
    if r <= 0.0 {
        push_line(out, right, top);
        return;
    }
    let k = KAPPA * r;
    push_cubic(
        out,
        (right - r + k, top),
        (right, top + r - k),
        (right, top + r),
    );
}

/// 右下角：当前点 (right, bottom-r) → (right-r, bottom)。
fn corner_br(out: &mut Vec<PathCmd>, right: f64, bottom: f64, r: f64) {
    if r <= 0.0 {
        push_line(out, right, bottom);
        return;
    }
    let k = KAPPA * r;
    push_cubic(
        out,
        (right, bottom - r + k),
        (right - r + k, bottom),
        (right - r, bottom),
    );
}

/// 左下角：当前点 (left+r, bottom) → (left, bottom-r)。
fn corner_bl(out: &mut Vec<PathCmd>, left: f64, bottom: f64, r: f64) {
    if r <= 0.0 {
        push_line(out, left, bottom);
        return;
    }
    let k = KAPPA * r;
    push_cubic(
        out,
        (left + r - k, bottom),
        (left, bottom - r + k),
        (left, bottom - r),
    );
}

/// 左上角：当前点 (left, top+r) → (left+r, top)。
fn corner_tl(out: &mut Vec<PathCmd>, left: f64, top: f64, r: f64) {
    if r <= 0.0 {
        push_line(out, left, top);
        return;
    }
    let k = KAPPA * r;
    push_cubic(
        out,
        (left, top + r - k),
        (left + r - k, top),
        (left + r, top),
    );
}

fn path_left(out: &mut Vec<PathCmd>, w: f64, h: f64, spec: &ArrowSpec) {
    let r = clamp_radius(spec.radius, h / 2.0);
    let (aw, ah) = (spec.arrow_width, spec.arrow_height);
    let corner_y = arrow_cross(ArrowDirection::Left, w, h, spec);

    // C++ moveTo(topLeft.x + (m_arrowWidth - m_arrowHeight), topLeft.y)
    push_move(out, ah + (aw - ah), 0.0);
    push_line(out, w - r, 0.0);
    corner_tr(out, w, 0.0, r);
    push_line(out, w, h - r);
    corner_br(out, w, h, r);

    if spec.rounded_arrow {
        rounded_arrow_left(out, h, spec, corner_y, r);
    } else {
        push_line(out, ah, h);
        if corner_y > aw {
            push_line(out, ah, corner_y + aw / 2.0);
        }
        push_line(out, 0.0, corner_y);
        if corner_y > aw {
            push_line(out, ah, corner_y - aw / 2.0);
        }
        push_line(out, ah, 0.0);
    }
    out.push(PathCmd::Close);
}

/// 左向圆角箭头（在 body 右上/右下圆角之后调用；cornerPoint.x = 0）。
fn rounded_arrow_left(
    out: &mut Vec<PathCmd>,
    h: f64,
    spec: &ArrowSpec,
    corner_y: f64,
    r: f64,
) {
    let (aw, ah) = (spec.arrow_width, spec.arrow_height);
    push_line(out, ah + r, h);
    corner_bl(out, ah, h, r);
    push_line(out, ah, corner_y + aw / 2.0 + r / 2.0);
    let cur = (ah, corner_y + aw / 2.0 + r / 2.0);
    push_cubic(
        out,
        cur,
        (ah, corner_y + aw / 2.0),
        (ah / 2.0, corner_y + aw / 4.5),
    );
    let cur = (ah / 2.0, corner_y + aw / 4.5);
    push_cubic(out, cur, (0.0, corner_y), (ah / 2.0, corner_y - aw / 4.5));
    let cur = (ah / 2.0, corner_y - aw / 4.5);
    push_cubic(
        out,
        cur,
        (ah, corner_y - aw / 2.0),
        (ah, corner_y - aw / 2.0 - r / 2.0),
    );
    push_line(out, ah, corner_y - aw / 2.0 - r / 2.0);
    push_line(out, ah, r);
    corner_tl(out, ah, 0.0, r);
}

fn path_right(out: &mut Vec<PathCmd>, w: f64, h: f64, spec: &ArrowSpec) {
    let r = clamp_radius(spec.radius, h / 2.0);
    let (aw, ah) = (spec.arrow_width, spec.arrow_height);
    let corner_y = arrow_cross(ArrowDirection::Right, w, h, spec);

    push_move(out, 0.0, 0.0);
    push_line(out, w - ah - r, 0.0);
    if spec.rounded_arrow {
        corner_tr(out, w - ah, 0.0, r);
        push_line(out, w - ah, corner_y - aw / 2.0 - r / 2.0);
        let cur = (w - ah, corner_y - aw / 2.0 - r / 2.0);
        push_cubic(
            out,
            cur,
            (w - ah, corner_y - aw / 2.0),
            (w - ah / 2.0, corner_y - aw / 4.5),
        );
        let cur = (w - ah / 2.0, corner_y - aw / 4.5);
        push_cubic(out, cur, (w, corner_y), (w - ah / 2.0, corner_y + aw / 4.5));
        let cur = (w - ah / 2.0, corner_y + aw / 4.5);
        push_cubic(
            out,
            cur,
            (w - ah, corner_y + aw / 2.0),
            (w - ah, corner_y + aw / 2.0 + r / 2.0),
        );
        push_line(out, w - ah, corner_y + aw / 2.0 + r / 2.0);
        push_line(out, w - ah, h - r);
        corner_br(out, w - ah, h, r);
        push_line(out, r, h);
    } else {
        push_line(out, w - ah, 0.0);
        if corner_y > aw {
            push_line(out, w - ah, corner_y - aw / 2.0);
        }
        push_line(out, w, corner_y);
        if corner_y > aw {
            push_line(out, w - ah, corner_y + aw / 2.0);
        }
        push_line(out, w - ah, h);
        push_line(out, r, h);
    }
    corner_bl(out, 0.0, h, r);
    push_line(out, 0.0, r);
    corner_tl(out, 0.0, 0.0, r);
    out.push(PathCmd::Close);
}

fn path_top(out: &mut Vec<PathCmd>, w: f64, h: f64, spec: &ArrowSpec) {
    let r = clamp_radius(spec.radius, h / 2.0 - spec.arrow_height);
    let (aw, ah) = (spec.arrow_width, spec.arrow_height);
    let corner_x = arrow_cross(ArrowDirection::Top, w, h, spec);

    push_move(out, r, ah);
    if spec.rounded_arrow {
        push_line(out, corner_x - aw / 2.0 - r / 2.0, ah);
        let cur = (corner_x - aw / 2.0 - r / 2.0, ah);
        push_cubic(
            out,
            cur,
            (corner_x - aw / 2.0, ah),
            (corner_x - aw / 4.5, ah / 2.0),
        );
        let cur = (corner_x - aw / 4.5, ah / 2.0);
        push_cubic(out, cur, (corner_x, 0.0), (corner_x + aw / 4.5, ah / 2.0));
        let cur = (corner_x + aw / 4.5, ah / 2.0);
        push_cubic(
            out,
            cur,
            (corner_x + aw / 2.0, ah),
            (corner_x + aw / 2.0 + r / 2.0, ah),
        );
        push_line(out, corner_x + aw / 2.0 + r / 2.0, ah);
    } else {
        push_line(out, corner_x - aw / 2.0, ah);
        push_line(out, corner_x, 0.0);
        push_line(out, corner_x + aw / 2.0, ah);
    }
    push_line(out, w - r, ah);
    corner_tr(out, w, ah, r);
    push_line(out, w, h - r);
    corner_br(out, w, h, r);
    push_line(out, r, h);
    corner_bl(out, 0.0, h, r);
    push_line(out, 0.0, ah + r);
    corner_tl(out, 0.0, ah, r);
    out.push(PathCmd::Close);
}

fn path_bottom(out: &mut Vec<PathCmd>, w: f64, h: f64, spec: &ArrowSpec) {
    let r = clamp_radius(spec.radius, h / 2.0 - spec.arrow_height);
    let (aw, ah) = (spec.arrow_width, spec.arrow_height);
    let corner_x = arrow_cross(ArrowDirection::Bottom, w, h, spec);
    let edge_y = h - ah;

    push_move(out, r, 0.0);
    push_line(out, w - r, 0.0);
    corner_tr(out, w, 0.0, r);
    push_line(out, w, edge_y - r);
    corner_br(out, w, edge_y, r);

    if spec.rounded_arrow {
        push_line(out, corner_x + aw / 2.0 + r / 2.0, edge_y);
        let cur = (corner_x + aw / 2.0 + r / 2.0, edge_y);
        push_cubic(
            out,
            cur,
            (corner_x + aw / 2.0, edge_y),
            (corner_x + aw / 4.5, edge_y + ah / 2.0),
        );
        let cur = (corner_x + aw / 4.5, edge_y + ah / 2.0);
        push_cubic(out, cur, (corner_x, h), (corner_x - aw / 4.5, edge_y + ah / 2.0));
        let cur = (corner_x - aw / 4.5, edge_y + ah / 2.0);
        push_cubic(
            out,
            cur,
            (corner_x - aw / 2.0, edge_y),
            (corner_x - aw / 2.0 - r / 2.0, edge_y),
        );
        push_line(out, corner_x - aw / 2.0 - r / 2.0, edge_y);
    } else {
        push_line(out, corner_x + aw / 2.0, edge_y);
        push_line(out, corner_x, h);
        push_line(out, corner_x - aw / 2.0, edge_y);
    }
    push_line(out, r, edge_y);
    corner_bl(out, 0.0, edge_y, r);
    push_line(out, 0.0, r);
    corner_tl(out, 0.0, 0.0, r);
    out.push(PathCmd::Close);
}

/// 正态分布 CDF（Abramowitz-Stegun 7.1.26 erf 近似，误差 < 1.5e-7）。
fn normal_cdf(z: f64) -> f64 {
    0.5 * (1.0 + erf(z / std::f64::consts::SQRT_2))
}

fn erf(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let y = 1.0
        - ((((1.061_405_429 * t - 1.453_152_027) * t + 1.421_413_741) * t - 0.284_496_736) * t
            + 0.254_829_592)
            * t
            * (-x * x).exp();
    sign * y
}

/// 阴影分层（blur 的近似）：返回 (描边宽度, alpha)。
///
/// Qt `QGraphicsDropShadowEffect`（FloatWidget 模式，blur 20 / offset (0,5) /
/// rgba(0,0,0,25)）实测是高斯卷积：σ ≈ blur/4 ≈ 5，边缘可见 alpha ≈ 颜色
/// alpha 的一半（合成 244/255），衰减到 ~10px 消失。gpui 没有路径模糊，
/// 用 16 层同心描边逼近高斯半平面累积：第 k 层半宽 d_k = k·blur/16，
/// alpha_k = A·[Φ(d_k/σ) − Φ(d_{k−1}/σ)]（A = 颜色 alpha，σ = blur/4）。
///
/// T49 实测标定：旧实现 16 层等 α（合计 24）→ 边缘 231、扩散 25px，比
/// oracle 深一倍；新累积在边缘 ≈ A/2 = 12（合成 243）、10px 后归零。
pub fn arrow_shadow_layers(blur: f64) -> Vec<(f64, u8)> {
    arrow_shadow_layers_with_alpha(blur, ARROW_SHADOW_ALPHA)
}

/// 同 [`arrow_shadow_layers`]，可指定阴影色 alpha（DToolTip 的平台阴影更淡）。
pub fn arrow_shadow_layers_with_alpha(blur: f64, alpha: u8) -> Vec<(f64, u8)> {
    const N: usize = 16;
    let sigma = (blur / 4.0).max(0.5);
    let a = alpha as f64;
    let step = blur / N as f64;
    let mut out = Vec::with_capacity(N);
    for k in 1..=N {
        let d0 = (k - 1) as f64 * step;
        let d1 = k as f64 * step;
        let alpha_k = (a * (normal_cdf(d1 / sigma) - normal_cdf(d0 / sigma))).round() as u8;
        if alpha_k > 0 {
            // 描边以路径为中心：宽度 = 2×半宽。
            out.push((2.0 * d1, alpha_k));
        }
    }
    out
}

/// DToolTip 尺寸（QTipLabel 真值）：宽 = 文本 advance + 6、高 = 行高 + 4。
///
/// `size_mode` 只影响圆角（PM_FrameRadius 8/6），不改变 QTipLabel 的内边距。
pub fn tooltip_size(text_width: f64, line_height: f64, _size_mode: SizeMode) -> (f64, f64) {
    (
        text_width + 2.0 * TOOLTIP_PADDING_X,
        line_height + 2.0 * TOOLTIP_PADDING_Y,
    )
}

// ---------------------------------------------------------------------------
// ArrowRectangle 渲染元素
// ---------------------------------------------------------------------------

/// `DArrowRectangle`：四向尖角 popup 容器。
///
/// ```ignore
/// ArrowRectangle::new("tip", ArrowDirection::Bottom, spec)
///     .content(div().w(px(90.)).h(px(40.)).child("深度音乐"))
/// ```
#[derive(gpui_kit::IntoElement)]
pub struct ArrowRectangle {
    id: ElementId,
    direction: ArrowDirection,
    spec: ArrowSpec,
    background: Option<DtkColor>,
    border: Option<DtkColor>,
    content: AnyElement,
}

impl ArrowRectangle {
    /// 新建。`spec` 通常用 `ArrowSpec::for_direction(dir)`。
    pub fn new(id: impl Into<ElementId>, direction: ArrowDirection, spec: ArrowSpec) -> Self {
        Self {
            id: id.into(),
            direction,
            spec,
            background: None,
            border: None,
            content: div().into_any_element(),
        }
    }

    /// 内容元素（尺寸由内容自身决定）。
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    /// `setBackgroundColor`；缺省用 palette Window。
    pub fn background(mut self, color: DtkColor) -> Self {
        self.background = Some(color);
        self
    }

    /// `setBorderColor`；缺省 rgba(0,0,0,25)。
    pub fn border(mut self, color: DtkColor) -> Self {
        self.border = Some(color);
        self
    }
}

impl RenderOnce for ArrowRectangle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let bleed = self.spec.shadow_bleed();
        let m = self.spec.margin;
        let a = self.spec.arrow_height;
        let (left, right, top, bottom) = match self.direction {
            ArrowDirection::Left => (bleed + m + a, bleed + m, bleed + m, bleed + m),
            ArrowDirection::Right => (bleed + m, bleed + m + a, bleed + m, bleed + m),
            ArrowDirection::Top => (bleed + m, bleed + m, bleed + m + a, bleed + m),
            ArrowDirection::Bottom => (bleed + m, bleed + m, bleed + m, bleed + m + a),
        };

        let background = self.background.unwrap_or_else(|| p.window());
        let border = self.border.unwrap_or_else(|| {
            DtkColor::from_rgba8(0, 0, 0, ARROW_BORDER_ALPHA_EFFECTIVE)
        });
        let direction = self.direction;
        let spec = self.spec;

        div()
            .id(self.id)
            .relative()
            .pl(px(left as f32))
            .pr(px(right as f32))
            .pt(px(top as f32))
            .pb(px(bottom as f32))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _cx| {
                        paint_arrow(
                            bounds,
                            direction,
                            &spec,
                            bleed,
                            background,
                            border,
                            window,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(self.content)
    }
}

/// 在 canvas 内绘制阴影 + body 填充 + 1px 描边。
fn paint_arrow(
    bounds: gpui_kit::Bounds<gpui_kit::Pixels>,
    direction: ArrowDirection,
    spec: &ArrowSpec,
    bleed: f64,
    background: DtkColor,
    border: DtkColor,
    window: &mut Window,
) {
    let w = f32::from(bounds.size.width) as f64;
    let h = f32::from(bounds.size.height) as f64;
    let body_w = w - 2.0 * bleed;
    let body_h = h - 2.0 * bleed;
    if body_w <= 0.0 || body_h <= 0.0 {
        return;
    }
    let ox = f32::from(bounds.origin.x) as f64 + bleed;
    let oy = f32::from(bounds.origin.y) as f64 + bleed;
    let cmds = arrow_path(direction, body_w, body_h, spec);

    // 1) 阴影：偏移后的路径描边分层（从外到内，最后 body 填充覆盖内侧）。
    let shadow_ox = ox;
    let shadow_oy = oy + spec.shadow_offset_y;
    for (width, alpha) in arrow_shadow_layers(spec.shadow_blur) {
        if let Some(path) = build_path(&cmds, shadow_ox, shadow_oy, Some(width)) {
            window.paint_path(path, DtkColor::from_rgba8(0, 0, 0, alpha).to_hsla());
        }
    }

    // 2) body 填充。
    if let Some(path) = build_path(&cmds, ox, oy, None) {
        window.paint_path(path, background.to_hsla());
    }
    // 3) 1px 描边。
    if spec.border_width > 0.0 {
        if let Some(path) = build_path(&cmds, ox, oy, Some(spec.border_width)) {
            window.paint_path(path, border.to_hsla());
        }
    }
}

/// 把 PathCmd 序列转成 gpui Path；`stroke_width=None` 为填充。
fn build_path(cmds: &[PathCmd], ox: f64, oy: f64, stroke_width: Option<f64>) -> Option<gpui_kit::Path> {
    let mut b = match stroke_width {
        Some(width) => PathBuilder::stroke(px(width as f32)),
        None => PathBuilder::fill(),
    };
    for cmd in cmds {
        match *cmd {
            PathCmd::MoveTo(x, y) => b.move_to(point(px((ox + x) as f32), px((oy + y) as f32))),
            PathCmd::LineTo(x, y) => b.line_to(point(px((ox + x) as f32), px((oy + y) as f32))),
            PathCmd::CubicTo(c1x, c1y, c2x, c2y, ex, ey) => b.cubic_bezier_to(
                point(px((ox + ex) as f32), px((oy + ey) as f32)),
                point(px((ox + c1x) as f32), px((oy + c1y) as f32)),
                point(px((ox + c2x) as f32), px((oy + c2y) as f32)),
            ),
            PathCmd::Close => b.close(),
        }
    }
    b.build().ok()
}

/// `DArrowRectangle` 的便捷构造：默认规格 + 内容。
pub fn arrow_rectangle(
    id: impl Into<ElementId>,
    direction: ArrowDirection,
    content: impl IntoElement,
) -> ArrowRectangle {
    ArrowRectangle::new(id, direction, ArrowSpec::for_direction(direction)).content(content)
}

// ---------------------------------------------------------------------------
// DToolTip
// ---------------------------------------------------------------------------

/// `DToolTip`：提示卡片（圆角 8、Window 底色、TextTips 文本、平台阴影）。
///
/// DTK 里屏上的 tooltip 是 Qt 的 `QTipLabel`（`QToolTip::showText` 创建；
/// collections 的 `setToolTip` 走这条路径）：尺寸 = 文本 advance + 6、高 =
/// `fontMetrics().height()` + 4，字号 = 应用字体（本机 16px），圆角/1px
/// 描边/阴影由 dxcb 平台窗口绘制。gpui 版本在同窗口内自绘这些装饰
/// （画布 + 路径，同 ArrowRectangle），T49 实测对齐。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct ToolTip {
    text: SharedString,
    max_width: f64,
}

impl ToolTip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            max_width: TOOLTIP_MAX_WIDTH,
        }
    }

    /// 最大宽度（`PM_ToolTipLabelWidth` 300，超出折行）。
    pub fn max_width(mut self, width: f64) -> Self {
        self.max_width = width;
        self
    }
}

impl RenderOnce for ToolTip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        // 圆角随尺寸模式（PM_FrameRadius 8/6）；内边距是 QTipLabel 的固定 3/2。
        let radius = tooltip_frame_radius(cx.dtk_theme().size_mode());
        let bleed = TOOLTIP_SHADOW_BLEED;
        let background = p.window();
        let border = DtkColor::from_rgba8(0, 0, 0, ARROW_BORDER_ALPHA_EFFECTIVE);
        let a11y_label = self.text.clone();
        // 卡片本体：画布负责底/描边/阴影，文本层只负责排版。
        let card = div()
            .relative()
            .max_w(px((self.max_width + 2.0 * TOOLTIP_PADDING_X) as f32))
            .px(px(TOOLTIP_PADDING_X as f32))
            .py(px(TOOLTIP_PADDING_Y as f32))
            .text_size(px(TOOLTIP_FONT_SIZE as f32))
            .line_height(px(TOOLTIP_LINE_HEIGHT as f32))
            .text_align(TextAlign::Center)
            .text_color(p.text_tips().to_hsla())
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _cx| {
                        paint_tooltip_frame(bounds, radius, background, border, window);
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(self.text);
        // 预留阴影区域，避免路径阴影被元素 content mask 裁掉。
        div()
            .id(ElementId::from("dtk-tooltip"))
            .a11y_role(a11y::Role::Tooltip)
            .a11y_id(a11y::id("tooltip", "popup"))
            .a11y_label(a11y_label)
            .p(px(bleed as f32))
            .child(card)
    }
}

/// 绘制 tooltip 卡片：分层阴影 + 圆角底 + 1px 描边（同 ArrowRectangle 手法）。
fn paint_tooltip_frame(
    bounds: gpui_kit::Bounds<gpui_kit::Pixels>,
    radius: f64,
    background: DtkColor,
    border: DtkColor,
    window: &mut Window,
) {
    let x = f32::from(bounds.origin.x) as f64;
    let y = f32::from(bounds.origin.y) as f64;
    let w = f32::from(bounds.size.width) as f64;
    let h = f32::from(bounds.size.height) as f64;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = radius.clamp(0.0, h / 2.0);
    let cmds = rounded_rect_cmds(0.0, 0.0, w, h, r);

    // 阴影：平台窗口阴影更淡（边缘 α≈7），偏移 (0,2)。
    let sy = y + TOOLTIP_SHADOW_OFFSET_Y;
    for (width, alpha) in arrow_shadow_layers_with_alpha(TOOLTIP_SHADOW_BLUR, TOOLTIP_SHADOW_ALPHA) {
        if let Some(path) = build_path(&cmds, x, sy, Some(width)) {
            window.paint_path(path, DtkColor::from_rgba8(0, 0, 0, alpha).to_hsla());
        }
    }
    if let Some(path) = build_path(&cmds, x, y, None) {
        window.paint_path(path, background.to_hsla());
    }
    if let Some(path) = build_path(&cmds, x, y, Some(ARROW_BORDER_WIDTH)) {
        window.paint_path(path, border.to_hsla());
    }
}

/// 圆角矩形路径（QPainterPath::addRoundedRect 同构的 kappa 圆角）。
fn rounded_rect_cmds(left: f64, top: f64, width: f64, height: f64, r: f64) -> Vec<PathCmd> {
    let right = left + width;
    let bottom = top + height;
    let mut out = Vec::new();
    push_move(&mut out, left + r, top);
    push_line(&mut out, right - r, top);
    corner_tr(&mut out, right, top, r);
    push_line(&mut out, right, bottom - r);
    corner_br(&mut out, right, bottom, r);
    push_line(&mut out, left + r, bottom);
    corner_bl(&mut out, left, bottom, r);
    push_line(&mut out, left, top + r);
    corner_tl(&mut out, left, top, r);
    out.push(PathCmd::Close);
    out
}

/// 悬停提示状态（`DToolTip::show(pos, duration)` + 延迟出现）。
pub struct ToolTipState {
    /// 当前提示文本（None = 不显示）。
    pub text: Option<SharedString>,
    /// 是否已到显示时机。
    pub visible: bool,
    /// 延迟（毫秒，DTK 文档约 2000）。
    pub delay_ms: u64,
    token: u64,
}

impl Default for ToolTipState {
    fn default() -> Self {
        Self {
            text: None,
            visible: false,
            delay_ms: TOOLTIP_SHOW_DELAY_MS,
            token: 0,
        }
    }
}

impl ToolTipState {
    pub fn new() -> Self {
        Self::default()
    }

    /// 自定义悬停延迟。
    pub fn with_delay(delay_ms: u64) -> Self {
        Self {
            delay_ms,
            ..Self::default()
        }
    }
}

/// 立即显示提示（对应 `DToolTip::show`；duration<0 时由调用方负责隐藏）。
pub fn show_tooltip(state: &Entity<ToolTipState>, text: impl Into<SharedString>, cx: &mut App) {
    let text = text.into();
    state.update(cx, |s, cx| {
        s.token = s.token.wrapping_add(1);
        s.text = Some(text);
        s.visible = true;
        cx.notify();
    });
}

/// 悬停延迟显示：`delay_ms` 后可见（新计划会作废旧定时器）。
pub fn schedule_tooltip(
    state: &Entity<ToolTipState>,
    text: impl Into<SharedString>,
    delay_ms: u64,
    cx: &mut App,
) {
    let text = text.into();
    let token = state.update(cx, |s, cx| {
        s.token = s.token.wrapping_add(1);
        s.text = Some(text);
        s.visible = false;
        cx.notify();
        s.token
    });
    let state = state.clone();
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(delay_ms))
            .await;
        let _ = state.update(cx, |s, cx| {
            if s.token == token {
                s.visible = true;
                cx.notify();
            }
        });
    })
    .detach();
}

/// 隐藏提示（`DTipLabel::close`）。
pub fn hide_tooltip(state: &Entity<ToolTipState>, cx: &mut App) {
    state.update(cx, |s, cx| {
        s.token = s.token.wrapping_add(1);
        s.visible = false;
        cx.notify();
    });
}

/// 悬停宿主：目标控件 + 延迟出现的 DToolTip 卡片（在目标下方 4px）。
///
/// 用于 gallery 演示与业务接入；工具提示不参与布局（absolute）。
#[derive(gpui_kit::IntoElement)]
pub struct HoverToolTip {
    id: ElementId,
    target: AnyElement,
    state: Entity<ToolTipState>,
    text: SharedString,
    target_height: f64,
    delay_ms: u64,
}

impl HoverToolTip {
    pub fn new(
        id: impl Into<ElementId>,
        target: impl IntoElement,
        state: Entity<ToolTipState>,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            target: target.into_any_element(),
            state,
            text: text.into(),
            target_height: 36.0,
            delay_ms: TOOLTIP_SHOW_DELAY_MS,
        }
    }

    /// 目标控件高度（决定提示卡片出现位置）。
    pub fn target_height(mut self, height: f64) -> Self {
        self.target_height = height;
        self
    }

    /// 悬停延迟（毫秒）。
    pub fn delay_ms(mut self, delay: u64) -> Self {
        self.delay_ms = delay;
        self
    }
}

impl RenderOnce for HoverToolTip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let visible = {
            let s = self.state.read(cx);
            s.visible && s.text.as_ref().is_some_and(|t| t == &self.text)
        };
        let state_enter = self.state.clone();
        let state_leave = self.state.clone();
        let text_enter = self.text.clone();
        let delay = self.delay_ms;
        // Qt 把 tooltip 放在光标下方 23px；实机（按钮中心悬停）卡片顶 = 按钮底 + 9。
        let top = self.target_height + 9.0 - TOOLTIP_SHADOW_BLEED;
        // Presence：显示淡入；隐藏时先播退场再卸载（reduce_motion 下瞬时）。
        let presence_id = ElementId::from((self.id.clone(), SharedString::from("tooltip-presence")));

        div()
            .id(self.id)
            .relative()
            .on_hover(move |hovered: &bool, _window, cx| {
                if *hovered {
                    schedule_tooltip(&state_enter, text_enter.clone(), delay, cx);
                } else {
                    hide_tooltip(&state_leave, cx);
                }
            })
            .child(self.target)
            .child(Presence::new(
                presence_id,
                visible,
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(top.max(0.0) as f32))
                    .child(ToolTip::new(self.text.clone())),
            ))
    }
}

// ---------------------------------------------------------------------------
// 单测
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(dir: ArrowDirection) -> ArrowSpec {
        ArrowSpec::for_direction(dir)
    }

    #[test]
    fn defaults_match_dtk_private_header() {
        let s = ArrowSpec::default();
        assert_eq!(s.radius, 3.0);
        assert_eq!(s.arrow_width, 12.0);
        assert_eq!(s.arrow_height, 8.0);
        assert_eq!(s.margin, 5.0);
        assert_eq!(s.border_width, 1.0);
        assert_eq!(s.shadow_blur, 20.0);
        assert_eq!(s.shadow_offset_y, 5.0);
        assert_eq!(ARROW_SIDE_SIZE, 16.0);
        assert_eq!(ARROW_BORDER_ALPHA, 25);
        assert_eq!(ARROW_SHADOW_BLEED, 25.0);
        assert_eq!(ARROW_BORDER_ALPHA_EFFECTIVE, 13);
        assert_eq!(TOOLTIP_FRAME_RADIUS, 8.0);
        assert_eq!(TOOLTIP_FONT_SIZE, 16.0);
        assert_eq!(TOOLTIP_LINE_HEIGHT, 24.0);
        assert_eq!(TOOLTIP_PADDING_X, 3.0);
        assert_eq!(TOOLTIP_PADDING_Y, 2.0);
        assert_eq!(TOOLTIP_SHOW_DELAY_MS, 2000);
    }

    #[test]
    fn side_arrows_are_16_square() {
        let l = spec(ArrowDirection::Left);
        assert_eq!((l.arrow_width, l.arrow_height), (16.0, 16.0));
        let t = spec(ArrowDirection::Top);
        assert_eq!((t.arrow_width, t.arrow_height), (12.0, 8.0));
        let r = ArrowSpec::for_direction(ArrowDirection::Bottom).with_rounded_arrow(true);
        assert_eq!((r.arrow_width, r.arrow_height), (40.0, 24.0));
    }

    #[test]
    fn sizes_match_oracle() {
        // oracle：FWBottom 内容 89×24 → 99×42；FWTop 62×24 → 72×42；
        // FWLeft 62×24 → 88×34；FWRounded 101×24 → 111×58。
        let s = ArrowSpec::default();
        assert_eq!(arrow_size(ArrowDirection::Bottom, 89.0, 24.0, &s), (99.0, 42.0));
        assert_eq!(arrow_size(ArrowDirection::Top, 62.0, 24.0, &s), (72.0, 42.0));
        assert_eq!(
            arrow_size(ArrowDirection::Left, 62.0, 24.0, &spec(ArrowDirection::Left)),
            (88.0, 34.0)
        );
        let rounded = s.with_rounded_arrow(true);
        assert_eq!(
            arrow_size(ArrowDirection::Bottom, 101.0, 24.0, &rounded),
            (111.0, 58.0)
        );
    }

    #[test]
    fn content_offsets_match_oracle() {
        assert_eq!(arrow_content_offset(ArrowDirection::Left, &spec(ArrowDirection::Left)), (21.0, 5.0));
        assert_eq!(arrow_content_offset(ArrowDirection::Right, &spec(ArrowDirection::Right)), (5.0, 5.0));
        assert_eq!(arrow_content_offset(ArrowDirection::Top, &spec(ArrowDirection::Top)), (5.0, 13.0));
        assert_eq!(arrow_content_offset(ArrowDirection::Bottom, &spec(ArrowDirection::Bottom)), (5.0, 5.0));
    }

    #[test]
    fn tip_sits_on_body_edge_center() {
        let s = ArrowSpec::default();
        assert_eq!(arrow_tip(ArrowDirection::Top, 72.0, 42.0, &s), (36.0, 0.0));
        assert_eq!(arrow_tip(ArrowDirection::Bottom, 72.0, 42.0, &s), (36.0, 42.0));
        let ls = spec(ArrowDirection::Left);
        assert_eq!(arrow_tip(ArrowDirection::Left, 88.0, 34.0, &ls), (0.0, 17.0));
        assert_eq!(arrow_tip(ArrowDirection::Right, 88.0, 34.0, &ls), (88.0, 17.0));
    }

    #[test]
    fn arrow_offsets_only_apply_when_positive() {
        let mut s = ArrowSpec::default();
        s.arrow_x = Some(20.0);
        assert_eq!(arrow_cross(ArrowDirection::Top, 100.0, 42.0, &s), 20.0);
        s.arrow_x = Some(-5.0);
        assert_eq!(arrow_cross(ArrowDirection::Top, 100.0, 42.0, &s), 50.0);
        let mut side = spec(ArrowDirection::Left);
        side.arrow_y = Some(9.0);
        assert_eq!(arrow_cross(ArrowDirection::Left, 88.0, 34.0, &side), 9.0);
    }

    #[test]
    fn top_path_has_four_rounded_corners_and_arrow_notch() {
        let s = ArrowSpec::default();
        let cmds = arrow_path(ArrowDirection::Top, 72.0, 42.0, &s);
        // move(r, ah) 起笔
        assert_eq!(cmds.first(), Some(&PathCmd::MoveTo(3.0, 8.0)));
        // 箭头三点： (36-6,8) → (36,0) → (36+6,8)
        assert!(cmds.contains(&PathCmd::LineTo(30.0, 8.0)));
        assert!(cmds.contains(&PathCmd::LineTo(36.0, 0.0)));
        assert!(cmds.contains(&PathCmd::LineTo(42.0, 8.0)));
        // 四个贝塞尔角
        let cubics = cmds.iter().filter(|c| matches!(c, PathCmd::CubicTo(..))).count();
        assert_eq!(cubics, 4);
        assert_eq!(cmds.last(), Some(&PathCmd::Close));
    }

    #[test]
    fn left_path_rounds_only_far_corners() {
        let s = spec(ArrowDirection::Left);
        let cmds = arrow_path(ArrowDirection::Left, 88.0, 34.0, &s);
        // 起笔 = (arrow_h + (aw-ah), 0) = (16, 0)
        assert_eq!(cmds.first(), Some(&PathCmd::MoveTo(16.0, 0.0)));
        // 只应有 2 个圆弧角（右上 + 右下）+ 箭头尖点 (0, 17)
        let cubics = cmds.iter().filter(|c| matches!(c, PathCmd::CubicTo(..))).count();
        assert_eq!(cubics, 2);
        assert!(cmds.contains(&PathCmd::LineTo(0.0, 17.0)));
    }

    #[test]
    fn short_body_skips_arrow_base_lines() {
        // Left/Right 的箭头基线有 `corner.y > arrow_width` 守卫（C++ 原样）：
        // body 高 20、corner.y=10 ≤ 16 → 不画 ±aw/2 基线，只剩尖点。
        let s = spec(ArrowDirection::Left);
        let cmds = arrow_path(ArrowDirection::Left, 60.0, 20.0, &s);
        assert!(cmds.contains(&PathCmd::LineTo(0.0, 10.0)));
        assert!(!cmds.contains(&PathCmd::LineTo(16.0, 18.0)));
        assert!(!cmds.contains(&PathCmd::LineTo(16.0, 2.0)));
        // 对照：body 高 34（corner.y=17 > 16）时基线存在。
        let cmds = arrow_path(ArrowDirection::Left, 60.0, 34.0, &s);
        assert!(cmds.contains(&PathCmd::LineTo(16.0, 25.0)));
        assert!(cmds.contains(&PathCmd::LineTo(16.0, 9.0)));
    }

    #[test]
    fn radius_is_clamped_to_body_height() {
        let mut s = ArrowSpec::default();
        s.radius = 100.0;
        // Top: h/2 - ah = 21-8 = 13
        let cmds = arrow_path(ArrowDirection::Top, 72.0, 42.0, &s);
        assert_eq!(cmds.first(), Some(&PathCmd::MoveTo(13.0, 8.0)));
        // Left/Right: min(radius, h/2) = 17；Left 只圆右两角，最后一个圆弧
        // 是右下角，终点 (w-r, h) = (71, 34)。
        let mut sl = spec(ArrowDirection::Left);
        sl.radius = 100.0;
        let cmds = arrow_path(ArrowDirection::Left, 88.0, 34.0, &sl);
        assert_eq!(cmds.first(), Some(&PathCmd::MoveTo(16.0, 0.0)));
        let last_cubic_end = cmds
            .iter()
            .rev()
            .find_map(|c| match c {
                PathCmd::CubicTo(_, _, _, _, x, y) => Some((*x, *y)),
                _ => None,
            })
            .unwrap();
        assert_eq!(last_cubic_end, (71.0, 34.0));
    }

    #[test]
    fn rounded_arrow_path_is_smooth() {
        let s = ArrowSpec::default().with_rounded_arrow(true);
        let cmds = arrow_path(ArrowDirection::Bottom, 111.0, 58.0, &s);
        assert_eq!(cmds.first(), Some(&PathCmd::MoveTo(3.0, 0.0)));
        // 圆角箭头：上下四个角（TR/BR/BL/TL = 4）+ 三段贝塞尔 = 7 个 CubicTo
        let cubics = cmds.iter().filter(|c| matches!(c, PathCmd::CubicTo(..))).count();
        assert_eq!(cubics, 7);
        // 三段贝塞尔的中段以尖点 (55.5, 58) 为第二控制点
        assert!(cmds
            .iter()
            .any(|c| matches!(c, PathCmd::CubicTo(_, _, 55.5, 58.0, _, _))));
        // 箭头 bump 的起点在 body 底边（58 - 24 = 34）
        assert!(cmds.iter().any(|c| matches!(c, PathCmd::LineTo(_, 34.0))));
    }

    #[test]
    fn shadow_layers_match_gaussian_profile() {
        // QGraphicsDropShadowEffect blur 20 实测：边缘 α≈11-12（合成 244/255），
        // ~8px 衰减到 0。旧实现累计 24 → 231；T49 按 Φ 曲线标定。
        let layers = arrow_shadow_layers(ARROW_SHADOW_BLUR);
        let total: u32 = layers.iter().map(|(_, a)| *a as u32).sum();
        assert!((10..=13).contains(&total), "total alpha = {total}");
        // 第一层半宽 = blur/16（png 像素级衰减），最外层不超过 blur。
        assert_eq!(layers.first().unwrap().0, 2.0 * ARROW_SHADOW_BLUR / 16.0);
        assert!(layers.last().unwrap().0 <= 2.0 * ARROW_SHADOW_BLUR);
        // 轮廓外 1px 处 ≈ 244/255（α≈11）： sampler 取半宽 >=1 的层和。
        let edge: u32 = layers
            .iter()
            .filter(|(w, _)| *w / 2.0 >= 1.0)
            .map(|(_, a)| *a as u32)
            .sum();
        assert!((9..=13).contains(&edge), "edge alpha = {edge}");
        // 单调衰减：分层半宽递增、alpha 非增。
        let mut prev = u8::MAX;
        for (_, a) in &layers {
            assert!(*a <= prev, "alpha should not increase");
            prev = *a;
        }
        // DToolTip 的平台阴影更淡（peak ≈7）。
        let tip = arrow_shadow_layers_with_alpha(TOOLTIP_SHADOW_BLUR, TOOLTIP_SHADOW_ALPHA);
        let tip_edge: u32 = tip
            .iter()
            .filter(|(w, _)| *w / 2.0 >= 1.0)
            .map(|(_, a)| *a as u32)
            .sum();
        assert!((5..=9).contains(&tip_edge), "tip edge alpha = {tip_edge}");
    }

    #[test]
    fn tooltip_size_matches_qtip_label() {
        // QTipLabel 实测：advance 80 → 86×28（+6 / +4）；144 → 150×28。
        assert_eq!(tooltip_size(80.0, 24.0, SizeMode::Normal), (86.0, 28.0));
        assert_eq!(tooltip_size(144.0, 24.0, SizeMode::Normal), (150.0, 28.0));
        // 内边距与尺寸模式无关（圆角才随 8/6 变）。
        assert_eq!(tooltip_size(80.0, 24.0, SizeMode::Compact), (86.0, 28.0));
    }

    #[test]
    fn direction_helpers() {
        assert!(ArrowDirection::Left.is_side());
        assert!(!ArrowDirection::Top.is_side());
        assert_eq!(ArrowDirection::Top.outward(), (0.0, -1.0));
        assert_eq!(ArrowDirection::Right.outward(), (1.0, 0.0));
    }

    #[test]
    fn rounded_style_sets_arrow_size_without_changing_margin() {
        let s = ArrowSpec::default().with_rounded_arrow(true).with_radius(8.0);
        assert_eq!(s.margin, 5.0);
        assert_eq!(s.radius, 8.0);
        assert!(s.rounded_arrow);
        let reverted = s.with_rounded_arrow(false);
        assert_eq!(reverted.arrow_width, 40.0); // 同 C++：关闭不还原尺寸
    }
}
