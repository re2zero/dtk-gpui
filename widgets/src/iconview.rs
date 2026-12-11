//! DTK 文件图标网格视图族（T33）——图标网格视图与 item 委托几何。
//!
//! 几何规则：
//! - 网格/边距：
//!   列宽 = item 宽 + 2×spacing、行高 = item 高 + 2×spacing；
//!   列数 = ⌊(可用宽 + 2×spacing) / (item 宽 + 2×spacing)⌋，
//!   可用宽 = 控件宽 − 2×水平边距（普通 15 / 紧凑 10）；
//!   spacing = 10（间距的一半）；item 定位左边距：普通取 spacing、紧凑取 10，
//!   顶部边距同理；行数 > 1 时整块水平居中。
//! - 委托几何：
//!   item 宽 = 图标宽 + 2×图标边距(3)（仅当图标尺寸在档位表中），
//!   再与网格密度宽取大；item 高 = 图标高 + 文字间距(4) + 2×3
//!   （**不含文字**），sizeHint 再 + 两行文字行高；
//!   图标区在 item 内水平居中、顶部 +3；选中/悬停背景 = 图标区外扩 3，
//!   圆角 = 图标宽 / 16；
//!   文件名区顶 = 图标底 + 4 + 3、左缩进 4、宽减 4、两行居中。
//! - 图标档位/网格密度：
//!   24..192 步进 8，208..512 步进 16；网格密度 60..198 步进 6。
//!   默认档位：图标 index 1（32px）、密度 index 3（78px）。
//! - 背景色：
//!   ItemBackground 选中 α+40、拖放目标 α40、悬停（普通）lighter() 后 α22；
//!   悬停（深色底）用 base 提亮后的实色。

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, ClickEvent, ElementId, Entity, IntoElement, RenderOnce, SharedString, TextAlign,
    Window,
};

use icons::DtkIcon;
use theme::color::{adjust_lightness, to_color_type, DtkColor};
use theme::state::SizeMode;
use theme::ActiveDtkTheme;

use crate::a11y::{self, A11yExt as _};
use crate::buttons::child_id;

// ---------------------------------------------------------------------------
// 规格常量（单测锚点）
// ---------------------------------------------------------------------------

/// 图标模式下间距的一半（视图 spacing 直接取该值）。
pub const ICON_VIEW_SPACING: f64 = 10.0;
/// 图标与背景的边距。
///
/// 注意：常见参考实现里另有一个 5px 的图标间距常量，但委托几何实际
/// 使用的是 3px，本实现按 3px。
pub const ICON_MODE_ICON_SPACING: f64 = 3.0;
/// 选中背景与文字之间的距离。
pub const ICON_MODE_TEXT_PADDING: f64 = 4.0;
/// 文件名区左缩进（= ICON_MODE_TEXT_PADDING）。
pub const ICON_MODE_RECT_RADIUS: f64 = ICON_MODE_TEXT_PADDING;
/// 背景圆角系数：圆角 = 图标宽 / 16。
pub const ICON_MODE_BACK_RADIUS_COEFFICIENT: f64 = 16.0;
/// 文件名区列内边距。
pub const ICON_MODE_COLUMN_PADDING: f64 = 10.0;
/// 列数计算时的水平边距（普通）。
pub const ICON_HORIZONTAL_MARGIN: f64 = 15.0;
/// 紧凑模式水平边距。
pub const COMPACT_ICON_HORIZONTAL_MARGIN: f64 = 10.0;
/// 顶部边距（普通取 spacing，此常量仅作对照）。
pub const ICON_VERTICAL_TOP_MARGIN: f64 = 15.0;
/// 紧凑模式顶部边距。
pub const COMPACT_ICON_VERTICAL_TOP_MARGIN: f64 = 10.0;

/// 图标尺寸档位下限。
pub const ICON_SIZE_MIN: f64 = 24.0;
/// 图标尺寸档位中段终点。
pub const ICON_SIZE_MIDDLE: f64 = 192.0;
/// 图标尺寸档位上限。
pub const ICON_SIZE_MAX: f64 = 512.0;
/// 中段步进。
pub const ICON_SIZE_NORMAL_STEP: f64 = 8.0;
/// 大图标步进。
pub const ICON_SIZE_LARGE_STEP: f64 = 16.0;
/// 网格密度下限。
pub const ICON_GRID_DENSITY_MIN: f64 = 60.0;
/// 网格密度上限。
pub const ICON_GRID_DENSITY_MAX: f64 = 198.0;
/// 网格密度步进。
pub const ICON_GRID_DENSITY_STEP: f64 = 6.0;

/// 默认图标档位：index 1 → 32px。
pub const DEFAULT_ICON_SIZE_LEVEL: usize = 1;
/// 默认网格密度档位：index 3 → 78px。
pub const DEFAULT_ICON_GRID_WIDTH_LEVEL: usize = 3;

/// 文件名字号：12pt = 16px @96dpi（与 listview 同档）。
pub const ICON_TEXT_SIZE: f64 = 16.0;
/// 文件名行高：QFontMetrics.height() = 24（两行最多 48）。
pub const ICON_TEXT_LINE_HEIGHT: f64 = 24.0;

// ---------------------------------------------------------------------------
// 档位表
// ---------------------------------------------------------------------------

/// 图标尺寸档位表：24..192 步进 8，208..512 步进 16（共 42 档）。
pub fn icon_size_levels() -> Vec<f64> {
    let mut levels = Vec::new();
    let mut size = ICON_SIZE_MIN;
    while size <= ICON_SIZE_MIDDLE {
        levels.push(size);
        size += ICON_SIZE_NORMAL_STEP;
    }
    let mut size = ICON_SIZE_MIDDLE + ICON_SIZE_LARGE_STEP;
    while size <= ICON_SIZE_MAX {
        levels.push(size);
        size += ICON_SIZE_LARGE_STEP;
    }
    levels
}

/// 网格密度档位表：60..198 步进 6（共 24 档）。
pub fn icon_grid_densities() -> Vec<f64> {
    let mut levels = Vec::new();
    let mut width = ICON_GRID_DENSITY_MIN;
    while width <= ICON_GRID_DENSITY_MAX {
        levels.push(width);
        width += ICON_GRID_DENSITY_STEP;
    }
    levels
}

/// 图标档位 → 尺寸；越界取最近一档（滑杆上限即 count−1）。
pub fn icon_size_for_level(level: usize) -> f64 {
    let levels = icon_size_levels();
    levels[level.min(levels.len() - 1)]
}

/// 网格密度档位 → 宽度；越界取最近一档。
pub fn icon_grid_width_for_level(level: usize) -> f64 {
    let levels = icon_grid_densities();
    levels[level.min(levels.len() - 1)]
}

// ---------------------------------------------------------------------------
// 布局纯函数（单测锚点）
// ---------------------------------------------------------------------------

/// 矩形（逻辑像素，左上原点）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IconRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl IconRect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    /// 四边外扩 `by`。
    pub fn expand(&self, by: f64) -> Self {
        Self::new(self.x - by, self.y - by, self.width + 2.0 * by, self.height + 2.0 * by)
    }
}

/// 列数计算时的水平边距：普通 15 / 紧凑 10。
pub fn icon_column_margin(mode: SizeMode) -> f64 {
    match mode {
        SizeMode::Normal => ICON_HORIZONTAL_MARGIN,
        SizeMode::Compact => COMPACT_ICON_HORIZONTAL_MARGIN,
    }
}

/// item 定位水平边距：普通取 spacing、紧凑取 10。
pub fn icon_horizontal_margin(mode: SizeMode, spacing: f64) -> f64 {
    match mode {
        SizeMode::Normal => spacing,
        SizeMode::Compact => COMPACT_ICON_HORIZONTAL_MARGIN,
    }
}

/// item 定位顶部边距：同水平公式（普通取 spacing、紧凑取 10）。
pub fn icon_vertical_top_margin(mode: SizeMode, spacing: f64) -> f64 {
    match mode {
        SizeMode::Normal => spacing,
        SizeMode::Compact => COMPACT_ICON_VERTICAL_TOP_MARGIN,
    }
}

/// 委托 item 宽：图标宽（在档位表中 + 2×3）与网格密度宽取大。
pub fn icon_item_width(icon_size: f64, grid_width: f64) -> f64 {
    let mut width = icon_size;
    if icon_size_levels().iter().any(|s| *s == icon_size) {
        width += ICON_MODE_ICON_SPACING * 2.0;
    }
    width.max(grid_width)
}

/// 委托 item 基础高（不含文字）：图标 + 文字间距 + 上下图标边距。
pub fn icon_item_base_height(icon_size: f64) -> f64 {
    icon_size + ICON_MODE_TEXT_PADDING + 2.0 * ICON_MODE_ICON_SPACING
}

/// 委托 sizeHint 高：基础高 + 两行文字行高。
pub fn icon_item_height(icon_size: f64, line_height: f64) -> f64 {
    icon_item_base_height(icon_size) + 2.0 * line_height
}

/// 网格步距（列距, 行距）= item 尺寸 + 2×spacing。
pub fn icon_grid_pitch(item_width: f64, item_height: f64, spacing: f64) -> (f64, f64) {
    (item_width + 2.0 * spacing, item_height + 2.0 * spacing)
}

/// 列数：⌊(控件宽 − 2×列边距 + 2×spacing) / (item 宽 + 2×spacing)⌋（C++ int 除法）。
pub fn icon_column_count(widget_width: f64, item_width: f64, mode: SizeMode, spacing: f64) -> usize {
    let available = widget_width - 2.0 * icon_column_margin(mode);
    let stride = item_width + 2.0 * spacing;
    if stride <= 0.0 {
        return 0;
    }
    ((available + 2.0 * spacing) / stride).floor().max(0.0) as usize
}

/// 第 `index` 项的网格矩形。
///
/// `widget_width` 为视口宽、`total_items` 用于行数与水平居中判断；
/// 返回 `None` 表示列数为 0（放不下）或 index 越界。滚动偏移由调用方扣除。
#[allow(clippy::too_many_arguments)]
pub fn icon_item_rect(
    index: usize,
    columns: usize,
    item_width: f64,
    item_height: f64,
    spacing: f64,
    horizontal_margin: f64,
    vertical_top_margin: f64,
    widget_width: f64,
    total_items: usize,
) -> Option<IconRect> {
    if columns == 0 || index >= total_items {
        return None;
    }
    let (pitch_x, pitch_y) = icon_grid_pitch(item_width, item_height, spacing);
    let column = (index % columns) as f64;
    let row = (index / columns) as f64;

    let mut x = horizontal_margin + column * pitch_x;
    let y = vertical_top_margin + row * pitch_y;

    // 行数 > 1 时整块水平居中（分组视图不居中，由分组布局另行处理）。
    let row_count = total_items.div_ceil(columns);
    if row_count > 1 {
        let available = widget_width - 2.0 * horizontal_margin;
        let total_width = columns as f64 * item_width + (columns - 1) as f64 * 2.0 * spacing;
        x += (available - total_width) / 2.0;
    }

    Some(IconRect::new(x, y, item_width, item_height))
}

/// 图标区：item 内水平居中、顶部 + 图标边距。
pub fn icon_item_icon_rect(item: IconRect, icon_size: f64) -> IconRect {
    IconRect::new(
        item.x + (item.width - icon_size) / 2.0,
        item.y + ICON_MODE_ICON_SPACING,
        icon_size,
        icon_size,
    )
}

/// 选中/悬停背景区：图标区外扩图标边距。
pub fn icon_item_background_rect(icon: IconRect) -> IconRect {
    icon.expand(ICON_MODE_ICON_SPACING)
}

/// 背景圆角：图标宽 / 圆角系数。
pub fn icon_background_radius(icon_size: f64) -> f64 {
    icon_size / ICON_MODE_BACK_RADIUS_COEFFICIENT
}

/// 文件名区：顶 = 图标底 + 文字间距 + 图标边距，左缩进 4、宽减 4，高到 item 底。
pub fn icon_item_label_rect(item: IconRect, icon: IconRect) -> IconRect {
    let y = icon.bottom() + ICON_MODE_TEXT_PADDING + ICON_MODE_ICON_SPACING;
    IconRect::new(
        item.x + ICON_MODE_RECT_RADIUS,
        y,
        item.width - ICON_MODE_RECT_RADIUS,
        (item.bottom() - y).max(0.0),
    )
}

// ---------------------------------------------------------------------------
// 背景色（纯函数）
// ---------------------------------------------------------------------------

/// item 视觉态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconItemState {
    Normal,
    Hover,
    Selected,
    DropTarget,
}

/// QColor::lighter()（默认 factor 150）：HSV 的 V ×1.5（S 不变），alpha 保留。
///
/// 等价于按 max 分量等比缩放：V=max，S=(max−min)/max，全通道 ×k 时 V、S 同步。
pub fn qcolor_lighter(c: DtkColor) -> DtkColor {
    let v = c.r.max(c.g).max(c.b);
    if v <= 0.0 {
        return c; // 黑色 lighter 仍是黑色（QColor 特殊分支）
    }
    let k = (v * 1.5).min(1.0) / v;
    DtkColor { r: c.r * k, g: c.g * k, b: c.b * k, a: c.a }
}

/// 图标区背景色。
///
/// 规则：
/// - `item_background` = DPalette ItemBackground；
/// - 控件 base 为深色时先提亮 +5（isUpshow）；
/// - 选中：α+40；拖放目标：α40；
/// - 悬停：深色且未提亮 → base 提亮 +5 实色；否则 lighter() 后 α22；
/// - 普通：base。
pub fn icon_item_background_color(
    item_background: DtkColor,
    base: DtkColor,
    state: IconItemState,
    dark_base: bool,
) -> DtkColor {
    let mut background = item_background;
    let mut base_color = base;
    let mut upshow = false;
    if dark_base {
        base_color = adjust_lightness(base_color, 5);
        upshow = true;
    }
    match state {
        IconItemState::DropTarget => {
            background.a = 40.0 / 255.0;
        }
        IconItemState::Selected => {
            background.a = (background.a + 40.0 / 255.0).min(1.0);
        }
        IconItemState::Hover => {
            if dark_base && !upshow {
                background = adjust_lightness(base_color, 5);
            } else {
                background = qcolor_lighter(background);
                background.a = 22.0 / 255.0;
            }
        }
        IconItemState::Normal => {
            background = base_color;
        }
    }
    background
}

/// 图标素材图标的可选项包装：缺图标时保留空位（DtkIcon 自带空盒占位）。
#[derive(Clone)]
pub struct IconViewItem {
    pub icon: Option<DtkIcon>,
    pub label: SharedString,
}

impl IconViewItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { icon: None, label: label.into() }
    }

    pub fn icon(mut self, icon: DtkIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

// ---------------------------------------------------------------------------
// IconView
// ---------------------------------------------------------------------------

/// 滚动视图状态（调用方持有；滚轮事件在分发期不能建 keyed state，
/// 与 `ListViewState` 同一模式）。
#[derive(Clone, Debug, Default)]
pub struct IconViewState {
    /// 滚动偏移 [0, content_h - view_h]。
    pub offset: f64,
}

/// 文件图标网格视图。
///
/// 给定 `width` 后按列数公式排布；配合 `view_height` + `state` 时为
/// 自管滚动视口。`icon_size`/`grid_width` 缺省为默认档位（32px / 78px）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct IconView {
    id: ElementId,
    items: Vec<IconViewItem>,
    selected: Option<usize>,
    icon_size: f64,
    grid_width: f64,
    width: Option<f64>,
    view_height: Option<f64>,
    state: Option<Entity<IconViewState>>,
    on_select: Option<Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>>,
}

impl IconView {
    pub fn new(id: impl Into<ElementId>, items: Vec<IconViewItem>) -> Self {
        Self {
            id: id.into(),
            items,
            selected: None,
            icon_size: icon_size_for_level(DEFAULT_ICON_SIZE_LEVEL),
            grid_width: icon_grid_width_for_level(DEFAULT_ICON_GRID_WIDTH_LEVEL),
            width: None,
            view_height: None,
            state: None,
            on_select: None,
        }
    }

    /// 当前选中项。
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// 图标尺寸（像素；档位表内取值）。
    pub fn icon_size(mut self, size: f64) -> Self {
        self.icon_size = size;
        self
    }

    /// 网格最小密度宽。
    pub fn grid_width(mut self, width: f64) -> Self {
        self.grid_width = width;
        self
    }

    /// 视口宽（列数与居中依赖它）。
    pub fn width(mut self, width: f64) -> Self {
        self.width = Some(width);
        self
    }

    /// 视口高度（配合 [`IconView::state`] 启用滚动）。
    pub fn view_height(mut self, height: f64) -> Self {
        self.view_height = Some(height);
        self
    }

    /// 滚动状态（调用方持有，`IconViewState::default()` 即可）。
    pub fn state(mut self, state: &Entity<IconViewState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for IconView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let id = self.id.clone();
        let spacing = ICON_VIEW_SPACING;
        let icon_size = self.icon_size;
        let item_width = icon_item_width(icon_size, self.grid_width);
        let item_height = icon_item_height(icon_size, ICON_TEXT_LINE_HEIGHT);
        // 未给宽度时按单个网格宽处理（单列、无居中偏移）。
        let (pitch_x, pitch_y) = icon_grid_pitch(item_width, item_height, spacing);
        let view_width = self.width.unwrap_or(pitch_x);
        let columns = icon_column_count(view_width, item_width, mode, spacing);
        let count = self.items.len();
        let rows = if columns == 0 { 0 } else { count.div_ceil(columns) };
        let content_height = rows as f64 * pitch_y;
        let view_height = self.view_height.unwrap_or(content_height);
        let h_margin = icon_horizontal_margin(mode, spacing);
        let v_margin = icon_vertical_top_margin(mode, spacing);
        let offset = self
            .state
            .as_ref()
            .map(|state| state.read(cx).offset)
            .unwrap_or(0.0);
        let max_offset = (content_height - view_height).max(0.0);
        let offset = offset.clamp(0.0, max_offset);

        let base = p.base();
        let dark_base = to_color_type(base).is_dark();
        let item_background = p.item_background();
        let selected_bg =
            icon_item_background_color(item_background, base, IconItemState::Selected, dark_base)
                .to_hsla();
        let hover_bg =
            icon_item_background_color(item_background, base, IconItemState::Hover, dark_base)
                .to_hsla();
        let text_color = p.window_text().to_hsla();
        let radius = icon_background_radius(icon_size);
        let selected = self.selected;
        let a11y_id = a11y::id("icon_view", &id.to_string());
        let a11y_label = a11y::label(a11y::KEY_LIST);
        let on_select = self.on_select.clone();

        let items: Vec<gpui_kit::AnyElement> = self
            .items
            .into_iter()
            .enumerate()
            .filter_map(|(i, item)| {
                let rect = icon_item_rect(
                    i,
                    columns,
                    item_width,
                    item_height,
                    spacing,
                    h_margin,
                    v_margin,
                    view_width,
                    count,
                )?;
                let icon_rect = icon_item_icon_rect(rect, icon_size);
                let bg_rect = icon_item_background_rect(icon_rect);
                let label_rect = icon_item_label_rect(rect, icon_rect);
                let is_sel = selected == Some(i);
                let item_id = child_id(&id, SharedString::from(format!("item-{i}")));
                let group_name = SharedString::from(format!("{item_id}"));
                let item_a11y_id = a11y::id("icon_view_item", &item_id.to_string());
                let label = item.label.clone();
                let on_select = on_select.clone();
                // 滚动偏移：内容整体上移。
                let y = rect.y - offset;

                Some(
                    div()
                        .id(item_id)
                        .a11y_role(a11y::Role::ListItem)
                        .a11y_id(item_a11y_id)
                        .a11y_label(label.clone())
                        .a11y_selected(is_sel)
                        .aria_position_in_set(i + 1)
                        .aria_size_of_set(count)
                        .absolute()
                        .left(px(rect.x as f32))
                        .top(px(y as f32))
                        .w(px(rect.width as f32))
                        .h(px(rect.height as f32))
                        .group(group_name.clone())
                        .cursor_pointer()
                        .when_some(on_select, |d, cb| {
                            d.on_click(move |_: &ClickEvent, w, cx| cb(&i, w, cx))
                        })
                        // 选中背景（图标区外扩 3、圆角 = 图标/16）
                        .when(is_sel, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .left(px((bg_rect.x - rect.x) as f32))
                                    .top(px((bg_rect.y - y) as f32))
                                    .w(px(bg_rect.width as f32))
                                    .h(px(bg_rect.height as f32))
                                    .rounded(px(radius as f32))
                                    .bg(selected_bg),
                            )
                        })
                        // 悬停背景：默认透明，组悬停时显形（选中态不叠加）
                        .when(!is_sel, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .left(px((bg_rect.x - rect.x) as f32))
                                    .top(px((bg_rect.y - y) as f32))
                                    .w(px(bg_rect.width as f32))
                                    .h(px(bg_rect.height as f32))
                                    .rounded(px(radius as f32))
                                    .bg(hover_bg)
                                    .opacity(0.0)
                                    .group_hover(group_name, |s| s.opacity(1.0)),
                            )
                        })
                        // 图标：item 内水平居中、顶部 +3
                        .when_some(item.icon, |d, icon| {
                            d.child(
                                div()
                                    .absolute()
                                    .left(px((icon_rect.x - rect.x) as f32))
                                    .top(px((icon_rect.y - y) as f32))
                                    .w(px(icon_rect.width as f32))
                                    .h(px(icon_rect.height as f32))
                                    .child(icon.size(px(icon_size as f32))),
                            )
                        })
                        // 文件名：两行居中，超出裁切（完整截断策略见 T50）
                        .child(
                            div()
                                .absolute()
                                .left(px((label_rect.x - rect.x) as f32))
                                .top(px((label_rect.y - y) as f32))
                                .w(px(label_rect.width as f32))
                                .h(px(label_rect.height as f32))
                                .overflow_hidden()
                                .text_size(px(ICON_TEXT_SIZE as f32))
                                .line_height(px(ICON_TEXT_LINE_HEIGHT as f32))
                                .text_align(TextAlign::Center)
                                .text_color(text_color)
                                .child(label),
                        )
                        .into_any_element(),
                )
            })
            .collect();

        let content = div()
            .relative()
            .w(px(view_width as f32))
            .h(px(content_height as f32))
            .children(items);

        let scrollable = self.state.is_some() && self.view_height.is_some();
        let mut viewport = div()
            .id(id)
            .a11y_role(a11y::Role::List)
            .a11y_id(a11y_id)
            .a11y_label(a11y_label)
            .relative()
            .w(px(view_width as f32))
            .h(px(view_height as f32))
            .overflow_hidden()
            .child(content);

        if scrollable {
            if let Some(state) = self.state.clone() {
                viewport = viewport.on_scroll(move |event, _window, cx| {
                    let dy = match event.delta {
                        gpui_kit::ScrollDelta::Pixels(pt) => f64::from(pt.y),
                        gpui_kit::ScrollDelta::Lines(lines) => f64::from(lines.y) * 40.0,
                    };
                    state.update(cx, |s, cx| {
                        s.offset = (s.offset - dy).clamp(0.0, max_offset);
                        cx.notify();
                    });
                });
            }
        }

        viewport.into_any_element()
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use theme::palette::standard_palette;
    use theme::ColorType;

    #[test]
    fn iconview_icon_size_levels() {
        let levels = icon_size_levels();
        // 24..192 步进 8 → 22 档；208..512 步进 16 → 20 档
        assert_eq!(levels.len(), 42);
        assert_eq!(levels[0], 24.0);
        assert_eq!(levels[21], 192.0);
        assert_eq!(levels[22], 208.0);
        assert_eq!(levels[41], 512.0);
        // 默认档 index 1 = 32px
        assert_eq!(icon_size_for_level(DEFAULT_ICON_SIZE_LEVEL), 32.0);
        // 越界钳到最近一档
        assert_eq!(icon_size_for_level(usize::MAX), 512.0);
    }

    #[test]
    fn iconview_grid_densities() {
        let levels = icon_grid_densities();
        assert_eq!(levels.len(), 24);
        assert_eq!(levels[0], 60.0);
        assert_eq!(levels[3], 78.0);
        assert_eq!(levels[23], 198.0);
        assert_eq!(icon_grid_width_for_level(DEFAULT_ICON_GRID_WIDTH_LEVEL), 78.0);
        assert_eq!(icon_grid_width_for_level(usize::MAX), 198.0);
    }

    #[test]
    fn iconview_item_metrics() {
        // 默认 32px 图标：宽度由网格密度 78 决定（32+6=38 < 78）
        assert_eq!(icon_item_width(32.0, 78.0), 78.0);
        // 192 在档位表中：192+6=198 ≥ 78
        assert_eq!(icon_item_width(192.0, 78.0), 198.0);
        // 非档位尺寸不加 6
        assert_eq!(icon_item_width(100.0, 78.0), 100.0);
        // 基础高 = 图标 + 4 + 2×3；sizeHint 再 + 两行文字
        assert_eq!(icon_item_base_height(32.0), 42.0);
        assert_eq!(icon_item_height(32.0, ICON_TEXT_LINE_HEIGHT), 90.0);
        // 步距 = item + 2×10
        assert_eq!(icon_grid_pitch(78.0, 90.0, ICON_VIEW_SPACING), (98.0, 110.0));
    }

    #[test]
    fn iconview_margins() {
        // 列数边距：普通 15 / 紧凑 10
        assert_eq!(icon_column_margin(SizeMode::Normal), 15.0);
        assert_eq!(icon_column_margin(SizeMode::Compact), 10.0);
        // 定位边距：普通取 spacing(10)，紧凑 10
        assert_eq!(icon_horizontal_margin(SizeMode::Normal, 10.0), 10.0);
        assert_eq!(icon_horizontal_margin(SizeMode::Compact, 10.0), 10.0);
        assert_eq!(icon_vertical_top_margin(SizeMode::Normal, 10.0), 10.0);
        assert_eq!(icon_vertical_top_margin(SizeMode::Compact, 10.0), 10.0);
        // 分组视图 spacing=0 时普通模式定位边距为 0（左对齐）
        assert_eq!(icon_horizontal_margin(SizeMode::Normal, 0.0), 0.0);
    }

    #[test]
    fn iconview_column_count() {
        // 800 宽、78 宽 item、普通模式、spacing 10：
        // ⌊(800−30+20)/98⌋ = ⌊790/98⌋ = 8
        assert_eq!(icon_column_count(800.0, 78.0, SizeMode::Normal, 10.0), 8);
        // 紧凑：(800−20+20)/98 = 8.16 → 8
        assert_eq!(icon_column_count(800.0, 78.0, SizeMode::Compact, 10.0), 8);
        // 放不下：100−30+20=90 < 98 → 0
        assert_eq!(icon_column_count(100.0, 78.0, SizeMode::Normal, 10.0), 0);
        // 刚好一列：⌊(130−30+20)/98⌋ = 1
        assert_eq!(icon_column_count(130.0, 78.0, SizeMode::Normal, 10.0), 1);
    }

    #[test]
    fn iconview_item_rect() {
        let rect = |i: usize, total: usize| {
            icon_item_rect(
                i, 5, 78.0, 90.0, 10.0, 10.0, 10.0, 500.0, total,
            )
            .unwrap()
        };
        // 5 列、500 宽：可用 480、整块 5×78+4×20=470 → 偏移 5
        assert_eq!(rect(0, 7), IconRect::new(15.0, 10.0, 78.0, 90.0));
        // 第二行第一列：x 同上、y = 10 + 110
        assert_eq!(rect(5, 7), IconRect::new(15.0, 120.0, 78.0, 90.0));
        // 单行不居中：3 项 5 列 → x = 10
        assert_eq!(rect(2, 3), IconRect::new(10.0 + 2.0 * 98.0, 10.0, 78.0, 90.0));
        // 列数为 0 / index 越界 → None
        assert!(icon_item_rect(0, 0, 78.0, 90.0, 10.0, 10.0, 10.0, 500.0, 7).is_none());
        assert!(icon_item_rect(7, 5, 78.0, 90.0, 10.0, 10.0, 10.0, 500.0, 7).is_none());
    }

    #[test]
    fn iconview_delegate_rects() {
        let item = IconRect::new(15.0, 10.0, 78.0, 90.0);
        let icon = icon_item_icon_rect(item, 32.0);
        // 水平居中：(78−32)/2 = 23 → x=38；顶部 +3
        assert_eq!(icon, IconRect::new(38.0, 13.0, 32.0, 32.0));
        // 背景外扩 3、圆角 = 32/16 = 2
        assert_eq!(icon_item_background_rect(icon), IconRect::new(35.0, 10.0, 38.0, 38.0));
        assert_eq!(icon_background_radius(32.0), 2.0);
        // 文字区：顶 = 45 + 4 + 3 = 52，左 = 15+4，宽 74，高到 item 底 100
        assert_eq!(
            icon_item_label_rect(item, icon),
            IconRect::new(19.0, 52.0, 74.0, 48.0)
        );
        // 恰好两行文字高
        assert_eq!(icon_item_label_rect(item, icon).height, 2.0 * ICON_TEXT_LINE_HEIGHT);
    }

    #[test]
    fn iconview_background_color() {
        use IconItemState::*;
        let light_bg = standard_palette(ColorType::Light).item_background();
        let dark_bg = standard_palette(ColorType::Dark).item_background();
        let light_base = standard_palette(ColorType::Light).base();
        let dark_base = standard_palette(ColorType::Dark).base();
        // ItemBackground light #00000007 / dark #FFFFFF0C
        assert_eq!(light_bg.to_hex(), "#00000007");
        assert_eq!(dark_bg.to_hex(), "#FFFFFF0C");
        // 选中 α+40：7→47、12→52
        assert_eq!(
            icon_item_background_color(light_bg, light_base, Selected, false).to_hex(),
            "#0000002F"
        );
        assert_eq!(
            icon_item_background_color(dark_bg, dark_base, Selected, true).to_hex(),
            "#FFFFFF34"
        );
        // 拖放目标恒 α40
        assert_eq!(
            icon_item_background_color(light_bg, light_base, DropTarget, false).to_hex(),
            "#00000028"
        );
        // 悬停：lighter()（黑仍黑/白仍白）后 α22
        assert_eq!(
            icon_item_background_color(light_bg, light_base, Hover, false).to_hex(),
            "#00000016"
        );
        assert_eq!(
            icon_item_background_color(dark_bg, dark_base, Hover, true).to_hex(),
            "#FFFFFF16"
        );
        // 普通态回到 base
        assert_eq!(
            icon_item_background_color(light_bg, light_base, Normal, false),
            light_base
        );
    }

    #[test]
    fn iconview_lighter_scales_value() {
        // QColor::lighter：V×1.5，S 不变；黑不变、白饱和
        assert_eq!(qcolor_lighter(DtkColor::from_rgba8(0, 0, 0, 7)).to_hex(), "#00000007");
        assert_eq!(qcolor_lighter(DtkColor::from_rgba8(255, 255, 255, 12)).to_hex(), "#FFFFFF0C");
        // (100, 50, 0) → max 100 → k=1.5 → (150, 75, 0)
        assert_eq!(
            qcolor_lighter(DtkColor::from_rgba8(100, 50, 0, 255)).to_hex(),
            "#964B00"
        );
        // V 封顶 1.0：max=200 → k=255/200=1.275 → (255,102,64)
        assert_eq!(
            qcolor_lighter(DtkColor::from_rgba8(200, 80, 50, 255)).to_hex(),
            "#FF6640"
        );
    }
}
