//! DTabBar 基础（T18）——QTabBar/DTabBar 的 GPUI 移植（closable/movable/
//! 拖入反馈；跨窗拖拽 P2）。
//!
//! 真值来源：`dtkwidget/src/widgets/dtabbar.cpp` + `dde-qt6integration`
//! chameleon 样式（`styleplugins/chameleon/chameleonstyle.cpp`
//! `CE_TabBarTab`/`PE_IndicatorTabClose`/`sizeFromContents(CT_TabBarTab)`）
//! + 本机 DTK 6.7 oracle 实测（DTabBar 40 高、浅/深两套 grab）。
//!
//! 像素规格（oracle 实测 + 样式源码，T46 复核）：
//! - 标签条高 40；tab 命中矩形高 36（上下各 2）；绘制矩形 = 命中矩形左右各内缩
//!   6、上下各内缩 1 → 34 高；圆角 PM_FrameRadius（普通 8 / 紧凑 6）。
//! - 宽度 = 文本宽 + 50（无关闭钮）/ + 60（closable，多出 TabBar_TabMargin 10）；
//!   图标再 +14(PM_SmallIconSize) + 10(Icon_Margins)。实测（16px 字体）：
//!   "标签一" 48→108、"Tab 2" 40→100、"一个比较长的标签名称" 160→220、
//!   带图标 "带图标" 48→132（+24）。
//! - **字号 = 16px（12pt）**：DTabBar 不绑 DFontSizeManager，用应用默认字体
//!   （oracle QFontInfo 实测 Source Han Sans SC 12pt/pixelSize 16/行高 24）。
//!   T18 曾按 T6=14px 实现，导致所有标签窄 6px。
//! - 文本布局（QTabBar + chameleon drawTabBarLabel + DTabBar::paintEvent）：
//!   绘制矩形内的标签区 = 命中矩形左右各内缩 5（chameleon CE_TabBarTab 的
//!   TabBar_TabMargin/2），再左右各内缩 8（PM_TabBarTabHSpace/2 = 2×radius/2）；
//!   paint-local 文本区 = [8 + 图标增量, 宽−7)（drawItemText 的 rect 右移 1、
//!   左移 1 后等价中心 +0.5px）。**DTabBar::paintEvent 强制 rightButtonSize 为空**
//!   → 关闭钮不占文本区（文本始终在整条居中）。有图标时图标盒 14 在 paint-local
//!   (7,9)（14 = PM_SmallIconSize；y = label 矩形整型中心 −7 = 9，比绘制矩形
//!   居中高 1px），文本区左移到 26。
//! - 选中底 Highlight、文字 HighlightedText；未选中底 ItemBackground
//!   （黑 3% / 白 5%），hover 底 ObviousBackground（黑/白 10%）；文字
//!   WindowText（α .7）。
//! - 关闭钮：**仅当前（选中）标签显示**（DTabBar::updateCloseButtonVisible 只
//!   setVisible(i == current)；chameleon 的 visible_close_button 也只认 selected，
//!   hover 不算）。22×22 槽位（PM_TabCloseIndicatorWidth），位于命中矩形右缘
//!   内缩 8（= 绘制矩形右缘内缩 3），居中绘制 17px 圆：浅色白圆 #FFF + 5% 黑
//!   描边 + 5px X #536076；深色圆 #6D6D6D + X #C0C6D4。
//! - 添加钮：DIconButton(SP_IncreaseElement) 36×36（PM_ButtonMinimizedSize）位于
//!   标签末尾 +10（refreshSpacers addBtnL）、条内 y=2；chameleon
//!   PE_PanelButtonCommand = 36×36 圆角 8 的 Light→Dark 竖向渐变
//!   （浅 #E6E6E6→#E3E3E3 / 深 #484848→#414141）+ 1px FrameBorder；加号
//!   button_add DCI 12×12（约 1.4px 笔、浅 α.34 / 深 α.60）。hover/press 不改底色。
//! - 拖入反馈：全条遮罩 maskColor = rgba(0,0,255,125)（DTabBar topFullWidget）；
//!   新插入标签闪烁 flashColor 同色：**填满命中矩形**（tab.rect，36 高、无圆角
//!   ——不是绘制矩形），500ms × 3 次、透明度 1↔0 交替（startTabFlash）。
//! - 移动：拖动超过 startDragDistance(10) 进入拖拽；插入位 = 指针位于 tab 中心
//!   左侧 → 该下标，否则 +1（tabInsertIndexFromMouse）；释放即重排。本实现为
//!   基础版：拖拽期按预览顺序即时让位，不做 Qt 的 floating movingTab 动画。
//!
//! 拖出标签：拖动中指针离开标签条（上下越界或左右超出条宽，见
//! [`drag_out_of_bar`]）后释放 → 回调 [`TabBar::on_drag_out`]，由调用方新建窗口
//! 并接管该标签的页面（原版 `TabBar::handleTabReleased` /
//! `createWindowFromTermPage`）。在条内释放仍按预览顺序重排。
//!
//! 未实现（P2/后续）：跨窗口拖入（需要全局拖拽会话与 MIME，原版
//! `insertFromMimeData*`）、滚动箭头（溢出时 QTabBar 自带滚动条替换为
//! DIconButton 左右钮）、竖直 shape、圆形/三角 tab、双击事件。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    div, font, hsla, linear_color_stop, linear_gradient, px, rgba, Animation, AnimationExt as _,
    App, ClickEvent, ElementId, Entity, Hsla, IntoElement, MouseButton, MouseDownEvent, Pixels,
    Point, RenderOnce, SharedString, TextRun, Window,
};

use icons::DtkIcon;
use theme::font::DtkThemeFontExt;
use theme::palette::{ColorGroup, Role};
use theme::{ActiveDtkTheme, SizeMode};

use crate::a11y::{self, A11yExt as _};
use crate::buttons::{child_id, frame_radius_for};
use crate::motion::{IndicatorRect, SelectionIndicator};

// ---------------------------------------------------------------------------
// 规格常量（dtabbar.cpp + chameleonstyle.cpp + oracle 实测）
// ---------------------------------------------------------------------------

/// DTabBar 高度（QTabBar 高 36 + 上下 2）。
pub const TAB_BAR_HEIGHT: f64 = 40.0;
/// 标签命中矩形高（bar 40 - 上下 2）。
pub const TAB_HIT_HEIGHT: f64 = 36.0;
/// 标签最小宽度（原版 `TabBar::setTabItemMinWidth(110)`）。
pub const TAB_ITEM_MIN_WIDTH: f64 = 110.0;
/// 标签最大宽度（原版 `TabBar::setTabItemMaxWidth(450)`）。
pub const TAB_ITEM_MAX_WIDTH: f64 = 450.0;
/// 标签命中矩形顶（bar 内 y）。
pub const TAB_HIT_TOP: f64 = 2.0;
/// 绘制矩形相对命中矩形的左右内缩（TabBar_TabMargin/2 + PM_FrameMargins = 5+1）。
pub const TAB_PAINT_INSET_X: f64 = 6.0;
/// 绘制矩形相对命中矩形的上下内缩（PM_FrameMargins = 1）。
pub const TAB_PAINT_INSET_Y: f64 = 1.0;
/// 无关闭钮标签的宽度基数（CT_PushButton 文本边距 + 2×FrameRadius 等实测锚点）。
pub const TAB_WIDTH_BASE: f64 = 50.0;
/// closable 额外宽度（TabBar_TabMargin = 10）。
pub const TAB_CLOSE_EXTRA: f64 = 10.0;
/// 关闭钮槽位（PM_TabCloseIndicatorWidth = TabBar_TabButtonSize = 22）。
pub const TAB_CLOSE_SIZE: f64 = 22.0;
/// 关闭钮圆直径（window-close_round 图标内圆按 22 槽缩放 ≈ 17）。
pub const TAB_CLOSE_CIRCLE: f64 = 17.0;
/// 关闭钮 X 笔画长度（图标 5×5 装进 17px 圆）。
pub const TAB_CLOSE_X_SIZE: f64 = 4.0;
/// 关闭钮 X 笔画宽度。
pub const TAB_CLOSE_X_STROKE: f64 = 0.9;
/// 关闭钮槽位距绘制矩形右缘。
pub const TAB_CLOSE_RIGHT_MARGIN: f64 = 3.0;
/// 标签图标尺寸（QTabBar 默认 iconSize = PM_SmallIconSize 14）。
pub const TAB_ICON_SIZE: f64 = 14.0;
/// 图标与文本间距（Icon_Margins = 10 用于宽度；标签内排版是 QTabBar 的固定 4）。
pub const TAB_ICON_GAP: f64 = 10.0;
/// 标签内图标与文本的实际间距（QCommonStylePrivate::tabLayout 的 +4）。
pub const TAB_ICON_LABEL_GAP: f64 = 4.0;
/// 图标盒在绘制矩形内的左边距（paint-local）。
pub const TAB_ICON_LEFT: f64 = 7.0;
/// 图标盒顶（paint-local，比垂直居中高 1px —— label 矩形整型中心 35 − 7）。
pub const TAB_ICON_TOP: f64 = 9.0;
/// 文本区左边距（paint-local，含 drawItemText 的 +1px 位移）。
pub const TAB_TEXT_LEFT: f64 = 8.0;
/// 文本区右边距（paint-local，不含 +1px → 与左边不对称，中心较几何中心 +0.5px）。
pub const TAB_TEXT_RIGHT: f64 = 7.0;
/// 添加钮边长（PM_ButtonMinimizedSize = 36）。
pub const TAB_ADD_BUTTON_SIZE: f64 = 36.0;
/// 添加钮前间距（refreshSpacers：addBtnL = 10）。
pub const TAB_ADD_GAP: f64 = 10.0;
/// 添加钮在条内的顶（36 高居中于 40 条）。
pub const TAB_ADD_TOP: f64 = 2.0;
/// 加号边长（DIconButton iconSize 12）。
pub const TAB_ADD_PLUS_SIZE: f64 = 12.0;
/// 加号笔画宽度（DCI button_add ≈1.4px）。
pub const TAB_ADD_PLUS_STROKE: f64 = 1.3;
/// 标签文字字号（应用默认字体 12pt = 16px，oracle QFontInfo 实测）。
pub const TAB_FONT_SIZE: f64 = 16.0;
/// 开始拖拽的位移阈值（QApplication::startDragDistance 典型值 10）。
pub const TAB_DRAG_DISTANCE: f64 = 10.0;
/// 拖出判定：指针离开标签条边缘超过该距离即视为“拖出成新窗口”。
/// 原版在条外释放（`tabDroped` 的 target 为空）就新建窗口；这里留出
/// 10px 余量，避免条内重排时轻微越界被误判为拖出。
pub const TAB_DRAG_OUT_MARGIN: f64 = 10.0;
/// 闪烁单次时长（startTabFlash 500ms × loopCount 3）。
pub const TAB_FLASH_LOOP_MS: u64 = 500;
/// 闪烁总时长。
pub const TAB_FLASH_MS: u64 = TAB_FLASH_LOOP_MS * 3;
/// 旧硬编码字体族（T7 起 deprecated）：库默认改走 `DtkTheme` 的
/// `FontConfig`（系统字体）；常量仅为旧 API 兼容保留，下一里程碑删除。
#[deprecated(note = "改用 DtkTheme FontConfig（cx.dtk_font().effective_family()）；下一里程碑删除")]
pub const TAB_FONT_FAMILY: &str = "Noto Sans CJK SC";

/// 标签溢出滚动按钮宽度（QTabBar 滚动箭头；覆盖在标签条两端）。
pub const TAB_SCROLL_BUTTON_WIDTH: f64 = 16.0;

/// 拖入遮罩/闪烁色（dtabbar.cpp maskColor = flashColor = QColor(0,0,255,125)）。
pub fn tab_mask_color() -> Hsla {
    rgba(0x0000FF7D).into()
}

// ---------------------------------------------------------------------------
// 真值纯函数（单测锚点）
// ---------------------------------------------------------------------------

/// 标签宽度：文本宽 + 基数 + closable 增量 + 图标增量。
pub fn tab_width(text_width: f64, closable: bool, icon: bool) -> f64 {
    tab_width_for(SizeMode::Normal, text_width, closable, icon)
}

/// 尺寸模式版本的标签宽度（基数 = `PM_TabBarTabHSpace + 34`：46 / 50）。
pub fn tab_width_for(mode: SizeMode, text_width: f64, closable: bool, icon: bool) -> f64 {
    let mut w = text_width.max(0.0) + crate::sizemode::tab_width_base(mode);
    if closable {
        w += TAB_CLOSE_EXTRA;
    }
    if icon {
        w += TAB_ICON_SIZE + TAB_ICON_GAP;
    }
    w.ceil()
}

/// 标签命中矩形（x, w）序列：相邻无间隙（QTabBar tabRect 首尾相接）。
pub fn layout_tab_rects(widths: &[f64]) -> Vec<(f64, f64)> {
    let mut x = 0.0;
    widths
        .iter()
        .map(|&w| {
            let rect = (x, w);
            x += w;
            rect
        })
        .collect()
}

/// 命中测试：x 落在哪个标签的命中矩形内。
pub fn tab_index_at(x: f64, rects: &[(f64, f64)]) -> Option<usize> {
    rects
        .iter()
        .position(|&(rx, rw)| x >= rx && x < rx + rw)
}

/// 标签绘制矩形（相对 bar）：left/top/w/h。
pub fn tab_paint_rect(rect: (f64, f64)) -> (f64, f64, f64, f64) {
    tab_paint_rect_for(SizeMode::Normal, rect)
}

/// 尺寸模式版本的标签绘制矩形（命中高 36 / 28）。
pub fn tab_paint_rect_for(mode: SizeMode, rect: (f64, f64)) -> (f64, f64, f64, f64) {
    (
        rect.0 + TAB_PAINT_INSET_X,
        TAB_HIT_TOP + TAB_PAINT_INSET_Y,
        (rect.1 - 2.0 * TAB_PAINT_INSET_X).max(0.0),
        crate::sizemode::tab_hit_height(mode) - 2.0 * TAB_PAINT_INSET_Y,
    )
}

/// 关闭钮槽位（相对 bar）：left/top/w/h（垂直居中于绘制矩形，右缘内缩 3）。
pub fn tab_close_rect(paint: (f64, f64, f64, f64)) -> (f64, f64, f64, f64) {
    let left = paint.0 + paint.2 - TAB_CLOSE_RIGHT_MARGIN - TAB_CLOSE_SIZE;
    let top = paint.1 + (paint.3 - TAB_CLOSE_SIZE) / 2.0;
    (left, top, TAB_CLOSE_SIZE, TAB_CLOSE_SIZE)
}

/// 关闭钮是否显示：DTabBar::updateCloseButtonVisible 只对**当前标签**显示
/// （chameleon 的 visible_close_button 也只认 selected；hover 不算）。
pub fn tab_close_visible(closable: bool, selected: bool, _hovered: bool) -> bool {
    closable && selected
}

/// 拖拽插入位（tabInsertIndexFromMouse）：位于 tab 中心左侧 → 该下标，否则 +1。
/// 超出范围：指针在最右 → count-1；最左/无效 → 0。
pub fn tab_insert_index(x: f64, rects: &[(f64, f64)]) -> usize {
    if rects.is_empty() {
        return 0;
    }
    if let Some(i) = tab_index_at(x, rects) {
        let center = rects[i].0 + rects[i].1 / 2.0;
        if x <= center {
            return i;
        }
        return i + 1;
    }
    if x >= rects.last().map(|r| r.0 + r.1).unwrap_or(0.0) {
        rects.len() - 1
    } else {
        0
    }
}

/// 拖出判定：指针（条内局部坐标）离开标签条超过
/// [`TAB_DRAG_OUT_MARGIN`]。左右以整条宽度、上下以标签条高度为界。
pub fn drag_out_of_bar(x: f64, y: f64, bar_width: f64, mode: SizeMode) -> bool {
    let height = crate::sizemode::tab_bar_height(mode);
    x < -TAB_DRAG_OUT_MARGIN
        || x > bar_width + TAB_DRAG_OUT_MARGIN
        || y < -TAB_DRAG_OUT_MARGIN
        || y > height + TAB_DRAG_OUT_MARGIN
}

/// 一次拖动释放的结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragEnd {
    /// 没有拖动（普通点击）。
    None,
    /// 条内重排：`from` 落到 `to`。
    Reorder(usize, usize),
    /// 拖出标签条：调用方应新建窗口接管该标签。
    Detach(usize),
}

/// `from` 移到插入位 `insert` 后的目标下标（先移除再插入）。
pub fn moved_tab_index(from: usize, insert: usize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let insert = insert.min(count);
    if insert > from {
        insert - 1
    } else {
        insert
    }
    .min(count - 1)
}

/// 预览顺序：拖动 `from` 到插入位 `insert` 时的显示顺序。
pub fn drag_preview_order(count: usize, from: usize, insert: usize) -> Vec<usize> {
    if count == 0 || from >= count {
        return (0..count).collect();
    }
    let target = moved_tab_index(from, insert, count);
    let mut order: Vec<usize> = (0..count).filter(|&i| i != from).collect();
    order.insert(target.min(order.len()), from);
    order
}

/// 重排后某原下标的落位（用于选中项跟随）。
pub fn remap_index(index: usize, from: usize, target: usize) -> usize {
    if index == from {
        return target;
    }
    if from < target && index > from && index <= target {
        return index - 1;
    }
    if target < from && index >= target && index < from {
        return index + 1;
    }
    index
}

/// 删除某标签后新的选中下标（selectionBehaviorOnRemove 默认 SelectRightTab）。
pub fn selected_after_remove(selected: usize, removed: usize, count_after: usize) -> usize {
    if count_after == 0 {
        return 0;
    }
    if removed < selected {
        (selected - 1).min(count_after - 1)
    } else if removed == selected {
        selected.min(count_after - 1)
    } else {
        selected.min(count_after - 1)
    }
}

/// 闪烁透明度（startTabFlash：loopCount 3 × 500ms，逐圈 1→0 / 0→1 / 1→0）。
/// t ∈ [0,1] 为 1500ms 归一化时间。
pub fn flash_opacity(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let scaled = t * 3.0;
    let loop_index = (scaled.floor() as usize).min(2);
    let phase = scaled - loop_index as f32;
    if loop_index % 2 == 0 {
        1.0 - phase
    } else {
        phase
    }
}

/// 文字宽度测量（与渲染同字体）；空串返回 0。
pub fn measure_text_width(window: &mut Window, text: &str, family: &str, size: f64) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    let run = TextRun {
        len: text.len(),
        font: font(family),
        color: hsla(0.0, 0.0, 0.0, 1.0),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size as f32),
        &[run],
        None,
    );
    f64::from(line.width())
}

// ---------------------------------------------------------------------------
// 状态与数据
// ---------------------------------------------------------------------------

/// 标签数据（QTabBar::addTab(icon, text) 等价）。
#[derive(Clone)]
pub struct TabItem {
    pub label: SharedString,
    /// 可选前置图标（14px，选中时跟随 HighlightedText 着色）。
    pub icon: Option<DtkIcon>,
    /// 该标签是否显示关闭钮（默认 true；插件接管的标签为 false）。
    pub closable: bool,
}

impl TabItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            closable: true,
        }
    }

    pub fn icon(mut self, icon: DtkIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

/// 一次按下/拖动过程。
#[derive(Clone, Copy, Debug)]
struct PressState {
    index: usize,
    start_x: f64,
    dragging: bool,
    /// 拖动中指针已离开标签条（释放时新建窗口而不是重排）。
    drag_out: bool,
    insert: usize,
}

/// 闪烁记录（代次用于重放动画）。
#[derive(Clone, Copy, Debug)]
struct FlashState {
    index: usize,
    generation: u64,
}

/// DTabBar 状态（调用方持有；标签列表也在此，可编程增删/选中/闪烁）。
#[derive(Clone)]
pub struct TabBarState {
    pub tabs: Vec<TabItem>,
    /// 当前选中（空列表时为 0）。
    pub selected: usize,
    /// hover 的标签下标。
    pub hovered: Option<usize>,
    /// 拖入遮罩（dragingFromOther）。
    pub mask: bool,
    press: Option<PressState>,
    flash: Option<FlashState>,
    generation: u64,
    /// 组件在窗口中的位置（canvas prepaint 写入；鼠标事件坐标换算用）。
    bounds: (f32, f32, f32, f32),
    /// 标签宽度上下限（原版 `minimumTabSizeHint` / `maximumTabSizeHint`；
    /// 由 `TabBar::min_tab_width` / `max_tab_width` 每帧写入）。
    min_tab_width: f64,
    max_tab_width: f64,
    /// 标签溢出时的横向滚动偏移（QTabBar `usesScrollButtons`；0=最左）。
    scroll_offset: f64,
    /// 溢出时两端滚动按钮占用的内缩（16px；无溢出为 0）。
    scroll_inset: f64,
}

impl Default for TabBarState {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl TabBarState {
    pub fn new(tabs: Vec<TabItem>) -> Self {
        let selected = if tabs.is_empty() { 0 } else { 0 };
        Self {
            tabs,
            selected,
            hovered: None,
            mask: false,
            press: None,
            flash: None,
            generation: 0,
            bounds: (0.0, 0.0, 0.0, 0.0),
            min_tab_width: 0.0,
            max_tab_width: f64::INFINITY,
            scroll_offset: 0.0,
            scroll_inset: 0.0,
        }
    }

    /// gallery 示例：四个标签（含一个图标标签）。
    pub fn demo() -> Self {
        Self::new(vec![
            TabItem::new("标签一"),
            TabItem::new("Tab 2"),
            TabItem::new("一个比较长的标签名称"),
            TabItem::new("带图标").icon(DtkIcon::from_theme("folder").size(px(14.))),
        ])
    }

    pub fn current(&self) -> Option<usize> {
        if self.tabs.is_empty() {
            None
        } else {
            Some(self.selected.min(self.tabs.len() - 1))
        }
    }

    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.tabs.len() || self.selected == index {
            return false;
        }
        self.selected = index;
        true
    }

    pub fn add_tab(&mut self, item: TabItem) {
        self.tabs.push(item);
    }

    pub fn insert_tab(&mut self, index: usize, item: TabItem) {
        let index = index.min(self.tabs.len());
        self.tabs.insert(index, item);
        if index <= self.selected {
            self.selected = (self.selected + 1).min(self.tabs.len() - 1);
        }
    }

    pub fn remove_tab(&mut self, index: usize) -> Option<TabItem> {
        if index >= self.tabs.len() {
            return None;
        }
        let removed = self.tabs.remove(index);
        self.selected = selected_after_remove(self.selected, index, self.tabs.len());
        self.hovered = None;
        Some(removed)
    }

    /// 重排（`from` 的标签落到 `target`）；选中项跟随原标签。
    pub fn move_tab(&mut self, from: usize, target: usize) {
        if from >= self.tabs.len() || target >= self.tabs.len() || from == target {
            return;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(target, tab);
        self.selected = remap_index(self.selected, from, target);
    }

    /// 开始闪烁某标签（拖入新标签后调用；startTabFlash 500ms × 3）。
    pub fn flash_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.generation = self.generation.wrapping_add(1);
        self.flash = Some(FlashState {
            index,
            generation: self.generation,
        });
    }

    /// 拖入遮罩开关（setDragingFromOther）。
    pub fn set_drag_from_other(&mut self, on: bool) {
        self.mask = on;
    }

    /// 溢出时两端滚动按钮占用的内缩（QTabBar 的滚动按钮占据标签视口）。
    fn viewport_inset(content_width: f64, bar_width: f64) -> f64 {
        if content_width > bar_width + 0.5 && bar_width > 2.0 * TAB_SCROLL_BUTTON_WIDTH {
            TAB_SCROLL_BUTTON_WIDTH
        } else {
            0.0
        }
    }

    /// 最大滚动偏移（按去掉两端滚动按钮后的视口计算）。
    fn max_scroll_offset(content_width: f64, bar_width: f64) -> f64 {
        let inset = Self::viewport_inset(content_width, bar_width);
        (content_width - (bar_width - 2.0 * inset)).max(0.0)
    }

    /// 窗口/标签条局部 x → 内容坐标（去掉滚动按钮内缩、加上滚动偏移）。
    fn content_x(&self, x: f64) -> f64 {
        x + self.scroll_offset - self.scroll_inset
    }

    /// 滚动一页（QTabBar 滚动按钮语义）；返回是否变化。
    fn scroll_by(&mut self, delta: f64, content_width: f64, bar_width: f64) -> bool {
        let max = Self::max_scroll_offset(content_width, bar_width);
        let next = (self.scroll_offset + delta).clamp(0.0, max);
        if (next - self.scroll_offset).abs() < 0.5 {
            return false;
        }
        self.scroll_offset = next;
        true
    }

    /// 外部拖入（跨窗口）时的插入下标：按窗口坐标 x 换算到标签条局部，
    /// 与条内拖动使用同一 QTabBar `tabInsertIndexFromMouse` 规则。
    pub fn external_insert_index(
        &self,
        window_x: f32,
        cx: &App,
        window: &mut Window,
        closable: bool,
        mode: SizeMode,
    ) -> usize {
        let x = self.content_x(self.local_x(window_x));
        let rects = layout_tab_rects(&self.measure_widths(cx, window, closable, mode));
        tab_insert_index(x, &rects)
    }

    /// 从外部拖入：在 `index` 插入并闪烁。
    pub fn insert_tab_from_drag(&mut self, index: usize, item: TabItem) {
        self.insert_tab(index, item);
        self.flash_tab(index.min(self.tabs.len().saturating_sub(1)));
    }

    /// 由窗口根节点转发的拖动更新（窗口坐标）。
    ///
    /// 标签条自身的 `on_mouse_move` 只在指针悬停于条内时触发；拖出标签时
    /// 指针已离开条，必须由祖先节点继续喂 move 事件，才能记录“已拖出”
    /// 并在释放时走 `on_drag_out`。普通（条内）移动重复调用是本等价的。
    #[allow(clippy::too_many_arguments)]
    pub fn window_drag_update(
        &mut self,
        window_x: f32,
        window_y: f32,
        cx: &App,
        window: &mut Window,
        closable: bool,
        movable: bool,
        mode: SizeMode,
    ) -> bool {
        let x = self.local_x(window_x);
        let y = self.local_y(window_y);
        let bar_width = f64::from(self.bounds.2);
        self.drag_to(x, y, bar_width, cx, window, closable, movable, mode)
    }

    /// 当前是否处于拖动状态（调用方可据此转发窗口级 move 事件）。
    pub fn is_dragging(&self) -> bool {
        self.press.map(|press| press.dragging).unwrap_or(false)
    }

    fn set_bounds(&mut self, bounds: (f32, f32, f32, f32)) {
        self.bounds = bounds;
    }

    fn local_x(&self, window_x: f32) -> f64 {
        f64::from(window_x - self.bounds.0)
    }

    fn local_y(&self, window_y: f32) -> f64 {
        f64::from(window_y - self.bounds.1)
    }

    /// 按下标签：点到关闭钮则忽略（交给子元素），否则记录按下并立即选中。
    /// 返回是否真正进入按下态。
    fn press_start(
        &mut self,
        index: usize,
        x: f64,
        cx: &App,
        window: &mut Window,
        closable: bool,
        mode: SizeMode,
    ) -> bool {
        let widths = self.measure_widths(cx, window, closable, mode);
        let rects = layout_tab_rects(&widths);
        let x = self.content_x(x);
        if let Some(rect) = rects.get(index).copied() {
            let paint = tab_paint_rect_for(mode, rect);
            let close = tab_close_rect(paint);
            // per-tab closable：插件标签没有关闭钮，点到原关闭钮区域也不吞按下。
            let tab_closable = closable && self.tabs.get(index).is_some_and(|t| t.closable);
            if tab_close_visible(tab_closable, index == self.selected, self.hovered == Some(index))
                && x >= close.0
                && x < close.0 + close.2
            {
                return false;
            }
        }
        self.press = Some(PressState {
            index,
            start_x: x,
            dragging: false,
            drag_out: false,
            insert: index,
        });
        self.selected = index;
        self.hovered = Some(index);
        true
    }

    /// 拖动更新；返回拖拽预览是否变化（无按下/未超阈值时不动）。
    fn drag_to(
        &mut self,
        x: f64,
        y: f64,
        bar_width: f64,
        cx: &App,
        window: &mut Window,
        closable: bool,
        movable: bool,
        mode: SizeMode,
    ) -> bool {
        let Some(mut press) = self.press else {
            return false;
        };
        if !movable {
            return false;
        }
        let before = (press.dragging, press.drag_out, press.insert);
        if !press.dragging && (x - press.start_x).abs() >= TAB_DRAG_DISTANCE {
            press.dragging = true;
        }
        if press.dragging {
            press.drag_out = drag_out_of_bar(x, y, bar_width, mode);
            let rects = layout_tab_rects(&self.measure_widths(cx, window, closable, mode));
            press.insert = tab_insert_index(self.content_x(x), &rects);
        }
        self.press = Some(press);
        (press.dragging, press.drag_out, press.insert) != before
    }

    /// 结束拖动；返回重排或拖出结果。
    fn drag_end(&mut self) -> DragEnd {
        let Some(press) = self.press.take() else {
            return DragEnd::None;
        };
        if !press.dragging {
            return DragEnd::None;
        }
        if press.drag_out {
            return DragEnd::Detach(press.index);
        }
        let to = moved_tab_index(press.index, press.insert, self.tabs.len());
        if press.index == to {
            return DragEnd::None;
        }
        self.move_tab(press.index, to);
        DragEnd::Reorder(press.index, to)
    }

    fn measure_widths(&self, cx: &App, window: &mut Window, closable: bool, mode: SizeMode) -> Vec<f64> {
        self.measure_layout(cx, window, closable, mode).1
    }

    /// (文本 advance 宽, 标签宽) 列表——选中标签的近关闭钮文字渐变要用文本宽。
    fn measure_layout(
        &self,
        cx: &App,
        window: &mut Window,
        closable: bool,
        mode: SizeMode,
    ) -> (Vec<f64>, Vec<f64>) {
        // T7：字体族来自主题 FontConfig（系统字体时度量/渲染同源为
        // ".SystemUIFont"），不再硬编码 Noto。
        let family = cx.dtk_font().effective_family();
        let texts: Vec<f64> = self
            .tabs
            .iter()
            .map(|t| measure_text_width(window, &t.label, &family, TAB_FONT_SIZE))
            .collect();
        let min = self.min_tab_width.max(0.0);
        let max = self.max_tab_width.max(min);
        let widths = self
            .tabs
            .iter()
            .zip(texts.iter())
            .map(|(t, &text)| {
                tab_width_for(mode, text, closable && t.closable, t.icon.is_some())
                    .clamp(min, max)
            })
            .collect();
        (texts, widths)
    }
}

// ---------------------------------------------------------------------------
// TabBar 组件
// ---------------------------------------------------------------------------

/// `DTabBar`：标签条（基础版）。标签数据与选中/hover/闪烁状态都在
/// [`TabBarState`]（调用方以 `cx.new` 持有）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct TabBar {
    id: ElementId,
    state: Entity<TabBarState>,
    closable: bool,
    movable: bool,
    add_button: bool,
    min_tab_width: f64,
    max_tab_width: f64,
    on_change: Option<Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>>,
    on_close: Option<Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>>,
    on_add: Option<Rc<dyn Fn(&mut Window, &mut App) + 'static>>,
    on_reorder: Option<Rc<dyn Fn(&usize, &usize, &mut Window, &mut App) + 'static>>,
    on_context_menu: Option<Rc<dyn Fn(&usize, &Point<Pixels>, &mut Window, &mut App) + 'static>>,
    on_drag_out: Option<Rc<dyn Fn(&usize, &Point<Pixels>, &mut Window, &mut App) + 'static>>,
}

impl TabBar {
    pub fn new(id: impl Into<ElementId>, state: &Entity<TabBarState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            closable: false,
            movable: false,
            add_button: true,
            min_tab_width: 0.0,
            max_tab_width: f64::INFINITY,
            on_change: None,
            on_close: None,
            on_add: None,
            on_reorder: None,
            on_context_menu: None,
            on_drag_out: None,
        }
    }

    /// tabsClosable：显示关闭钮（选中/hover 的标签）并增加标签宽 10。
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// movable：按住拖动超过 10px 后重排。
    pub fn movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }

    /// visibleAddButton（默认 true）。
    pub fn add_button(mut self, visible: bool) -> Self {
        self.add_button = visible;
        self
    }

    /// 标签最小宽度（原版 `minimumTabSizeHint` 的 `tabItemMinWidth`）。
    pub fn min_tab_width(mut self, width: f64) -> Self {
        self.min_tab_width = width.max(0.0);
        self
    }

    /// 标签最大宽度（原版 `maximumTabSizeHint` 的 `tabItemMaxWidth`）。
    pub fn max_tab_width(mut self, width: f64) -> Self {
        self.max_tab_width = width.max(0.0);
        self
    }

    /// 选中变化（点击标签）。
    pub fn on_change(mut self, cb: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    /// 关闭钮点击（未提供时默认从状态中删除该标签）。
    pub fn on_close(mut self, cb: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(cb));
        self
    }

    /// 添加钮点击（未提供时默认追加“新标签 N”）。
    pub fn on_add(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(cb));
        self
    }

    /// 拖动重排完成（from, to）。
    pub fn on_reorder(
        mut self,
        cb: impl Fn(&usize, &usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(cb));
        self
    }

    /// 右键点击标签（index + 窗口坐标）。由调用方弹自己的菜单；
    /// 原版 `TabBar::handleRightButtonClick` 的菜单项是关闭/关闭其他/重命名。
    pub fn on_context_menu(
        mut self,
        cb: impl Fn(&usize, &Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context_menu = Some(Rc::new(cb));
        self
    }

    /// 拖动标签并在条外释放（index + 窗口坐标）。调用方新建窗口接管标签
    /// （原版 `handleTabReleased → createWindowFromTermPage`）。
    pub fn on_drag_out(
        mut self,
        cb: impl Fn(&usize, &Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_drag_out = Some(Rc::new(cb));
        self
    }
}

impl RenderOnce for TabBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
        let mode = cx.dtk_theme().size_mode();
        let id = self.id.clone();
        let state = self.state.clone();
        let closable = self.closable;
        let movable = self.movable;
        let bar_a11y_id = a11y::id("tab_bar", &id.to_string());

        let (current_min, current_max) = {
            let snapshot = state.read(cx);
            (snapshot.min_tab_width, snapshot.max_tab_width)
        };
        if current_min != self.min_tab_width || current_max != self.max_tab_width {
            state.update(cx, |s, _| {
                s.min_tab_width = self.min_tab_width;
                s.max_tab_width = self.max_tab_width;
            });
        }
        let snapshot = state.read(cx);
        let (text_widths, widths) = snapshot.measure_layout(cx, window, closable, mode);
        let rects = layout_tab_rects(&widths);
        let tabs_end = rects.last().map(|r| r.0 + r.1).unwrap_or(0.0);
        let selected = snapshot.current();
        // 滚动视口：选中标签始终完整可见（切换/插入/关闭后自动归位）。
        let bar_width = f64::from(snapshot.bounds.2);
        let add_width = if self.add_button {
            TAB_ADD_GAP + TAB_ADD_BUTTON_SIZE
        } else {
            0.0
        };
        let content_width = tabs_end + add_width;
        let max_scroll = TabBarState::max_scroll_offset(content_width, bar_width);
        let inset = TabBarState::viewport_inset(content_width, bar_width);
        let stored_scroll = snapshot.scroll_offset;
        let stored_inset = snapshot.scroll_inset;
        let mut scroll_offset = stored_scroll.clamp(0.0, max_scroll);
        if max_scroll > 0.5 {
            if let Some(i) = selected {
                if let Some(&(x, w)) = rects.get(i) {
                    let view_left = inset + scroll_offset;
                    let view_right = bar_width - inset + scroll_offset;
                    if x < view_left {
                        scroll_offset = (x - inset).max(0.0);
                    } else if x + w > view_right {
                        scroll_offset = (x + w - bar_width + inset).clamp(0.0, max_scroll);
                    }
                }
            }
        }
        let overflow = max_scroll > 0.5;
        let arrow_zone = inset > 0.0;
        let hovered = snapshot.hovered;
        let mask = snapshot.mask;
        let flash = snapshot.flash;
        let drag = snapshot.press.filter(|p| p.dragging);
        let drag_order = drag.map(|p| {
            drag_preview_order(snapshot.tabs.len(), p.index, p.insert)
        });
        let tab_data: Vec<(SharedString, Option<DtkIcon>, bool)> = snapshot
            .tabs
            .iter()
            .map(|t| (t.label.clone(), t.icon.clone(), t.closable))
            .collect();
        if (scroll_offset - stored_scroll).abs() > 0.5 || (inset - stored_inset).abs() > 0.5 {
            state.update(cx, |s, _| {
                s.scroll_offset = scroll_offset;
                s.scroll_inset = inset;
            });
        }

        let radius = frame_radius_for(mode);
        let text_color = p.window_text().to_hsla();
        let selected_text = p.highlighted_text().to_hsla();
        let selected_bg = p.highlight().to_hsla();
        let normal_bg = p.item_background().to_hsla();
        let hover_bg = p.obvious_background().to_hsla();
        // 添加钮 = DIconButton → chameleon PE_PanelButtonCommand：36×36 圆角 8 的
        // Light→Dark 竖向渐变 + 1px FrameBorder（hover/press 不改色）。
        let add_bg = linear_gradient(
            180.0,
            linear_color_stop(p.q(ColorGroup::Normal, Role::Light).to_hsla(), 0.0),
            linear_color_stop(p.q(ColorGroup::Normal, Role::Dark).to_hsla(), 1.0),
        );
        let add_border = p.frame_border().to_hsla();
        // button_add DCI 的前景色 ≈ 60% 前景（oracle：浅底 #000 α.60 / 深底 #FFF α.60）。
        let plus_color = if dark {
            rgba(0xFFFFFF99)
        } else {
            rgba(0x00000099)
        };
        let close_circle = if dark {
            rgba(0x6E6E6EFF)
        } else {
            rgba(0xFFFFFFFF)
        };
        let close_x = if dark {
            rgba(0xC0C6D4FF)
        } else {
            rgba(0x536076FF)
        };

        // ---- 标签定位：拖拽期按预览顺序在连续槽位中让位
        let positions: Vec<(f64, f64)> = if let Some(order) = drag_order.as_ref() {
            let ordered_widths: Vec<f64> = order.iter().map(|&i| widths[i]).collect();
            let slots = layout_tab_rects(&ordered_widths);
            let mut pos = vec![(0.0, 0.0); widths.len()];
            for (slot, &i) in order.iter().enumerate() {
                pos[i] = slots[slot];
            }
            pos
        } else {
            rects.clone()
        };

        // 绘制位置减去滚动偏移；命中测试在事件路径里用布局坐标 + offset。
        let positions: Vec<(f64, f64)> = positions
            .into_iter()
            .map(|(x, w)| (x - scroll_offset + inset, w))
            .collect();

        // ---- 动效模式：选中底交给独立指示条（可在标签间滑动）；截图 /
        // reduce_motion 下保留每个标签自绘选中底的静态路径，保证像素回归不变。
        let selection_rect = if cx.reduce_motion() {
            None
        } else {
            selected.and_then(|i| {
                positions.get(i).map(|&(x, w)| {
                    let (sx, sy, sw, sh) = tab_paint_rect_for(mode, (x, w));
                    IndicatorRect::new(sx as f32, sy as f32, sw as f32, sh as f32)
                })
            })
        };
        let use_indicator = selection_rect.is_some();

        let mut tabs: Vec<gpui_kit::AnyElement> = Vec::new();
        for i in 0..tab_data.len() {
            let (x, w) = positions[i];
            let (px_, py_, pw_, ph_) = tab_paint_rect_for(mode, (x, w));
            let is_sel = selected == Some(i);
            let is_hover = hovered == Some(i);
            let is_dragged = drag.map(|p| p.index == i).unwrap_or(false);
            let (label, icon, tab_closable) = tab_data[i].clone();
            let tab_a11y_id = a11y::id("tab", &format!("{}-tab-{i}", id));
            let tab_a11y_label = label.clone();
            let state_hover = state.clone();
            let state_close = state.clone();
            let on_close = self.on_close.clone();

            // 关闭钮几何（tab 局部坐标：right 内缩 3、垂直居中）
            let show_close = tab_close_visible(closable && tab_closable, is_sel, is_hover);
            let close_color = if is_sel { close_x } else { close_x };

            let mut el = div()
                .id(child_id(&id, SharedString::from(format!("tab-{i}"))))
                .a11y_role(a11y::Role::Tab)
                .a11y_id(tab_a11y_id)
                .a11y_label(tab_a11y_label)
                .a11y_selected(is_sel)
                .aria_position_in_set(i + 1)
                .aria_size_of_set(tab_data.len())
                .absolute()
                .left(px(px_ as f32))
                .top(px(py_ as f32))
                .w(px(pw_ as f32))
                .h(px(ph_ as f32))
                .flex()
                .items_center()
                .rounded(px(radius as f32))
                .cursor_pointer()
                .overflow_hidden()
                .on_hover(move |hovered_now: &bool, _, cx| {
                    state_hover.update(cx, |s, cx| {
                        let next = if *hovered_now { Some(i) } else { None };
                        let changed = match (s.hovered, next) {
                            (Some(a), Some(b)) => a != b,
                            (None, None) => false,
                            _ => true,
                        };
                        if changed {
                            s.hovered = next;
                            cx.notify();
                        }
                    });
                })
                .when(is_sel && !use_indicator, |d| d.bg(selected_bg))
                .when(!is_sel, |d| d.bg(normal_bg))
                .when(is_hover && !is_sel, |d| d.bg(hover_bg))
                .when(is_dragged, |d| d.opacity(0.65))
                .when(is_dragged, |d| d.border_1().border_color(selected_bg));

            // 图标：box 14 @ paint-local (7,9)，用图标自身配色（Qt 直接 drawPixmap，
            // 不做 SourceIn 着色——DCI folder 是彩色图标）。
            if let Some(icon) = icon {
                el = el.child(
                    div()
                        .absolute()
                        .left(px(TAB_ICON_LEFT as f32))
                        .top(px(TAB_ICON_TOP as f32))
                        .child(icon.size(px(TAB_ICON_SIZE as f32))),
                );
            }

            // 文本：居中于 [8(+图标 14+4), 宽−7)——DTabBar 把 rightButtonSize 清空，
            // 关闭钮不占文本区；左右不对称复刻 drawItemText 的 +1px 位移。
            let text_left = TAB_TEXT_LEFT
                + if tab_data[i].1.is_some() {
                    TAB_ICON_SIZE + TAB_ICON_LABEL_GAP
                } else {
                    0.0
                };
            el = el.child(
                div()
                    .absolute()
                    .left(px(text_left as f32))
                    .right(px(TAB_TEXT_RIGHT as f32))
                    .top(px(0.))
                    .bottom(px(0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .text_size(px(TAB_FONT_SIZE as f32))
                    .text_color(if is_sel { selected_text } else { text_color })
                    .text_ellipsis()
                    .child(label),
            );

            // 选中标签的文字渐变淡出（chameleon drawTabBarLabel selected 分支）：
            // 文本右端靠近关闭钮时，从 stop−offset 处开始渐变到 α100，再从 stop
            // 渐变到透明。背景是纯 Highlight → 用「Highlight 渐变覆层」精确等效
            // （文字 α 衰减 ≡ 底色按同比例叠加）。
            if is_sel && closable && tab_closable {
                let tw = text_widths[i];
                if tw > 0.0 {
                    let text_x = text_left + (pw_ - TAB_TEXT_RIGHT - text_left - tw) / 2.0;
                    let tr_right = pw_ - 8.0;
                    let stop = (tr_right - TAB_CLOSE_SIZE - text_x - 5.0) / tw;
                    let inked_right = text_x + tw - 1.0;
                    if stop > 0.0 && stop < 1.0 && tr_right - TAB_CLOSE_SIZE < inked_right {
                        // gpui 的 linear_gradient 只有两个停靠点 → 拆两段：
                        // [stop−offset, stop] α0→α100、[stop, 文本右缘] α100→α255。
                        let fade_start = text_x + (stop - 5.0 / tw).max(0.0) * tw;
                        let fade_stop = text_x + stop * tw;
                        let fade_end = text_x + tw;
                        let mut bg0 = selected_bg;
                        bg0.a = 0.0;
                        let mut bg1 = selected_bg;
                        bg1.a = 100.0 / 255.0;
                        let h = (ph_ - 10.0) as f32;
                        el = el.child(
                            div()
                                .absolute()
                                .left(px(fade_start as f32))
                                .top(px(5.))
                                .w(px((fade_stop - fade_start).max(0.001) as f32))
                                .h(px(h))
                                .bg(linear_gradient(
                                    90.0,
                                    linear_color_stop(bg0, 0.0),
                                    linear_color_stop(bg1, 1.0),
                                )),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(fade_stop as f32))
                                .top(px(5.))
                                .w(px((fade_end - fade_stop).max(0.001) as f32))
                                .h(px(h))
                                .bg(linear_gradient(
                                    90.0,
                                    linear_color_stop(bg1, 0.0),
                                    linear_color_stop(selected_bg, 1.0),
                                )),
                        );
                    }
                }
            }

            // 关闭钮（仅选中标签显示；点击只关闭，不选中/不拖拽）
            if show_close {
                let circle_inset = (TAB_CLOSE_SIZE - TAB_CLOSE_CIRCLE) / 2.0;
                let close_left =
                    pw_ - TAB_CLOSE_RIGHT_MARGIN - TAB_CLOSE_SIZE + circle_inset;
                let close_top = (ph_ - TAB_CLOSE_SIZE) / 2.0 + circle_inset;
                let glyph = px(TAB_CLOSE_X_SIZE as f32);
                el = el.child(
                    div()
                        .id(child_id(&id, SharedString::from(format!("close-{i}"))))
                        .a11y_role(a11y::Role::Button)
                        .a11y_id(a11y::id("tab", &format!("{}-close-{i}", id)))
                        .a11y_label(a11y::label(a11y::KEY_TAB_CLOSE))
                        .absolute()
                        .left(px(close_left as f32))
                        .top(px(close_top as f32))
                        .w(px(TAB_CLOSE_CIRCLE as f32))
                        .h(px(TAB_CLOSE_CIRCLE as f32))
                        .rounded_full()
                        .bg(close_circle)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .when(!dark, |d| d.border_1().border_color(rgba(0x0000000D)))
                        .when(dark, |d| d.border_1().border_color(rgba(0xFFFFFF08)))
                        .on_click(move |_: &ClickEvent, window, cx| {
                            if let Some(cb) = on_close.as_ref() {
                                cb(&i, window, cx);
                            } else {
                                state_close.update(cx, |s, cx| {
                                    s.remove_tab(i);
                                    cx.notify();
                                });
                            }
                        })
                        .child(
                            div()
                                .w(glyph)
                                .h(glyph)
                                .child(
                                    gpui_kit::canvas(
                                        |_, _, _| (),
                                        move |bounds, _, window, _| {
                                            let (x0, y0) = (bounds.origin.x, bounds.origin.y);
                                            let (x1, y1) =
                                                (bounds.origin.x + glyph, bounds.origin.y + glyph);
                                            let mut path = gpui_kit::PathBuilder::stroke(px(
                                                TAB_CLOSE_X_STROKE as f32,
                                            ));
                                            path.move_to(gpui_kit::point(x0, y0));
                                            path.line_to(gpui_kit::point(x1, y1));
                                            path.move_to(gpui_kit::point(x1, y0));
                                            path.line_to(gpui_kit::point(x0, y1));
                                            if let Ok(path) = path.build() {
                                                window.paint_path(path, close_color);
                                            }
                                        },
                                    )
                                    .w(glyph)
                                    .h(glyph),
                                ),
                        ),
                );
            }

            tabs.push(el.into_any_element());
        }

        // ---- 闪烁覆盖：Qt 是 p.fillRect(tab.rect)（命中矩形 36 高、无圆角、
        // 不被标签圆角裁切）→ 作为独立层叠在标签之上。
        let mut flashes: Vec<gpui_kit::AnyElement> = Vec::new();
        if let Some(f) = flash {
            if let Some(&(fx, fw)) = positions.get(f.index) {
                flashes.push(
                    div()
                        .absolute()
                        .left(px(fx as f32))
                        .top(px(TAB_HIT_TOP as f32))
                        .w(px(fw as f32))
                        .h(px(crate::sizemode::tab_hit_height(mode) as f32))
                        .bg(tab_mask_color())
                        .with_animation(
                            child_id(&id, SharedString::from(format!("flash-{}", f.generation))),
                            Animation::new(Duration::from_millis(TAB_FLASH_MS)),
                            |el, t| el.opacity(flash_opacity(t)),
                        )
                        .into_any_element(),
                );
            }
        }

        // ---- 添加钮：36×36 @ (tabs_end + 10, 2)，圆角 8 的 Light→Dark 渐变 +
        // 1px FrameBorder（chameleon PE_PanelButtonCommand；hover/press 不改底色）。
        let mut add: Option<gpui_kit::AnyElement> = None;
        if self.add_button {
            let add_x = inset + tabs_end + TAB_ADD_GAP - scroll_offset;
            let state_add = state.clone();
            let on_add = self.on_add.clone();
            add = Some(
                div()
                    .id(child_id(&id, "add"))
                    .a11y_role(a11y::Role::Button)
                    .a11y_id(a11y::id("tab_bar", "add"))
                    .a11y_label(a11y::label(a11y::KEY_TAB_ADD))
                    .absolute()
                    .left(px(add_x as f32))
                    .top(px(TAB_ADD_TOP as f32))
                    .w(px(TAB_ADD_BUTTON_SIZE as f32))
                    .h(px(TAB_ADD_BUTTON_SIZE as f32))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius as f32))
                    .border_1()
                    .border_color(add_border)
                    .bg(add_bg.clone())
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, window, cx| {
                        if let Some(cb) = on_add.as_ref() {
                            cb(window, cx);
                        } else {
                            state_add.update(cx, |s, cx| {
                                let n = s.tabs.len() + 1;
                                s.add_tab(TabItem::new(format!("新标签 {n}")));
                                s.selected = s.tabs.len() - 1;
                                cx.notify();
                            });
                        }
                    })
                    .child(
                        gpui_kit::canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let x = bounds.origin.x;
                                let y = bounds.origin.y;
                                let mid = px((TAB_ADD_PLUS_SIZE / 2.0) as f32);
                                let size = px(TAB_ADD_PLUS_SIZE as f32);
                                let mut path = gpui_kit::PathBuilder::stroke(px(
                                    TAB_ADD_PLUS_STROKE as f32,
                                ));
                                path.move_to(gpui_kit::point(x, y + mid));
                                path.line_to(gpui_kit::point(x + size, y + mid));
                                path.move_to(gpui_kit::point(x + mid, y));
                                path.line_to(gpui_kit::point(x + mid, y + size));
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, plus_color);
                                }
                            },
                        )
                        .w(px(TAB_ADD_PLUS_SIZE as f32))
                        .h(px(TAB_ADD_PLUS_SIZE as f32)),
                    )
                    .into_any_element(),
            );
        }

        // ---- 选中指示条：先于标签绘制（标签内容盖在其上），滑动由 motion 的
        // 四维 spring 驱动。
        let selection_indicator = selection_rect.map(|rect| {
            SelectionIndicator::new(child_id(&id, "selection-indicator"), rect, selected_bg)
                .radius(radius as f32)
                .into_any_element()
        });

        // ---- 溢出滚动按钮（QTabBar usesScrollButtons）：左右各 16px，
        // 覆盖在标签之上；标签偏移由 scroll_offset 驱动。
        let mut scroll_buttons: Vec<gpui_kit::AnyElement> = Vec::new();
        if overflow && arrow_zone {
            let step = ((bar_width - 2.0 * TAB_SCROLL_BUTTON_WIDTH) * 0.8).max(40.0);
            for (left, enabled) in [
                (true, scroll_offset > 0.5),
                (false, scroll_offset < max_scroll - 0.5),
            ] {
                let st = state.clone();
                let bg = p.window().to_hsla();
                let mut color = text_color;
                if !enabled {
                    color.a *= 0.25;
                }
                let x = if left {
                    0.0
                } else {
                    bar_width - TAB_SCROLL_BUTTON_WIDTH
                };
                scroll_buttons.push(
                    div()
                        .id(child_id(&id, if left { "scroll-left" } else { "scroll-right" }))
                        .absolute()
                        .left(px(x as f32))
                        .top(px(0.))
                        .w(px(TAB_SCROLL_BUTTON_WIDTH as f32))
                        .h_full()
                        .bg(bg)
                        .occlude()
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.prevent_default();
                            if enabled {
                                st.update(cx, |s, cx| {
                                    if s.scroll_by(
                                        if left { -step } else { step },
                                        content_width,
                                        bar_width,
                                    ) {
                                        cx.notify();
                                    }
                                });
                            }
                            cx.stop_propagation();
                        })
                        .child(
                            gpui_kit::canvas(
                                |_, _, _| (),
                                move |bounds, _, window, _| {
                                    let mut path = gpui_kit::PathBuilder::fill();
                                    let cx_ = bounds.origin.x + bounds.size.width / 2.0;
                                    let cy_ = bounds.origin.y + bounds.size.height / 2.0;
                                    let d = px(4.0);
                                    if left {
                                        path.move_to(gpui_kit::point(cx_ + px(2.), cy_ - d));
                                        path.line_to(gpui_kit::point(cx_ - px(2.), cy_));
                                        path.line_to(gpui_kit::point(cx_ + px(2.), cy_ + d));
                                    } else {
                                        path.move_to(gpui_kit::point(cx_ - px(2.), cy_ - d));
                                        path.line_to(gpui_kit::point(cx_ + px(2.), cy_));
                                        path.line_to(gpui_kit::point(cx_ - px(2.), cy_ + d));
                                    }
                                    path.close();
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, color);
                                    }
                                },
                            )
                            .w_full()
                            .h_full(),
                        )
                        .into_any_element(),
                );
            }
        }

        // ---- 鼠标交互（父级统一处理；子元素事件冒泡）
        let state_down = state.clone();
        let state_move = state.clone();
        let state_up = state.clone();
        let state_leave = state.clone();
        let state_canvas = state.clone();
        let state_right = state.clone();
        let state_middle = state.clone();
        let on_change_down = self.on_change.clone();
        let on_close_middle = self.on_close.clone();
        let on_context_menu = self.on_context_menu.clone();
        let on_reorder_up = self.on_reorder.clone();
        let on_reorder_leave = self.on_reorder.clone();
        let on_drag_out_up = self.on_drag_out.clone();
        let on_drag_out_leave = self.on_drag_out.clone();

        div()
            .id(id)
            .a11y_role(a11y::Role::TabList)
            .a11y_id(bar_a11y_id)
            .a11y_label(a11y::label(a11y::KEY_TAB_BAR))
            .relative()
            .h(px(crate::sizemode::tab_bar_height(mode) as f32))
            .w_full()
            .bg(p.window().to_hsla())
            .overflow_hidden()
            .text_size(px(TAB_FONT_SIZE as f32))
            .font_family(cx.dtk_font().effective_family())
            .child(
                gpui_kit::canvas(
                    move |bounds, _, cx| {
                        let b = (
                            f32::from(bounds.origin.x),
                            f32::from(bounds.origin.y),
                            f32::from(bounds.size.width),
                            f32::from(bounds.size.height),
                        );
                        state_canvas.update(cx, |s, _| s.set_bounds(b));
                    },
                    |_, _, _, _| (),
                )
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w_full()
                .h_full(),
            )
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let local_x = state_down.read(cx).local_x(f32::from(event.position.x));
                let x = local_x + state_down.read(cx).scroll_offset;
                let y = state_down.read(cx).local_y(f32::from(event.position.y));
                if y < TAB_HIT_TOP || y > TAB_HIT_TOP + crate::sizemode::tab_hit_height(mode) {
                    return;
                }
                let widths = state_down.read(cx).measure_widths(cx, window, closable, mode);
                let rects = layout_tab_rects(&widths);
                // 只有按在标签上才消费：否则标题栏会把空白区当成可拖动区
                // （QTabBar 空白处的 mousePressEvent 也会 ignore 并上交）。
                // 反过来，标签上的按下必须消费，不然拖标签会拖走整个窗口。
                let Some(i) = tab_index_at(x, &rects) else {
                    return;
                };
                window.prevent_default();
                {
                    let prev = state_down.read(cx).selected;
                    let started = state_down.update(cx, |s, cx| {
                        // press_start 内部负责 content_x 换算，传未偏移的局部坐标。
                        let started = s.press_start(i, local_x, cx, window, closable, mode);
                        if started {
                            cx.notify();
                        }
                        started
                    });
                    if !started {
                        return;
                    }
                    let now = state_down.read(cx).selected;
                    if let (Some(cb), true) = (on_change_down.as_ref(), prev != now) {
                        cb(&now, window, cx);
                    }
                }
            })
            .on_mouse_move(move |event, window, cx| {
                let x = state_move.read(cx).local_x(f32::from(event.position.x));
                let y = state_move.read(cx).local_y(f32::from(event.position.y));
                let bar_width = f64::from(state_move.read(cx).bounds.2);
                state_move.update(cx, |s, cx| {
                    if s.drag_to(x, y, bar_width, cx, window, closable, movable, mode) {
                        cx.notify();
                    }
                });
            })
            .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                let ended = state_up.update(cx, |s, cx| {
                    let ended = s.drag_end();
                    if ended != DragEnd::None {
                        cx.notify();
                    }
                    ended
                });
                match ended {
                    DragEnd::Reorder(from, to) => {
                        if let Some(cb) = on_reorder_up.as_ref() {
                            cb(&from, &to, window, cx);
                        }
                    }
                    DragEnd::Detach(index) => {
                        if let Some(cb) = on_drag_out_up.as_ref() {
                            cb(&index, &event.position, window, cx);
                        }
                    }
                    DragEnd::None => {}
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
                let ended = state_leave.update(cx, |s, cx| {
                    let ended = s.drag_end();
                    if ended != DragEnd::None {
                        cx.notify();
                    }
                    ended
                });
                match ended {
                    DragEnd::Reorder(from, to) => {
                        if let Some(cb) = on_reorder_leave.as_ref() {
                            cb(&from, &to, window, cx);
                        }
                    }
                    DragEnd::Detach(index) => {
                        if let Some(cb) = on_drag_out_leave.as_ref() {
                            cb(&index, &event.position, window, cx);
                        }
                    }
                    DragEnd::None => {}
                }
            })
            .on_mouse_down(MouseButton::Right, move |event: &MouseDownEvent, window, cx| {
                let x = state_right.read(cx).local_x(f32::from(event.position.x))
                    + state_right.read(cx).scroll_offset;
                let y = state_right.read(cx).local_y(f32::from(event.position.y));
                if y < TAB_HIT_TOP || y > TAB_HIT_TOP + crate::sizemode::tab_hit_height(mode) {
                    return;
                }
                let widths = state_right.read(cx).measure_widths(cx, window, closable, mode);
                let rects = layout_tab_rects(&widths);
                if let Some(i) = tab_index_at(x, &rects) {
                    if let Some(cb) = on_context_menu.as_ref() {
                        cb(&i, &event.position, window, cx);
                    }
                }
            })
            .on_mouse_down(MouseButton::Middle, move |event: &MouseDownEvent, window, cx| {
                let x = state_middle.read(cx).local_x(f32::from(event.position.x))
                    + state_middle.read(cx).scroll_offset;
                let y = state_middle.read(cx).local_y(f32::from(event.position.y));
                if y < TAB_HIT_TOP || y > TAB_HIT_TOP + crate::sizemode::tab_hit_height(mode) {
                    return;
                }
                let widths = state_middle.read(cx).measure_widths(cx, window, closable, mode);
                let rects = layout_tab_rects(&widths);
                if let Some(i) = tab_index_at(x, &rects) {
                    // 原版 `handleMiddleButtonClick` 只发 tabCloseRequested，不选中。
                    if let Some(cb) = on_close_middle.as_ref() {
                        cb(&i, window, cx);
                    }
                }
            })
            .children(selection_indicator)
            .children(tabs)
            .children(flashes)
            .children(add)
            .children(scroll_buttons)
            .when(mask, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(0.))
                        .w_full()
                        .h_full()
                        .bg(tab_mask_color())
                        .occlude(),
                )
            })
    }
}

// ---------------------------------------------------------------------------
// 单测（真值锚点）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cjk_fallback_wired_into_gpui_font() {
        // T8：默认 FontConfig → gpui Font 携带 CJK 回退族（跨平台中文兜底）。
        let f = theme::font::FontConfig::system().to_gpui_font();
        assert_eq!(f.family, ".SystemUIFont");
        let fallbacks = f.fallbacks.expect("默认开启 CJK 回退");
        let list = fallbacks.fallback_list();
        assert!(list.iter().any(|s| s == "Noto Sans CJK SC"));
        assert!(list.iter().any(|s| s == "Microsoft YaHei"));
        assert!(list.iter().any(|s| s == "PingFang SC"));
        // 显式关闭 → 无回退列表，交给平台字体栈。
        let off = theme::font::FontConfig {
            cjk_fallback: false,
            ..Default::default()
        };
        assert!(off.to_gpui_font().fallbacks.is_none());
    }

    #[test]
    fn font_family_comes_from_theme_config() {
        // T7：库默认走系统字体（".SystemUIFont"），不绑定 Noto；
        // 旧常量 TAB_FONT_FAMILY/MESSAGE_FONT_FAMILY 仅 deprecated 兼容保留。
        // gallery 视觉基准用 DtkTheme::set_font 注入显式族名，度量/渲染同源。
        assert_eq!(
            theme::font::FontConfig::system().effective_family(),
            ".SystemUIFont"
        );
        let injected = theme::font::FontConfig {
            family: Some("Noto Sans CJK SC".into()),
            ..Default::default()
        };
        assert_eq!(injected.effective_family(), "Noto Sans CJK SC");
    }

    #[test]
    fn tabbar_width_oracle_anchors() {
        // oracle 实测（closable）："标签一" text 48 → 108；"Tab 2" 40 → 100；
        // "AB" 21 → 81；空 0 → 60；"一个比较长的标签名称" 160 → 220。
        assert_eq!(tab_width(48.0, true, false), 108.0);
        assert_eq!(tab_width(40.0, true, false), 100.0);
        assert_eq!(tab_width(21.0, true, false), 81.0);
        assert_eq!(tab_width(0.0, true, false), 60.0);
        assert_eq!(tab_width(160.0, true, false), 220.0);
        // 无 closable 宽度基数 50（实测 "A" 10 → 60）。
        assert_eq!(tab_width(10.0, false, false), 60.0);
        // 图标 +14+10（实测 closable "AB" 无图标 81 → 带图标 105）。
        assert_eq!(tab_width(21.0, true, true), 105.0);
    }

    #[test]
    fn tab_item_closable_defaults_true_and_builder_sets_false() {
        assert!(TabItem::new("a").closable);
        assert!(!TabItem::new("a").closable(false).closable);
        // 全局 closable 关闭时，per-tab 标志不能让关闭钮出现。
        assert!(!tab_close_visible(false, true, true));
        assert!(tab_close_visible(true, true, true));
    }

    #[test]
    fn tabbar_compact_metrics_from_t59_probe() {
        // T59 探针：`Tab 1`（advance 50）标签 100×36（普通）/ 96×28（紧凑）。
        assert_eq!(tab_width_for(SizeMode::Normal, 50.0, false, false), 100.0);
        assert_eq!(tab_width_for(SizeMode::Compact, 50.0, false, false), 96.0);
        // 绘制矩形：左右内缩 6、顶部 2+1、高 = 命中高 −2（34 / 26）。
        assert_eq!(tab_paint_rect_for(SizeMode::Normal, (0.0, 100.0)), (6.0, 3.0, 88.0, 34.0));
        assert_eq!(tab_paint_rect_for(SizeMode::Compact, (0.0, 96.0)), (6.0, 3.0, 84.0, 26.0));
        // 条高 40 / 32、命中高 36 / 28。
        assert_eq!(crate::sizemode::tab_bar_height(SizeMode::Normal), 40.0);
        assert_eq!(crate::sizemode::tab_bar_height(SizeMode::Compact), 32.0);
    }

    #[test]
    fn overflow_scroll_reserves_button_inset() {
        // 600px 视口、800px 内容：两端各留 16px 滚动按钮，最大偏移 232。
        assert_eq!(TabBarState::viewport_inset(800.0, 600.0), 16.0);
        assert_eq!(TabBarState::max_scroll_offset(800.0, 600.0), 232.0);
        // 恰好放下 / 空内容：无内缩、无偏移。
        assert_eq!(TabBarState::viewport_inset(600.0, 600.0), 0.0);
        assert_eq!(TabBarState::max_scroll_offset(600.0, 600.0), 0.0);
        // 极窄标签条放不下两个按钮：不内缩，按普通裁剪。
        assert_eq!(TabBarState::viewport_inset(200.0, 20.0), 0.0);
        assert_eq!(TabBarState::max_scroll_offset(200.0, 20.0), 180.0);
    }

    #[test]
    fn tabbar_layout_hit_test() {
        let rects = layout_tab_rects(&[108.0, 100.0, 220.0]);
        assert_eq!(rects, vec![(0.0, 108.0), (108.0, 100.0), (208.0, 220.0)]);
        assert_eq!(tab_index_at(0.0, &rects), Some(0));
        assert_eq!(tab_index_at(107.9, &rects), Some(0));
        assert_eq!(tab_index_at(108.0, &rects), Some(1));
        assert_eq!(tab_index_at(207.9, &rects), Some(1));
        assert_eq!(tab_index_at(208.0, &rects), Some(2));
        assert_eq!(tab_index_at(500.0, &rects), None);
    }

    #[test]
    fn tabbar_paint_and_close_geometry() {
        // 命中矩形 (0,108) → 绘制 (6,3,96,34)；关闭槽 22，垂直居中，右缩 3。
        assert_eq!(tab_paint_rect((0.0, 108.0)), (6.0, 3.0, 96.0, 34.0));
        let close = tab_close_rect(tab_paint_rect((0.0, 108.0)));
        assert_eq!(close.2, 22.0);
        assert_eq!(close.3, 22.0);
        assert_eq!(close.0, 6.0 + 96.0 - 3.0 - 22.0);
        assert_eq!(close.1, 3.0 + (34.0 - 22.0) / 2.0);
    }

    #[test]
    fn tabbar_close_visibility() {
        // DTabBar::updateCloseButtonVisible：只有当前（选中）标签显示关闭钮，
        // hover 不算（T46 oracle 复核）。
        assert!(!tab_close_visible(false, true, true));
        assert!(tab_close_visible(true, true, false));
        assert!(!tab_close_visible(true, false, true));
        assert!(!tab_close_visible(true, false, false));
    }

    #[test]
    fn tabbar_insert_index_center_rule() {
        let rects = layout_tab_rects(&[100.0, 100.0]);
        // 左半 → 该下标；右半（> 中心）→ +1。
        assert_eq!(tab_insert_index(10.0, &rects), 0);
        assert_eq!(tab_insert_index(50.0, &rects), 0);
        assert_eq!(tab_insert_index(51.0, &rects), 1);
        assert_eq!(tab_insert_index(150.0, &rects), 1);
        assert_eq!(tab_insert_index(151.0, &rects), 2);
        // 超出两端。
        assert_eq!(tab_insert_index(500.0, &rects), 1);
        assert_eq!(tab_insert_index(-5.0, &rects), 0);
        assert_eq!(tab_insert_index(10.0, &[]), 0);
    }

    #[test]
    fn tabbar_move_semantics() {
        // from < insert：先移除再插入。
        assert_eq!(moved_tab_index(0, 2, 4), 1);
        assert_eq!(moved_tab_index(0, 4, 4), 3);
        assert_eq!(moved_tab_index(1, 1, 4), 1);
        assert_eq!(moved_tab_index(3, 0, 4), 0);
        assert_eq!(moved_tab_index(0, 0, 0), 0);

        // 预览顺序与重排结果一致。
        assert_eq!(drag_preview_order(4, 1, 3), vec![0, 2, 1, 3]);
        assert_eq!(drag_preview_order(4, 3, 0), vec![3, 0, 1, 2]);
        assert_eq!(drag_preview_order(3, 0, 3), vec![1, 2, 0]);

        // 选中项跟随原标签。
        assert_eq!(remap_index(1, 1, 3), 3);
        assert_eq!(remap_index(2, 1, 3), 1);
        assert_eq!(remap_index(3, 1, 3), 2);
        // from 3 → target 1：顺序 [0,3,1,2]，原 0→0、1→2、2→3。
        assert_eq!(remap_index(0, 3, 1), 0);
        assert_eq!(remap_index(1, 3, 1), 2);
        assert_eq!(remap_index(2, 3, 1), 3);
    }

    #[test]
    fn tabbar_selection_after_remove() {
        // SelectRightTab：删当前 → 右邻顶上来；空表归 0。
        assert_eq!(selected_after_remove(2, 2, 3), 2);
        assert_eq!(selected_after_remove(3, 3, 3), 2);
        assert_eq!(selected_after_remove(2, 0, 2), 1);
        assert_eq!(selected_after_remove(0, 1, 2), 0);
        assert_eq!(selected_after_remove(0, 0, 0), 0);
    }

    #[test]
    fn tabbar_flash_waveform() {
        // 3 圈 × 500ms：1→0、0→1、1→0（startTabFlash loopCount 3）。
        assert!((flash_opacity(0.0) - 1.0).abs() < 1e-6);
        assert!((flash_opacity(1.0 / 6.0) - 0.5).abs() < 1e-6);
        assert!(flash_opacity(1.0 / 3.0) < 1e-6);
        assert!((flash_opacity(0.5) - 0.5).abs() < 1e-6);
        assert!((flash_opacity(2.0 / 3.0) - 1.0).abs() < 1e-6);
        assert!(flash_opacity(1.0) < 1e-6);
    }

    #[test]
    fn tabbar_drag_out_detection() {
        // 条内（含上下 2px 命中余量与左右整条宽度）不算拖出。
        assert!(!drag_out_of_bar(10.0, 0.0, 300.0, SizeMode::Normal));
        assert!(!drag_out_of_bar(299.0, 36.0, 300.0, SizeMode::Normal));
        // 上下越界超过 10px 余量。
        assert!(!drag_out_of_bar(10.0, -9.0, 300.0, SizeMode::Normal));
        assert!(drag_out_of_bar(10.0, -11.0, 300.0, SizeMode::Normal));
        assert!(drag_out_of_bar(10.0, 51.0, 300.0, SizeMode::Normal));
        // 左右越界。
        assert!(!drag_out_of_bar(-9.0, 10.0, 300.0, SizeMode::Normal));
        assert!(drag_out_of_bar(-11.0, 10.0, 300.0, SizeMode::Normal));
        assert!(drag_out_of_bar(311.0, 10.0, 300.0, SizeMode::Normal));
        // 紧凑模式条高 32：y=43 已越界。
        assert!(drag_out_of_bar(10.0, 43.0, 300.0, SizeMode::Compact));
    }

    #[test]
    fn tabbar_drag_end_kinds() {
        assert_eq!(DragEnd::None, DragEnd::None);
        assert_ne!(DragEnd::Detach(1), DragEnd::Reorder(1, 1));
    }

    #[test]
    fn tabbar_state_flow() {
        let mut s = TabBarState::new(vec![TabItem::new("a"), TabItem::new("b")]);
        assert_eq!(s.current(), Some(0));
        assert!(s.select(1));
        assert!(!s.select(1));
        s.add_tab(TabItem::new("c"));
        s.move_tab(2, 0);
        assert_eq!(s.tabs[0].label.as_ref(), "c");
        // 选中项跟随原 "b"：c,a,b → 下标 2。
        assert_eq!(s.selected, 2);
        s.remove_tab(1);
        assert_eq!(s.tabs.len(), 2);
        assert_eq!(s.selected, 1);
        s.insert_tab(0, TabItem::new("d"));
        assert_eq!(s.selected, 2);
    }
}
