//! widget 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;
use crate::assets::{load_scaled_picture};

/// 控件宽 392 = 7 列 ×56（T32 的 391/55.86 是文字中心测量误差）。
const CAL_W: f64 = 392.0;

const CAL_COL_W: f64 = 56.0;

/// 导航 58；周标题 40；5 个 40 高日期行 + 末行 39
/// （Qt Stretch 把 279 分给 7 行时余数落在最后一行）。
const CAL_NAV_H: f64 = 58.0;

const CAL_HEADER_H: f64 = 40.0;

const CAL_ROW_H: f64 = 40.0;

const CAL_LAST_ROW_H: f64 = 39.0;

const CAL_H: f64 = CAL_NAV_H + CAL_HEADER_H + CAL_ROW_H * 5.0 + CAL_LAST_ROW_H;

/// 导航条：margins 9；prev/next 36×40；月/年按钮 18px Normal（T5）。
const CAL_NAV_MARGIN: f64 = 9.0;

const CAL_NAV_BTN_W: f64 = 36.0;

const CAL_NAV_BTN_H: f64 = 40.0;

const CAL_NAV_TEXT_PX: f64 = 18.0;

const CAL_NAV_TEXT_LINE: f64 = 26.0;

/// QToolButton（TextOnly + 菜单指示器）宽 = advance + 18 + 4。
const CAL_NAV_DECO_W: f64 = 22.0;

/// PE_IndicatorArrowDown 盒 18×18；墨迹 10×7。
const CAL_INDICATOR_BOX: f64 = 18.0;

const CAL_INDICATOR_GAP: f64 = 4.0;

/// 年编辑框（原位 QSpinBox）：宽 = advance("9999")×3 = 108；行编辑 81 + 27 按钮列。
const CAL_YEAR_EDIT_W: f64 = 108.0;

const CAL_YEAR_FIELD_W: f64 = 81.0;

const CAL_YEAR_EDIT_PX: f64 = 16.0;

const CAL_YEAR_EDIT_LINE: f64 = 24.0;

/// Qt QFontMetrics（Source Han Sans SC）：CJK 18px = 18/字；数字 18px = 10/位、
/// 16px = 9/位（T56 探针 advance 实测）。
const CAL_NAV_CJK_ADV: f64 = 18.0;

const CAL_NAV_DIGIT_ADV: f64 = 10.0;

const CAL_EDIT_DIGIT_ADV: f64 = 9.0;

/// Qt 默认日期范围 1752-09-14..9999-12-31 的年份界（QSpinBox 的 min/max 同值）。
const CAL_YEAR_MIN: i32 = 1752;

const CAL_YEAR_MAX: i32 = 9999;

/// QLocale 中文月名（周一开头的周标题同理）。
const CAL_MONTH_NAMES: [&str; 12] = [
    "一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "十一月",
    "十二月",
];

const CAL_WEEKDAY_NAMES: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

/// 日历日期（只用于本页；不依赖 QDate）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct CalDate {
    pub(crate) year: i32,
    pub(crate) month: u32,
    pub(crate) day: u32,
}

/// 日历上的弹出层（Qt：月按钮弹 QMenu；年按钮点击 = 原位 QSpinBox，不是弹层）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CalPopup {
    None,
    Months,
}

fn cal_is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn cal_days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if cal_is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// 周一 = 0 … 周日 = 6（QCalendarWidget 默认 firstDayOfWeek = 周一）。
///
/// Sakamoto 算法先得 0=周日，再平移到 0=周一；golden（2026-11）里 11/1 落在
/// 第 7 列（周日），与 `QDate::dayOfWeek()=7 → (7+5)%7=6` 一致。
fn cal_weekday_index(date: CalDate) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = date.year;
    if date.month < 3 {
        y -= 1;
    }
    let w = (y + y / 4 - y / 100 + y / 400 + T[(date.month - 1) as usize] + date.day as i32) % 7;
    ((w + 6) % 7) as u32
}

/// QDate::addDays 的等价实现（逐日进退，跨月/跨年）。
fn cal_add_days(mut date: CalDate, delta: i64) -> CalDate {
    let mut delta = delta;
    while delta > 0 {
        let dim = cal_days_in_month(date.year, date.month);
        if date.day == dim {
            date.day = 1;
            if date.month == 12 {
                date.month = 1;
                date.year += 1;
            } else {
                date.month += 1;
            }
        } else {
            date.day += 1;
        }
        delta -= 1;
    }
    while delta < 0 {
        if date.day == 1 {
            if date.month == 1 {
                date.month = 12;
                date.year -= 1;
            } else {
                date.month -= 1;
            }
            date.day = cal_days_in_month(date.year, date.month);
        } else {
            date.day -= 1;
        }
        delta += 1;
    }
    date
}

/// 6×7 的日期网格（周一开头，含前后月补位）。对应 `QCalendarModel::dateForCell`
/// 的可见结果：首行从所示月 1 日所在周的周一开始。
fn calendar_month_grid(year: i32, month: u32) -> [[CalDate; 7]; 6] {
    let first = CalDate { year, month, day: 1 };
    let start = cal_add_days(first, -(cal_weekday_index(first) as i64));
    let mut grid = [[first; 7]; 6];
    for (r, row) in grid.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = cal_add_days(start, (r * 7 + c) as i64);
        }
    }
    grid
}

/// 年份/月份加减（进位、借位）。
fn cal_add_months(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let idx = year * 12 + (month as i32 - 1) + delta;
    (idx.div_euclid(12), (idx.rem_euclid(12) + 1) as u32)
}

/// QDate::addMonths 的日裁切：31 日落到 30 天/2 月时收到月末。
fn cal_clamp_day(year: i32, month: u32, day: u32) -> u32 {
    day.clamp(1, cal_days_in_month(year, month))
}

/// 日期格配色分类。优先级照 `QCalendarModel::formatForCell`：非本月日期
/// 最后 `setForeground(Disabled Text)` 覆盖周末色（golden 第 6 行 Dec 5/6
/// 是灰色而非蓝色）；选中格最高优先。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CalDayKind {
    Selected,
    Current,
    OtherMonth,
    Weekend,
}

fn cal_day_kind(date: CalDate, shown: (i32, u32), selected: CalDate) -> CalDayKind {
    if date == selected {
        CalDayKind::Selected
    } else if (date.year, date.month) != shown {
        CalDayKind::OtherMonth
    } else if cal_weekday_index(date) >= 5 {
        CalDayKind::Weekend
    } else {
        CalDayKind::Current
    }
}

/// 月/年按钮组在导航条里的几何（Qt：两按钮相邻、无间距、整组居中）。
/// 返回（组左缘, 月按钮宽, 年按钮宽）。
fn cal_nav_group(year: i32, month: u32) -> (f64, f64, f64) {
    let label = CAL_MONTH_NAMES[(month - 1) as usize];
    let month_adv = CAL_NAV_CJK_ADV * label.chars().count() as f64;
    let year_adv = CAL_NAV_DIGIT_ADV * year.to_string().chars().count() as f64;
    let month_w = month_adv + CAL_NAV_DECO_W;
    let year_w = year_adv + CAL_NAV_DECO_W;
    ((CAL_W - month_w - year_w) / 2.0, month_w, year_w)
}

/// DStyle::generatedBrush 的 hover 底色：Button 亮度 ∓10
/// （light #E5E5E5→#CECECE、dark #444444→#565656，与 t56 探针 [calc] 逐位一致）。
fn cal_nav_hover_color(p: &theme::Palette) -> gpui_kit::Hsla {
    let delta = if p.color_type == ColorType::Dark { 10 } else { -10 };
    theme::adjust_color(p.button(), 0, 0, delta, 0, 0, 0, 0).to_hsla()
}

/// press 底色：`adjustColor(Button, 0,0,−20, 0,0,+20,0)` 再 `blendColor(…, highlight α0.1)`。
/// **注意**：DTK 的 adjustColor 在无彩色上 +20S 会带出轻微蓝调（Qt 实测
/// (178,178,192)），theme::color 的同函数在 H=−1 分支不产生该蓝调 →
/// 这里用探针实测的合成值（light #A3ABC3 / dark #30385F）。
fn cal_nav_press_color(p: &theme::Palette) -> gpui_kit::Hsla {
    if p.color_type == ColorType::Dark {
        gpui_kit::rgba(0x30385FFF).into()
    } else {
        gpui_kit::rgba(0xA3ABC3FF).into()
    }
}

/// 日历文字配色（T56 探针 model ForegroundRole 实测）：
/// 本月 = QPalette::Text（注意 alpha 178，绘制时叠底）；非本月 = **Disabled
/// Text**（不是 PlaceholderText）；周末/选中圆 = Highlight（运行时 accent）；
/// 选中文字 = HighlightedText。
fn cal_kind_color(kind: CalDayKind, p: &theme::Palette) -> gpui_kit::Hsla {
    match kind {
        CalDayKind::Selected => p.highlighted_text().to_hsla(),
        CalDayKind::Weekend => p.highlight().to_hsla(),
        CalDayKind::Current => p.text().to_hsla(),
        CalDayKind::OtherMonth => {
            p.q(theme::ColorGroup::Disabled, theme::Role::Text).to_hsla()
        }
    }
}

/// collections 的 DCalendarWidget 示例图片（1140×852，显示 550×406，
/// `setScaledContents(true)` 拉伸）。
fn dcalendarwidget_picture() -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGE: OnceLock<Arc<gpui_kit::RenderImage>> = OnceLock::new();
    IMAGE
        .get_or_init(|| {
            // 550×406 显示（T32），1140×852 源图预缩放（T35）
            load_scaled_picture(
                include_bytes!("../../assets/dcalendarwidget.png"),
                550.0,
                406.0,
                "collections DCalendarWidget 图片",
            )
        })
        .clone()
}

impl Gallery {
    /// Qt `_q_prevMonthClicked/_q_nextMonthClicked`：以当前日期为基准加减月，
    /// 页面与选中日期同步（QDate::addMonths 会把 31 日裁到月末）。
    fn cal_shift_month(&mut self, delta: i32) {
        let (year, month) = cal_add_months(self.cal_year, self.cal_month, delta);
        self.cal_year = year;
        self.cal_month = month;
        self.cal_selected = CalDate {
            year,
            month,
            day: cal_clamp_day(year, month, self.cal_selected.day),
        };
        self.cal_popup = CalPopup::None;
    }

    /// Qt `_q_monthChanged`：换月并保持日（裁切）；与 `addMonths(差值)` 等价。
    fn cal_set_month(&mut self, month: u32) {
        self.cal_month = month.clamp(1, 12);
        self.cal_selected = CalDate {
            year: self.cal_year,
            month: self.cal_month,
            day: cal_clamp_day(self.cal_year, self.cal_month, self.cal_selected.day),
        };
        self.cal_popup = CalPopup::None;
    }

    /// Qt `_q_yearEditingFinished`：换年并保持月/日（2/29 → 2/28）。
    fn cal_set_year(&mut self, year: i32) {
        self.cal_year = year;
        self.cal_selected = CalDate {
            year,
            month: self.cal_month,
            day: cal_clamp_day(year, self.cal_month, self.cal_selected.day),
        };
        self.cal_popup = CalPopup::None;
    }

    /// 年编辑器的提交（Enter / 点击其它控件）：解析缓冲并落到 `cal_set_year`。
    fn cal_commit_year(&mut self) {
        if let Ok(year) = self.cal_year_buffer.trim().parse::<i32>() {
            self.cal_set_year(year.clamp(CAL_YEAR_MIN, CAL_YEAR_MAX));
        }
        self.cal_year_editing = false;
        self.cal_year_selected = false;
    }

    /// 年编辑器取消（Esc）。
    fn cal_cancel_year(&mut self) {
        self.cal_year_editing = false;
        self.cal_year_selected = false;
    }

    /// QSpinBox 的上下按钮：以当前缓冲（或当前年）±1，保持编辑态。
    fn cal_step_year(&mut self, delta: i32) {
        let base = self
            .cal_year_buffer
            .trim()
            .parse::<i32>()
            .unwrap_or(self.cal_year);
        let next = (base + delta).clamp(CAL_YEAR_MIN, CAL_YEAR_MAX);
        self.cal_year_buffer = next.to_string();
        self.cal_year_selected = false;
    }
}

/// 导航按钮 hover 回调（Qt QToolButton autoRaise：hover 整钮底色）。
fn cal_nav_hover(
    handle: gpui_kit::WeakEntity<Gallery>,
    id: &'static str,
) -> impl Fn(&bool, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    move |entered: &bool, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        let entered = *entered;
        let _ = handle.update(cx, |g, cx| {
            if entered {
                if g.cal_hover_btn != Some(id) {
                    g.cal_hover_btn = Some(id);
                    cx.notify();
                }
            } else if g.cal_hover_btn == Some(id) {
                g.cal_hover_btn = None;
                cx.notify();
            }
        });
    }
}

/// 导航按钮按下态（press 底色 + 字形改画 Highlight）。
fn cal_nav_press_down(
    handle: gpui_kit::WeakEntity<Gallery>,
    id: &'static str,
) -> impl Fn(&gpui_kit::MouseDownEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    move |_: &gpui_kit::MouseDownEvent, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        let _ = handle.update(cx, |g, cx| {
            if g.cal_press_btn != Some(id) {
                g.cal_press_btn = Some(id);
                cx.notify();
            }
        });
    }
}

fn cal_nav_press_up(
    handle: gpui_kit::WeakEntity<Gallery>,
    id: &'static str,
) -> impl Fn(&gpui_kit::MouseUpEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    move |_: &gpui_kit::MouseUpEvent, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        let _ = handle.update(cx, |g, cx| {
            if g.cal_press_btn == Some(id) {
                g.cal_press_btn = None;
                cx.notify();
            }
        });
    }
}

/// 月/年按钮尾部的小下拉箭头（PE_IndicatorArrowDown）：18×18 盒、墨迹 12×7
/// （t56 探针 cal-light 逐列实测；年号按钮的图标盒比公式值右移 2px）。
fn cal_down_chevron(color: gpui_kit::Hsla, dx: f64) -> gpui_kit::AnyElement {
    use gpui_kit::{div, point, px, IntoElement, PathBuilder, Styled};
    div()
        .w(px(CAL_INDICATOR_BOX as f32))
        .h(px(CAL_INDICATOR_BOX as f32))
        .flex_shrink_0()
        .child(
            gpui_kit::canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let ox = f64::from(bounds.origin.x) + dx;
                    let oy = f64::from(bounds.origin.y);
                    let mut path = PathBuilder::stroke(px(1.2));
                    path.move_to(point(px((ox + 1.9) as f32), px((oy + 6.4) as f32)));
                    path.line_to(point(px((ox + 6.5) as f32), px((oy + 11.1) as f32)));
                    path.line_to(point(px((ox + 11.1) as f32), px((oy + 6.4) as f32)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                },
            )
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full(),
        )
        .into_any_element()
}

/// 月/年按钮内部：文字（advance 盒）+ 4 + 指示器盒；两者垂直居中
/// （chameleon 把 `fontWidth+18+4` 的子矩形整组居中，按钮宽恰好同宽）。
///
/// 文本左缘 +3px：Qt 的 Source Han Sans 18px 字形左侧留白比 gpui 的 Noto
/// CJK 多 3px（探针 ink x131 vs 渲染 x128）；不补则整段月名/年号左移。
/// `whitespace_nowrap` 防止 "2026" 在 40px 盒里折行（advance 40.4 > 40）。
fn cal_nav_text(
    label: &str,
    adv: f64,
    fg: gpui_kit::Hsla,
    indicator_dx: f64,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};
    div()
        .flex()
        .flex_row()
        .items_center()
        .h_full()
        .child(
            div()
                .w(px(adv as f32))
                .h(px(CAL_NAV_TEXT_LINE as f32))
                .pl(px(3.))
                .whitespace_nowrap()
                .text_size(px(CAL_NAV_TEXT_PX as f32))
                .line_height(px(CAL_NAV_TEXT_LINE as f32))
                .text_color(fg)
                .child(label.to_string()),
        )
        .child(div().w(px(CAL_INDICATOR_GAP as f32)).flex_shrink_0())
        .child(cal_down_chevron(fg, indicator_dx))
        .into_any_element()
}

/// 年编辑框上下按钮的点击层（QSpinBox 右列：上半 +1 / 下半 −1）。
fn cal_year_step_hit(
    handle: &gpui_kit::WeakEntity<Gallery>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    delta: i32,
) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};
    let hd = handle.clone();
    div()
        .id(if delta > 0 {
            "cal-year-up"
        } else {
            "cal-year-down"
        })
        .absolute()
        .left(px(x as f32))
        .top(px(y as f32))
        .w(px(w as f32))
        .h(px(h as f32))
        .cursor_pointer()
        .on_click(move |_: &gpui_kit::ClickEvent,
                        _: &mut gpui_kit::Window,
                        cx: &mut gpui_kit::App| {
            let _ = hd.update(cx, |g, cx| {
                g.cal_step_year(delta);
                cx.notify();
            });
        })
        .into_any_element()
}

/// 月名（CJK）在 18px 下的 advance：全角字 = 18px/字。
fn calc_nav_advance(label: &str) -> f64 {
    CAL_NAV_CJK_ADV * label.chars().count() as f64
}

/// 年编辑框的 2px 焦点环色 = `adjustColor(Highlight, 0,0,−10)`：
/// 探针实测 light #1662D4 / dark #0246B4。
fn cal_year_ring_color(p: &theme::Palette) -> gpui_kit::Hsla {
    theme::adjust_color(p.highlight(), 0, 0, -10, 0, 0, 0, 0).to_hsla()
}

/// DCalendarWidget 本体（`QCalendarWidget` 的 typedef，chameleon 特化 + golden
/// 13-Widget.png 逐像素复刻）。
fn calendar_widget(g: &Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, point, px, IntoElement, PathBuilder, Styled};

    let ink = p.text().to_hsla();
    let accent = p.highlight().to_hsla();
    let selected_text = p.highlighted_text().to_hsla();
    let hover_bg = cal_nav_hover_color(p);
    let press_bg = cal_nav_press_color(p);
    let (group_left, month_w, year_w) = cal_nav_group(g.cal_year, g.cal_month);
    let month_label = CAL_MONTH_NAMES[(g.cal_month - 1) as usize];
    let month_adv = calc_nav_advance(month_label);
    let year_label = g.cal_year.to_string();
    let year_adv = CAL_NAV_DIGIT_ADV * year_label.chars().count() as f64;

    // 左右翻月按钮：36×40 热区（nav margin 9）。图标是 16×16 盒（按钮内
    // (10,12)），墨迹 = 45° 折线，笔宽 1.5；按钮内坐标 x13..21 / y12..27。
    let nav_btn = |id: &'static str, next: bool, delta: i32| -> gpui_kit::AnyElement {
        let pressed = g.cal_press_btn == Some(id);
        let hovered = g.cal_hover_btn == Some(id);
        let bg = if pressed {
            press_bg
        } else if hovered {
            hover_bg
        } else {
            gpui_kit::transparent_black()
        };
        let glyph = if pressed { accent } else { ink };
        let h = g.handle.clone();
        let mut btn = div()
            .id(id)
            .absolute()
            .top(px(CAL_NAV_MARGIN as f32))
            .w(px(CAL_NAV_BTN_W as f32))
            .h(px(CAL_NAV_BTN_H as f32))
            .cursor_pointer()
            .on_hover(cal_nav_hover(g.handle.clone(), id))
            .on_mouse_down(
                gpui_kit::MouseButton::Left,
                cal_nav_press_down(g.handle.clone(), id),
            )
            .on_mouse_up(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), id),
            )
            .on_mouse_up_out(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), id),
            )
            .on_click(
                move |_: &gpui_kit::ClickEvent,
                      _: &mut gpui_kit::Window,
                      cx: &mut gpui_kit::App| {
                    let _ = h.update(cx, |g, cx| {
                        if g.cal_year_editing {
                            g.cal_commit_year();
                        }
                        g.cal_shift_month(delta);
                        cx.notify();
                    });
                },
            )
            .child(
                // chameleon 的 hover/press 底色画在「按钮 rect 内缩 1px」的圆角矩形里
                // （CE_ToolButtonLabel 的 label.rect = rect.adjusted(fw,fw,-fw,-fw)）。
                div()
                    .absolute()
                    .left(px(1.))
                    .top(px(1.))
                    .w(px((CAL_NAV_BTN_W - 2.0) as f32))
                    .h(px((CAL_NAV_BTN_H - 2.0) as f32))
                    .rounded(px(8.))
                    .bg(bg),
            )
            .child(
                gpui_kit::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let ox = f64::from(bounds.origin.x);
                        let oy = f64::from(bounds.origin.y);
                        // 折线中心线：外侧竖边 x19.6 / 15.4，尖端 x14.4 / 20.6。
                        let (outer, tip) = if next { (15.4, 20.6) } else { (19.6, 14.4) };
                        let mut path = PathBuilder::stroke(px(1.5));
                        path.move_to(point(px((ox + outer) as f32), px((oy + 13.3) as f32)));
                        path.line_to(point(px((ox + tip) as f32), px((oy + 19.75) as f32)));
                        path.line_to(point(px((ox + outer) as f32), px((oy + 26.2) as f32)));
                        if let Ok(path) = path.build() {
                            window.paint_path(path, glyph);
                        }
                    },
                )
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w_full()
                .h_full(),
            );
        btn = if next {
            btn.right(px(CAL_NAV_MARGIN as f32))
        } else {
            btn.left(px(CAL_NAV_MARGIN as f32))
        };
        btn.into_any_element()
    };

    let toggle_months = {
        let h = g.handle.clone();
        move |_: &gpui_kit::ClickEvent,
              _: &mut gpui_kit::Window,
              cx: &mut gpui_kit::App| {
            let _ = h.update(cx, |g, cx| {
                if g.cal_year_editing {
                    g.cal_commit_year();
                }
                g.cal_popup = if g.cal_popup == CalPopup::Months {
                    CalPopup::None
                } else {
                    CalPopup::Months
                };
                cx.notify();
            });
        }
    };
    let open_year_edit = {
        let h = g.handle.clone();
        let focus = g.cal_year_focus.clone();
        move |_: &gpui_kit::ClickEvent,
              window: &mut gpui_kit::Window,
              cx: &mut gpui_kit::App| {
            let _ = h.update(cx, |g, cx| {
                g.cal_popup = CalPopup::None;
                g.cal_year_editing = true;
                g.cal_year_buffer = g.cal_year.to_string();
                g.cal_year_selected = true;
                focus.focus(window, cx);
                cx.notify();
            });
        }
    };

    let month_pressed = g.cal_press_btn == Some("month");
    let month_hovered = g.cal_hover_btn == Some("month");
    let month_bg = if month_pressed {
        press_bg
    } else if month_hovered {
        hover_bg
    } else {
        gpui_kit::transparent_black()
    };
    let month_fg = if month_pressed { accent } else { ink };
    let month_btn = div()
        .id("cal-month-btn")
        .absolute()
        .left(px(group_left as f32))
        .top(px(CAL_NAV_MARGIN as f32))
        .w(px(month_w as f32))
        .h(px(CAL_NAV_BTN_H as f32))
        .cursor_pointer()
        .on_hover(cal_nav_hover(g.handle.clone(), "month"))
        .on_mouse_down(
            gpui_kit::MouseButton::Left,
            cal_nav_press_down(g.handle.clone(), "month"),
        )
        .on_mouse_up(
            gpui_kit::MouseButton::Left,
            cal_nav_press_up(g.handle.clone(), "month"),
        )
        .on_mouse_up_out(
            gpui_kit::MouseButton::Left,
            cal_nav_press_up(g.handle.clone(), "month"),
        )
        .on_click(toggle_months)
        .child(
            div()
                .absolute()
                .left(px(1.))
                .top(px(1.))
                .w(px((month_w - 2.0) as f32))
                .h(px((CAL_NAV_BTN_H - 2.0) as f32))
                .rounded(px(8.))
                .bg(month_bg),
        )
        .child(cal_nav_text(month_label, month_adv, month_fg, 0.0));

    let year_pressed = g.cal_press_btn == Some("year");
    let year_hovered = g.cal_hover_btn == Some("year");
    let year_bg = if year_pressed {
        press_bg
    } else if year_hovered {
        hover_bg
    } else {
        gpui_kit::transparent_black()
    };
    let year_fg = if year_pressed { accent } else { ink };

    // 年按钮：点击后原位换成 QSpinBox（`_q_yearClicked`），编辑框比按钮宽 46。
    let year_slot: gpui_kit::AnyElement = if g.cal_year_editing {
        let buffer = g.cal_year_buffer.clone();
        let selection_w = CAL_EDIT_DIGIT_ADV * buffer.len() as f64;
        let text_fg = if g.cal_year_selected { selected_text } else { ink };
        let mut editor = div()
            .id("cal-year-edit")
            .absolute()
            .left(px((group_left + month_w) as f32))
            .top(px(CAL_NAV_MARGIN as f32))
            .w(px(CAL_YEAR_EDIT_W as f32))
            .h(px(CAL_NAV_BTN_H as f32))
            .rounded_tl(px(8.))
            .rounded_bl(px(8.))
            // QSpinBox 右列无描边，右角被圆角裁掉 3..4px（探针 F8F8F8 角）。
            .rounded_tr(px(5.))
            .rounded_br(px(5.))
            .bg(p.button().to_hsla())
            .track_focus(&g.cal_year_focus)
            .on_key_down({
                let h = g.handle.clone();
                move |ev: &gpui_kit::KeyDownEvent,
                      _window: &mut gpui_kit::Window,
                      cx: &mut gpui_kit::App| {
                    let key = ev.keystroke.key.as_str().to_string();
                    let ch = ev.keystroke.key_char.clone().unwrap_or_default();
                    let _ = h.update(cx, |g, cx| {
                        match key.as_str() {
                            "escape" => g.cal_cancel_year(),
                            "enter" => g.cal_commit_year(),
                            "backspace" => {
                                if g.cal_year_selected {
                                    g.cal_year_buffer.clear();
                                    g.cal_year_selected = false;
                                } else {
                                    g.cal_year_buffer.pop();
                                }
                            }
                            _ => {
                                if !ch.is_empty() && ch.chars().all(|c| c.is_ascii_digit()) {
                                    if g.cal_year_selected {
                                        g.cal_year_buffer.clear();
                                        g.cal_year_selected = false;
                                    }
                                    if g.cal_year_buffer.len() < 4 {
                                        g.cal_year_buffer.push_str(&ch);
                                    }
                                }
                            }
                        }
                        cx.notify();
                    });
                }
            })
            // 左侧行编辑区：2px 焦点环（adjustColor(Highlight, −10L)），只圆左侧。
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .w(px(CAL_YEAR_FIELD_W as f32))
                    .h_full()
                    .rounded_tl(px(8.))
                    .rounded_bl(px(8.))
                    .border(px(2.))
                    .border_color(cal_year_ring_color(p)),
            )
            // 行编辑/按钮列之间的 1px 分隔线（y=20、x81..107，探针 #DADADA）。
            .child(
                div()
                    .absolute()
                    .left(px(CAL_YEAR_FIELD_W as f32))
                    .top(px(20.))
                    .w(px(27.))
                    .h(px(1.))
                    .bg(p.frame_border().to_hsla()),
            )
            // 按钮列的两个 45° 折线（笔宽 1.5；盒内 y6..11 / y27..32）。
            .child(
                gpui_kit::canvas(
                    |_, _, _| (),
                    {
                        let fg = ink;
                        move |bounds, _, window, _| {
                            let ox = f64::from(bounds.origin.x);
                            let oy = f64::from(bounds.origin.y);
                            for up in [true, false] {
                                let (y0, y1) = if up { (11.3, 6.5) } else { (26.7, 31.5) };
                                let mut path = PathBuilder::stroke(px(1.5));
                                path.move_to(point(
                                    px((ox + 8.2) as f32),
                                    px((oy + y0) as f32),
                                ));
                                path.line_to(point(
                                    px((ox + 13.0) as f32),
                                    px((oy + y1) as f32),
                                ));
                                path.line_to(point(
                                    px((ox + 17.8) as f32),
                                    px((oy + y0) as f32),
                                ));
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, fg);
                                }
                            }
                        }
                    },
                )
                .absolute()
                .left(px(CAL_YEAR_FIELD_W as f32))
                .top(px(0.))
                .w(px(27.))
                .h_full(),
            )
            // QSpinBox 右列点击区：上半 +1 / 下半 −1（y=20 是分隔线）。
            .child(cal_year_step_hit(&g.handle, 81., 0., 27., 20., 1))
            .child(cal_year_step_hit(&g.handle, 81., 21., 27., 19., -1));
        // 选中块（QLineEdit selection）：文本原点 (13,8)、每数字 9px、高 24。
        if g.cal_year_selected {
            editor = editor.child(
                div()
                    .absolute()
                    .left(px(13.))
                    .top(px(8.))
                    .w(px((selection_w.max(1.0)) as f32))
                    .h(px(CAL_YEAR_EDIT_LINE as f32))
                    .bg(accent),
            );
        }
        editor = editor.child(
            div()
                .absolute()
                .left(px(13.))
                .top(px(8.))
                .w(px(68.))
                .h(px(CAL_YEAR_EDIT_LINE as f32))
                .text_size(px(CAL_YEAR_EDIT_PX as f32))
                .line_height(px(CAL_YEAR_EDIT_LINE as f32))
                .text_color(text_fg)
                .child(buffer),
        );
        // 光标（未全选时）：1px 竖线在文本右缘。
        if !g.cal_year_selected {
            editor = editor.child(
                div()
                    .absolute()
                    .left(px((13.0 + selection_w) as f32))
                    .top(px(8.))
                    .w(px(1.))
                    .h(px(CAL_YEAR_EDIT_LINE as f32))
                    .bg(ink),
            );
        }
        editor.into_any_element()
    } else {
        div()
            .id("cal-year-btn")
            .absolute()
            .left(px((group_left + month_w) as f32))
            .top(px(CAL_NAV_MARGIN as f32))
            .w(px(year_w as f32))
            .h(px(CAL_NAV_BTN_H as f32))
            .cursor_pointer()
            .on_hover(cal_nav_hover(g.handle.clone(), "year"))
            .on_mouse_down(
                gpui_kit::MouseButton::Left,
                cal_nav_press_down(g.handle.clone(), "year"),
            )
            .on_mouse_up(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), "year"),
            )
            .on_mouse_up_out(
                gpui_kit::MouseButton::Left,
                cal_nav_press_up(g.handle.clone(), "year"),
            )
            .on_click(open_year_edit)
            .child(
                div()
                    .absolute()
                    .left(px(1.))
                    .top(px(1.))
                    .w(px((year_w - 2.0) as f32))
                    .h(px((CAL_NAV_BTN_H - 2.0) as f32))
                    .rounded(px(8.))
                    .bg(year_bg),
            )
            .child(cal_nav_text(&year_label, year_adv, year_fg, 2.0))
            .into_any_element()
    };

    // 周标题行：周一…周五 Text、周六/周日 accent；底部 2px 分隔线（左右内缩 9）。
    let sep_color = if p.color_type == ColorType::Dark {
        gpui_kit::rgba(0xFFFFFF0Cu32)
    } else {
        gpui_kit::rgba(0x0000000Cu32)
    };

    // 日期格：6×7，56×40（末行 39）；选中/今日 = 行高−2 的实心圆（cell+(9,1)）。
    let grid = calendar_month_grid(g.cal_year, g.cal_month);
    let selected = g.cal_selected;
    let rows = grid.iter().enumerate().map(|(ri, row)| {
        let row_h = if ri == 5 { CAL_LAST_ROW_H } else { CAL_ROW_H };
        let cells: Vec<gpui_kit::AnyElement> = (*row)
            .iter()
            .map(|date| {
                let date = *date;
                let kind = cal_day_kind(date, (g.cal_year, g.cal_month), selected);
                let fg = cal_kind_color(kind, p);
                let is_selected = kind == CalDayKind::Selected;
                let h = g.handle.clone();
                let cell = div()
                    .id(SharedString::from(format!(
                        "cal-day-{}-{}-{}",
                        date.year, date.month, date.day
                    )))
                    .w(px(CAL_COL_W as f32))
                    .h_full()
                    .relative()
                    .cursor_pointer()
                    .on_click(move |_: &gpui_kit::ClickEvent,
                                    _: &mut gpui_kit::Window,
                                    cx: &mut gpui_kit::App| {
                        let _ = h.update(cx, |g, cx| {
                            if g.cal_year_editing {
                                g.cal_commit_year();
                            }
                            g.cal_selected = date;
                            g.cal_popup = CalPopup::None;
                            cx.notify();
                        });
                    });
                let cell = if is_selected {
                    let d = row_h - 2.0;
                    cell.child(
                        div()
                            .absolute()
                            .left(px(9.))
                            .top(px(1.))
                            .w(px(d as f32))
                            .h(px(d as f32))
                            .rounded_full()
                            .bg(accent),
                    )
                } else {
                    cell
                };
                cell.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px((((row_h - 24.) / 2.).floor()) as f32))
                        .w(px(CAL_COL_W as f32))
                        .h(px(24.))
                        .flex()
                        .justify_center()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .text_color(fg)
                        .child(date.day.to_string()),
                )
                .into_any_element()
            })
            .collect();
        div()
            .h(px(row_h as f32))
            .w_full()
            .flex()
            .flex_row()
            .children(cells)
            .into_any_element()
    });

    // 日历左上角窗口坐标（月弹层做锚点；滚动时 prepaint 自动更新）。
    div()
        .id("calendar")
        .relative()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(px(CAL_W as f32))
        .h(px(CAL_H as f32))
        .child(
            div()
                .relative()
                .w_full()
                .h(px(CAL_NAV_H as f32))
                .child(nav_btn("cal-prev", false, -1))
                .child(nav_btn("cal-next", true, 1))
                .child(month_btn)
                .child(year_slot),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(CAL_HEADER_H as f32))
                .flex()
                .flex_row()
                .children((0..7).map(|col| {
                    let fg = if col >= 5 { accent } else { ink };
                    div()
                        .w(px(CAL_COL_W as f32))
                        .h_full()
                        .relative()
                        .child(
                            div()
                                .absolute()
                                .left(px(0.))
                                .top(px(8.))
                                .w(px(CAL_COL_W as f32))
                                .h(px(24.))
                                .flex()
                                .justify_center()
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .text_color(fg)
                                .child(CAL_WEEKDAY_NAMES[col]),
                        )
                }))
                .child(
                    div()
                        .absolute()
                        .left(px(9.))
                        .top(px((CAL_HEADER_H - 2.0) as f32))
                        .w(px(373.))
                        .h(px(2.))
                        .bg(sep_color),
                ),
        )
        .child(div().flex().flex_col().children(rows))
        .child({
            let h = g.handle.clone();
            gpui_kit::canvas(
                move |bounds, _window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let _ = h.update(cx, |g, _| g.cal_origin = origin);
                },
                |_, _, _, _| (),
            )
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full()
        })
        .into_any_element()
}

/// Widget 页：DCalendarWidget + `DCalendarWidget.png` 550×406（T56）。
///
/// 对照 Qt collections 的 Widget 页（golden/13-Widget.png）：
/// - 该页 Qt 侧有 3 个示例（DCalendarWidget 816 高 / DTableWidget 352 /
///   DMPRISControl 200），golden 首屏只露出第 1 个；范围只做
///   DCalendarWidget + 静态图，另两个记为已知简化。
/// - 布局：日历（水平居中）+ 50 + 550×406 图（`setFixedSize` +
///   `ScaledContents`），与 widgetexample.cpp 一致；gallery 内容区放不下
///   Qt 的 292 宽描述栏，沿用统一的「标题 + 说明」页头。
/// - 初始日期固定 2026-11-29（与 golden 同日），不读系统时钟。
pub(crate) fn build_widget_page(g: &Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, img, px, IntoElement, MouseButton, ObjectFit, Styled};

    const IMG_W: f64 = 550.0;
    const IMG_H: f64 = 406.0;

    let panel = div()
        .flex()
        .flex_col()
        .items_center()
        .flex_shrink_0()
        .rounded(px(8.))
        .border_1()
        .border_color(p.frame_border().to_hsla())
        .bg(p.base().to_hsla())
        .p(px(10.))
        .child(calendar_widget(g, p))
        .child(div().h(px(50.)).flex_shrink_0())
        .child(
            img(dcalendarwidget_picture())
                .flex_shrink_0()
                .w(px(IMG_W as f32))
                .h(px(IMG_H as f32))
                .object_fit(ObjectFit::Fill),
        );

    let content = div()
        .w_full()
        .flex()
        .flex_col()
        .p(px(16.))
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("DCalendarWidget"),
        )
        .child(
            div()
                .mt(px(4.))
                .max_w(px(760.))
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(p.text_tips().to_hsla())
                .child("所涉及到日期操作的地方。"),
        )
        .child(
            div()
                .mt(px(2.))
                .max_w(px(760.))
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "交互：◀/▶ 换月（选中日期同步、31 日裁到月末）；点月名弹出月份菜单；\
                     点年号原位换成年份输入框（选中全部，↑/↓ 或输入数字，Enter 确认、Esc 取消）；\
                     点日期选中（今日 2026-11-29 为实心圆点）。QCalendarWidget 默认周一开头、\
                     周末 accent 蓝、非本月 Disabled Text。",
                ),
        )
        .child(
            div()
                .mt(px(10.))
                .w_full()
                .flex()
                .justify_center()
                .child(panel),
        );

    // 内容区根：滚动内容 + 根几何（弹层坐标换算）+ 月弹层的点击外部关闭层。
    let mut root = div().flex_1().min_w(px(0.)).h_full().relative();
    root = root.child(
        gpui_kit::canvas(
            {
                let h = g.handle.clone();
                move |bounds, _window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let size = (f64::from(bounds.size.width), f64::from(bounds.size.height));
                    let _ = h.update(cx, |g, _| {
                        g.cal_root_origin = origin;
                        g.cal_root_size = size;
                    });
                }
            },
            |_, _, _, _| (),
        )
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w_full()
        .h_full(),
    );
    root = root.child(
        div()
            .id("widget-page")
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full()
            .overflow_y_scroll()
            .child(content),
    );

    if g.cal_popup == CalPopup::Months {
        // Qt 弹出菜单持有鼠标抓取：点击任何非菜单区域只关闭菜单、不触发下层面板。
        root = root.child(
            div()
                .id("cal-menu-dismiss")
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w_full()
                .h_full()
                .on_mouse_down(MouseButton::Left, {
                    let h = g.handle.clone();
                    move |_: &gpui_kit::MouseDownEvent,
                          _: &mut gpui_kit::Window,
                          cx: &mut gpui_kit::App| {
                        let _ = h.update(cx, |g, cx| {
                            if g.cal_year_editing {
                                g.cal_commit_year();
                            }
                            g.cal_popup = CalPopup::None;
                            cx.notify();
                        });
                    }
                }),
        );
    }

    if g.cal_popup == CalPopup::Months {
        // QToolButton InstantPopup 的锚点 = 按钮 bottomLeft + (0,1)
        // （Qt6 qtoolbutton.cpp positionMenu → 菜单顶 = 月按钮底边，rel 日历 y=49）。
        let (group_left, _, _) = cal_nav_group(g.cal_year, g.cal_month);
        let popup_w = 162.0;
        let popup_h = 400.0;
        let (root_w, root_h) = g.cal_root_size;
        let mut x = g.cal_origin.0 - g.cal_root_origin.0 + group_left;
        let mut y = g.cal_origin.1 - g.cal_root_origin.1 + CAL_NAV_MARGIN + CAL_NAV_BTN_H;
        if root_w > 0.0 {
            x = x.min((root_w - popup_w - 8.0).max(8.0));
        }
        if root_h > 0.0 {
            y = y.min((root_h - popup_h - 8.0).max(8.0));
        }
        x = x.max(8.0);
        y = y.max(8.0);

        let popup: gpui_kit::AnyElement = TitlebarMenu::new("cal-month-popup")
            .items(CAL_MONTH_NAMES.iter().map(|name| TitlebarMenuItem::new(*name)))
            .on_item({
                let h = g.handle.clone();
                move |index: usize, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                    let _ = h.update(cx, |g, cx| {
                        g.cal_set_month(index as u32 + 1);
                        cx.notify();
                    });
                }
            })
            .into_any_element();
        root = root.child(
            div()
                .absolute()
                .left(px(x as f32))
                .top(px(y as f32))
                .child(popup),
        );
    }

    root.into_any_element()
}

// ---------------------------------------------------------------------------
// LCDNumber 页（T33）：QLCDNumber
// ---------------------------------------------------------------------------

#[cfg(test)]
mod widget_page_tests {
    use super::{
        cal_add_days, cal_add_months, cal_clamp_day, cal_day_kind, cal_days_in_month,
        cal_nav_group, cal_weekday_index, calendar_month_grid, CalDate, CalDayKind, CAL_H,
        CAL_MONTH_NAMES, CAL_WEEKDAY_NAMES, CAL_W,
    };

    fn d(year: i32, month: u32, day: u32) -> CalDate {
        CalDate { year, month, day }
    }

    #[test]
    fn weekday_index_is_monday_first() {
        // golden：2026-11-01 落在「周日」列（周一开头 → 6）。
        assert_eq!(cal_weekday_index(d(2026, 11, 1)), 6);
        assert_eq!(cal_weekday_index(d(2026, 11, 29)), 6);
        assert_eq!(cal_weekday_index(d(2026, 11, 2)), 0);
        assert_eq!(cal_weekday_index(d(2024, 2, 29)), 3); // 周四
        assert_eq!(cal_weekday_index(d(2026, 1, 1)), 3); // 周四
        assert_eq!(cal_weekday_index(d(1970, 1, 1)), 3); // 周四（Unix 纪元）
    }

    #[test]
    fn month_grid_starts_on_monday() {
        let grid = calendar_month_grid(2026, 11);
        // 首行 = 10/26(一) … 10/31(六) + 11/1(日)。
        assert_eq!(grid[0][0], d(2026, 10, 26));
        assert_eq!(grid[0][5], d(2026, 10, 31));
        assert_eq!(grid[0][6], d(2026, 11, 1));
        // 末行 = 11/30(一) + 12/1..12/6。
        assert_eq!(grid[5][0], d(2026, 11, 30));
        assert_eq!(grid[5][1], d(2026, 12, 1));
        assert_eq!(grid[5][6], d(2026, 12, 6));
        for (r, row) in grid.iter().enumerate() {
            assert_eq!(cal_weekday_index(row[0]), 0, "第 {r} 行首列应为周一");
            for c in 1..7 {
                assert_eq!(row[c], cal_add_days(row[c - 1], 1));
            }
        }
    }

    #[test]
    fn month_grid_contains_all_month_days() {
        let grid = calendar_month_grid(2026, 11);
        let days: Vec<u32> = grid
            .iter()
            .flatten()
            .filter(|date| date.month == 11)
            .map(|date| date.day)
            .collect();
        assert_eq!(days.len(), 30);
        assert_eq!(days.first(), Some(&1));
        assert_eq!(days.last(), Some(&30));
        // 闰年二月：2024 有 29 天，2026 有 28 天。
        assert_eq!(cal_days_in_month(2024, 2), 29);
        assert_eq!(cal_days_in_month(2026, 2), 28);
        assert_eq!(cal_days_in_month(2000, 2), 29); // 400 整除
        assert_eq!(cal_days_in_month(1900, 2), 28); // 100 整除
        let leap = calendar_month_grid(2024, 2);
        assert!(leap.iter().flatten().any(|date| *date == d(2024, 2, 29)));
        let common = calendar_month_grid(2026, 2);
        assert!(!common.iter().flatten().any(|date| date.month == 2 && date.day == 29));
    }

    #[test]
    fn month_arithmetic_wraps_and_clamps() {
        assert_eq!(cal_add_months(2026, 11, 1), (2026, 12));
        assert_eq!(cal_add_months(2026, 12, 1), (2027, 1));
        assert_eq!(cal_add_months(2026, 1, -1), (2025, 12));
        assert_eq!(cal_add_months(2026, 11, -11), (2025, 12));
        assert_eq!(cal_clamp_day(2026, 11, 29), 29);
        // QDate::addMonths：1/31 → 2/28（闰年 2/29）。
        assert_eq!(cal_clamp_day(2026, 2, 31), 28);
        assert_eq!(cal_clamp_day(2024, 2, 31), 29);
        assert_eq!(cal_clamp_day(2026, 4, 31), 30);
        assert_eq!(cal_clamp_day(2026, 1, 0), 1);
    }

    #[test]
    fn day_kind_priority_matches_format_for_cell() {
        let shown = (2026, 11);
        let selected = d(2026, 11, 29);
        // 本月周末 → accent 蓝。
        assert_eq!(cal_day_kind(d(2026, 11, 1), shown, selected), CalDayKind::Weekend);
        assert_eq!(cal_day_kind(d(2026, 11, 7), shown, selected), CalDayKind::Weekend);
        // 本月工作日 → Text。
        assert_eq!(cal_day_kind(d(2026, 11, 2), shown, selected), CalDayKind::Current);
        // 非本月 → Disabled Text（Qt 在周末色之后 setForeground 覆盖）。
        assert_eq!(
            cal_day_kind(d(2026, 10, 31), shown, selected),
            CalDayKind::OtherMonth
        );
        assert_eq!(
            cal_day_kind(d(2026, 12, 5), shown, selected),
            CalDayKind::OtherMonth
        );
        // 选中优先于一切（今日 29 是周日，仍显示实心圆）。
        assert_eq!(cal_day_kind(selected, shown, selected), CalDayKind::Selected);
    }

    #[test]
    fn nav_group_matches_probe_geometry() {
        // t56 探针：十一月（3 字）→ 月钮 76、年钮 62、组左 127；七月（2 字）→ 58。
        assert_eq!(cal_nav_group(2026, 11), (127.0, 76.0, 62.0));
        assert_eq!(cal_nav_group(2026, 7), (136.0, 58.0, 62.0));
        // 4 位年号 tenure：9999 与 2026 同宽。
        assert_eq!(cal_nav_group(9999, 12).2, 62.0);
    }

    #[test]
    fn widget_geometry_matches_golden() {
        // golden 13-Widget.png：日历 392×337 = 导航 58 + 周标题 40 + 5×40 + 末行 39。
        assert_eq!(CAL_W, 392.0);
        assert_eq!(CAL_H, 337.0);
        assert_eq!(CAL_W / 7.0, 56.0);
    }

    #[test]
    fn labels_match_qt_locale() {
        assert_eq!(CAL_MONTH_NAMES[10], "十一月");
        assert_eq!(CAL_MONTH_NAMES[0], "一月");
        assert_eq!(CAL_WEEKDAY_NAMES[0], "周一");
        assert_eq!(CAL_WEEKDAY_NAMES[5], "周六");
        assert_eq!(CAL_WEEKDAY_NAMES[6], "周日");
    }
}

// ---------------------------------------------------------------------------
// LCDNumber 页（T33）单测：QLCDNumber 的段表与整数几何
// ---------------------------------------------------------------------------
