//! DTK 树视图族（T16）——DBackgroundGroup / DGroupBox / DTreeView / DHeaderView。
//!
//! 真值来源：
//! - DBackgroundGroup（dbackgroundgroup.cpp）：容器把子项位置分四态
//!   OnlyOne/Beginning/Middle/End，逐项绘 PE_ItemBackground（dstyle.cpp L1089）——
//!   垂直布局首项上圆角、末项下圆角、中项直角；水平布局首项左圆角、末项右圆角；
//!   背景色 = palette Base（构造 setBackgroundRole(Base) 且 useWidgetBackground=true
//!   把 Base 刷入 DPalette::ItemBackground）；子项背景矩形外扩 itemMargins
//!   （默认 = layout contentsMargins = PM_Layout*Margin = FrameRadius 8/6，
//!   dstyle.cpp L2225），布局间距 = margins 左+右（水平）/上+下（垂直）
//!   + PM_Layout*Spacing（普通 5/紧凑 2，DSizeModeHelper，dstyle.cpp L2232）。
//! - DGroupBox = QGroupBox（dwidgetstype.h typedef）；DTK 观感取 dtkdeclarative
//!   GroupBox.qml：标签 x = control.radius（8）、色 windowText；背景 Rectangle
//!   y = label.height/2、radius = 8、色 window；topPadding = label.height +
//!   control.spacing（6，FlowStyle control.spacing）——仅当标题非空。
//!   标签行高取 14px 文本近似 22。
//! - DTreeView = QTreeView（typedef）；缩进 20/级（QTreeView 默认 indentation），
//!   分支指示 PE_IndicatorBranch：1px windowText 折线，收起画右箭头/展开画下箭头
//!   （QCommonStyle 同款）；行走 DStyledItemDelegate（默认 RoundedBackground，
//!   与 listview 同款圆角/hover/选中）。
//! - DHeaderView = QHeaderView（typedef）；段高 36（DHeaderView.png 基线实测）、
//!   段间 1px FrameBorder 分隔、文本 14 windowText 左对齐、内容边距 10
//!   （PM_ContentsMargins）；排序箭头 PE_IndicatorHeaderArrow（dstyle.cpp L2173）：
//!   **SortUp 反画向下箭头、SortDown 反画向上箭头**（"sort up draw down icon,
//!   since both windows, mac and even wikipedia did this..."）。

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, point, px, AnyElement, App, ClickEvent, ElementId, Entity, Hsla, IntoElement,
    PathBuilder, RenderOnce, SharedString, Window,
};

use theme::state::SizeMode;
use theme::ActiveDtkTheme;

use crate::buttons::{child_id, frame_radius_for};
use crate::listview::{CornerRadii, ItemPosition};

// ---------------------------------------------------------------------------
// 真值纯函数（单测锚点）
// ---------------------------------------------------------------------------

/// 树缩进/级（QTreeView 默认 indentation）。
pub const TREE_INDENT: f64 = 20.0;
/// 树行高（DStyledItemDelegate FlowStyle itemDelegate，与列表行同源）。
pub const TREE_ROW_HEIGHT: f64 = 40.0;
/// 分支指示折线尺寸（PE_IndicatorBranch 近似 12px 基线）。
pub const BRANCH_SIZE: f64 = 12.0;
/// 表头段高（DHeaderView.png 基线实测）。
pub const HEADER_SECTION_HEIGHT: f64 = 36.0;
/// 表头内容边距（PM_ContentsMargins）。
pub const HEADER_SECTION_PADDING: f64 = 10.0;
/// GroupBox 圆角（GroupBox.qml background.radius = control.radius）。
pub const GROUPBOX_RADIUS: f64 = 8.0;
/// GroupBox 标签 x（GroupBox.qml label.x = control.radius）。
pub const GROUPBOX_LABEL_X: f64 = 8.0;
/// GroupBox 标签行高（14px 文本近似 QML Label implicitHeight）。
pub const GROUPBOX_LABEL_HEIGHT: f64 = 22.0;
/// GroupBox 标题-内容间距（FlowStyle control.spacing）。
pub const GROUPBOX_LABEL_SPACING: f64 = 6.0;

/// 布局间距（PM_Layout*Spacing：DSizeModeHelper 普通 5/紧凑 2）。
pub fn layout_spacing_for(mode: SizeMode) -> f64 {
    match mode {
        SizeMode::Normal => 5.0,
        SizeMode::Compact => 2.0,
    }
}

/// 背景组默认 itemMargins（layout contentsMargins = PM_Layout*Margin = FrameRadius）。
pub fn group_margins_default(mode: SizeMode) -> (f64, f64, f64, f64) {
    let r = frame_radius_for(mode);
    (r, r, r, r)
}

/// 背景组布局间距（updateLayoutSpacing：margins 左+右/上+下 + PM_Layout*Spacing）。
pub fn group_item_spacing(margins: (f64, f64, f64, f64), horizontal: bool, mode: SizeMode) -> f64 {
    let (l, t, r, b) = margins;
    let s = layout_spacing_for(mode);
    if horizontal {
        l + r + s
    } else {
        t + b + s
    }
}

/// 背景组四角圆角（PE_ItemBackground 分段：垂直首上/末下；水平首左/末右；中项直角）。
pub fn group_corner_radii(pos: ItemPosition, horizontal: bool, mode: SizeMode) -> CornerRadii {
    let r = frame_radius_for(mode);
    match pos {
        ItemPosition::OnlyOne => CornerRadii { tl: r, tr: r, br: r, bl: r },
        ItemPosition::Beginning => {
            if horizontal {
                CornerRadii { tl: r, tr: 0.0, br: 0.0, bl: r }
            } else {
                CornerRadii { tl: r, tr: r, br: 0.0, bl: 0.0 }
            }
        }
        ItemPosition::Middle => CornerRadii::default(),
        ItemPosition::End => {
            if horizontal {
                CornerRadii { tl: 0.0, tr: r, br: r, bl: 0.0 }
            } else {
                CornerRadii { tl: 0.0, tr: 0.0, br: r, bl: r }
            }
        }
    }
}

/// GroupBox 顶部内边距（GroupBox.qml topPadding：标题高 + spacing，仅当有标题）。
pub fn groupbox_top_padding(has_title: bool) -> f64 {
    if has_title {
        GROUPBOX_LABEL_HEIGHT + GROUPBOX_LABEL_SPACING
    } else {
        0.0
    }
}

/// GroupBox 背景起点 y（GroupBox.qml background.y = label.height / 2）。
pub fn groupbox_background_y(has_title: bool) -> f64 {
    if has_title {
        GROUPBOX_LABEL_HEIGHT / 2.0
    } else {
        0.0
    }
}

/// 排序指示（QStyleOptionHeader::SortState 语义化）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SortIndicator {
    #[default]
    None,
    /// SortUp（升序）
    Up,
    /// SortDown（降序）
    Down,
}

/// 分支/排序折线方向（PE_IndicatorArrowUp/Down/Right 同名语义）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChevronDir {
    Up,
    Down,
    Left,
    Right,
}

/// 排序箭头方向（dstyle.cpp PE_IndicatorHeaderArrow：SortUp 反画 ArrowDown，
/// SortDown 反画 ArrowUp；None 不画）。
pub fn header_sort_arrow(sort: SortIndicator) -> Option<ChevronDir> {
    match sort {
        SortIndicator::None => None,
        SortIndicator::Up => Some(ChevronDir::Down),
        SortIndicator::Down => Some(ChevronDir::Up),
    }
}

/// 折线拐点三点（PE_IndicatorBranch / 排序箭头共用；1px 折线）。
/// Down/Up 为 v/⌃ 形，Left/Right 为 ‹/› 形；以 (0,0)-(size,size) 包盒计算。
pub fn chevron_points(dir: ChevronDir, size: f64) -> [(f64, f64); 3] {
    let s = size;
    match dir {
        // v：左上 → 中下 → 右上
        ChevronDir::Down => [(0.0, 0.0), (s / 2.0, s), (s, 0.0)],
        // ⌃：左下 → 中上 → 右下
        ChevronDir::Up => [(0.0, s), (s / 2.0, 0.0), (s, s)],
        // ›：左上 → 右中 → 左下
        ChevronDir::Right => [(0.0, 0.0), (s, s / 2.0), (0.0, s)],
        // ‹：右上 → 左中 → 右下
        ChevronDir::Left => [(s, 0.0), (0.0, s / 2.0), (s, s)],
    }
}

// ---------------------------------------------------------------------------
// 树模型
// ---------------------------------------------------------------------------

/// 树节点（标签 + 子节点）。
#[derive(Clone, Debug)]
pub struct TreeNode {
    pub label: SharedString,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn leaf(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), children: Vec::new() }
    }

    pub fn branch(label: impl Into<SharedString>, children: Vec<TreeNode>) -> Self {
        Self { label: label.into(), children }
    }
}

/// 展平后的可见行（前序遍历 id；分支 id 即其编号，展开集合以此为键）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlatRow {
    /// 前序遍历稳定编号。
    pub id: usize,
    pub depth: usize,
    pub is_branch: bool,
    pub label: SharedString,
}

/// 树展平（前序遍历 id 对全部节点分配、与展开状态无关——展开/收起后 id 不漂移，
/// 对齐 QPersistentModelIndex 语义；仅可见链路入行）。
pub fn flatten_tree(nodes: &[TreeNode], expanded: &std::collections::HashSet<usize>) -> Vec<FlatRow> {
    let mut rows = Vec::new();
    let mut counter = 0usize;
    walk(nodes, 0, true, expanded, &mut counter, &mut rows);
    rows
}

fn walk(
    nodes: &[TreeNode],
    depth: usize,
    visible: bool,
    expanded: &std::collections::HashSet<usize>,
    counter: &mut usize,
    rows: &mut Vec<FlatRow>,
) {
    for n in nodes {
        let id = *counter;
        *counter += 1;
        let is_branch = !n.children.is_empty();
        let open = is_branch && expanded.contains(&id);
        if visible {
            rows.push(FlatRow { id, depth, is_branch, label: n.label.clone() });
        }
        walk(&n.children, depth + 1, visible && open, expanded, counter, rows);
    }
}

// ---------------------------------------------------------------------------
// 折线（分支指示 / 排序箭头共用绘制）
// ---------------------------------------------------------------------------

fn chevron(dir: ChevronDir, size: f64, color: Hsla) -> impl IntoElement {
    canvas(
        |_bounds, _window, _cx| (),
        move |bounds, _, window, _cx| {
            // 折线在包盒内居中（Path 用窗口绝对坐标，须加 origin）
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let ox = f32::from(bounds.origin.x) + (w - size as f32) / 2.0;
            let oy = f32::from(bounds.origin.y) + (h - size as f32) / 2.0;
            let pts = chevron_points(dir, size);
            let mut b = PathBuilder::stroke(px(1.0));
            b.move_to(point(px(pts[0].0 as f32 + ox), px(pts[0].1 as f32 + oy)));
            b.line_to(point(px(pts[1].0 as f32 + ox), px(pts[1].1 as f32 + oy)));
            b.line_to(point(px(pts[2].0 as f32 + ox), px(pts[2].1 as f32 + oy)));
            if let Ok(path) = b.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}

// ---------------------------------------------------------------------------
// DBackgroundGroup
// ---------------------------------------------------------------------------

/// `DBackgroundGroup`：把一组子控件视为整体，逐项绘 PE_ItemBackground 圆角底
/// （垂直/水平分段；背景色 = palette Base）。子项背景外扩 itemMargins。
/// （含 AnyElement 子项，不可 Clone。）
#[derive(gpui_kit::IntoElement)]
pub struct BackgroundGroup {
    id: ElementId,
    direction_h: bool,
    children: Vec<AnyElement>,
    item_margins: (f64, f64, f64, f64),
    width: Option<f64>,
}

impl BackgroundGroup {
    pub fn new(id: impl Into<ElementId>, children: Vec<AnyElement>) -> Self {
        Self {
            id: id.into(),
            direction_h: false,
            children,
            item_margins: (0.0, 0.0, 0.0, 0.0),
            width: None,
        }
    }

    /// 水平布局（默认垂直；QBoxLayout LeftToRight 语义）。
    pub fn horizontal(mut self) -> Self {
        self.direction_h = true;
        self
    }

    /// itemMargins（默认应传 [`group_margins_default`]；Qt 默认取自 layout contentsMargins）。
    pub fn item_margins(mut self, l: f64, t: f64, r: f64, b: f64) -> Self {
        self.item_margins = (l, t, r, b);
        self
    }

    pub fn width(mut self, w: f64) -> Self {
        self.width = Some(w);
        self
    }
}

impl RenderOnce for BackgroundGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let id = self.id.clone();
        let n = self.children.len();
        let (ml, mt, mr, mb) = self.item_margins;
        let base = p.base().to_hsla();
        let gap = group_item_spacing(self.item_margins, self.direction_h, mode);

        let items: Vec<gpui_kit::AnyElement> = self
            .children
            .into_iter()
            .enumerate()
            .map(|(i, child)| {
                let pos = crate::listview::item_position(i, n);
                let radii = group_corner_radii(pos, self.direction_h, mode);
                div()
                    .relative()
                    .flex_shrink_0()
                    .child(
                        // 背景外扩 itemMargins（option.rect += QMargins）
                        div()
                            .absolute()
                            .left(px(-(ml as f32)))
                            .top(px(-(mt as f32)))
                            .right(px(-(mr as f32)))
                            .bottom(px(-(mb as f32)))
                            .bg(base)
                            .rounded_tl(px(radii.tl as f32))
                            .rounded_tr(px(radii.tr as f32))
                            .rounded_br(px(radii.br as f32))
                            .rounded_bl(px(radii.bl as f32)),
                    )
                    .child(child)
                    .into_any_element()
            })
            .collect();

        let mut stack = if self.direction_h {
            div().flex().flex_row().gap(px(gap as f32))
        } else {
            div().flex().flex_col().gap(px(gap as f32))
        };
        if let Some(w) = self.width {
            stack = stack.w(px(w as f32));
        }
        div()
            .id(id)
            .flex()
            .flex_col()
            .items_start()
            .child(stack.children(items))
    }
}

// ---------------------------------------------------------------------------
// DGroupBox
// ---------------------------------------------------------------------------

/// `DGroupBox`（GroupBox.qml）：圆角 window 色底（从标题半高处起）+ 标签
/// （x = radius，windowText）+ 内容（topPadding = 标题高 + spacing）。
/// （含 AnyElement 子项，不可 Clone。）
#[derive(gpui_kit::IntoElement)]
pub struct GroupBox {
    id: ElementId,
    title: Option<SharedString>,
    children: Vec<AnyElement>,
    width: f64,
    content_padding: f64,
}

impl GroupBox {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: Some(title.into()),
            children: Vec::new(),
            width: 280.0,
            content_padding: 0.0,
        }
    }

    /// 内容内边距（QML padding=0，此为陈列辅助）。
    pub fn content_padding(mut self, v: f64) -> Self {
        self.content_padding = v;
        self
    }

    pub fn width(mut self, w: f64) -> Self {
        self.width = w;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for GroupBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let id = self.id.clone();
        let has_title = self.title.as_ref().map_or(false, |t| !t.is_empty());
        let bg_y = groupbox_background_y(has_title);
        let top_pad = groupbox_top_padding(has_title);
        let window = p.window().to_hsla();
        let window_text = p.window_text().to_hsla();
        let title = self.title.unwrap_or_default();

        div()
            .id(id)
            .relative()
            .w(px(self.width as f32))
            .child(
                // 背景：y = label.height/2 起，全宽圆角 8（GroupBox.qml background）
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(bg_y as f32))
                    .bottom(px(0.))
                    .w_full()
                    .bg(window)
                    .rounded(px(GROUPBOX_RADIUS as f32)),
            )
            .when(has_title, |d| {
                d.child(
                    // 标签：x = control.radius，色 windowText
                    div()
                        .absolute()
                        .left(px(GROUPBOX_LABEL_X as f32))
                        .top(px(0.))
                        .h(px(GROUPBOX_LABEL_HEIGHT as f32))
                        .flex()
                        .items_center()
                        .text_size(px(14.))
                        .text_color(window_text)
                        .child(title),
                )
            })
            .child(
                // 内容：topPadding = label.height + spacing
                div()
                    .relative()
                    .pt(px(top_pad as f32))
                    .px(px(self.content_padding as f32))
                    .pb(px(self.content_padding as f32))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .children(self.children),
            )
    }
}

// ---------------------------------------------------------------------------
// DTreeView
// ---------------------------------------------------------------------------

/// 树视图状态（调用方持有，滚轮/点击事件写入，与 `ListViewState` 同一模式）。
#[derive(Clone, Debug, Default)]
pub struct TreeViewState {
    /// 展开的分支节点 id（前序遍历编号）。
    pub expanded: std::collections::HashSet<usize>,
    /// 当前选中行 id。
    pub selected: Option<usize>,
}

/// `DTreeView`：缩进树（分支 1px 折线指示，收起 ›/展开 ⌄；行走
/// DStyledItemDelegate 默认 RoundedBackground：hover generatedBrush / 选中 Highlight）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct TreeView {
    id: ElementId,
    tree: Vec<TreeNode>,
    state: Entity<TreeViewState>,
    width: f64,
    on_select: Option<Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>>,
}

impl TreeView {
    pub fn new(id: impl Into<ElementId>, tree: Vec<TreeNode>, state: &Entity<TreeViewState>) -> Self {
        Self {
            id: id.into(),
            tree,
            state: state.clone(),
            width: 280.0,
            on_select: None,
        }
    }

    pub fn width(mut self, w: f64) -> Self {
        self.width = w;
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

impl RenderOnce for TreeView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
        let mode = cx.dtk_theme().size_mode();
        let id = self.id.clone();
        let st = self.state.read(cx);
        let (expanded, selected) = (st.expanded.clone(), st.selected);
        let rows = flatten_tree(&self.tree, &expanded);
        let highlight = p.highlight().to_hsla();
        let highlighted_text = p.highlighted_text().to_hsla();
        let text_color = p.window_text().to_hsla();
        let hover_color =
            crate::listview::item_background_hover(p.item_background(), dark).to_hsla();
        let on_select = self.on_select.clone();
        let state = self.state.clone();

        let rows_el: Vec<gpui_kit::AnyElement> = rows
            .into_iter()
            .map(|row| {
                let radii = crate::listview::item_corner_radii(
                    crate::listview::BackgroundType::RoundedBackground,
                    crate::listview::item_position(0, 1), // 每行独立整圆角
                    mode,
                );
                let is_sel = selected == Some(row.id);
                let row_id = child_id(&id, SharedString::from(format!("row-{}", row.id)));
                let on_select = on_select.clone();
                let state = state.clone();
                let is_branch = row.is_branch;
                let nid = row.id;
                let chev = chevron(
                    if expanded.contains(&row.id) { ChevronDir::Down } else { ChevronDir::Right },
                    BRANCH_SIZE,
                    text_color,
                );

                div()
                    .id(row_id)
                    .relative()
                    .w_full()
                    .h(px(TREE_ROW_HEIGHT as f32))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .rounded_tl(px(radii.tl as f32))
                    .rounded_tr(px(radii.tr as f32))
                    .rounded_br(px(radii.br as f32))
                    .rounded_bl(px(radii.bl as f32))
                    .when(is_sel, |d| d.bg(highlight))
                    .when(!is_sel, |d| d.hover(move |s| s.bg(hover_color)))
                    .on_click({
                        // 分支行：切换展开（QTreeView expandAll 语义单点版）；
                        // 同时交给 on_select（Qt 点击分支亦选中）
                        let on_select = on_select.clone();
                        move |_: &ClickEvent, w, cx| {
                            if is_branch {
                                state.update(cx, |s, cx| {
                                    if !s.expanded.remove(&nid) {
                                        s.expanded.insert(nid);
                                    }
                                    cx.notify();
                                });
                            }
                            if let Some(cb) = &on_select {
                                cb(&nid, w, cx);
                            }
                        }
                    })
                    // 缩进：深度 × TREE_INDENT（QTreeView indentation）+
                    // 分支折线（叶子占 12px 对齐）/标签
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .pl(px((row.depth as f32 * TREE_INDENT as f32 + 8.0)))
                            .when(is_branch, |d| {
                                d.child(div().size(px(BRANCH_SIZE as f32)).child(chev))
                            })
                            .when(!is_branch, |d| d.child(div().w(px(BRANCH_SIZE as f32))))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(if is_sel { highlighted_text } else { text_color })
                                    .child(row.label),
                            ),
                    )
                    .into_any_element()
            })
            .collect();

        div()
            .id(id)
            .w(px(self.width as f32))
            .flex()
            .flex_col()
            .children(rows_el)
    }
}

// ---------------------------------------------------------------------------
// DHeaderView
// ---------------------------------------------------------------------------

/// `DHeaderView`：表头行（段高 36、1px FrameBorder 分隔、排序箭头反画真值；
/// 点击段循环 None→Up→Down，状态由调用方持有）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct HeaderView {
    id: ElementId,
    sections: Vec<(SharedString, f64)>,
    sorts: Vec<SortIndicator>,
    on_section_click: Option<Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>>,
}

impl HeaderView {
    pub fn new(id: impl Into<ElementId>, sections: Vec<(SharedString, f64)>) -> Self {
        let n = sections.len();
        Self {
            id: id.into(),
            sections,
            sorts: vec![SortIndicator::None; n],
            on_section_click: None,
        }
    }

    /// 各段排序指示（长度应与段数一致，缺省 None）。
    pub fn sorts(mut self, sorts: Vec<SortIndicator>) -> Self {
        self.sorts = sorts;
        self
    }

    pub fn on_section_click(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_section_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for HeaderView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let id = self.id.clone();
        let text_color = p.window_text().to_hsla();
        let border = p.frame_border().to_hsla();
        let on_click = self.on_section_click.clone();
        let n = self.sections.len();

        let cells: Vec<gpui_kit::AnyElement> = self
            .sections
            .into_iter()
            .enumerate()
            .map(|(i, (label, w))| {
                let sort = self.sorts.get(i).copied().unwrap_or_default();
                let cell_id = child_id(&id, SharedString::from(format!("sec-{i}")));
                let on_click = on_click.clone();

                let mut cell = div()
                    .id(cell_id)
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .h(px(HEADER_SECTION_HEIGHT as f32))
                    .w(px(w as f32))
                    .flex_shrink_0()
                    .px(px(HEADER_SECTION_PADDING as f32))
                    .text_size(px(14.))
                    .text_color(text_color)
                    .when_some(on_click, |d, cb| {
                        d.cursor_pointer().on_click(move |_: &ClickEvent, w, cx| cb(&i, w, cx))
                    })
                    .child(label);

                // 排序箭头（PE_IndicatorHeaderArrow 反画真值）
                if let Some(dir) = header_sort_arrow(sort) {
                    cell = cell.child(
                        div().size(px(BRANCH_SIZE as f32)).child(chevron(dir, BRANCH_SIZE, text_color)),
                    );
                }

                // 段间分隔（末段无）
                let cell = if i + 1 < n {
                    cell.border_r_1().border_color(border)
                } else {
                    cell
                };
                cell.into_any_element()
            })
            .collect();

        div()
            .id(id)
            .flex()
            .flex_row()
            .h(px(HEADER_SECTION_HEIGHT as f32))
            .children(cells)
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use theme::palette::standard_palette;

    fn tree() -> Vec<TreeNode> {
        vec![
            TreeNode::branch(
                "好友",
                vec![
                    TreeNode::leaf("张三"),
                    TreeNode::branch("工作", vec![TreeNode::leaf("Barbara")]),
                ],
            ),
            TreeNode::leaf("群"),
        ]
    }

    #[test]
    fn tree_metrics_truth() {
        // QTreeView 缩进 20；行高走 FlowStyle itemDelegate 40；分支折线 12
        assert_eq!(TREE_INDENT, 20.0);
        assert_eq!(TREE_ROW_HEIGHT, 40.0);
        assert_eq!(BRANCH_SIZE, 12.0);
        // 表头：段高 36 基线、内容边距 10（PM_ContentsMargins）
        assert_eq!(HEADER_SECTION_HEIGHT, 36.0);
        assert_eq!(HEADER_SECTION_PADDING, 10.0);
    }

    #[test]
    fn header_sort_arrow_inverted_truth() {
        // dstyle.cpp PE_IndicatorHeaderArrow：SortUp 画向下、SortDown 画向上
        assert_eq!(header_sort_arrow(SortIndicator::Up), Some(ChevronDir::Down));
        assert_eq!(header_sort_arrow(SortIndicator::Down), Some(ChevronDir::Up));
        assert_eq!(header_sort_arrow(SortIndicator::None), None);
    }

    #[test]
    fn chevron_points_shape() {
        // v 形：左上→中下→右上（12px）
        let d = chevron_points(ChevronDir::Down, 12.0);
        assert_eq!(d, [(0.0, 0.0), (6.0, 12.0), (12.0, 0.0)]);
        // › 形：左上→右中→左下
        let r = chevron_points(ChevronDir::Right, 12.0);
        assert_eq!(r, [(0.0, 0.0), (12.0, 6.0), (0.0, 12.0)]);
    }

    #[test]
    fn group_corner_radii_directional_truth() {
        // 垂直：首上/末下（与 listview ClipCornerBackground 分段一致）
        let v = |pos| group_corner_radii(pos, false, SizeMode::Normal);
        assert_eq!(v(ItemPosition::Beginning).tl, 8.0);
        assert_eq!(v(ItemPosition::Beginning).br, 0.0);
        assert_eq!(v(ItemPosition::End).bl, 8.0);
        assert_eq!(v(ItemPosition::End).tr, 0.0);
        // 水平：首左/末右
        let h = |pos| group_corner_radii(pos, true, SizeMode::Normal);
        assert_eq!(h(ItemPosition::Beginning).tl, 8.0);
        assert_eq!(h(ItemPosition::Beginning).bl, 8.0);
        assert_eq!(h(ItemPosition::Beginning).tr, 0.0);
        assert_eq!(h(ItemPosition::End).tr, 8.0);
        assert_eq!(h(ItemPosition::End).br, 8.0);
        assert_eq!(h(ItemPosition::End).tl, 0.0);
        // 中项直角；OnlyOne 全圆角；紧凑 6
        assert_eq!(v(ItemPosition::Middle), CornerRadii::default());
        assert_eq!(
            v(ItemPosition::OnlyOne),
            CornerRadii { tl: 8.0, tr: 8.0, br: 8.0, bl: 8.0 }
        );
        assert_eq!(group_corner_radii(ItemPosition::OnlyOne, true, SizeMode::Compact).tl, 6.0);
    }

    #[test]
    fn group_spacing_truth() {
        // margins = PM_Layout*Margin = FrameRadius（8 普通/6 紧凑）
        assert_eq!(group_margins_default(SizeMode::Normal), (8.0, 8.0, 8.0, 8.0));
        assert_eq!(group_margins_default(SizeMode::Compact), (6.0, 6.0, 6.0, 6.0));
        // 布局间距 = margins 左+右/上+下 + PM_Layout*Spacing（DSizeModeHelper 5/2）
        assert_eq!(layout_spacing_for(SizeMode::Normal), 5.0);
        assert_eq!(layout_spacing_for(SizeMode::Compact), 2.0);
        let m = group_margins_default(SizeMode::Normal);
        assert_eq!(group_item_spacing(m, false, SizeMode::Normal), 8.0 + 8.0 + 5.0);
        assert_eq!(group_item_spacing(m, true, SizeMode::Normal), 8.0 + 8.0 + 5.0);
        assert_eq!(
            group_item_spacing(group_margins_default(SizeMode::Compact), false, SizeMode::Compact),
            6.0 + 6.0 + 2.0
        );
    }

    #[test]
    fn groupbox_paddings_truth() {
        // topPadding = label.height(22) + control.spacing(6)；背景 y = label.height/2
        assert_eq!(groupbox_top_padding(true), 28.0);
        assert_eq!(groupbox_top_padding(false), 0.0);
        assert_eq!(groupbox_background_y(true), 11.0);
        assert_eq!(groupbox_background_y(false), 0.0);
        assert_eq!(GROUPBOX_LABEL_X, 8.0);
        assert_eq!(GROUPBOX_RADIUS, 8.0);
    }

    #[test]
    fn flatten_tree_respects_expanded() {
        let nodes = tree();
        // 全序编号（与展开状态无关）：0 好友 / 1 张三 / 2 工作 / 3 Barbara / 4 群
        // 全收起：仅 2 个顶层
        let none = std::collections::HashSet::new();
        let rows = flatten_tree(&nodes, &none);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], FlatRow { id: 0, depth: 0, is_branch: true, label: "好友".into() });
        assert_eq!(rows[1], FlatRow { id: 4, depth: 0, is_branch: false, label: "群".into() });

        // 展开顶层好友：张三 + 工作（Barbara 仍收起）
        let mut ex = std::collections::HashSet::new();
        ex.insert(0usize);
        let rows = flatten_tree(&nodes, &ex);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[1], FlatRow { id: 1, depth: 1, is_branch: false, label: "张三".into() });
        assert_eq!(rows[2], FlatRow { id: 2, depth: 1, is_branch: true, label: "工作".into() });

        // 级联展开工作（id=2）：Barbara 深度 2
        ex.insert(2usize);
        let rows = flatten_tree(&nodes, &ex);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[3], FlatRow { id: 3, depth: 2, is_branch: false, label: "Barbara".into() });
    }

    #[test]
    fn flatten_tree_ids_stable_across_expansion() {
        // id 全序分配，不随展开状态漂移（QPersistentModelIndex 语义回归）
        let nodes = tree();
        let none = flatten_tree(&nodes, &std::collections::HashSet::new());
        let mut ex = std::collections::HashSet::new();
        ex.insert(0usize);
        let open = flatten_tree(&nodes, &ex);
        // "群" 在两种状态下都是 id=4
        assert_eq!(none[1].id, open[3].id);
        assert_eq!(none[1].label, open[3].label);
    }

    #[test]
    fn sort_indicator_default_is_none() {
        assert_eq!(SortIndicator::default(), SortIndicator::None);
    }

    #[test]
    fn group_background_is_palette_base() {
        // useWidgetBackground=true（默认）：ItemBackground 刷 = palette Base
        let light = standard_palette(theme::ColorType::Light).base();
        let dark = standard_palette(theme::ColorType::Dark).base();
        assert_eq!(light.to_hex(), "#FFFFFF");
        assert_eq!(dark.to_hex(), "#282828");
    }
}
