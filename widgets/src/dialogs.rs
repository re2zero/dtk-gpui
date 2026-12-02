//! DTK 容器与基础对话框（T14）——DFrame/DHorizontalLine/DVerticalLine/
//! DDialog/DInputDialog。
//!
//! 真值来源：`dtkwidget` 源码 + 本机 DTK 6.7.47 oracle 实测（QApplication +
//! `QWidget::grab()` 逐像素采样；light/dark 两套）。
//!
//! - **DFrame**（dframe.cpp + T42 探针 `t42_layout.cpp`）：QFrame::StyledPanel。
//!   **圆角分支**（frameRounded 默认 true）：drawRoundedRect(rect 内缩 0.5,
//!   PM_FrameRadius 8/6) — Base 填充 + 1px FrameBorder 描边。1px 笔跨 0.5px
//!   边界 → 直边像素底衬是「50% 填充 + 50% 父底」，实测 light 240（父底
//!   Window #F8F8F8）/ 243（父底白）、dark 59（父底 #252525）；内部 Base
//!   #FFFFFF / #282828。**直角分支**：无填充 + 1px WindowText 70%（light 75 /
//!   dark 189）。**NoFrame**：不绘制（连 Base 填充也没有）。
//! - **DHorizontalLine/DVerticalLine**（dframe.h）：QFrame HLine/VLine，sizeHint
//!   **3px 槽**，1px 线画在槽中间行/列（`rect.width()/2`）。线色实测为 **10%
//!   前景色**：light 223 叠在 Window #F8F8F8 上、dark 59 叠在 #252525 上——即
//!   DPalette ObviousBackground，勿用 WindowText（70%）。
//! - **DDialog**（ddialog.cpp + dialog_constants.h）：默认宽
//!   `min(maxWidth, max(sizeHint, 380))`、最小高 120；标题栏高 50（紧凑 40，
//!   dtitlebar `DSizeModeHelper::element(40, 50)`），右侧关闭钮 50×50、图标
//!   12px（DCI window_close）；内容左右边距 10。标题 T5（16px）Medium、alpha .9，
//!   正文 T6（14px）Medium、alpha .7，均居中，行距 1.5，两块间距 5（textLayout
//!   spacing）。首个按钮加入时主布局插入 10px spacer（PM_ContentsSpacing）；
//!   按钮行边距 10/10/10（左右 + 底），按钮高 36、圆角 8、等分拉伸；按钮之间
//!   是 DVerticalLine（高 30/20，实测 1px 着色于 3px 槽位）→ 间隙
//!   5+3+5 = 13。首个 DVerticalLine 隐藏。默认按钮无描边（PM_ButtonDefaultIndicator=0）。
//!   `DIALOG::BORDER_RADIUS=4` 为 constants 死值（C++ 未用于绘制；窗口圆角由
//!   WM 提供，PM_TopLevelWindowRadius=18，属 M4 顶窗任务）。背景此处取
//!   Window（真实 DTK 为 80% 模糊底，blur 明确后置）。
//! - **DInputDialog**（dinputdialog.cpp）：DDialog + `addSpacing(10)` + DLineEdit
//!   内容 + 取消/确定两钮（均 Normal，默认按钮下标 1）。

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, point, px, relative, AnyElement, App, ClickEvent, ElementId, Entity, FontWeight,
    IntoElement, PathBuilder, Pixels, RenderOnce, SharedString, TextAlign, Window,
};

use gpui_kit::component::input::InputState;
use icons::DtkIcon;
use theme::color::{adjust_color, DtkColor};
use theme::palette::Palette;
use theme::state::SizeMode;
use theme::ActiveDtkTheme;

use crate::a11y::{self, A11yExt as _};
use crate::buttons::{child_id, frame_radius_for, PushButton};
use crate::inputs::{line_edit_height_for, line_edit_with};

// ---------------------------------------------------------------------------
// 规格常量（dialog_constants.h + dstyle.cpp + oracle 实测）
// ---------------------------------------------------------------------------

/// DStyle `PM_ContentsMargins`：内容边距（dstyle.cpp 固定 10）。
pub const CONTENTS_MARGINS: f64 = 10.0;
/// DStyle `PM_ContentsSpacing`：内容间距（dstyle.cpp 固定 10）。
pub const CONTENTS_SPACING: f64 = 10.0;
/// DIALOG::DEFAULT_WIDTH：对话框默认/最小宽。
pub const DIALOG_DEFAULT_WIDTH: f64 = 380.0;
/// DIALOG::DEFAULT_HEIGHT：对话框最小高。
pub const DIALOG_DEFAULT_HEIGHT: f64 = 120.0;
/// DIALOG::BORDER_RADIUS（constants 值；C++ 未参与绘制，仅作卡面圆角缺省）。
pub const DIALOG_BORDER_RADIUS: f64 = 4.0;
/// DTitlebar 高：普通模式（dtitlebar `element(40, 50)`）。
pub const DIALOG_TITLEBAR_HEIGHT: f64 = 50.0;
/// DTitlebar 高：紧凑模式。
pub const DIALOG_TITLEBAR_HEIGHT_COMPACT: f64 = 40.0;
/// 内容布局左右边距（`contentLayout->setContentsMargins(10, 0, 10, 0)`）。
pub const DIALOG_CONTENT_MARGIN: f64 = 10.0;
/// 标题与正文间距（`textLayout->setSpacing(5)`）。
pub const DIALOG_TEXT_SPACING: f64 = 5.0;
/// 正文/内容与按钮行的间距（PM_ContentsSpacing，`setSpacer(spacing)`）。
pub const DIALOG_CONTENT_SPACING: f64 = 10.0;
/// 按钮布局间距（`buttonLayout->setSpacing(5)`）。
pub const DIALOG_BUTTON_SPACING: f64 = 5.0;
/// 按钮间 DVerticalLine 的布局槽宽（实测线居中 1px）。
pub const DIALOG_SEPARATOR_WIDTH: f64 = 3.0;
/// 按钮间分割线高：普通模式（`setFixedHeight(element(20, 30))`）。
pub const DIALOG_SEPARATOR_HEIGHT: f64 = 30.0;
/// 按钮间分割线高：紧凑模式。
pub const DIALOG_SEPARATOR_HEIGHT_COMPACT: f64 = 20.0;
/// 按钮布局左右/底边距（DIALOG::BUTTON_LAYOUT_*_MARGIN = 10）。
pub const DIALOG_BUTTON_MARGIN: f64 = 10.0;
/// 标题字号（DFontSizeManager T5；T50 探针：应用字体 16px → T6=16、T5=18）。
pub const DIALOG_TITLE_FONT_SIZE: f64 = 18.0;
/// 正文字号（DFontSizeManager T6；T50 探针：屏上 16px）。
pub const DIALOG_MESSAGE_FONT_SIZE: f64 = 16.0;
/// 标题行高倍率（QLabel 高度 = fontMetrics().height() ≈ 1.5×字号）。
pub const DIALOG_TEXT_LINE_HEIGHT: f64 = 1.5;
/// 标题 alpha（palrtteTransparency -10 → BrightText α .9）。
pub const DIALOG_TITLE_ALPHA: f64 = 0.9;
/// 正文 alpha（palrtteTransparency -30 → BrightText α .7）。
pub const DIALOG_MESSAGE_ALPHA: f64 = 0.7;
/// 关闭钮热区（DTitlebar 按钮区 50×50）。
pub const DIALOG_CLOSE_SIZE: f64 = 50.0;
/// 关闭图标（DCI window_close）绘制尺寸 12。
pub const DIALOG_CLOSE_ICON_SIZE: f64 = 12.0;
/// 关闭图标热区圆角（titlebar 按钮 hover 底）。
pub const DIALOG_CLOSE_RADIUS: f64 = 6.0;
/// 标题栏图标尺寸：普通模式（dtitlebar `element(24, 32)`）。
pub const DIALOG_ICON_SIZE: f64 = 32.0;
/// 标题栏图标尺寸：紧凑模式。
pub const DIALOG_ICON_SIZE_COMPACT: f64 = 24.0;
/// DInputDialog 确定按钮文本（QApplication::translate("DInputDialog","Confirm")）。
/// T19 i18n key：渲染走 `widgets::i18n::t(INPUT_DIALOG_OK_KEY)`。
pub const INPUT_DIALOG_OK_KEY: &str = "dtk.dialog.ok";

#[deprecated(note = "改用 INPUT_DIALOG_OK_KEY + widgets::i18n::t()；下一里程碑删除")]
pub const INPUT_DIALOG_OK_TEXT: &str = "确定";
/// DInputDialog 取消按钮文本（translate("DInputDialog","Cancel")）。
/// T19 i18n key：渲染走 `widgets::i18n::t(INPUT_DIALOG_CANCEL_KEY)`。
pub const INPUT_DIALOG_CANCEL_KEY: &str = "dtk.dialog.cancel";

#[deprecated(note = "改用 INPUT_DIALOG_CANCEL_KEY + widgets::i18n::t()；下一里程碑删除")]
pub const INPUT_DIALOG_CANCEL_TEXT: &str = "取消";
/// DLineEdit 清除钮热区宽（Qt QLineEditIconButton 26×22，oracle T50）。
pub const DIALOG_CLEAR_BUTTON_WIDTH: f64 = 26.0;
/// DLineEdit 清除钮热区高。
pub const DIALOG_CLEAR_BUTTON_HEIGHT: f64 = 22.0;
/// 清除图标白圆半径（oracle：直径 14）。
pub const DIALOG_CLEAR_CIRCLE_RADIUS: f64 = 7.0;
/// 清除图标 X 端点半距（oracle：约 7×7 墨迹）。
pub const DIALOG_CLEAR_X_HALF: f64 = 3.0;

/// 标题栏高度（40/50）。
pub fn dialog_titlebar_height_for(mode: SizeMode) -> f64 {
    crate::sizemode::titlebar_height(mode)
}

/// 按钮间分割线高度（20/30；ddialog.cpp `element(20, 30)`）。
pub fn dialog_separator_height_for(mode: SizeMode) -> f64 {
    crate::sizemode::dialog_button_line_height(mode)
}

/// 标题栏图标尺寸（24/32）。
pub fn dialog_icon_size_for(mode: SizeMode) -> f64 {
    crate::sizemode::dialog_icon_size(mode)
}

/// 按钮之间的实际视觉间隙：spacing 5 + 3px 线槽 + spacing 5 = 13。
pub fn dialog_button_gap() -> f64 {
    2.0 * DIALOG_BUTTON_SPACING + DIALOG_SEPARATOR_WIDTH
}

/// 对话框宽度：`min(max_width, max(size_hint, 380))`（DDialogPrivate::updateSize）。
pub fn dialog_width_for(size_hint: f64, max_width: f64) -> f64 {
    max_width.min(size_hint.max(DIALOG_DEFAULT_WIDTH))
}

/// 对话框高度：`max(content_height, 120)`。
pub fn dialog_height_for(content_height: f64) -> f64 {
    content_height.max(DIALOG_DEFAULT_HEIGHT)
}

/// 标题色：BrightText 透明度 -10%（light 黑 90% / dark 白 90%）。
pub fn dialog_title_color(p: &Palette) -> DtkColor {
    adjust_color(bright_text(p), 0, 0, 0, 0, 0, 0, -10)
}

/// 正文色：BrightText 透明度 -30%（light 黑 70% / dark 白 70%）。
pub fn dialog_message_color(p: &Palette) -> DtkColor {
    adjust_color(bright_text(p), 0, 0, 0, 0, 0, 0, -30)
}

/// 分割线/浅色叠层：ObviousBackground（黑 10% / 白 10%）。
///
/// DStyle 的 QFrame HLine/VLine 实测即此色（#DFDFDF on #F8F8F8）。
pub fn dialog_line_color(p: &Palette) -> DtkColor {
    p.obvious_background()
}

/// DFrame 描边：DPalette FrameBorder（黑 5% / 白 10%）。
pub fn dialog_frame_color(p: &Palette) -> DtkColor {
    p.frame_border()
}

/// DFrame 的 (填充, 描边) 规格——三变体的绘制真值（T42 探针实测）。
///
/// - 圆角 + 有边框：填充缺省 Base（`background` 覆盖）；描边 FrameBorder。
/// - 直角 + 有边框：**无填充**；描边 WindowText 70%（Qt PE_Frame `qDrawPlainRect`）。
/// - `border(false)`（NoFrame）：(None, None)，CE_ShapedFrame 整个不绘制。
pub fn frame_paint_spec(
    p: &Palette,
    rounded: bool,
    border: bool,
    background: Option<DtkColor>,
) -> (Option<DtkColor>, Option<DtkColor>) {
    if !border {
        return (None, None);
    }
    if rounded {
        (Some(background.unwrap_or_else(|| p.base())), Some(p.frame_border()))
    } else {
        (None, Some(p.window_text()))
    }
}

fn bright_text(p: &Palette) -> DtkColor {
    p.q(theme::palette::ColorGroup::Normal, theme::palette::Role::BrightText)
}

// ---------------------------------------------------------------------------
// DFrame（DFrame）
// ---------------------------------------------------------------------------

/// `DFrame`：DTK 框选容器。缺省 Base 底 + FrameBorder 1px + PM_FrameRadius 圆角，
/// 对应 `DFrame(frameRounded=true)` 且 `setBackgroundRole(QPalette::Base)`。
///
/// 绘制结构照 DStyle 实测（T42 探针 `t42_layout.cpp`，亮/暗两轮）：
/// - **圆角分支**：`drawRoundedRect(rect.adjusted(0.5,0.5,-0.5,-0.5), r)`——
///   先用 painter 背景刷（DFrame 设的 Base 刷）填圆角矩形，再用 1px FrameBorder
///   描同一条路径。1px 笔跨 0.5px 边界 → 直边像素的底衬是「50% 填充 + 50% 父底」，
///   故直边实测 light 240（父底 Window #F8F8F8）/ 243（父底白）；
///   dark 59（父底 #252525）。不要再按「α12 直接叠父底」算（会得 236/43）。
/// - **直角分支**（`frameRounded(false)`）：QCommonStyle PE_Frame 走
///   `qDrawPlainRect(rect, WindowText, 1)`——**不填底**、1px WindowText 70%
///   （light 75 on #F8F8F8 / dark 189 on #252525）。
/// - **NoFrame（`border(false)`）**：CE_ShapedFrame 什么都不画（连 Base 填充也没有）。
///   quirk：`setBackgroundRole(DPalette::NoType)` 在圆角分支仍会填白色
///   （QPainter 缺省背景刷是白），本实现不复制该缺陷——`no_background()` 即不填。
#[derive(gpui_kit::IntoElement)]
pub struct Frame {
    id: ElementId,
    rounded: bool,
    background: Option<DtkColor>,
    border: bool,
    padding: Option<Pixels>,
    children: Vec<AnyElement>,
}

impl Frame {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rounded: true,
            background: None,
            border: true,
            padding: None,
            children: Vec::new(),
        }
    }

    /// `setFrameRounded(false)`：直角。
    pub fn rounded(mut self, rounded: bool) -> Self {
        self.rounded = rounded;
        self
    }

    /// 指定底色（缺省 Base）；透明用 [`Self::no_background`]。
    pub fn background(mut self, color: DtkColor) -> Self {
        self.background = Some(color);
        self
    }

    /// `setBackgroundRole(DPalette::NoType)`：不绘底色。
    pub fn no_background(mut self) -> Self {
        self.background = Some(DtkColor::rgba(0.0, 0.0, 0.0, 0.0));
        self
    }

    /// 是否绘制 FrameBorder 描边（缺省开）。
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = Some(px(padding as f32));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for Frame {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let radius = if self.rounded {
            frame_radius_for(mode) as f32
        } else {
            0.0
        };
        // 三变体语义见 frame_paint_spec（直角不填底、NoFrame 不绘制）。
        let (fill, stroke) = frame_paint_spec(&p, self.rounded, self.border, self.background);

        div()
            .id(self.id)
            .relative()
            .when(fill.is_some() || stroke.is_some(), |d| {
                d.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let x = bounds.origin.x + px(0.5);
                            let y = bounds.origin.y + px(0.5);
                            let w = bounds.size.width - px(1.);
                            let h = bounds.size.height - px(1.);
                            if let Some(fill) = fill {
                                let mut b = PathBuilder::fill();
                                rounded_rect_into(&mut b, x, y, w, h, px(radius));
                                if let Ok(path) = b.build() {
                                    window.paint_path(path, fill.to_hsla());
                                }
                            }
                            if let Some(stroke) = stroke {
                                let mut b = PathBuilder::stroke(px(1.));
                                rounded_rect_into(&mut b, x, y, w, h, px(radius));
                                if let Ok(path) = b.build() {
                                    window.paint_path(path, stroke.to_hsla());
                                }
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .when_some(self.padding, |d, pad| d.p(pad))
            .children(self.children)
    }
}

/// 圆弧半径 clamp 后的圆角矩形路径（`QPainterPath::addRoundedRect` 同构）。
/// 半径为 0 时退化成直角矩形（四个 1/4 圆仍按 0 半径走 arc_to，生成同一条直边）。
pub(crate) fn rounded_rect_into(b: &mut PathBuilder, x: Pixels, y: Pixels, w: Pixels, h: Pixels, r: Pixels) {
    let r = r.max(px(0.)).min(w / 2.).min(h / 2.);
    b.move_to(point(x + r, y));
    b.line_to(point(x + w - r, y));
    b.arc_to(point(r, r), px(0.), false, true, point(x + w, y + r));
    b.line_to(point(x + w, y + h - r));
    b.arc_to(point(r, r), px(0.), false, true, point(x + w - r, y + h));
    b.line_to(point(x + r, y + h));
    b.arc_to(point(r, r), px(0.), false, true, point(x, y + h - r));
    b.line_to(point(x, y + r));
    b.arc_to(point(r, r), px(0.), false, true, point(x + r, y));
    b.close();
}

// ---------------------------------------------------------------------------
// DHorizontalLine / DVerticalLine
// ---------------------------------------------------------------------------

/// `DHorizontalLine` 的布局槽高（QFrame HLine `sizeHint().height() == 3`，oracle 实测）。
pub const LINE_SLOT_SIZE: f64 = 3.0;

/// 线在槽内的起点：`floor((slot - thickness) / 2)`。
///
/// Qt `CE_ShapedFrame` 用整数除法 `rect.height()/2` 取线所在行（槽 3 → 行 1），
/// 这里等价于居中偏移向下取整。
pub fn line_offset_in_slot(slot: f64, thickness: f64) -> f64 {
    ((slot - thickness) / 2.0).floor().max(0.0)
}

/// `DHorizontalLine`：QFrame HLine。1px 线画在 3px 槽的中间行
/// （`CE_ShapedFrame`：`y = rect.y() + rect.height()/2`），线色缺省
/// DPalette ObviousBackground 10%（light 223 on #F8F8F8 / dark 59 on #252525）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct HorizontalLine {
    id: ElementId,
    color: Option<DtkColor>,
    thickness: f64,
    slot: f64,
}

impl HorizontalLine {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: None,
            thickness: 1.0,
            slot: LINE_SLOT_SIZE,
        }
    }

    pub fn color(mut self, color: DtkColor) -> Self {
        self.color = Some(color);
        self
    }

    /// 线宽（缺省 1）。
    pub fn thickness(mut self, thickness: f64) -> Self {
        self.thickness = thickness;
        self
    }

    /// 布局槽高（缺省 3，对应 QFrame sizeHint）；线在槽内居中。
    pub fn slot(mut self, slot: f64) -> Self {
        self.slot = slot;
        self
    }
}

impl RenderOnce for HorizontalLine {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .color
            .unwrap_or_else(|| dialog_line_color(cx.dtk_palette()));
        let slot = self.slot.max(0.0);
        let line = self.thickness.max(0.0);
        let top = line_offset_in_slot(slot, line);
        div()
            .id(self.id)
            .w_full()
            .h(px(slot as f32))
            .relative()
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(top as f32))
                    .h(px(line as f32))
                    .bg(color.to_hsla()),
            )
    }
}

/// `DVerticalLine`：QFrame VLine。1px 线画在 3px 槽的中间列
/// （`x = rect.x() + rect.width()/2`），线色同 [`HorizontalLine`]。
///
/// 高度缺省撑满父容器；DDialog 按钮间为 30（紧凑 20）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct VerticalLine {
    id: ElementId,
    color: Option<DtkColor>,
    thickness: f64,
    height: Option<f64>,
    slot: f64,
}

impl VerticalLine {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: None,
            thickness: 1.0,
            height: None,
            slot: LINE_SLOT_SIZE,
        }
    }

    pub fn color(mut self, color: DtkColor) -> Self {
        self.color = Some(color);
        self
    }

    /// 线宽（缺省 1）。
    pub fn thickness(mut self, thickness: f64) -> Self {
        self.thickness = thickness;
        self
    }

    /// 布局槽宽（缺省 3，对应 QFrame sizeHint）；线在槽内居中。
    pub fn slot(mut self, slot: f64) -> Self {
        self.slot = slot;
        self
    }

    /// 槽高（Qt `setFixedHeight`）。
    pub fn height(mut self, height: f64) -> Self {
        self.height = Some(height);
        self
    }
}

impl RenderOnce for VerticalLine {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .color
            .unwrap_or_else(|| dialog_line_color(cx.dtk_palette()));
        let slot = self.slot.max(0.0);
        let line = self.thickness.max(0.0);
        let left = line_offset_in_slot(slot, line);
        let el = div()
            .id(self.id)
            .w(px(slot as f32))
            .relative()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(left as f32))
                    .w(px(line as f32))
                    .bg(color.to_hsla()),
            );
        match self.height {
            Some(h) => el.h(px(h as f32)),
            None => el.h_full(),
        }
    }
}

// ---------------------------------------------------------------------------
// DDialog
// ---------------------------------------------------------------------------

/// DDialog 按钮类型（`DDialog::ButtonType`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DialogButtonKind {
    /// `ButtonNormal`：DPushButton。
    #[default]
    Normal,
    /// `ButtonWarning`：DWarningButton（TextWarning 文本）。
    Warning,
    /// `ButtonRecommend`：DSuggestButton（Highlight 渐变底）。
    Recommend,
}

/// 两个 CJK 字符的按钮文本在 DTK 中插入 U+00A0（`DDialog::insertButton`：
/// 文本恰 2 字符且两字符均为 Han/Katakana/Hiragana/Hangul 时插 QChar::Nbsp）。
pub fn dialog_button_text(label: &str) -> SharedString {
    fn is_cjk_script(c: char) -> bool {
        matches!(
            c as u32,
            0x2E80..=0x2EFF        // CJK Radicals Supplement
            | 0x3005 | 0x3007
            | 0x3400..=0x4DBF      // CJK Unified Ideographs Extension A
            | 0x4E00..=0x9FFF      // CJK Unified Ideographs
            | 0xF900..=0xFAFF      // CJK Compatibility Ideographs
            | 0x3040..=0x309F      // Hiragana
            | 0x30A0..=0x30FF      // Katakana
            | 0x31F0..=0x31FF      // Katakana Phonetic Extensions
            | 0x1100..=0x11FF      // Hangul Jamo
            | 0x3130..=0x318F      // Hangul Compatibility Jamo
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7AF      // Hangul Syllables
            | 0xD7B0..=0xD7FF
        )
    }
    let chars: Vec<char> = label.chars().collect();
    if chars.len() == 2 && chars.iter().all(|c| is_cjk_script(*c)) {
        SharedString::from(format!("{}\u{00A0}{}", chars[0], chars[1]))
    } else {
        SharedString::from(label)
    }
}

/// 对话框按钮规格：文本 + 类型 + 是否默认（默认按钮无视觉差异，仅回车语义）。
#[derive(Clone)]
pub struct DialogButton {
    id: ElementId,
    label: SharedString,
    kind: DialogButtonKind,
    is_default: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl DialogButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: DialogButtonKind::Normal,
            is_default: false,
            on_click: None,
        }
    }

    /// `DialogButtonKind::Warning` 形态。
    pub fn warning(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            kind: DialogButtonKind::Warning,
            ..Self::new(id, label)
        }
    }

    /// `DialogButtonKind::Recommend` 形态。
    pub fn recommend(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            kind: DialogButtonKind::Recommend,
            ..Self::new(id, label)
        }
    }

    pub fn kind(mut self, kind: DialogButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// 默认按钮（`setDefaultButton`）：回车触发；DStyle 不额外描边。
    pub fn default_button(mut self) -> Self {
        self.is_default = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// `DDialog`：DTK 基础对话框（卡面 + 标题栏 + 标题/正文 + 内容 + 按钮行）。
///
/// 作为「已渲染的对话框卡面」用于 gallery / 自定义弹层；顶层窗口装饰
/// （18 圆角、阴影、模糊）属 M4 Window 页。
#[derive(gpui_kit::IntoElement)]
pub struct Dialog {
    id: ElementId,
    icon: Option<DtkIcon>,
    title: Option<SharedString>,
    message: Option<SharedString>,
    content: Option<AnyElement>,
    content_gap: f64,
    buttons: Vec<DialogButton>,
    close_visible: bool,
    on_close: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    radius: f64,
    width: f64,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            title: None,
            message: None,
            content: None,
            content_gap: 0.0,
            buttons: Vec::new(),
            close_visible: true,
            on_close: None,
            radius: DIALOG_BORDER_RADIUS,
            width: DIALOG_DEFAULT_WIDTH,
        }
    }

    /// `setIcon`：标题栏左侧图标（DDialog 把图标交给 DTitlebar）。
    pub fn icon(mut self, icon: DtkIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `setTitle`（T5 Medium，居中，α .9）。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `setMessage`（T6 Medium，居中，α .7）。
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// `addContent`：标题/正文之下的自定义内容（宽撑满内容区）。
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// `addSpacing`：内容之上/内容区内的间距（DInputDialog 用 10）。
    pub fn content_gap(mut self, gap: f64) -> Self {
        self.content_gap = gap;
        self
    }

    /// `addButton`：按调用顺序追加按钮（等分宽度）。
    pub fn button(mut self, button: DialogButton) -> Self {
        self.buttons.push(button);
        self
    }

    /// `setCloseButtonVisible`：右上关闭钮。
    pub fn close_visible(mut self, visible: bool) -> Self {
        self.close_visible = visible;
        self
    }

    /// 关闭钮回调（`aboutToClose`/`reject` 语义由调用方决定）。
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// 卡面圆角（缺省 DIALOG::BORDER_RADIUS 4）。
    pub fn radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    /// 卡面宽度（缺省 380；`updateSize` 的 `max(sizeHint, 380)` 语义）。
    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    /// 默认按钮下标（`setDefaultButton` 的落点；无则 None）。
    pub fn default_button_index(&self) -> Option<usize> {
        self.buttons.iter().position(|b| b.is_default)
    }

    /// 是否含内容控件（`contentCount() > 0`）。
    pub fn has_content(&self) -> bool {
        self.content.is_some()
    }

    /// 按钮数量（`buttonCount()`）。
    pub fn button_count(&self) -> usize {
        self.buttons.len()
    }
}

impl RenderOnce for Dialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let id = self.id.clone();
        let line = dialog_line_color(&p).to_hsla();
        let titlebar_height = dialog_titlebar_height_for(mode);
        let separator_height = dialog_separator_height_for(mode);
        // 对话框可访问名：标题 → 正文 → 通用「对话框」。
        let a11y_label = self
            .title
            .clone()
            .or_else(|| self.message.clone())
            .unwrap_or_else(|| a11y::label(a11y::KEY_DIALOG));
        let a11y_id = a11y::id("dialog", &id.to_string());

        // ---- 标题栏：图标（左）+ 弹簧 + 关闭钮（右 50×50，图标 12）
        let mut titlebar = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h(px(titlebar_height as f32))
            .flex_shrink_0();
        if let Some(icon) = self.icon {
            titlebar = titlebar.child(
                div()
                    .flex()
                    .items_center()
                    .pl(px(10.))
                    .child(icon.size(px(dialog_icon_size_for(mode) as f32))),
            );
        }
        titlebar = titlebar.child(div().flex_1());
        if self.close_visible {
            let close_color = p.button_text().to_hsla();
            let on_close = self.on_close.clone();
            let glyph = px(DIALOG_CLOSE_ICON_SIZE as f32);
            let close_id = child_id(&id, "close");
            let close_a11y_id = a11y::id("dialog", &close_id.to_string());
            titlebar = titlebar.child(
                div()
                    .id(close_id)
                    .a11y_role(a11y::Role::Button)
                    .a11y_id(close_a11y_id)
                    .a11y_label(a11y::label(a11y::KEY_DIALOG_CLOSE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(DIALOG_CLOSE_SIZE as f32))
                    .h_full()
                    .rounded(px(DIALOG_CLOSE_RADIUS as f32))
                    .cursor_pointer()
                    .hover(|s| s.bg(line))
                    .active(|s| s.bg(line))
                    .when_some(on_close, |d, cb| {
                        d.on_click(move |e, w, cx| cb(e, w, cx))
                    })
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                // DCI window_close 墨迹 10×10（T25/T50 oracle：关闭钮
                                // 50×50 内的 X bbox 起止 350..359，端角 AA 161/190）。
                                // 12px 画布端点内缩 1.6 → 含 1.2 笔宽后 bbox 恰 10px。
                                let inset = px(1.6);
                                let (x0, y0) =
                                    (bounds.origin.x + inset, bounds.origin.y + inset);
                                let (x1, y1) = (
                                    bounds.origin.x + glyph - inset,
                                    bounds.origin.y + glyph - inset,
                                );
                                let mut path = PathBuilder::stroke(px(1.2));
                                path.move_to(point(x0, y0));
                                path.line_to(point(x1, y1));
                                path.move_to(point(x1, y0));
                                path.line_to(point(x0, y1));
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, close_color);
                                }
                            },
                        )
                        .w(glyph)
                        .h(glyph),
                    ),
            );
        }

        // ---- 内容区：标题 / 正文（左右 10，行高 1.5，居中）
        let has_title = self.title.is_some();
        let mut body = div()
            .flex()
            .flex_col()
            .w_full()
            .px(px(DIALOG_CONTENT_MARGIN as f32));
        if let Some(title) = self.title {
            body = body.child(
                div()
                    .w_full()
                    .text_size(px(DIALOG_TITLE_FONT_SIZE as f32))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(DIALOG_TEXT_LINE_HEIGHT as f32))
                    .text_align(TextAlign::Center)
                    .text_color(dialog_title_color(&p).to_hsla())
                    .child(title),
            );
        }
        if let Some(message) = self.message {
            if has_title {
                body = body.child(div().h(px(DIALOG_TEXT_SPACING as f32)));
            }
            body = body.child(
                div()
                    .w_full()
                    .text_size(px(DIALOG_MESSAGE_FONT_SIZE as f32))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(DIALOG_TEXT_LINE_HEIGHT as f32))
                    .text_align(TextAlign::Center)
                    .text_color(dialog_message_color(&p).to_hsla())
                    .child(message),
            );
        }
        if self.content.is_some() && self.content_gap > 0.0 {
            body = body.child(div().h(px(self.content_gap as f32)));
        }
        if let Some(content) = self.content {
            body = body.child(content);
        }

        // ---- 按钮行：10px spacer + 行边距 10/10/10，按钮等分 + 13px 间隙（线居中）
        let mut buttons = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            // 按钮间：spacing 5 + 线槽 3 + spacing 5 = 13（oracle 实测 btn0 右缘
            // 184 → btn1 左缘 197）；1px 线在 3px 槽内居中。
            .gap(px(DIALOG_BUTTON_SPACING as f32));
        let count = self.buttons.len();
        for (i, button) in self.buttons.into_iter().enumerate() {
            if i > 0 {
                buttons = buttons.child(
                    div()
                        .w(px(DIALOG_SEPARATOR_WIDTH as f32))
                        .h(px(separator_height as f32))
                        .flex_shrink_0()
                        .flex()
                        .justify_center()
                        .child(div().w(px(1.)).h_full().bg(line)),
                );
            }
            let label = dialog_button_text(button.label.as_ref());
            let mut el = match button.kind {
                DialogButtonKind::Normal => PushButton::new(button.id.clone(), label),
                DialogButtonKind::Warning => PushButton::warning(button.id.clone(), label),
                DialogButtonKind::Recommend => PushButton::suggest(button.id.clone(), label),
            }
            .stretch();
            if let Some(cb) = button.on_click {
                el = el.on_click(move |e, w, cx| cb(e, w, cx));
            }
            buttons = buttons.child(el);
        }

        let mut card = div()
            .id(id)
            .a11y_role(a11y::Role::Dialog)
            .a11y_id(a11y_id)
            .a11y_label(a11y_label)
            .flex()
            .flex_col()
            .w(px(self.width as f32))
            .flex_shrink_0()
            .rounded(px(self.radius as f32))
            .overflow_hidden()
            .bg(p.window().to_hsla())
            .child(titlebar)
            .child(body);
        if count > 0 {
            card = card
                .child(div().h(px(DIALOG_CONTENT_SPACING as f32)))
                .child(
                    buttons
                        .px(px(DIALOG_BUTTON_MARGIN as f32))
                        .pb(px(DIALOG_BUTTON_MARGIN as f32)),
                );
        }
        card
    }
}

// ---------------------------------------------------------------------------
// DInputDialog
// ---------------------------------------------------------------------------

/// DInputDialog 按钮规格：`(文本, 类型, 是否默认)`——两钮均 Normal，确定默认
/// （dinputdialog.cpp：`addButtons({"Cancel","Confirm"})` + `setDefaultButton(1)`）。
/// 按钮规格的 i18n key 版（T19）：文本由渲染层 `t()` 解析。
pub fn input_dialog_button_spec_keys() -> [(&'static str, DialogButtonKind, bool); 2] {
    [(INPUT_DIALOG_CANCEL_KEY, DialogButtonKind::Normal, false),
     (INPUT_DIALOG_OK_KEY, DialogButtonKind::Normal, true)]
}

#[deprecated(note = "改用 input_dialog_button_spec_keys()；下一里程碑删除")]
#[allow(deprecated)]
pub fn input_dialog_button_specs() -> [(&'static str, DialogButtonKind, bool); 2] {
    [
        (INPUT_DIALOG_CANCEL_TEXT, DialogButtonKind::Normal, false),
        (INPUT_DIALOG_OK_TEXT, DialogButtonKind::Normal, true),
    ]
}

/// `DInputDialog`：DDialog + 10px 间距 + DLineEdit + 取消/确定。
///
/// 输入态由调用方持有（`Entity<InputState>`）；确定回调里读 `state.read(cx).value()`
/// 即可（`InputState::value()`）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct InputDialog {
    id: ElementId,
    state: Entity<InputState>,
    title: Option<SharedString>,
    message: Option<SharedString>,
    on_accept: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_cancel: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl InputDialog {
    pub fn new(id: impl Into<ElementId>, state: Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state,
            title: None,
            message: None,
            on_accept: None,
            on_cancel: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// 确定（默认按钮）回调。
    pub fn on_accept(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_accept = Some(Rc::new(handler));
        self
    }

    /// 取消回调。
    pub fn on_cancel(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for InputDialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        // DLineEdit 的清除钮：有文本时常驻（Qt QLineEditIconButton 26×22，白圆 14 +
        // 8×8 灰蓝 X #838C9C；T50 oracle）。gpui-kit Input 自带的 cleanable 只在悬停/
        // 聚焦时显示，且是无底 X 图标，视觉不符 —— 这里在 InputDialog 内叠加。
        let state = self.state.clone();
        let has_text = !state.read(cx).value().is_empty();
        let edit_h = line_edit_height_for(cx);
        let clear = div()
            .id(child_id(&id, "clear"))
            .a11y_role(a11y::Role::Button)
            .a11y_id(a11y::id("dialog", &child_id(&id, "clear").to_string()))
            .a11y_label(a11y::label(a11y::KEY_INPUT_CLEAR))
            .absolute()
            .right(px(3.))
            .top(px(((edit_h - DIALOG_CLEAR_BUTTON_HEIGHT) / 2.0) as f32))
            .w(px(DIALOG_CLEAR_BUTTON_WIDTH as f32))
            .h(px(DIALOG_CLEAR_BUTTON_HEIGHT as f32))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                state.update(cx, |s, cx| s.set_value("", window, cx));
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let cx0 = bounds.origin.x + bounds.size.width / 2.0;
                        let cy0 = bounds.origin.y + bounds.size.height / 2.0;
                        let r = px(DIALOG_CLEAR_CIRCLE_RADIUS as f32);
                        let mut circle = PathBuilder::fill();
                        rounded_rect_into(
                            &mut circle,
                            cx0 - r,
                            cy0 - r,
                            px(DIALOG_CLEAR_CIRCLE_RADIUS as f32 * 2.0),
                            px(DIALOG_CLEAR_CIRCLE_RADIUS as f32 * 2.0),
                            r,
                        );
                        if let Ok(path) = circle.build() {
                            window.paint_path(path, gpui_kit::white());
                        }
                        let k = px(DIALOG_CLEAR_X_HALF as f32);
                        let mut x = PathBuilder::stroke(px(1.5));
                        x.move_to(point(cx0 - k, cy0 - k));
                        x.line_to(point(cx0 + k, cy0 + k));
                        x.move_to(point(cx0 + k, cy0 - k));
                        x.line_to(point(cx0 - k, cy0 + k));
                        if let Ok(path) = x.build() {
                            window.paint_path(path, DtkColor::from_rgba8(0x83, 0x8C, 0x9C, 255).to_hsla());
                        }
                    },
                )
                .w_full()
                .h_full(),
            );
        let content = div()
            .relative()
            .child(line_edit_with(
                &self.state,
                format!("{}-edit", id),
                a11y::label(a11y::KEY_INPUT_TEXT),
                cx,
            ))
            .when(has_text, |d| d.child(clear));
        let mut dialog = Dialog::new(child_id(&id, "dialog"))
            .content_gap(DIALOG_CONTENT_SPACING)
            .content(content);
        if let Some(title) = self.title {
            dialog = dialog.title(title);
        }
        if let Some(message) = self.message {
            dialog = dialog.message(message);
        }
        for (i, (key, kind, is_default)) in
            input_dialog_button_spec_keys().into_iter().enumerate()
        {
            let text = crate::i18n::t(key);
            let callback = if i == 1 {
                self.on_accept.clone()
            } else {
                self.on_cancel.clone()
            };
            let mut button = DialogButton::new(child_id(&id, format!("button-{i}")), text)
                .kind(kind);
            if is_default {
                button = button.default_button();
            }
            if let Some(cb) = callback {
                button = button.on_click(move |e, w, cx| cb(e, w, cx));
            }
            dialog = dialog.button(button);
        }
        dialog
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inputs::line_edit_height_for;
    use theme::palette::standard_palette;

    fn palette(dark: bool) -> Palette {
        if dark {
            standard_palette(theme::ColorType::Dark)
        } else {
            standard_palette(theme::ColorType::Light)
        }
    }

    #[test]
    fn dialogs_constants_match_dialog_constants_h() {
        // dialog_constants.h：DEFAULT_WIDTH 380 / DEFAULT_HEIGHT 120 / BORDER_RADIUS 4
        assert_eq!(DIALOG_DEFAULT_WIDTH, 380.0);
        assert_eq!(DIALOG_DEFAULT_HEIGHT, 120.0);
        assert_eq!(DIALOG_BORDER_RADIUS, 4.0);
        // 布局常量：内容 10、文本间距 5、按钮 spacer 10、按钮边距 10
        assert_eq!(DIALOG_CONTENT_MARGIN, 10.0);
        assert_eq!(DIALOG_TEXT_SPACING, 5.0);
        assert_eq!(DIALOG_CONTENT_SPACING, 10.0);
        assert_eq!(DIALOG_BUTTON_SPACING, 5.0);
        assert_eq!(DIALOG_BUTTON_MARGIN, 10.0);
        // 标题栏 / 关闭 / 图标
        assert_eq!(DIALOG_TITLEBAR_HEIGHT, 50.0);
        assert_eq!(DIALOG_TITLEBAR_HEIGHT_COMPACT, 40.0);
        assert_eq!(DIALOG_CLOSE_SIZE, 50.0);
        assert_eq!(DIALOG_CLOSE_ICON_SIZE, 12.0);
        assert_eq!(DIALOG_ICON_SIZE, 32.0);
        assert_eq!(DIALOG_ICON_SIZE_COMPACT, 24.0);
        // 字号：T5=18、T6=16（应用字体 16px + DFontSizeManager 基准差 +2），行高 1.5
        assert_eq!(DIALOG_TITLE_FONT_SIZE, 18.0);
        assert_eq!(DIALOG_MESSAGE_FONT_SIZE, 16.0);
        assert_eq!(DIALOG_TITLE_FONT_SIZE - DIALOG_MESSAGE_FONT_SIZE, 2.0);
        assert_eq!(DIALOG_TEXT_LINE_HEIGHT, 1.5);
    }

    #[test]
    fn dialogs_geometry_helpers() {
        // 标题栏 50/40；分割线 30/20；图标 32/24
        assert_eq!(dialog_titlebar_height_for(SizeMode::Normal), 50.0);
        assert_eq!(dialog_titlebar_height_for(SizeMode::Compact), 40.0);
        assert_eq!(dialog_separator_height_for(SizeMode::Normal), 30.0);
        assert_eq!(dialog_separator_height_for(SizeMode::Compact), 20.0);
        assert_eq!(dialog_icon_size_for(SizeMode::Normal), 32.0);
        assert_eq!(dialog_icon_size_for(SizeMode::Compact), 24.0);
        // 按钮间隙 = 5 + 3 + 5 = 13（oracle 实测 btn0 右缘 184 → btn1 左缘 197）
        assert_eq!(dialog_button_gap(), 13.0);
        // 宽度 clamp：min(max, max(hint, 380))
        assert_eq!(dialog_width_for(200.0, f64::MAX), 380.0);
        assert_eq!(dialog_width_for(500.0, f64::MAX), 500.0);
        assert_eq!(dialog_width_for(500.0, 400.0), 400.0);
        // 高度下限 120
        assert_eq!(dialog_height_for(80.0), 120.0);
        assert_eq!(dialog_height_for(162.0), 162.0);
    }

    #[test]
    fn dialogs_colors_truth() {
        let light = palette(false);
        let dark = palette(true);

        // 标题：BrightText 透明度 -10%（light 黑 .9 / dark 白 .9）；
        // C++ 整数截断 → alpha 229（oracle 实测 #E5000000 / #E5FFFFFF）
        let t = dialog_title_color(&light);
        assert_eq!((t.r, t.g, t.b), (0.0, 0.0, 0.0));
        assert_eq!((t.a * 255.0).round() as i32, 229);
        assert_eq!(t.to_hex(), "#000000E5");
        let t = dialog_title_color(&dark);
        assert_eq!((t.r, t.g, t.b), (1.0, 1.0, 1.0));
        assert_eq!(t.to_hex(), "#FFFFFFE5");

        // 正文：透明度 -30% → alpha 178（oracle 实测 #B2000000 / #B2FFFFFF）
        let m = dialog_message_color(&light);
        assert_eq!((m.a * 255.0).round() as i32, 178);
        assert_eq!(m.to_hex(), "#000000B2");
        let m = dialog_message_color(&dark);
        assert_eq!((m.r, m.g, m.b), (1.0, 1.0, 1.0));
        assert_eq!(m.to_hex(), "#FFFFFFB2");

        // 分割线：黑 10% / 白 10%（T42 oracle：#DFDFDF on #F8F8F8 / #3B3B3B on #252525）
        assert_eq!(dialog_line_color(&light).to_hex(), "#00000019");
        assert_eq!(dialog_line_color(&dark).to_hex(), "#FFFFFF19");

        // DFrame 描边：黑 5% / 白 10%（T42 oracle：直边 light 240 on #F8F8F8、dark 59 on #252525——
        // 1px 笔跨 0.5px 边界，底衬是「50% 填充 + 50% 父底」）
        let f = dialog_frame_color(&light);
        assert_eq!((f.r, f.g, f.b), (0.0, 0.0, 0.0));
        assert!((f.a - 12.0 / 255.0).abs() < 1e-9);
        let f = dialog_frame_color(&dark);
        assert_eq!((f.r, f.g, f.b), (1.0, 1.0, 1.0));
        assert!((f.a - 25.0 / 255.0).abs() < 1e-9);

        // 与显式分派一致
        assert_eq!(dialog_line_color(&light), light.obvious_background());
        assert_eq!(dialog_frame_color(&dark), dark.frame_border());
    }

    #[test]
    fn dialogs_frame_paint_spec_matches_qt_variants() {
        let light = palette(false);
        let dark = palette(true);
        // 圆角：Base 填充 + FrameBorder 描边
        let (fill, stroke) = frame_paint_spec(&light, true, true, None);
        assert_eq!(fill, Some(light.base()));
        assert_eq!(stroke, Some(light.frame_border()));
        // 圆角 + 自定义底色：底色覆盖 Base，描边不变
        let custom = DtkColor::from_rgba8(0x12, 0x34, 0x56, 255);
        let (fill, stroke) = frame_paint_spec(&light, true, true, Some(custom));
        assert_eq!(fill, Some(custom));
        assert_eq!(stroke, Some(light.frame_border()));
        // 直角：不填底、WindowText 70%（light 黑 178 → 叠 #F8F8F8 = 75）
        let (fill, stroke) = frame_paint_spec(&light, false, true, None);
        assert_eq!(fill, None);
        assert_eq!(stroke, Some(light.window_text()));
        assert_eq!(stroke.unwrap().to_hex(), "#000000B2");
        let (fill, stroke) = frame_paint_spec(&dark, false, true, None);
        assert_eq!(fill, None);
        assert_eq!(stroke.unwrap().to_hex(), "#FFFFFFB2");
        // NoFrame：什么都不画（连 Base 填充也没有，oracle 内部 = 父底）
        assert_eq!(frame_paint_spec(&light, true, false, None), (None, None));
        assert_eq!(frame_paint_spec(&light, false, false, None), (None, None));
    }

    #[test]
    fn dialogs_button_kind_mapping() {
        // ButtonNormal/Warning/Recommend → PushButton 三形态
        assert_eq!(DialogButtonKind::default(), DialogButtonKind::Normal);
        assert_eq!(
            DialogButton::new("b", "普通").kind,
            DialogButtonKind::Normal
        );
        assert_eq!(
            DialogButton::warning("b", "警告").kind,
            DialogButtonKind::Warning
        );
        assert_eq!(
            DialogButton::recommend("b", "推荐").kind,
            DialogButtonKind::Recommend
        );
        // 默认按钮语义
        assert!(!DialogButton::new("b", "x").is_default);
        assert!(DialogButton::new("b", "x").default_button().is_default);
    }

    #[test]
    fn dialogs_builder_semantics() {
        let mut dialog = Dialog::new("dlg")
            .title("标题")
            .message("正文")
            .width(420.0)
            .radius(18.0)
            .content_gap(10.0)
            .button(DialogButton::new("b0", "取消"))
            .button(DialogButton::recommend("b1", "授权").default_button());
        assert!(dialog.has_content() == false);
        dialog = dialog.content(div().child("password"));
        assert!(dialog.has_content());
        assert_eq!(dialog.button_count(), 2);
        assert_eq!(dialog.default_button_index(), Some(1));
        assert_eq!(dialog.width, 420.0);
        assert_eq!(dialog.radius, 18.0);
        assert_eq!(dialog.content_gap, 10.0);
        assert!(dialog.close_visible);

        // 关闭钮可隐藏；默认按钮唯一性按顺序取首个
        let d = Dialog::new("d2")
            .close_visible(false)
            .button(DialogButton::new("a", "1").default_button())
            .button(DialogButton::new("b", "2").default_button());
        assert!(!d.close_visible);
        assert_eq!(d.default_button_index(), Some(0));
        // 无按钮 → 无默认按钮
        assert_eq!(Dialog::new("d3").default_button_index(), None);
    }

    #[test]
    #[allow(deprecated)]
    fn dialogs_input_dialog_button_specs() {
        // dinputdialog.cpp：Cancel + Confirm，均 Normal，默认按钮下标 1
        let specs = input_dialog_button_specs();
        // T19：key 版与旧文本版结构一致。
        let keyed = input_dialog_button_spec_keys();
        assert_eq!(keyed[0].0, INPUT_DIALOG_CANCEL_KEY);
        assert_eq!(keyed[1].0, INPUT_DIALOG_OK_KEY);
        assert_eq!((keyed[0].1, keyed[0].2), (specs[0].1, specs[0].2));
        assert_eq!((keyed[1].1, keyed[1].2), (specs[1].1, specs[1].2));
        assert_eq!(specs[0].0, INPUT_DIALOG_CANCEL_TEXT);
        assert_eq!(specs[0].1, DialogButtonKind::Normal);
        assert!(!specs[0].2);
        assert_eq!(specs[1].0, INPUT_DIALOG_OK_TEXT);
        assert_eq!(specs[1].1, DialogButtonKind::Normal);
        assert!(specs[1].2);
        assert_eq!(INPUT_DIALOG_OK_TEXT, "确定");
        assert_eq!(INPUT_DIALOG_CANCEL_TEXT, "取消");
        // DInputDialog 额外 10px 间距（addSpacing(10)）
        assert_eq!(DIALOG_CONTENT_SPACING, 10.0);
        // 两字符 CJK 文本插入 U+00A0（DDialog::insertButton 的 QChar::Nbsp）
        assert_eq!(dialog_button_text("取消").as_ref(), "取\u{00A0}消");
        assert_eq!(dialog_button_text("授权").as_ref(), "授\u{00A0}权");
        assert_eq!(dialog_button_text("普通").as_ref(), "普\u{00A0}通");
        // 非两字符 / 非 CJK → 原样
        assert_eq!(dialog_button_text("OK").as_ref(), "OK");
        assert_eq!(dialog_button_text("关闭窗口").as_ref(), "关闭窗口");
        assert_eq!(dialog_button_text("确定!").as_ref(), "确定!");
    }

    #[test]
    fn dialogs_frame_and_line_defaults() {
        // PM_FrameRadius：普通 8 / 紧凑 6（DFrame 缺省圆角）
        assert_eq!(frame_radius_for(SizeMode::Normal), 8.0);
        assert_eq!(frame_radius_for(SizeMode::Compact), 6.0);
        // 线宽 1、槽 3（QFrame HLine/VLine sizeHint）；线在槽内 floor((slot-1)/2)
        let line = HorizontalLine::new("h");
        assert_eq!(line.thickness, 1.0);
        assert_eq!(line.slot, LINE_SLOT_SIZE);
        assert_eq!(line.slot, 3.0);
        assert!(line.color.is_none());
        let line = VerticalLine::new("v");
        assert_eq!(line.thickness, 1.0);
        assert_eq!(line.slot, 3.0);
        assert!(line.height.is_none());
        assert_eq!(line.height(30.0).height, Some(30.0));
        assert_eq!(line_offset_in_slot(3.0, 1.0), 1.0);
        assert_eq!(line_offset_in_slot(20.0, 1.0), 9.0); // Qt: y+h/2 = 10 → 行 10
        assert_eq!(line_offset_in_slot(1.0, 1.0), 0.0);
        // 输入框高（T59 探针）：普通 36 / 紧凑 30；对话框按钮高
        // max(PM_ButtonMinimizedSize, 行高+4) = 36 / 28
        let line = crate::sizemode::APP_FONT_LINE_HEIGHT;
        assert_eq!(crate::sizemode::line_edit_height(SizeMode::Normal, line), 36.0);
        assert_eq!(crate::sizemode::line_edit_height(SizeMode::Compact, line), 30.0);
        assert_eq!(
            crate::sizemode::push_button_height(SizeMode::Normal, crate::sizemode::APP_FONT_LINE_HEIGHT),
            36.0
        );
        assert_eq!(
            crate::sizemode::push_button_height(SizeMode::Compact, crate::sizemode::APP_FONT_LINE_HEIGHT),
            28.0
        );
    }
}
