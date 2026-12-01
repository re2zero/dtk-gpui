//! DTK 文件选择对话框（T27）——DFileDialog 的 DDE 外观复刻。
//!
//! 真值来源：`dtkwidget` 的 `dfiledialog.cpp` 只是 `QFileDialog` 的薄封装
//! （额外 ComboBox/LineEdit 由平台主题插件渲染，dtkwidget 内没有可见 UI），
//! 因此视觉规格取 Qt `collections` 示例的 DFileDialog 截图
//! （`.reference/dtkwidget/examples/collections/images/example/DFileDialog_1.png`
//! 无格式行 / `_2.png` 有格式行，均 1116×702 = 1074×658 内容 + 21px 阴影边）。
//!
//! 结构（1x 内容坐标，窗口 1074×658、圆角 18、1px 9% 前景边框；T57 逐像素重测）：
//! - **工具条**（高 58，底 #FDFDFD，下方 20px DShadowLine 渐变）：左 home 钮
//!   36×36（蓝色渐变文件夹 + 白色相纸条/奖章的手绘近似）、返回/前进胶囊 86×42（#E5E5E5 竖向
//!   渐变）、右侧搜索/图标/列表/详情/关闭五个图标钮（选中视图为 Highlight 蓝）。
//! - **侧栏**（宽 163.5，白底）：11 项（最近访问/主文件夹/桌面/文档/图片/
//!   视频/音乐/下载/回收站/SnapDrop/计算机），行高 42、左缘内缩 4、选中项
//!   蓝底白字胶囊 153×42（Highlight）、图标 20 / 文本 16px #414D68；
//!   回收站后与 SnapDrop 后各一条 2px 布局分隔线（4% 前景）。
//! - **内容区**（#F8F8F8，可滚动）：图标视图卡片 198×197.5（白底圆角 21、
//!   128 图标、14px 文本）、水平间距 23.7 / 垂直 23.8、边距 23.6；列表/详情
//!   视图行高 40。底部分隔线 1px。
//! - **页脚**（#FCFCFC，高 143）：计数行 35（"7项" 12px 居中 + 右侧点线
//!   缩放滑杆 143×29、右距 18）、标题行 53（对话框标题 20px Bold 居中）、
//!   名称行 42（左标签 16px、编辑框 #E8E8E8 圆角 8 内右距 7 的 26px 白色
//!   清除圆钮、取消 151×42 渐变按钮、保存 154×42 蓝色渐变
//!   #23B5FF→#0098FF）；有格式过滤时在名称行下追加 12px 间距 + 42px 的
//!   格式行（同编辑框样式 + 右缘 14 处 chevron），页脚整体上移（内容区变矮）。
//!
//! 组件与 [`crate::about::AboutDialog`] 同一用法：无状态卡面 + 回调，调用方
//! 持有条目/选中/页签/文件名输入等状态；`scale` 仅用于 gallery 预览
//! （缺省 1.0 = 截图 native 尺寸，gallery 0.72 放进 800 宽内容区）。

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, linear_color_stop, linear_gradient, point, px, AnyElement, App, ElementId,
    FontWeight, Hsla, IntoElement, PathBuilder, Pixels, RenderOnce, SharedString, TextAlign, Window,
};

use icons::DtkIcon;
use theme::color::{blend_color, DtkColor};
use theme::palette::Palette;
use theme::ActiveDtkTheme;

use crate::buttons::child_id;
use crate::inputs::FileDialogMode;
use crate::tooltip::PathCmd;

// ---------------------------------------------------------------------------
// 规格常量（DFileDialog_1/_2 截图逐像素测量）
// ---------------------------------------------------------------------------

/// 对话框内容宽（截图为 1074×658；截图另含 21px 合成阴影边）。
pub const FD_WIDTH: f64 = 1074.0;
/// 对话框内容高。
pub const FD_HEIGHT: f64 = 658.0;
/// 顶窗圆角（PM_TopLevelWindowRadius 18）。
pub const FD_RADIUS: f64 = 18.0;
/// 工具条高。
pub const FD_TOOLBAR_HEIGHT: f64 = 58.0;
/// 工具条下方 DShadowLine 高度。
pub const FD_TOOLBAR_SHADOW_HEIGHT: f64 = 20.0;
/// 侧栏宽。
pub const FD_SIDEBAR_WIDTH: f64 = 163.5;
/// 侧栏行高（T57：golden 分隔线在 442 → 行距 42.25，非整数 42）。
pub const FD_SIDEBAR_ITEM_HEIGHT: f64 = 42.25;
/// 侧栏列表顶（T57 实测行 0 顶 = 62：42 行高、行 1 胶囊 104..146）。
pub const FD_SIDEBAR_LIST_TOP: f64 = 62.0;
/// 选中胶囊左缘/宽度（右缘留 6.5）。
pub const FD_SIDEBAR_PILL_LEFT: f64 = 4.0;
/// 选中胶囊宽。
pub const FD_SIDEBAR_PILL_WIDTH: f64 = 153.0;
/// 侧栏图标盒左缘（T57：22px 盒左 16，中心 27）。
pub const FD_SIDEBAR_ICON_LEFT: f64 = 16.0;
/// 侧栏图标盒尺寸（T57：golden 图标墨迹 13–17px → 22 盒）。
pub const FD_SIDEBAR_ICON_SIZE: f64 = 22.0;
/// 侧栏文本左缘。
pub const FD_SIDEBAR_TEXT_LEFT: f64 = 48.0;
/// 侧栏文本字号（行高 22）。
pub const FD_SIDEBAR_FONT_SIZE: f64 = 16.0;
/// 内容区边距（T57：首列左 187.3 − 内容左 163.5 = 23.8；取 23.6 保证 4 列放得下，
/// 行顶 58 + 23.6 = 81.6 对齐实测 81.3）。
pub const FD_GRID_PADDING: f64 = 23.6;
/// 图标视图卡片宽（T57 子像素拟合：x 187.3..385.4 = 198.0）。
pub const FD_CARD_WIDTH: f64 = 198.0;
/// 图标视图卡片高（T57：y 81.3..278.9 = 197.6）。
pub const FD_CARD_HEIGHT: f64 = 197.5;
/// 卡片水平间距（列距 221.75 − 卡宽 198）。
pub const FD_CARD_GAP_X: f64 = 23.7;
/// 卡片垂直间距（行顶 81.3/302.6 → 行距 221.3 − 卡高 197.5）。
pub const FD_CARD_GAP_Y: f64 = 23.8;
/// 卡片圆角（T57 四角圆拟合 r≈20.9）。
pub const FD_CARD_RADIUS: f64 = 21.0;
/// 卡片图标尺寸。
pub const FD_TILE_ICON_SIZE: f64 = 128.0;
/// 卡片图标区高（图标槽，含上下留白）。
pub const FD_TILE_ICON_SLOT: f64 = 148.0;
/// 卡片文本字号（T57：两字标签墨宽 26 → 14px，非 16）。
pub const FD_TILE_FONT_SIZE: f64 = 14.0;
/// 卡片文本行高。
pub const FD_TILE_LINE_HEIGHT: f64 = 22.0;
/// 卡片文本盒顶（相对卡片；T57 墨顶 239 − 卡顶 81.3 − 行盒内偏移 5 ≈ 152）。
pub const FD_TILE_LABEL_TOP: f64 = 152.0;
/// 列表/详情视图行高。
pub const FD_LIST_ROW_HEIGHT: f64 = 40.0;
/// 列表视图图标尺寸。
pub const FD_LIST_ICON_SIZE: f64 = 24.0;
/// 页脚底距（T57：页脚顶 461 = 1+35+53+42+12+42+12）。
pub const FD_FOOTER_BOTTOM_PAD: f64 = 12.0;
/// 页脚顶部分隔线高。
pub const FD_FOOTER_TOP_LINE: f64 = 1.0;
/// 计数行高（含底部分隔线）。
pub const FD_COUNT_ROW_HEIGHT: f64 = 35.0;
/// 标题行高（T57：标题行 497..550 = 53）。
pub const FD_TITLE_ROW_HEIGHT: f64 = 53.0;
/// 名称/格式行高。
pub const FD_ROW_HEIGHT: f64 = 42.0;
/// 名称行与格式行间距。
pub const FD_FORMAT_GAP: f64 = 12.0;
/// 名称标签左缘。
pub const FD_NAME_LABEL_LEFT: f64 = 13.5;
/// 名称标签区宽（编辑框左缘 = 左缘 + 宽 = 82.5）。
pub const FD_NAME_LABEL_WIDTH: f64 = 69.0;
/// 编辑框与取消钮间距。
pub const FD_EDIT_CANCEL_GAP: f64 = 14.0;
/// 取消钮宽。
pub const FD_CANCEL_WIDTH: f64 = 151.0;
/// 确定/保存钮宽。
pub const FD_ACCEPT_WIDTH: f64 = 154.0;
/// 取消/确定间距。
pub const FD_BUTTON_GAP: f64 = 12.0;
/// 页脚右距。
pub const FD_FOOTER_RIGHT_PAD: f64 = 11.0;
/// 编辑框文本左内距。
pub const FD_EDIT_TEXT_PADDING: f64 = 16.0;
/// 清除圆钮直径。
pub const FD_CLEAR_SIZE: f64 = 26.0;
/// 清除圆钮右距（T57：圆 863..888、编辑框右缘 895 → 7）。
pub const FD_CLEAR_RIGHT: f64 = 7.0;
/// 计数文本字号。
pub const FD_COUNT_FONT_SIZE: f64 = 12.0;
/// 标题字号。
pub const FD_TITLE_FONT_SIZE: f64 = 20.0;
/// 正文文本字号（标签/按钮/编辑框/列表）。
pub const FD_FONT_SIZE: f64 = 16.0;
/// 正文行高。
pub const FD_LINE_HEIGHT: f64 = 22.0;
/// 缩放滑杆宽/高/右距（T57：轨道 913.5..1056.5=143、手柄椭圆 23×29）。
pub const FD_SLIDER_WIDTH: f64 = 143.0;
/// 滑杆高度（手柄椭圆高）。
pub const FD_SLIDER_HEIGHT: f64 = 29.0;
/// 滑杆右距（相对窗口；1074−1056.5）。
pub const FD_SLIDER_RIGHT: f64 = 18.0;
/// 滑杆蓝/灰分界（T57 实测手柄中心 987 → (987−913)/143 ≈ 0.517）。
pub const FD_SLIDER_RATIO: f64 = 0.517;
/// home 钮矩形（左/上/宽/高）。
pub const FD_HOME_RECT: (f64, f64, f64, f64) = (12.0, 11.0, 36.0, 36.0);
/// 返回/前进胶囊矩形。
pub const FD_NAV_RECT: (f64, f64, f64, f64) = (68.0, 8.0, 86.0, 42.0);
/// 返回 chevron 中心（相对卡片）。
pub const FD_BACK_CENTER_X: f64 = 88.0;
/// 前进 chevron 中心。
pub const FD_FORWARD_CENTER_X: f64 = 133.0;
/// 工具条右侧图标中心 x（搜索/图标/列表/详情/关闭）。
pub const FD_TOOL_ICON_CENTERS: [f64; 5] = [808.0, 874.5, 916.5, 970.0, 1045.0];
/// 工具条图标中心 y（T57：golden 墨迹中心 27.5–28.5）。
pub const FD_TOOL_ICON_CENTER_Y: f64 = 28.5;
/// 关闭图标尺寸（T57 墨迹 14×14）。
pub const FD_CLOSE_ICON_SIZE: f64 = 20.0;
/// 搜索/视图图标尺寸（T57 墨迹：搜索 17×16 / 网格 14×14 / 列表 15×13 / 详情 12×13）。
pub const FD_TOOL_ICON_SIZE: f64 = 22.0;
/// 工具条五个图标的逐项尺寸。
pub const FD_TOOL_ICON_SIZES: [f64; 5] = [22.0, 20.0, 20.0, 20.0, 20.0];

/// 侧栏条目数。
pub const FD_SIDEBAR_COUNT: usize = 11;
/// 侧栏分组分隔槽（T57：回收站后 / SnapDrop 后为 2px 分隔线，占布局高度）。
pub const FD_SIDEBAR_GROUP_GAP: f64 = 2.0;

/// 侧栏第 `index` 行相对列表顶的 y（组间 2px 分隔槽占位）。
pub fn file_sidebar_row_offset(index: usize) -> f64 {
    index as f64 * FD_SIDEBAR_ITEM_HEIGHT
        + if index >= 9 { FD_SIDEBAR_GROUP_GAP } else { 0.0 }
        + if index >= 10 { FD_SIDEBAR_GROUP_GAP } else { 0.0 }
}

// ---------------------------------------------------------------------------
// 颜色（light 取自截图，dark 取 DTK 深色角色/同构推导）
// ---------------------------------------------------------------------------

/// 侧栏/文本主色（T57 实测 #414D68，deepin 文件管理器正文色）。
pub const FD_TEXT_LIGHT: (u8, u8, u8) = (0x41, 0x4D, 0x68);
/// 深色文本主色（#C0C6D4）。
pub const FD_TEXT_DARK: (u8, u8, u8) = (0xC0, 0xC6, 0xD4);
/// 选中蓝（deepin Highlight；深浅一致）。
pub const FD_SELECTED: (u8, u8, u8) = (0x00, 0x81, 0xFF);
/// 保存钮渐变（light）：#23B5FF → #0098FF。
pub const FD_ACCEPT_TOP_LIGHT: (u8, u8, u8) = (0x23, 0xB5, 0xFF);
/// 保存钮渐变（light）底部。
pub const FD_ACCEPT_BOTTOM_LIGHT: (u8, u8, u8) = (0x00, 0x98, 0xFF);
/// 保存钮渐变（dark）：#2F8BFF → #0068D9。
pub const FD_ACCEPT_TOP_DARK: (u8, u8, u8) = (0x2F, 0x8B, 0xFF);
/// 保存钮渐变（dark）底部。
pub const FD_ACCEPT_BOTTOM_DARK: (u8, u8, u8) = (0x00, 0x68, 0xD9);

fn rgb8(rgb: (u8, u8, u8)) -> DtkColor {
    DtkColor::from_rgba8(rgb.0, rgb.1, rgb.2, 255)
}

/// 侧栏/标签/按钮文本色。
pub fn file_dialog_text_color(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8(FD_TEXT_DARK),
        _ => rgb8(FD_TEXT_LIGHT),
    }
}

/// 工具条底色（light #FDFDFD / dark #2A2A2A）。
pub fn file_dialog_chrome_bg(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0x2A, 0x2A, 0x2A)),
        _ => rgb8((0xFD, 0xFD, 0xFD)),
    }
}

/// 侧栏底色（light 白 / dark Base）。
pub fn file_dialog_sidebar_bg(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0x28, 0x28, 0x28)),
        _ => rgb8((0xFF, 0xFF, 0xFF)),
    }
}

/// 页脚底色（light #FCFCFC / dark #272727）。
pub fn file_dialog_footer_bg(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0x27, 0x27, 0x27)),
        _ => rgb8((0xFC, 0xFC, 0xFC)),
    }
}

/// 内容区底色（light Window #F8F8F8 / dark #1E1E1E）。
pub fn file_dialog_content_bg(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0x1E, 0x1E, 0x1E)),
        _ => p.window(),
    }
}

/// 图标视图卡片底色（light Base 白 / dark #2D2D2D）。
pub fn file_dialog_tile_bg(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0x2D, 0x2D, 0x2D)),
        _ => p.base(),
    }
}

/// 名称编辑框/格式框底色（light #E8E8E8 / dark #3B3B3B）。
pub fn file_dialog_edit_bg(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0x3B, 0x3B, 0x3B)),
        _ => rgb8((0xE8, 0xE8, 0xE8)),
    }
}

/// 取消钮/返回前进胶囊底色（上端；渐变见 [`file_dialog_button_colors`]）。
pub fn file_dialog_button_bg(p: &Palette) -> DtkColor {
    file_dialog_button_colors(p).0
}

/// 普通按钮/胶囊的竖向渐变（T57 实测：取消 231→227、导航胶囊 230→227；
/// DTK Normal QPushButton 的 Light→Dark 主题渐变）。
pub fn file_dialog_button_colors(p: &Palette) -> (DtkColor, DtkColor) {
    match p.color_type {
        theme::ColorType::Dark => (rgb8((0x48, 0x48, 0x48)), rgb8((0x41, 0x41, 0x41))),
        _ => (rgb8((0xE7, 0xE7, 0xE7)), rgb8((0xE3, 0xE3, 0xE3))),
    }
}

/// 清除圆钮底色（light 白 / dark #4A4A4A）。
pub fn file_dialog_clear_circle(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0x4A, 0x4A, 0x4A)),
        _ => rgb8((0xFF, 0xFF, 0xFF)),
    }
}

/// 侧栏选中胶囊/视图选中图标色（Highlight）。
pub fn file_dialog_selected_color(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => p.highlight(),
        _ => rgb8(FD_SELECTED),
    }
}

/// 保存钮渐变（顶/底）。
pub fn file_dialog_accept_colors(p: &Palette) -> (DtkColor, DtkColor) {
    match p.color_type {
        theme::ColorType::Dark => (rgb8(FD_ACCEPT_TOP_DARK), rgb8(FD_ACCEPT_BOTTOM_DARK)),
        _ => (rgb8(FD_ACCEPT_TOP_LIGHT), rgb8(FD_ACCEPT_BOTTOM_LIGHT)),
    }
}

/// 顶窗/卡片边框色（9% 前景）。
pub fn file_dialog_border(p: &Palette) -> DtkColor {
    crate::window::fg_overlay(p, 0.09)
}

/// 页脚/侧栏分隔线（T57 实测 4% 前景：页脚线 242 on 251、侧栏组线 241/243）。
pub fn file_dialog_separator(p: &Palette) -> DtkColor {
    crate::window::fg_overlay(p, 0.04)
}

fn fd_button_top(p: &Palette) -> DtkColor {
    file_dialog_button_colors(p).0
}

fn fd_button_bottom(p: &Palette) -> DtkColor {
    file_dialog_button_colors(p).1
}

/// 选中项底（Highlight 12%）。
pub fn file_dialog_selection_bg(p: &Palette) -> DtkColor {
    let mut c = file_dialog_selected_color(p);
    c.a = 0.12;
    c
}

/// 滑杆轨道色（激活蓝 / 未激活 40% 前景）。
pub fn file_dialog_slider_track(p: &Palette, active: bool) -> DtkColor {
    if active {
        file_dialog_selected_color(p)
    } else {
        // T57：灰条最暗 196/197 on 252 → 22% 前景。
        crate::window::fg_overlay(p, 0.22)
    }
}

// ---------------------------------------------------------------------------
// 矩形与布局（纯函数，供测试与渲染共用）
// ---------------------------------------------------------------------------

/// 卡片坐标矩形（左上原点，未乘 scale 的调用方自行换算）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl DialogRect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    fn scaled(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.w * s, self.h * s)
    }
}

/// 文件对话框布局（全部已乘 `scale`）。
#[derive(Clone, Debug, PartialEq)]
pub struct FileDialogMetrics {
    pub scale: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
    /// 工具条（含底色）。
    pub toolbar: DialogRect,
    /// 工具条下方的阴影渐变层。
    pub toolbar_shadow: DialogRect,
    /// 侧栏。
    pub sidebar: DialogRect,
    /// 内容区（可滚动的文件视图）。
    pub content: DialogRect,
    /// 页脚。
    pub footer: DialogRect,
    /// 计数行（含底部分隔线）。
    pub count_row: DialogRect,
    /// 标题行。
    pub title_row: DialogRect,
    /// 名称标签区。
    pub name_label: DialogRect,
    /// 名称编辑框。
    pub name_edit: DialogRect,
    /// 清除圆钮。
    pub clear: DialogRect,
    /// 取消钮。
    pub cancel: DialogRect,
    /// 确定/保存钮。
    pub accept: DialogRect,
    /// 格式标签（无过滤时为 None）。
    pub format_label: Option<DialogRect>,
    /// 格式下拉（无过滤时为 None）。
    pub format_box: Option<DialogRect>,
    /// home 钮。
    pub home: DialogRect,
    /// 返回/前进胶囊。
    pub nav: DialogRect,
    /// 缩放滑杆。
    pub slider: DialogRect,
    /// 侧栏行高。
    pub sidebar_item_height: f64,
    /// 侧栏列表顶。
    pub sidebar_list_top: f64,
    /// 卡片宽/高。
    pub card_w: f64,
    pub card_h: f64,
    /// 卡片间距。
    pub card_gap_x: f64,
    pub card_gap_y: f64,
    /// 网格边距。
    pub grid_padding: f64,
    /// 是否有格式行。
    pub has_filters: bool,
}

/// 计算布局。`scale` 为预览缩放（1.0 = native 1074×658）。
pub fn file_dialog_metrics(scale: f64, has_filters: bool) -> FileDialogMetrics {
    let s = scale.max(0.05);
    let footer_h = FD_FOOTER_TOP_LINE
        + FD_COUNT_ROW_HEIGHT
        + FD_TITLE_ROW_HEIGHT
        + FD_ROW_HEIGHT
        + if has_filters { FD_FORMAT_GAP + FD_ROW_HEIGHT } else { 0.0 }
        + FD_FOOTER_BOTTOM_PAD;
    let footer_top = FD_HEIGHT - footer_h;
    let count_y = footer_top + FD_FOOTER_TOP_LINE;
    let title_y = count_y + FD_COUNT_ROW_HEIGHT;
    let row_y = title_y + FD_TITLE_ROW_HEIGHT;
    let format_y = row_y + FD_ROW_HEIGHT + FD_FORMAT_GAP;

    let accept_x = FD_WIDTH - FD_FOOTER_RIGHT_PAD - FD_ACCEPT_WIDTH;
    let cancel_x = accept_x - FD_BUTTON_GAP - FD_CANCEL_WIDTH;
    let edit_x = FD_NAME_LABEL_LEFT + FD_NAME_LABEL_WIDTH;
    // 无格式行：取消/保存在名称行并排，编辑框止于取消钮左侧（_1.png）。
    // 有格式行：取消在名称行、保存在格式行，二者同列靠右，编辑框/格式框
    // 一直延伸到按钮列左侧（_2.png：输入 103..918、按钮 930..1084）。
    let (edit_w, cancel_rect, accept_rect) = if has_filters {
        let width = accept_x - FD_EDIT_CANCEL_GAP - edit_x;
        (
            width,
            DialogRect::new(accept_x, row_y, FD_ACCEPT_WIDTH, FD_ROW_HEIGHT),
            DialogRect::new(accept_x, format_y, FD_ACCEPT_WIDTH, FD_ROW_HEIGHT),
        )
    } else {
        (
            cancel_x - FD_EDIT_CANCEL_GAP - edit_x,
            DialogRect::new(cancel_x, row_y, FD_CANCEL_WIDTH, FD_ROW_HEIGHT),
            DialogRect::new(accept_x, row_y, FD_ACCEPT_WIDTH, FD_ROW_HEIGHT),
        )
    };
    let clear_x = edit_x + edit_w - FD_CLEAR_RIGHT - FD_CLEAR_SIZE;
    let clear_y = row_y + (FD_ROW_HEIGHT - FD_CLEAR_SIZE) / 2.0;
    let slider_x = FD_WIDTH - FD_SLIDER_RIGHT - FD_SLIDER_WIDTH;
    let slider_y = count_y + (FD_COUNT_ROW_HEIGHT - FD_SLIDER_HEIGHT) / 2.0;
    let content_h = footer_top - FD_TOOLBAR_HEIGHT;

    let (hx, hy, hw, hh) = FD_HOME_RECT;
    let (nx, ny, nw, nh) = FD_NAV_RECT;

    FileDialogMetrics {
        scale: s,
        width: FD_WIDTH * s,
        height: FD_HEIGHT * s,
        radius: FD_RADIUS * s,
        toolbar: DialogRect::new(0.0, 0.0, FD_WIDTH, FD_TOOLBAR_HEIGHT).scaled(s),
        toolbar_shadow: DialogRect::new(
            0.0,
            FD_TOOLBAR_HEIGHT,
            FD_WIDTH,
            FD_TOOLBAR_SHADOW_HEIGHT,
        )
        .scaled(s),
        sidebar: DialogRect::new(0.0, FD_TOOLBAR_HEIGHT, FD_SIDEBAR_WIDTH, content_h).scaled(s),
        content: DialogRect::new(
            FD_SIDEBAR_WIDTH,
            FD_TOOLBAR_HEIGHT,
            FD_WIDTH - FD_SIDEBAR_WIDTH,
            content_h,
        )
        .scaled(s),
        footer: DialogRect::new(0.0, footer_top, FD_WIDTH, footer_h).scaled(s),
        count_row: DialogRect::new(0.0, count_y, FD_WIDTH, FD_COUNT_ROW_HEIGHT).scaled(s),
        title_row: DialogRect::new(0.0, title_y, FD_WIDTH, FD_TITLE_ROW_HEIGHT).scaled(s),
        name_label: DialogRect::new(FD_NAME_LABEL_LEFT, row_y, FD_NAME_LABEL_WIDTH, FD_ROW_HEIGHT)
            .scaled(s),
        name_edit: DialogRect::new(edit_x, row_y, edit_w, FD_ROW_HEIGHT).scaled(s),
        clear: DialogRect::new(clear_x, clear_y, FD_CLEAR_SIZE, FD_CLEAR_SIZE).scaled(s),
        cancel: cancel_rect.scaled(s),
        accept: accept_rect.scaled(s),
        format_label: has_filters
            .then(|| DialogRect::new(FD_NAME_LABEL_LEFT, format_y, FD_NAME_LABEL_WIDTH, FD_ROW_HEIGHT))
            .map(|r| r.scaled(s)),
        format_box: has_filters
            .then(|| DialogRect::new(edit_x, format_y, edit_w, FD_ROW_HEIGHT))
            .map(|r| r.scaled(s)),
        home: DialogRect::new(hx, hy, hw, hh).scaled(s),
        nav: DialogRect::new(nx, ny, nw, nh).scaled(s),
        slider: DialogRect::new(slider_x, slider_y, FD_SLIDER_WIDTH, FD_SLIDER_HEIGHT).scaled(s),
        sidebar_item_height: FD_SIDEBAR_ITEM_HEIGHT * s,
        sidebar_list_top: FD_SIDEBAR_LIST_TOP * s,
        card_w: FD_CARD_WIDTH * s,
        card_h: FD_CARD_HEIGHT * s,
        card_gap_x: FD_CARD_GAP_X * s,
        card_gap_y: FD_CARD_GAP_Y * s,
        grid_padding: FD_GRID_PADDING * s,
        has_filters,
    }
}

/// 图标视图列数（内容区宽 → 放得下的卡片数）。
pub fn file_grid_columns(content_w: f64, pad: f64, card_w: f64, gap_x: f64) -> usize {
    let avail = content_w - 2.0 * pad;
    if avail <= 0.0 || card_w <= 0.0 {
        return 1;
    }
    (((avail + gap_x) / (card_w + gap_x)).floor() as usize).max(1)
}

/// 第 `index` 个卡片在窗口坐标中的矩形。
pub fn file_grid_card_rect(
    m: &FileDialogMetrics,
    index: usize,
    columns: usize,
) -> DialogRect {
    let columns = columns.max(1);
    let col = index % columns;
    let row = index / columns;
    DialogRect::new(
        m.content.x + m.grid_padding + col as f64 * (m.card_w + m.card_gap_x),
        m.content.y + m.grid_padding + row as f64 * (m.card_h + m.card_gap_y),
        m.card_w,
        m.card_h,
    )
}

/// 命中测试：点（窗口坐标）落在哪个卡片上。
pub fn file_grid_index_at(
    m: &FileDialogMetrics,
    columns: usize,
    entries_len: usize,
    x: f64,
    y: f64,
) -> Option<usize> {
    for i in 0..entries_len {
        if file_grid_card_rect(m, i, columns).contains(x, y) {
            return Some(i);
        }
    }
    None
}

/// 命中测试：点落在哪一行侧栏（忽略分组分隔线的净高度，与渲染一致）。
pub fn file_sidebar_index_at(m: &FileDialogMetrics, x: f64, y: f64) -> Option<usize> {
    if x < m.sidebar.x || x >= m.sidebar.right() {
        return None;
    }
    let top = m.sidebar_list_top;
    if y < top {
        return None;
    }
    for index in 0..FD_SIDEBAR_COUNT {
        let row_top = top + file_sidebar_row_offset(index) * m.scale;
        let row_bottom = row_top + m.sidebar_item_height;
        if y >= row_top && y < row_bottom {
            return Some(index);
        }
        // 组间分隔槽（回收站 / SnapDrop 之后）不属于任何行。
        if index == 8 || index == 9 {
            let gap_top = row_bottom;
            let gap_bottom = gap_top + FD_SIDEBAR_GROUP_GAP * m.scale;
            if y >= gap_top && y < gap_bottom {
                return None;
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 侧栏/视图枚举与条目模型
// ---------------------------------------------------------------------------

/// 侧栏条目（顺序 = 截图顺序）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileSidebarKey {
    Recent,
    Home,
    Desktop,
    Documents,
    Pictures,
    Videos,
    Music,
    Downloads,
    Trash,
    SnapDrop,
    Computer,
}

impl FileSidebarKey {
    /// 全部条目（截图顺序）。
    pub const ALL: [Self; FD_SIDEBAR_COUNT] = [
        Self::Recent,
        Self::Home,
        Self::Desktop,
        Self::Documents,
        Self::Pictures,
        Self::Videos,
        Self::Music,
        Self::Downloads,
        Self::Trash,
        Self::SnapDrop,
        Self::Computer,
    ];

    /// 侧栏标签 i18n key（T19）：渲染走 `widgets::i18n::t(self.label_key())`。
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Recent => "dtk.file_dialog.sidebar.recent",
            Self::Home => "dtk.file_dialog.sidebar.home",
            Self::Desktop => "dtk.file_dialog.sidebar.desktop",
            Self::Documents => "dtk.file_dialog.sidebar.documents",
            Self::Pictures => "dtk.file_dialog.sidebar.pictures",
            Self::Videos => "dtk.file_dialog.sidebar.videos",
            Self::Music => "dtk.file_dialog.sidebar.music",
            Self::Downloads => "dtk.file_dialog.sidebar.downloads",
            Self::Trash => "dtk.file_dialog.sidebar.trash",
            Self::SnapDrop => "dtk.file_dialog.sidebar.snap_drop",
            Self::Computer => "dtk.file_dialog.sidebar.computer",
        }
    }

    /// 侧栏标签（旧中文硬编码；T19 起 deprecated，渲染改走 label_key + t()）。
    #[deprecated(note = "改用 label_key() + widgets::i18n::t()；下一里程碑删除")]
    pub fn label(self) -> &'static str {
        match self {
            Self::Recent => "最近访问",
            Self::Home => "主文件夹",
            Self::Desktop => "桌面",
            Self::Documents => "文档",
            Self::Pictures => "图片",
            Self::Videos => "视频",
            Self::Music => "音乐",
            Self::Downloads => "下载",
            Self::Trash => "回收站",
            Self::SnapDrop => "SnapDrop",
            Self::Computer => "计算机",
        }
    }

    /// 条目下标。
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|k| *k == self).unwrap_or(0)
    }

    /// 由下标取条目。
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    /// 当前平台该条目是否可用（不可用项在 UI 中隐藏）。
    ///
    /// 回收站只在 Linux 有可路径化约定（XDG Trash）；Windows 回收站 /
    /// macOS 废纸篓不是普通目录，返回 `false`。其余条目全平台可用。
    pub fn is_available(self) -> bool {
        match self {
            Self::Trash => cfg!(target_os = "linux"),
            _ => true,
        }
    }

    /// 示意路径（家目录下的子目录；SnapDrop/计算机 特殊处理）。
    ///
    /// 最近访问 = 家目录（无最近记录数据源）；计算机 = `/`；
    /// SnapDrop = `~/SnapDrop`。真实路径可不存在，由调用方决定回退。
    pub fn default_path(self, home: &Path) -> PathBuf {
        match self {
            Self::Recent | Self::Home => home.to_path_buf(),
            Self::Desktop => home.join("Desktop"),
            Self::Documents => home.join("Documents"),
            Self::Pictures => home.join("Pictures"),
            Self::Videos => home.join("Videos"),
            Self::Music => home.join("Music"),
            Self::Downloads => home.join("Downloads"),
            Self::Trash => home.join(".local/share/Trash/files"),
            Self::SnapDrop => home.join("SnapDrop"),
            Self::Computer => PathBuf::from("/"),
        }
    }

    /// 是否在条目后绘制分隔线（回收站、SnapDrop 之后）。
    pub fn separator_after(self) -> bool {
        matches!(self, Self::Trash | Self::SnapDrop)
    }

    /// 实际可达路径：优先 XDG user-dirs 配置（`~/.config/user-dirs.dirs`，
    /// 中文桌面/文档等），其次家目录下的英文名，最后返回 [`Self::default_path`]。
    ///
    /// 返回 `None` 表示条目在当前平台不可用（见 [`Self::is_available`]），
    /// 调用方按「不可用」处理（侧栏隐藏/初始目录回退）。
    pub fn resolve_path(self, home: &Path) -> Option<PathBuf> {
        if !self.is_available() {
            return None;
        }
        let xdg_key = match self {
            Self::Desktop => Some("DESKTOP"),
            Self::Documents => Some("DOCUMENTS"),
            Self::Pictures => Some("PICTURES"),
            Self::Videos => Some("VIDEOS"),
            Self::Music => Some("MUSIC"),
            Self::Downloads => Some("DOWNLOAD"),
            _ => None,
        };
        if let Some(key) = xdg_key {
            if let Some(path) = xdg_user_dir(home, key) {
                if path.exists() {
                    return Some(path);
                }
            }
        }
        let primary = self.default_path(home);
        if primary.exists() {
            return Some(primary);
        }
        // 无 user-dirs 配置时的中文目录回退（deepin 中文桌面常用）。
        let localized = match self {
            Self::Desktop => Some("桌面"),
            Self::Documents => Some("文档"),
            Self::Pictures => Some("图片"),
            Self::Videos => Some("视频"),
            Self::Music => Some("音乐"),
            Self::Downloads => Some("下载"),
            _ => None,
        };
        if let Some(name) = localized {
            let path = home.join(name);
            if path.exists() {
                return Some(path);
            }
        }
        Some(primary)
    }
}

/// 读取 `~/.config/user-dirs.dirs` 中的某条 XDG 目录（如 `XDG_DESKTOP_DIR`）。
///
/// 只支持该文件的标准格式 `XDG_FOO_DIR="$HOME/目录"`；`$HOME` 展开为
/// 传入的 `home`。文件缺失/条目缺失时返回 None。
pub fn xdg_user_dir(home: &Path, key: &str) -> Option<PathBuf> {
    let text = std::fs::read_to_string(home.join(".config/user-dirs.dirs")).ok()?;
    let prefix = format!("XDG_{key}_DIR=");
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix(&prefix) else {
            continue;
        };
        let value = rest.trim().trim_matches('"');
        if value.is_empty() {
            continue;
        }
        let path = if let Some(rel) = value.strip_prefix("$HOME") {
            home.join(rel.trim_start_matches('/'))
        } else if value == "$HOME" {
            home.to_path_buf()
        } else {
            PathBuf::from(value)
        };
        return Some(path);
    }
    None
}

/// 侧栏/工具条字形（矢量线段，见 [`glyph_paths`]）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileGlyph {
    Recent,
    Home,
    Desktop,
    Documents,
    Pictures,
    Videos,
    Music,
    Downloads,
    Trash,
    SnapDrop,
    Computer,
    Search,
    Grid,
    List,
    Detail,
    Close,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    House,
    ClearX,
}

impl FileSidebarKey {
    /// 侧栏字形。
    pub fn glyph(self) -> FileGlyph {
        match self {
            Self::Recent => FileGlyph::Recent,
            Self::Home => FileGlyph::Home,
            Self::Desktop => FileGlyph::Desktop,
            Self::Documents => FileGlyph::Documents,
            Self::Pictures => FileGlyph::Pictures,
            Self::Videos => FileGlyph::Videos,
            Self::Music => FileGlyph::Music,
            Self::Downloads => FileGlyph::Downloads,
            Self::Trash => FileGlyph::Trash,
            Self::SnapDrop => FileGlyph::SnapDrop,
            Self::Computer => FileGlyph::Computer,
        }
    }
}

/// 视图模式（工具条三个图标）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileViewMode {
    /// 图标网格（截图基准）。
    #[default]
    Icon,
    /// 列表。
    List,
    /// 详情（列表 + 大小/类型列）。
    Detail,
}

impl FileViewMode {
    /// 切换到下一模式（gallery 演示用）。
    pub fn next(self) -> Self {
        match self {
            Self::Icon => Self::List,
            Self::List => Self::Detail,
            Self::Detail => Self::Icon,
        }
    }

    /// 工具条图标。
    pub fn glyph(self) -> FileGlyph {
        match self {
            Self::Icon => FileGlyph::Grid,
            Self::List => FileGlyph::List,
            Self::Detail => FileGlyph::Detail,
        }
    }
}

/// 条目种类。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileEntryKind {
    /// 目录。
    Dir,
    /// 普通文件。
    File,
}

impl FileEntryKind {
    pub fn is_dir(self) -> bool {
        self == Self::Dir
    }
}

/// 文件视图条目（由 [`scan_directory`] 生成，或调用方直接构造）。
#[derive(Clone, Debug, PartialEq)]
pub struct FileEntry {
    /// 显示名。
    pub name: SharedString,
    /// 完整路径。
    pub path: PathBuf,
    /// 种类。
    pub kind: FileEntryKind,
    /// 文件大小（目录为 0）。
    pub size: u64,
    /// DCI 图标名（主题查找链）。
    pub icon: SharedString,
}

impl FileEntry {
    /// 由路径构造条目（读元数据；失败时按文件处理、大小 0）。
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let meta = std::fs::metadata(&path).ok();
        let kind = if meta.as_ref().is_some_and(|m| m.is_dir()) {
            FileEntryKind::Dir
        } else {
            FileEntryKind::File
        };
        let size = meta.as_ref().filter(|m| m.is_file()).map(|m| m.len()).unwrap_or(0);
        let icon = SharedString::from(entry_icon_name(&name, kind));
        Self { name: name.into(), path, kind, size, icon }
    }

    /// 是否目录。
    pub fn is_dir(&self) -> bool {
        self.kind.is_dir()
    }

    /// 人类可读大小（目录返回空串）。
    pub fn display_size(&self) -> SharedString {
        if self.is_dir() {
            SharedString::default()
        } else {
            SharedString::from(format_size(self.size))
        }
    }
}

/// 条目图标名：目录按名称细分，文件按扩展名归类（与 deepin 文件管理器一致）。
pub fn entry_icon_name(name: &str, kind: FileEntryKind) -> &'static str {
    if kind.is_dir() {
        return match name {
            "Desktop" | "桌面" => "folder-desktop",
            "Documents" | "文档" => "folder-documents",
            "Downloads" | "下载" => "folder-downloads",
            "Music" | "音乐" => "folder-music",
            "Pictures" | "图片" => "folder-pictures",
            "Videos" | "视频" => "folder-videos",
            "Recent" | "最近访问" => "folder-recent",
            "Trash" | "回收站" => "user-trash",
            "SnapDrop" => "network-workgroup",
            "Computer" | "计算机" => "computer",
            _ => "folder",
        };
    }
    let ext = Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "svg" | "gif" | "bmp" | "ico" => "image-x-generic",
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" => "audio-x-generic",
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" => "video-x-generic",
        "pdf" => "application-pdf",
        "zip" | "tar" | "gz" | "xz" | "bz2" | "7z" | "rar" => "application-x-archive",
        "json" => "application-json",
        _ => "text-plain",
    }
}

/// 文件大小格式化（deepin 文件管理器风格：KB/MB/GB，一位小数去尾 0）。
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        let text = format!("{value:.1}");
        let text = text.trim_end_matches(".0");
        format!("{text} {}", UNITS[unit])
    }
}

/// 读取目录（隐藏项由 `show_hidden` 控制），返回排序后的条目。
pub fn scan_directory(path: &Path, show_hidden: bool) -> std::io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    for item in std::fs::read_dir(path)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        if !show_hidden && name.starts_with('.') {
            continue;
        }
        entries.push(FileEntry::from_path(item.path()));
    }
    sort_file_entries(&mut entries);
    Ok(entries)
}

/// 排序：目录优先，其后按名称不区分大小写。
pub fn sort_file_entries(entries: &mut [FileEntry]) {
    entries.sort_by(|a, b| {
        b.is_dir()
            .cmp(&a.is_dir())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

/// 全局通配（`*`/`?`，不区分大小写；Qt 的 nameFilters 语义简化）。
pub fn glob_match(pattern: &str, name: &str) -> bool {
    fn inner(p: &[char], n: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => {
                inner(&p[1..], n) || (!n.is_empty() && inner(p, &n[1..]))
            }
            Some('?') => !n.is_empty() && inner(&p[1..], &n[1..]),
            Some(c) => n.first().is_some_and(|nc| nc.eq_ignore_ascii_case(c)) && inner(&p[1..], &n[1..]),
        }
    }
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    inner(&p, &n)
}

/// 名称过滤（Qt nameFilter：`描述 (*.png *.jpg)` 或 `*.png *.jpg`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFilter {
    /// 显示名（下拉框文本）。
    pub label: SharedString,
    /// 通配模式。
    pub patterns: Vec<SharedString>,
}

impl FileFilter {
    /// 由 Qt 风格的 nameFilter 构造（"图片文件 (*.png *.jpg)"）。
    pub fn parse(text: &str) -> Self {
        let (label, patterns) = match text.split_once('(') {
            Some((label, rest)) => {
                let patterns = rest.trim_end_matches(')').trim();
                (label.trim().to_string(), patterns.to_string())
            }
            None => (text.trim().to_string(), text.trim().to_string()),
        };
        let patterns = patterns
            .split_whitespace()
            .filter(|p| !p.is_empty())
            // 无通配符的描述型过滤（"所有文件"）= 空模式表 = 全部匹配。
            .filter(|p| p.contains('*') || p.contains('?'))
            .map(SharedString::from)
            .collect::<Vec<_>>();
        Self { label: label.into(), patterns }
    }

    /// 名称是否匹配任一模式；空模式表 = 全部匹配。
    pub fn matches(&self, name: &str) -> bool {
        self.patterns.is_empty()
            || self.patterns.iter().any(|p| glob_match(p, name))
    }
}

/// 按过滤条件筛选条目下标（保持原顺序）。
pub fn filter_entry_indices(entries: &[FileEntry], filter: Option<&FileFilter>) -> Vec<usize> {
    match filter {
        None => (0..entries.len()).collect(),
        Some(f) => entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_dir() || f.matches(&e.name))
            .map(|(i, _)| i)
            .collect(),
    }
}

/// 计数行文本（`7项`）。
pub fn file_count_text(count: usize) -> SharedString {
    SharedString::from(format!("{count}项"))
}

/// 对话框标题（DFileDialog 的窗口标题）。
pub fn file_dialog_title(mode: FileDialogMode) -> &'static str {
    mode.title()
}

/// 名称标签文案（保存为 / 文件名 / 目录）。
pub fn file_name_label(mode: FileDialogMode) -> &'static str {
    match mode {
        FileDialogMode::OpenFile => "文件名",
        FileDialogMode::SaveFile => "保存为",
        FileDialogMode::Directory => "目录",
    }
}

/// 主按钮文案（打开 / 保存 / 选择）。
pub fn file_accept_text(mode: FileDialogMode) -> &'static str {
    match mode {
        FileDialogMode::OpenFile => "打开",
        FileDialogMode::SaveFile => "保存",
        FileDialogMode::Directory => "选择",
    }
}

/// 目录 + 文件名（空文件名返回 None）。
pub fn joined_path(dir: &Path, filename: &str) -> Option<PathBuf> {
    let name = filename.trim();
    if name.is_empty() {
        return None;
    }
    let path = Path::new(name);
    if path.is_absolute() {
        Some(path.to_path_buf())
    } else {
        Some(dir.join(path))
    }
}

/// 返回/前进历史（栈 + 当前位置；新导航截断前向）。
#[derive(Clone, Debug, PartialEq)]
pub struct FileHistory {
    entries: Vec<PathBuf>,
    index: usize,
}

impl FileHistory {
    /// 以初始目录建历史。
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { entries: vec![root.into()], index: 0 }
    }

    /// 当前目录。
    pub fn current(&self) -> Option<&Path> {
        self.entries.get(self.index).map(PathBuf::as_path)
    }

    /// 导航到新目录（截断前向历史；相同目录不重复入栈）。
    pub fn push(&mut self, path: impl Into<PathBuf>) {
        let path = path.into();
        if self.current() == Some(path.as_path()) {
            return;
        }
        self.entries.truncate(self.index + 1);
        self.entries.push(path);
        self.index = self.entries.len() - 1;
    }

    /// 返回（无历史时 None）。
    pub fn back(&mut self) -> Option<&Path> {
        if self.index == 0 {
            return None;
        }
        self.index -= 1;
        self.current()
    }

    /// 前进（无前向时 None）。
    pub fn forward(&mut self) -> Option<&Path> {
        if self.index + 1 >= self.entries.len() {
            return None;
        }
        self.index += 1;
        self.current()
    }

    /// 是否可返回/前进。
    pub fn can_back(&self) -> bool {
        self.index > 0
    }

    /// 是否可前进。
    pub fn can_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }

    /// 历史长度（测试用）。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 历史是否为空（恒 false，仅为 clippy 对称）。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

// ---------------------------------------------------------------------------
// 矢量字形（20×20 设计盒；stroke 列表 + fill 列表）
// ---------------------------------------------------------------------------

fn circle(out: &mut Vec<PathCmd>, cx: f64, cy: f64, r: f64) {
    // 四段三次贝塞尔（kappa 0.5523）。
    const K: f64 = 0.552_284_749_8;
    let k = r * K;
    out.push(PathCmd::MoveTo(cx, cy - r));
    out.push(PathCmd::CubicTo(cx + k, cy - r, cx + r, cy - k, cx + r, cy));
    out.push(PathCmd::CubicTo(cx + r, cy + k, cx + k, cy + r, cx, cy + r));
    out.push(PathCmd::CubicTo(cx - k, cy + r, cx - r, cy + k, cx - r, cy));
    out.push(PathCmd::CubicTo(cx - r, cy - k, cx - k, cy - r, cx, cy - r));
}

/// 椭圆（四段三次贝塞尔，与 Qt addEllipse 同构）。
fn ellipse(out: &mut Vec<PathCmd>, cx: f64, cy: f64, rx: f64, ry: f64) {
    const K: f64 = 0.552_284_749_8;
    let kx = rx * K;
    let ky = ry * K;
    out.push(PathCmd::MoveTo(cx, cy - ry));
    out.push(PathCmd::CubicTo(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy));
    out.push(PathCmd::CubicTo(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry));
    out.push(PathCmd::CubicTo(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy));
    out.push(PathCmd::CubicTo(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry));
}

fn polyline(out: &mut Vec<PathCmd>, pts: &[(f64, f64)]) {
    if let Some((x, y)) = pts.first() {
        out.push(PathCmd::MoveTo(*x, *y));
        for (x, y) in &pts[1..] {
            out.push(PathCmd::LineTo(*x, *y));
        }
    }
}

fn rect_path(out: &mut Vec<PathCmd>, x: f64, y: f64, w: f64, h: f64) {
    out.push(PathCmd::MoveTo(x, y));
    out.push(PathCmd::LineTo(x + w, y));
    out.push(PathCmd::LineTo(x + w, y + h));
    out.push(PathCmd::LineTo(x, y + h));
    out.push(PathCmd::Close);
}

fn rounded_rect(out: &mut Vec<PathCmd>, x: f64, y: f64, w: f64, h: f64, r: f64) {
    const K: f64 = 0.552_284_749_8;
    let k = r * K;
    out.push(PathCmd::MoveTo(x + r, y));
    out.push(PathCmd::LineTo(x + w - r, y));
    out.push(PathCmd::CubicTo(x + w - r + k, y, x + w, y + r - k, x + w, y + r));
    out.push(PathCmd::LineTo(x + w, y + h - r));
    out.push(PathCmd::CubicTo(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h));
    out.push(PathCmd::LineTo(x + r, y + h));
    out.push(PathCmd::CubicTo(x + r - k, y + h, x, y + h - r + k, x, y + h - r));
    out.push(PathCmd::LineTo(x, y + r));
    out.push(PathCmd::CubicTo(x, y + r - k, x + r - k, y, x + r, y));
    out.push(PathCmd::Close);
}

/// 字形路径：`(stroke_cmds, fill_cmds)`，坐标在 20×20 设计盒内。
///
/// 侧栏 11 个线性图标 + 工具条字形（搜索/网格/列表/详情/关闭/chevron/
/// home 白房子/清除 X）。绘制方按目标盒尺寸 `size/20` 缩放并平移。
pub fn glyph_paths(glyph: FileGlyph) -> (Vec<PathCmd>, Vec<PathCmd>) {
    let mut s = Vec::new();
    let mut f = Vec::new();
    match glyph {
        FileGlyph::Recent => {
            // 3:00 时钟（T57：golden 分针指向 3，不是 5 点方向）。
            circle(&mut s, 10.0, 10.0, 7.0);
            polyline(&mut s, &[(10.0, 10.0), (10.0, 5.4)]);
            polyline(&mut s, &[(10.0, 10.0), (14.2, 10.0)]);
        }
        FileGlyph::Home => {
            // 实心白房子（T57）：三角屋顶 + 白色主体，主体顶部开一个向下的
            // 圆拱形门洞（golden 门洞不落到底边）。
            polyline(&mut f, &[(2.7, 11.1), (18.2, 11.1), (10.45, 3.6), (2.7, 11.1)]);
            f.push(PathCmd::MoveTo(4.4, 11.1));
            f.push(PathCmd::LineTo(8.1, 11.1));
            f.push(PathCmd::LineTo(8.1, 13.1));
            f.push(PathCmd::CubicTo(8.1, 15.0, 12.8, 15.0, 12.8, 13.1));
            f.push(PathCmd::LineTo(12.8, 11.1));
            f.push(PathCmd::LineTo(16.5, 11.1));
            f.push(PathCmd::LineTo(16.5, 17.7));
            f.push(PathCmd::LineTo(4.4, 17.7));
            f.push(PathCmd::Close);
        }
        FileGlyph::Desktop => {
            // 桌面=窗口（外框 + 右侧栏分隔线 + 底部短横线），T57 实测。
            rounded_rect(&mut s, 2.7, 5.5, 14.6, 11.0, 1.2);
            polyline(&mut s, &[(15.4, 6.6), (15.4, 15.4)]);
            polyline(&mut s, &[(4.6, 13.8), (9.0, 13.8)]);
        }
        FileGlyph::Documents => {
            // 12 宽页面（T57：golden 页面 19..32，之前画窄了 3px）+ 折角 + 3 行。
            polyline(
                &mut s,
                &[(2.7, 3.6), (11.6, 3.6), (14.5, 6.5), (14.5, 17.3), (2.7, 17.3), (2.7, 3.6)],
            );
            polyline(&mut s, &[(11.6, 3.6), (11.6, 6.5), (14.5, 6.5)]);
            polyline(&mut s, &[(4.8, 9.6), (12.4, 9.6)]);
            polyline(&mut s, &[(4.8, 12.2), (12.4, 12.2)]);
            polyline(&mut s, &[(4.8, 14.8), (10.8, 14.8)]);
        }
        FileGlyph::Pictures => {
            rounded_rect(&mut s, 2.7, 4.5, 14.6, 11.9, 1.5);
            polyline(&mut s, &[(4.2, 14.6), (8.0, 10.4), (11.0, 13.4), (13.0, 11.4), (16.0, 14.6)]);
            circle(&mut s, 12.9, 8.0, 1.2);
        }
        FileGlyph::Videos => {
            // 胶片：外框 + 两条竖向分隔（两侧齿孔列）+ 中间横线（T57）。
            rounded_rect(&mut s, 2.7, 4.5, 11.8, 13.7, 1.0);
            polyline(&mut s, &[(5.9, 5.6), (5.9, 17.1)]);
            polyline(&mut s, &[(11.4, 5.6), (11.4, 17.1)]);
            polyline(&mut s, &[(3.8, 11.4), (13.5, 11.4)]);
        }
        FileGlyph::Music => {
            // 双八分音符：左低右高、两个符头、粗横梁（T57）。
            polyline(&mut s, &[(4.9, 15.6), (4.9, 5.4)]);
            polyline(&mut s, &[(14.0, 14.6), (14.0, 3.9)]);
            polyline(&mut f, &[(4.9, 4.4), (14.0, 2.9), (14.0, 5.1), (4.9, 6.6), (4.9, 4.4)]);
            circle(&mut s, 3.0, 16.1, 1.9);
            circle(&mut s, 12.1, 15.1, 1.9);
        }
        FileGlyph::Downloads => {
            // 下载=顶部四道横线 + 下方宽 V 托盘（T57：golden 19..35×371..387）。
            for y in [6.0, 8.25, 10.5, 12.75] {
                polyline(&mut s, &[(6.4, y), (13.6, y)]);
            }
            polyline(&mut s, &[(2.7, 15.0), (10.0, 19.9), (17.3, 15.0)]);
        }
        FileGlyph::Trash => {
            // 提手 / 盖线 / 桶身 / 三条竖线（T57：golden 19..33×412..428）。
            polyline(&mut s, &[(7.3, 4.4), (7.3, 6.2), (11.0, 6.2), (11.0, 4.4)]);
            polyline(&mut s, &[(2.8, 7.3), (15.4, 7.3)]);
            polyline(&mut s, &[(3.7, 7.3), (4.7, 18.9), (13.5, 18.9), (14.5, 7.3)]);
            polyline(&mut s, &[(7.3, 10.2), (7.3, 16.6)]);
            polyline(&mut s, &[(9.5, 10.2), (9.5, 16.6)]);
            polyline(&mut s, &[(11.7, 10.2), (11.7, 16.6)]);
        }
        FileGlyph::SnapDrop => {
            circle(&mut s, 10.0, 10.0, 6.8);
            circle(&mut s, 10.0, 10.0, 4.4);
            circle(&mut s, 10.0, 10.0, 2.0);
            circle(&mut f, 10.0, 10.0, 0.9);
        }
        FileGlyph::Computer => {
            rounded_rect(&mut s, 2.5, 4.0, 15.0, 9.5, 1.2);
            polyline(&mut s, &[(10.0, 13.5), (10.0, 16.5)]);
            polyline(&mut s, &[(6.5, 16.5), (13.5, 16.5)]);
        }
        FileGlyph::Search => {
            circle(&mut s, 8.6, 8.6, 5.4);
            polyline(&mut s, &[(12.6, 12.6), (16.4, 16.4)]);
        }
        FileGlyph::Grid => {
            // T57：四块 6×6、缝 2（golden 墨迹 14×14；旧 5.6+2.8 偏小）。
            let r = 1.0;
            rounded_rect(&mut f, 3.0, 3.0, 6.0, 6.0, r);
            rounded_rect(&mut f, 11.0, 3.0, 6.0, 6.0, r);
            rounded_rect(&mut f, 3.0, 11.0, 6.0, 6.0, r);
            rounded_rect(&mut f, 11.0, 11.0, 6.0, 6.0, r);
        }
        FileGlyph::List => {
            // T57：golden 是 4 条线（不是 3 条），宽 14、线距 3.67。
            for y in [4.5, 8.17, 11.83, 15.5] {
                polyline(&mut s, &[(3.3, y), (16.7, y)]);
            }
        }
        FileGlyph::Detail => {
            // T57：golden 是「顶部空心圆角框 + 两行小方块+线」，不是三行。
            rounded_rect(&mut s, 4.5, 4.0, 12.0, 6.0, 1.2);
            for y in [11.5, 15.5] {
                rect_path(&mut f, 4.5, y - 1.0, 3.0, 2.0);
                polyline(&mut s, &[(8.5, y), (16.5, y)]);
            }
        }
        FileGlyph::Close => {
            polyline(&mut s, &[(4.0, 4.0), (16.0, 16.0)]);
            polyline(&mut s, &[(16.0, 4.0), (4.0, 16.0)]);
        }
        FileGlyph::ChevronLeft => {
            polyline(&mut s, &[(12.5, 3.5), (6.5, 10.0), (12.5, 16.5)]);
        }
        FileGlyph::ChevronRight => {
            polyline(&mut s, &[(7.5, 3.5), (13.5, 10.0), (7.5, 16.5)]);
        }
        FileGlyph::ChevronDown => {
            polyline(&mut s, &[(3.5, 7.5), (10.0, 14.0), (16.5, 7.5)]);
        }
        FileGlyph::House => {
            polyline(&mut s, &[(2.5, 9.8), (10.0, 3.0), (17.5, 9.8)]);
            polyline(&mut s, &[(4.8, 9.0), (4.8, 17.0), (15.2, 17.0), (15.2, 9.0)]);
            polyline(&mut s, &[(8.2, 17.0), (8.2, 12.4), (11.8, 12.4), (11.8, 17.0)]);
        }
        FileGlyph::ClearX => {
            polyline(&mut s, &[(6.2, 6.2), (13.8, 13.8)]);
            polyline(&mut s, &[(13.8, 6.2), (6.2, 13.8)]);
        }
    }
    (s, f)
}

// ---------------------------------------------------------------------------
// FileDialog 元素
// ---------------------------------------------------------------------------

/// DFileDialog 卡面（无状态 + 回调）。
#[derive(gpui_kit::IntoElement)]
pub struct FileDialog {
    id: ElementId,
    mode: FileDialogMode,
    entries: Vec<FileEntry>,
    sidebar_index: usize,
    selected: Option<usize>,
    view: FileViewMode,
    filename: Option<gpui_kit::Entity<InputState>>,
    filters: Vec<FileFilter>,
    filter_index: usize,
    scale: f64,
    can_back: bool,
    can_forward: bool,
    on_sidebar: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
    on_select: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
    on_activate: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
    on_navigate_history: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
    on_home: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    on_close: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    on_cancel: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    on_accept: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    on_view_mode: Option<Rc<dyn Fn(FileViewMode, &mut Window, &mut App)>>,
    on_filter: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
    on_clear_filename: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    on_search: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl FileDialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            mode: FileDialogMode::OpenFile,
            entries: Vec::new(),
            sidebar_index: 1,
            selected: None,
            view: FileViewMode::Icon,
            filename: None,
            filters: Vec::new(),
            filter_index: 0,
            scale: 1.0,
            can_back: false,
            can_forward: false,
            on_sidebar: None,
            on_select: None,
            on_activate: None,
            on_navigate_history: None,
            on_home: None,
            on_close: None,
            on_cancel: None,
            on_accept: None,
            on_view_mode: None,
            on_filter: None,
            on_clear_filename: None,
            on_search: None,
        }
    }

    pub fn mode(mut self, mode: FileDialogMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn entries(mut self, entries: Vec<FileEntry>) -> Self {
        self.entries = entries;
        self
    }

    pub fn sidebar_index(mut self, index: usize) -> Self {
        self.sidebar_index = index;
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn view(mut self, view: FileViewMode) -> Self {
        self.view = view;
        self
    }

    pub fn filename_input(mut self, state: gpui_kit::Entity<InputState>) -> Self {
        self.filename = Some(state);
        self
    }

    pub fn filters(mut self, filters: Vec<FileFilter>) -> Self {
        self.filters = filters;
        self
    }

    pub fn filter_index(mut self, index: usize) -> Self {
        self.filter_index = index;
        self
    }

    pub fn scale(mut self, scale: f64) -> Self {
        self.scale = scale;
        self
    }

    /// 返回/前进可用态（调用方持有 [`FileHistory`]）。
    pub fn history_state(mut self, can_back: bool, can_forward: bool) -> Self {
        self.can_back = can_back;
        self.can_forward = can_forward;
        self
    }

    pub fn on_sidebar(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sidebar = Some(Rc::new(handler));
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_activate(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }

    /// 返回（`true`）/前进（`false`）。
    pub fn on_navigate_history(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_navigate_history = Some(Rc::new(handler));
        self
    }

    pub fn on_home(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_home = Some(Rc::new(handler));
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    pub fn on_accept(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_accept = Some(Rc::new(handler));
        self
    }

    pub fn on_view_mode(
        mut self,
        handler: impl Fn(FileViewMode, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_view_mode = Some(Rc::new(handler));
        self
    }

    pub fn on_filter(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_filter = Some(Rc::new(handler));
        self
    }

    pub fn on_clear_filename(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_clear_filename = Some(Rc::new(handler));
        self
    }

    pub fn on_search(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_search = Some(Rc::new(handler));
        self
    }

    /// native 宽（scale 后）。
    pub fn native_width(&self) -> f64 {
        FD_WIDTH * self.scale
    }

    /// native 高（scale 后）。
    pub fn native_height(&self) -> f64 {
        FD_HEIGHT * self.scale
    }
}

/// 标题色（截图近纯黑；深色用白）。
pub fn file_dialog_title_color(p: &Palette) -> DtkColor {
    match p.color_type {
        theme::ColorType::Dark => rgb8((0xFF, 0xFF, 0xFF)),
        _ => rgb8((0x00, 0x00, 0x00)),
    }
}

// ---------------------------------------------------------------------------
// 渲染辅助
// ---------------------------------------------------------------------------

/// 预览缩放后的逻辑像素：四舍五入（0.72 预览下避免 0.5 尾数被截断）。
fn fd_px(v: f64) -> Pixels {
    px(v.round() as f32)
}

/// 把 20×20 设计盒字形按 bounds 缩放绘制（描边宽度单位为像素）。
fn paint_glyph(
    bounds: gpui_kit::Bounds<Pixels>,
    glyph: FileGlyph,
    color: Hsla,
    stroke_px: f64,
    window: &mut Window,
) {
    let (strokes, fills) = glyph_paths(glyph);
    let ox = f32::from(bounds.origin.x) as f64;
    let oy = f32::from(bounds.origin.y) as f64;
    let w = f32::from(bounds.size.width) as f64;
    let h = f32::from(bounds.size.height) as f64;
    let k = w.min(h) / 20.0;
    let build = |cmds: &[PathCmd], fill: bool| -> Option<gpui_kit::Path> {
        let mut b = if fill {
            PathBuilder::fill()
        } else {
            PathBuilder::stroke(px(stroke_px.max(0.4) as f32))
        };
        for cmd in cmds {
            match *cmd {
                PathCmd::MoveTo(x, y) => {
                    b.move_to(point(px((ox + x * k) as f32), px((oy + y * k) as f32)))
                }
                PathCmd::LineTo(x, y) => {
                    b.line_to(point(px((ox + x * k) as f32), px((oy + y * k) as f32)))
                }
                PathCmd::CubicTo(c1x, c1y, c2x, c2y, ex, ey) => b.cubic_bezier_to(
                    point(px((ox + ex * k) as f32), px((oy + ey * k) as f32)),
                    point(px((ox + c1x * k) as f32), px((oy + c1y * k) as f32)),
                    point(px((ox + c2x * k) as f32), px((oy + c2y * k) as f32)),
                ),
                PathCmd::Close => b.close(),
            }
        }
        b.build().ok()
    };
    if let Some(path) = build(&fills, true) {
        window.paint_path(path, color);
    }
    if let Some(path) = build(&strokes, false) {
        window.paint_path(path, color);
    }
}

fn glyph_element(glyph: FileGlyph, size: f64, color: Hsla, stroke_px: f64) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| paint_glyph(bounds, glyph, color, stroke_px, window),
    )
    .w(fd_px(size))
    .h(fd_px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// 缩放滑杆：点线轨道 + 蓝色圆角矩形手柄（T57 对 golden 实测）。
///
/// `bounds` 是逻辑像素（gallery 0.72 预览），所有设计常量按
/// `k = bounds.w / FD_SLIDER_WIDTH` 折算，避免在预览缩放下画得过大
/// （旧实现直接用设计 px → 预览里点距 4.67、手柄宽 32 物理像素）。
/// - 轨道：1.5×6 竖条、周期 3.5px、蓝/灰分界在手柄位置；
/// - 手柄：23×29 圆角矩形 r10 `#0081FF` + 向下偏 2px 的淡蓝光晕；
/// - 旧实现的手柄用 `circle()`（CubicTo）但 `paint` 闭包丢弃 CubicTo →
///   手柄完全不绘制（T57 在 1x 截图确认）。
/// 工具条 home 钮插画（近似 golden 的旧版 bloom user-home 34×36）：
/// 白色相纸条（上缘红条）+ 白奖章（中心蓝孔 + 两条绶带）。
fn paint_home_badge(bounds: gpui_kit::Bounds<Pixels>, window: &mut Window) {
    let ox = f32::from(bounds.origin.x) as f64;
    let oy = f32::from(bounds.origin.y) as f64;
    let w = f32::from(bounds.size.width) as f64;
    let h = f32::from(bounds.size.height) as f64;
    let k = (w / 34.0).min(h / 36.0);
    let mut paint = |cmds: Vec<PathCmd>, color: Hsla| {
        if cmds.is_empty() {
            return;
        }
        let mut b = PathBuilder::fill();
        for cmd in cmds {
            match cmd {
                PathCmd::MoveTo(x, y) => {
                    b.move_to(point(px((ox + x * k) as f32), px((oy + y * k) as f32)))
                }
                PathCmd::LineTo(x, y) => {
                    b.line_to(point(px((ox + x * k) as f32), px((oy + y * k) as f32)))
                }
                PathCmd::CubicTo(c1x, c1y, c2x, c2y, ex, ey) => b.cubic_bezier_to(
                    point(px((ox + ex * k) as f32), px((oy + ey * k) as f32)),
                    point(px((ox + c1x * k) as f32), px((oy + c1y * k) as f32)),
                    point(px((ox + c2x * k) as f32), px((oy + c2y * k) as f32)),
                ),
                PathCmd::Close => b.close(),
            }
        }
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    };
    let white = DtkColor::from_rgba8(0xFF, 0xFF, 0xFF, 255).to_hsla();
    // 相纸条（白底 + 红上缘，轻微右高左低）
    let mut red = Vec::new();
    red.push(PathCmd::MoveTo(3.0, 5.6));
    red.push(PathCmd::LineTo(27.8, 2.9));
    red.push(PathCmd::LineTo(28.3, 4.5));
    red.push(PathCmd::LineTo(3.5, 7.2));
    red.push(PathCmd::Close);
    paint(red, DtkColor::from_rgba8(0xF2, 0x49, 0x5F, 255).to_hsla());
    let mut band = Vec::new();
    rounded_rect(&mut band, 3.6, 6.4, 25.4, 2.8, 1.4);
    paint(band, white);
    // 奖章：白圆 + 蓝孔 + 两条绶带
    let mut medal = Vec::new();
    circle(&mut medal, 17.0, 17.1, 4.6);
    paint(medal, white);
    let mut hole = Vec::new();
    circle(&mut hole, 17.0, 17.1, 1.25);
    paint(hole, DtkColor::from_rgba8(0x1B, 0x8B, 0xF4, 255).to_hsla());
    let mut leg_l = Vec::new();
    rect_path(&mut leg_l, 13.3, 21.3, 1.4, 3.4);
    paint(leg_l, white);
    let mut leg_r = Vec::new();
    rect_path(&mut leg_r, 18.0, 21.3, 1.4, 6.4);
    paint(leg_r, white);
}

fn paint_slider(
    bounds: gpui_kit::Bounds<Pixels>,
    ratio: f64,
    active: Hsla,
    inactive: Hsla,
    handle: Hsla,
    window: &mut Window,
) {
    let ox = f32::from(bounds.origin.x) as f64;
    let oy = f32::from(bounds.origin.y) as f64;
    let w = f32::from(bounds.size.width) as f64;
    let h = f32::from(bounds.size.height) as f64;
    let k = if w > 0.0 { w / FD_SLIDER_WIDTH } else { 1.0 };
    let cy = oy + h / 2.0;
    let hx = ox + (w * ratio.clamp(0.0, 1.0));
    let mut paint = |cmds: Vec<PathCmd>, color: Hsla| {
        if cmds.is_empty() {
            return;
        }
        let mut b = PathBuilder::fill();
        for cmd in cmds {
            match cmd {
                PathCmd::MoveTo(x, y) => b.move_to(point(px(x as f32), px(y as f32))),
                PathCmd::LineTo(x, y) => b.line_to(point(px(x as f32), px(y as f32))),
                PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => b.cubic_bezier_to(
                    point(px(x as f32), px(y as f32)),
                    point(px(c1x as f32), px(c1y as f32)),
                    point(px(c2x as f32), px(c2y as f32)),
                ),
                PathCmd::Close => b.close(),
            }
        }
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    };
    // 手柄光晕（向下的柔和蓝影：可见环峰值约 α .12，向外 3–5px 衰减）。
    let mut glow = |rx: f64, ry: f64, alpha: f32| {
        let mut c = handle;
        c.a = alpha;
        let mut cmds = Vec::new();
        ellipse(&mut cmds, hx, cy + h * 0.07, rx * k, ry * k);
        paint(cmds, c);
    };
    glow(15.0, 18.0, 0.05);
    glow(13.2, 16.2, 0.08);
    glow(12.2, 15.2, 0.12);
    // 轨道竖条（1.5 宽 / 3.5 周期 / 6 高）。手柄覆盖范围内的竖条直接画，
    // 随后被不透明手柄盖住（golden 蓝条一直画到手柄边缘）。
    let mut active_cmds = Vec::new();
    let mut inactive_cmds = Vec::new();
    let mut x = ox;
    while x + 1.5 * k <= ox + w {
        let cx = x + 0.75 * k;
        let target = if cx < hx {
            &mut active_cmds
        } else {
            &mut inactive_cmds
        };
        rect_path(target, x, cy - 3.0 * k, 1.5 * k, 6.0 * k);
        x += 3.5 * k;
    }
    paint(active_cmds, active);
    paint(inactive_cmds, inactive);
    // 手柄：23×29 圆角矩形（r10；golden 顶部/底部比椭圆更平）。
    let mut handle_cmds = Vec::new();
    rounded_rect(
        &mut handle_cmds,
        hx - 11.5 * k,
        cy - h / 2.0,
        23.0 * k,
        (29.0 * k).min(h),
        10.0 * k,
    );
    paint(handle_cmds, handle);
}

// ---------------------------------------------------------------------------
// 渲染
// ---------------------------------------------------------------------------

impl RenderOnce for FileDialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let s = self.scale;
        let m = file_dialog_metrics(s, !self.filters.is_empty());
        let id = self.id.clone();
        let text = file_dialog_text_color(&p).to_hsla();
        let text_dim = {
            let mut c = file_dialog_text_color(&p);
            c.a = 0.55;
            c.to_hsla()
        };
        let selected = self.selected;
        let view = self.view;
        let entries = self.entries.clone();
        let mode = self.mode;
        let filter_label = self
            .filters
            .get(self.filter_index.min(self.filters.len().saturating_sub(1)))
            .map(|f| f.label.clone());
        let filter_count = self.filters.len();

        // ---- 1) 内容区（可滚动文件视图）
        let cols = file_grid_columns(m.content.w, m.grid_padding, m.card_w, m.card_gap_x);
        let on_select = self.on_select.clone();
        let on_activate = self.on_activate.clone();
        let view_body = match view {
            FileViewMode::Icon => {
                let rows = entries.chunks(cols.max(1)).enumerate().map(|(row, chunk)| {
                    let cards = chunk.iter().enumerate().map(|(col, entry)| {
                        let index = row * cols + col;
                        let is_sel = selected == Some(index);
                        let icon = DtkIcon::from_theme(entry.icon.clone())
                            .size(fd_px(FD_TILE_ICON_SIZE * s));
                        let on_select = on_select.clone();
                        let on_activate = on_activate.clone();
                        let tile_bg = file_dialog_tile_bg(&p).to_hsla();
                        div()
                            .id(child_id(&id, format!("tile-{index}")))
                            .w(fd_px(m.card_w))
                            .h(fd_px(m.card_h))
                            .flex_shrink_0()
                            .relative()
                            .flex()
                            .flex_col()
                            .items_center()
                            .pt(fd_px(10.0 * s))
                            .rounded(fd_px(FD_CARD_RADIUS * s))
                            .bg(if is_sel {
                                let mut overlay = file_dialog_selected_color(&p);
                                overlay.a = 0.10;
                                blend_color(file_dialog_tile_bg(&p), overlay).to_hsla()
                            } else {
                                tile_bg
                            })
                            .when(is_sel, |d| {
                                d.border_1()
                                    .border_color(file_dialog_selected_color(&p).to_hsla())
                            })
                            .hover(|d| d.bg(file_dialog_selection_bg(&p).to_hsla()))
                            .cursor_pointer()
                            .on_click(move |e, window, cx| {
                                if e.click_count() >= 2 {
                                    if let Some(cb) = &on_activate {
                                        cb(index, window, cx);
                                    }
                                } else if let Some(cb) = &on_select {
                                    cb(index, window, cx);
                                }
                            })
                            .child(
                                div()
                                    .h(fd_px(FD_TILE_ICON_SLOT * s))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(icon),
                            )
                            .child(
                                // T57：标签绝对定位（Qt 委托把文本画在图标区下 152px，
                                // 14px 字号；flex 流 + 16px 行高会整体低 6px）。
                                div()
                                    .absolute()
                                    .left(px(0.))
                                    .right(px(0.))
                                    .top(fd_px(FD_TILE_LABEL_TOP * s))
                                    .h(fd_px(FD_TILE_LINE_HEIGHT * s))
                                    .px(fd_px(8.0 * s))
                                    .flex()
                                    .justify_center()
                                    .text_size(fd_px(FD_TILE_FONT_SIZE * s))
                                    .line_height(fd_px(FD_TILE_LINE_HEIGHT * s))
                                    .text_color(text)
                                    .text_align(TextAlign::Center)
                                    .text_ellipsis()
                                    .child(entry.name.clone()),
                            )
                            .into_any_element()
                    });
                    div()
                        .flex()
                        .flex_row()
                        .gap(fd_px(m.card_gap_x))
                        .children(cards)
                        .into_any_element()
                });
                div()
                    .flex()
                    .flex_col()
                    .gap(fd_px(m.card_gap_y))
                    .children(rows)
                    .into_any_element()
            }
            FileViewMode::List | FileViewMode::Detail => {
                let detail = view == FileViewMode::Detail;
                let rows = entries.iter().enumerate().map(|(index, entry)| {
                    let is_sel = selected == Some(index);
                    let on_select = on_select.clone();
                    let on_activate = on_activate.clone();
                    let icon = DtkIcon::from_theme(entry.icon.clone())
                        .size(fd_px(FD_LIST_ICON_SIZE * s));
                    let mut row = div()
                        .id(child_id(&id, format!("row-{index}")))
                        .h(fd_px(FD_LIST_ROW_HEIGHT * s))
                        .flex_shrink_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(fd_px(10.0 * s))
                        .px(fd_px(10.0 * s))
                        .rounded(fd_px(6.0 * s))
                        .bg(if is_sel {
                            file_dialog_selection_bg(&p).to_hsla()
                        } else {
                            gpui_kit::transparent_black()
                        })
                        .hover(|d| d.bg(file_dialog_selection_bg(&p).to_hsla()))
                        .cursor_pointer()
                        .on_click(move |e, window, cx| {
                            if e.click_count() >= 2 {
                                if let Some(cb) = &on_activate {
                                    cb(index, window, cx);
                                }
                            } else if let Some(cb) = &on_select {
                                cb(index, window, cx);
                            }
                        })
                        .child(icon)
                        .child(
                            div()
                                .flex_1()
                                .min_w(fd_px(0.0))
                                .text_size(fd_px(FD_FONT_SIZE * s))
                                .line_height(fd_px(FD_LINE_HEIGHT * s))
                                .text_color(text)
                                .text_ellipsis()
                                .child(entry.name.clone()),
                        );
                    if detail {
                        row = row
                            .child(
                                div()
                                    .w(fd_px(90.0 * s))
                                    .text_size(fd_px(13.0 * s))
                                    .text_color(text_dim)
                                    .text_align(TextAlign::Right)
                                    .child(entry.display_size()),
                            )
                            .child(
                                div()
                                    .w(fd_px(70.0 * s))
                                    .text_size(fd_px(13.0 * s))
                                    .text_color(text_dim)
                                    .text_align(TextAlign::Right)
                                    .child(if entry.is_dir() { "文件夹" } else { "文件" }),
                            );
                    }
                    row.into_any_element()
                });
                div()
                    .flex()
                    .flex_col()
                    .children(rows)
                    .into_any_element()
            }
        };

        let content_layer = div()
            .absolute()
            .left(fd_px(m.content.x))
            .top(fd_px(m.content.y))
            .w(fd_px(m.content.w))
            .h(fd_px(m.content.h))
            .bg(file_dialog_content_bg(&p).to_hsla())
            .overflow_hidden()
            .child(
                div()
                    .id(child_id(&id, "scroll"))
                    .size_full()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .p(fd_px(m.grid_padding))
                            .child(view_body),
                    ),
            );

        // ---- 2) 侧栏
        // 平台不可用条目（is_available=false）不渲染；enumerate 在过滤前做，
        // 保持 index ↔ ALL 下标稳定（命中测试/回调按下标回查）。
        let items = FileSidebarKey::ALL
            .iter()
            .enumerate()
            .filter(|(_, key)| key.is_available())
            .flat_map(|(index, key)| {
            let is_sel = index == self.sidebar_index;
            let divider = key.separator_after().then(|| {
                div()
                    .ml(fd_px(6.0 * s))
                    .w(fd_px(151.0 * s))
                    .h(px((FD_SIDEBAR_GROUP_GAP * s) as f32))
                    .flex_shrink_0()
                    .bg(file_dialog_separator(&p).to_hsla())
                    .into_any_element()
            });
            let fg = if is_sel { p.highlighted_text().to_hsla() } else { text };
            let on_sidebar = self.on_sidebar.clone();
            let item = div()
                .id(child_id(&id, format!("sidebar-{index}")))
                .ml(fd_px(FD_SIDEBAR_PILL_LEFT * s))
                .w(fd_px(FD_SIDEBAR_PILL_WIDTH * s))
                // 行高保留小数（0.72 预览里 fd_px 取整会把 42.25 压回 42）。
                .h(px((FD_SIDEBAR_ITEM_HEIGHT * s) as f32))
                .flex_shrink_0()
                .flex()
                .flex_row()
                .items_center()
                // T57：golden 行内容中心在行顶 +20（不是几何中心 +21）。
                .pb(fd_px(2.0 * s))
                .rounded(fd_px(10.0 * s))
                .bg(if is_sel {
                    file_dialog_selected_color(&p).to_hsla()
                } else {
                    gpui_kit::transparent_black()
                })
                .when(!is_sel, |d| {
                    d.hover(|d| d.bg(file_dialog_selection_bg(&p).to_hsla()))
                })
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    if let Some(cb) = &on_sidebar {
                        cb(index, window, cx);
                    }
                })
                .child(
                    div()
                        .ml(fd_px((FD_SIDEBAR_ICON_LEFT - FD_SIDEBAR_PILL_LEFT) * s))
                        .w(fd_px(FD_SIDEBAR_ICON_SIZE * s))
                        .flex()
                        .justify_center()
                        .child(glyph_element(
                            key.glyph(),
                            FD_SIDEBAR_ICON_SIZE * s,
                            fg,
                            1.4 * s,
                        )),
                )
                .child(
                    div()
                        .ml(fd_px(
                            (FD_SIDEBAR_TEXT_LEFT
                                - FD_SIDEBAR_ICON_LEFT
                                - FD_SIDEBAR_ICON_SIZE) * s,
                        ))
                        .text_size(fd_px(FD_SIDEBAR_FONT_SIZE * s))
                        .line_height(fd_px(FD_LINE_HEIGHT * s))
                        .text_color(fg)
                        .child(crate::i18n::t(key.label_key())),
                )
                .into_any_element();
            std::iter::once(item).chain(divider)
        });

        let sidebar_layer = div()
            .absolute()
            .left(fd_px(m.sidebar.x))
            .top(fd_px(m.sidebar.y))
            .w(fd_px(m.sidebar.w))
            .h(fd_px(m.sidebar.h))
            .bg(file_dialog_sidebar_bg(&p).to_hsla())
            .overflow_hidden()
            .flex()
            .flex_col()
            .pt(fd_px((m.sidebar_list_top - FD_TOOLBAR_HEIGHT * s).max(0.0)))
            .children(items);

        // ---- 3) 阴影层
        // T57：file dialog 的 DShadowLine 比标题栏阴影浅——工具条下缘峰值
        // 242 on 248（α≈.024 = .03×.8）、侧栏右缘峰值 244（α≈.016 = .03×.55）。
        let shadow_alpha = |scale: f64| -> f64 {
            let base = match p.color_type {
                theme::ColorType::Dark => crate::window::TITLEBAR_SHADOW_ALPHA_DARK,
                _ => crate::window::TITLEBAR_SHADOW_ALPHA_LIGHT,
            };
            base * scale
        };
        let shadow_stop = |alpha: f64| {
            let mut c = DtkColor::from_rgba8(0x00, 0x00, 0x00, 255);
            c.a = alpha;
            linear_color_stop(c.to_hsla(), 0.0)
        };
        let shadow_end = |_alpha: f64| {
            let mut c = DtkColor::from_rgba8(0x00, 0x00, 0x00, 255);
            c.a = 0.0;
            linear_color_stop(c.to_hsla(), 1.0)
        };
        let shadow_layer = div()
            .absolute()
            .left(fd_px(m.toolbar_shadow.x))
            .top(fd_px(m.toolbar_shadow.y))
            .w(fd_px(m.toolbar_shadow.w))
            .h(fd_px(m.toolbar_shadow.h))
            .bg(linear_gradient(
                180.0,
                shadow_stop(shadow_alpha(0.8)),
                shadow_end(0.0),
            ));
        // 侧栏右缘的竖向阴影（内容区左 20px）。
        let side_shadow_layer = div()
            .absolute()
            .left(fd_px(m.content.x))
            .top(fd_px(m.content.y))
            .w(fd_px(20.0 * s))
            .h(fd_px(m.content.h))
            .bg(linear_gradient(
                90.0,
                shadow_stop(shadow_alpha(0.55)),
                shadow_end(0.0),
            ));

        // ---- 4) 页脚
        let on_home = self.on_home.clone();
        let on_back = self.on_navigate_history.clone();
        let on_cancel = self.on_cancel.clone();
        let on_accept = self.on_accept.clone();
        let on_close = self.on_close.clone();
        let on_view_mode = self.on_view_mode.clone();
        let on_filter = self.on_filter.clone();
        let on_clear = self.on_clear_filename.clone();
        let on_search = self.on_search.clone();

        let accept_colors = file_dialog_accept_colors(&p);
        let can_back = self.can_back;
        let can_forward = self.can_forward;

        let mut footer = div()
            .absolute()
            .left(fd_px(m.footer.x))
            .top(fd_px(m.footer.y))
            .w(fd_px(m.footer.w))
            .h(fd_px(m.footer.h))
            .bg(file_dialog_footer_bg(&p).to_hsla())
            .child(
                // 顶部分隔线
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .w_full()
                    .h(fd_px(FD_FOOTER_TOP_LINE * s))
                    .bg(file_dialog_separator(&p).to_hsla()),
            )
            // 计数行
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(fd_px(m.count_row.y - m.footer.y))
                    .w_full()
                    .h(fd_px(m.count_row.h))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(fd_px(FD_COUNT_FONT_SIZE * s))
                    .text_color(text)
                    .child(file_count_text(entries.len()))
                    .child(
                        div()
                            .absolute()
                            .right(fd_px(FD_SLIDER_RIGHT * s))
                            .top(fd_px((m.count_row.h - m.slider.h) / 2.0))
                            .w(fd_px(m.slider.w))
                            .h(fd_px(m.slider.h))
                            .child({
                                let slider_p = p.clone();
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, _| {
                                        paint_slider(
                                            bounds,
                                            FD_SLIDER_RATIO,
                                            file_dialog_slider_track(&slider_p, true).to_hsla(),
                                            file_dialog_slider_track(&slider_p, false).to_hsla(),
                                            file_dialog_selected_color(&slider_p).to_hsla(),
                                            window,
                                        )
                                    },
                                )
                                .w(fd_px(m.slider.w))
                                .h(fd_px(m.slider.h))
                            }),
                    )
                    .child(
                        // 计数行底部分隔线
                        div()
                            .absolute()
                            .left(px(0.))
                            .bottom(px(0.))
                            .w_full()
                            .h(fd_px(1.0 * s))
                            .bg(file_dialog_separator(&p).to_hsla()),
                    ),
            )
            // 标题行
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(fd_px(m.title_row.y - m.footer.y))
                    .w_full()
                    .h(fd_px(m.title_row.h))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(fd_px(FD_TITLE_FONT_SIZE * s))
                    .font_weight(FontWeight::BOLD)
                    .line_height(fd_px(26.0 * s))
                    .text_color(file_dialog_title_color(&p).to_hsla())
                    .child(file_dialog_title(mode)),
            )
            // 名称标签
            .child(
                div()
                    .absolute()
                    .left(fd_px(m.name_label.x))
                    .top(fd_px(m.name_label.y - m.footer.y))
                    .w(fd_px(m.name_label.w))
                    .h(fd_px(m.name_label.h))
                    .flex()
                    .items_center()
                    .text_size(fd_px(FD_FONT_SIZE * s))
                    .text_color(text)
                    .child(file_name_label(mode)),
            )
            // 名称编辑框
            .child(
                div()
                    .absolute()
                    .left(fd_px(m.name_edit.x))
                    .top(fd_px(m.name_edit.y - m.footer.y))
                    .w(fd_px(m.name_edit.w))
                    .h(fd_px(m.name_edit.h))
                    .rounded(fd_px(8.0 * s))
                    .bg(file_dialog_edit_bg(&p).to_hsla())
                    .flex()
                    .items_center()
                    .pr(fd_px((FD_CLEAR_RIGHT + FD_CLEAR_SIZE + 8.0) * s))
                    .overflow_hidden()
                    .child(match &self.filename {
                        Some(state) => Input::new(state)
                            .appearance(false)
                            .bordered(false)
                            .text_size(fd_px(FD_FONT_SIZE * s))
                            .text_color(text)
                            .w_full()
                            .h_full()
                            .into_any_element(),
                        None => div()
                            .text_size(fd_px(FD_FONT_SIZE * s))
                            .text_color(text)
                            .child("deepin_V20.jpg")
                            .into_any_element(),
                    }),
            )
            // 清除圆钮
            .child({
                let on_clear = on_clear.clone();
                div()
                    .id(child_id(&id, "clear-name"))
                    .absolute()
                    .left(fd_px(m.clear.x))
                    .top(fd_px(m.clear.y - m.footer.y))
                    .size(fd_px(m.clear.w))
                    .rounded_full()
                    .bg(file_dialog_clear_circle(&p).to_hsla())
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.bg(file_dialog_button_bg(&p).to_hsla()))
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = &on_clear {
                            cb(window, cx);
                        }
                    })
                    .child(glyph_element(
                        FileGlyph::ClearX,
                        24.0 * s,
                        DtkColor::from_rgba8(0x80, 0x80, 0x80, 255).to_hsla(),
                        1.6 * s,
                    ))
            })
            // 取消
            .child({
                let on_cancel = on_cancel.clone();
                div()
                    .id(child_id(&id, "cancel"))
                    .absolute()
                    .left(fd_px(m.cancel.x))
                    .top(fd_px(m.cancel.y - m.footer.y))
                    .w(fd_px(m.cancel.w))
                    .h(fd_px(m.cancel.h))
                    .rounded(fd_px(8.0 * s))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(fd_button_top(&p).to_hsla(), 0.0),
                        linear_color_stop(fd_button_bottom(&p).to_hsla(), 1.0),
                    ))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(fd_px(FD_FONT_SIZE * s))
                    .text_color(text)
                    .cursor_pointer()
                    .hover(|d| d.bg(crate::window::fg_overlay(&p, 0.10).to_hsla()))
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = &on_cancel {
                            cb(window, cx);
                        }
                    })
                    .child("取消")
            })
            // 确定/保存
            .child({
                let on_accept = on_accept.clone();
                div()
                    .id(child_id(&id, "accept"))
                    .absolute()
                    .left(fd_px(m.accept.x))
                    .top(fd_px(m.accept.y - m.footer.y))
                    .w(fd_px(m.accept.w))
                    .h(fd_px(m.accept.h))
                    .rounded(fd_px(8.0 * s))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(accept_colors.0.to_hsla(), 0.0),
                        linear_color_stop(accept_colors.1.to_hsla(), 1.0),
                    ))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(fd_px(FD_FONT_SIZE * s))
                    .text_color(p.highlighted_text().to_hsla())
                    .cursor_pointer()
                    .hover(|d| d.bg(linear_gradient(
                        180.0,
                        linear_color_stop(accept_colors.1.to_hsla(), 0.0),
                        linear_color_stop(accept_colors.0.to_hsla(), 1.0),
                    )))
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = &on_accept {
                            cb(window, cx);
                        }
                    })
                    .child(file_accept_text(mode))
            });

        // 格式行（可选）
        if let (Some(fmt_label), Some(fmt_box)) = (m.format_label, m.format_box) {
            let label = filter_label.unwrap_or_default();
            let on_filter = on_filter.clone();
            let next = if filter_count > 0 {
                (self.filter_index + 1) % filter_count
            } else {
                0
            };
            footer = footer
                .child(
                    div()
                        .absolute()
                        .left(fd_px(fmt_label.x))
                        .top(fd_px(fmt_label.y - m.footer.y))
                        .w(fd_px(fmt_label.w))
                        .h(fd_px(fmt_label.h))
                        .flex()
                        .items_center()
                        .text_size(fd_px(FD_FONT_SIZE * s))
                        .text_color(text)
                        .child("格式"),
                )
                .child(
                    div()
                        .id(child_id(&id, "filter"))
                        .absolute()
                        .left(fd_px(fmt_box.x))
                        .top(fd_px(fmt_box.y - m.footer.y))
                        .w(fd_px(fmt_box.w))
                        .h(fd_px(fmt_box.h))
                        .rounded(fd_px(8.0 * s))
                        .bg(file_dialog_edit_bg(&p).to_hsla())
                        .flex()
                        .items_center()
                        .justify_between()
                        .pl(fd_px(FD_EDIT_TEXT_PADDING * s))
                        .pr(fd_px(14.0 * s))
                        .cursor_pointer()
                        .hover(|d| d.bg(file_dialog_selection_bg(&p).to_hsla()))
                        .on_click(move |_, window, cx| {
                            if let Some(cb) = &on_filter {
                                cb(next, window, cx);
                            }
                        })
                        .child(
                            div()
                                .text_size(fd_px(FD_FONT_SIZE * s))
                                .text_color(text)
                                .text_ellipsis()
                                .child(label),
                        )
                        .child(glyph_element(
                            FileGlyph::ChevronDown,
                            14.0 * s,
                            text,
                            1.3 * s,
                        )),
                );
        }

        // ---- 5) 工具条
        let mut toolbar = div()
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w(fd_px(m.toolbar.w))
            .h(fd_px(m.toolbar.h))
            .bg(file_dialog_chrome_bg(&p).to_hsla())
            .child({
                // home 钮：主题 `user-home` DCI 图标（蓝色文件夹钥匙孔，36×36）；
                // T57：旧实现的「蓝渐变方块 + 白房子折线」与 golden 外观不符。
                let on_home = on_home.clone();
                div()
                    .id(child_id(&id, "home"))
                    .absolute()
                    .left(fd_px(m.home.x))
                    .top(fd_px(m.home.y))
                    .w(fd_px(m.home.w))
                    .h(fd_px(m.home.h))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.opacity(0.92))
                    .on_click(move |_, window, cx| {
                        if let Some(cb) = &on_home {
                            cb(window, cx);
                        }
                    })
                    .child(
                        // T57：golden 的 home 插画（蓝渐变文件夹 + 白色相纸条
                        // + 白奖章）来自旧版 bloom user-home，本机主题已改版 →
                        // 手绘近似（渐变底 + canvas 画白条/奖章）。
                        div()
                            .relative()
                            .w(fd_px(m.home.w - 2.0 * s))
                            .h(fd_px(m.home.h))
                            .rounded(fd_px(7.0 * s))
                            .bg(linear_gradient(
                                180.0,
                                linear_color_stop(
                                    DtkColor::from_rgba8(0x0F, 0xA8, 0xFF, 255).to_hsla(),
                                    0.0,
                                ),
                                linear_color_stop(
                                    DtkColor::from_rgba8(0x11, 0x73, 0xF2, 255).to_hsla(),
                                    1.0,
                                ),
                            ))
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, _| paint_home_badge(bounds, window),
                                )
                                .size_full(),
                            ),
                    )
            })
            .child({
                // 返回/前进胶囊
                let back_color = if can_back { text } else { text_dim };
                let forward_color = if can_forward { text } else { text_dim };
                let on_back = on_back.clone();
                div()
                    .absolute()
                    .left(fd_px(m.nav.x))
                    .top(fd_px(m.nav.y))
                    .w(fd_px(m.nav.w))
                    .h(fd_px(m.nav.h))
                    // T57：胶囊 = 高/2 圆角（golden 两端半圆），底色 Light→Dark 渐变。
                    .rounded(fd_px(m.nav.h * 0.5))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(fd_button_top(&p).to_hsla(), 0.0),
                        linear_color_stop(fd_button_bottom(&p).to_hsla(), 1.0),
                    ))
                    .flex()
                    .flex_row()
                    .child(
                        div()
                            .id(child_id(&id, "back"))
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(fd_px(10.0 * s))
                            .cursor_pointer()
                            .hover(|d| d.bg(file_dialog_selection_bg(&p).to_hsla()))
                            .on_click({
                                let on_back = on_back.clone();
                                move |_, window, cx| {
                                    if let Some(cb) = &on_back {
                                        cb(true, window, cx);
                                    }
                                }
                            })
                            .child(glyph_element(
                                FileGlyph::ChevronLeft,
                                19.0 * s,
                                back_color,
                                1.6 * s,
                            )),
                    )
                    .child(
                        div()
                            .id(child_id(&id, "forward"))
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(fd_px(10.0 * s))
                            .cursor_pointer()
                            .hover(|d| d.bg(file_dialog_selection_bg(&p).to_hsla()))
                            .on_click(move |_, window, cx| {
                                if let Some(cb) = &on_back {
                                    cb(false, window, cx);
                                }
                            })
                            .child(glyph_element(
                                FileGlyph::ChevronRight,
                                19.0 * s,
                                forward_color,
                                1.6 * s,
                            )),
                    )
            });

        // 右侧图标钮：搜索 / 图标 / 列表 / 详情 / 关闭
        let tool_specs: [(FileGlyph, Option<Rc<dyn Fn(&mut Window, &mut App)>>); 5] = [
            (FileGlyph::Search, on_search.clone()),
            (FileGlyph::Grid, None),
            (FileGlyph::List, None),
            (FileGlyph::Detail, None),
            (FileGlyph::Close, on_close.clone()),
        ];
        for (i, (glyph, cb)) in tool_specs.into_iter().enumerate() {
            let center_x = FD_TOOL_ICON_CENTERS[i];
            let icon_size = FD_TOOL_ICON_SIZES[i] * s;
            let color = if i >= 1 && i <= 3 && view.glyph() == glyph {
                file_dialog_selected_color(&p).to_hsla()
            } else {
                text
            };
            let on_view_mode = on_view_mode.clone();
            let box_size = 32.0 * s;
            let button = div()
                .id(child_id(&id, format!("tool-{i}")))
                .absolute()
                .left(fd_px(center_x * s - box_size / 2.0))
                .top(fd_px(FD_TOOL_ICON_CENTER_Y * s - box_size / 2.0))
                .size(fd_px(box_size))
                .rounded(fd_px(6.0 * s))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(file_dialog_selection_bg(&p).to_hsla()))
                .on_click(move |_, window, cx| {
                    let target = match i {
                        1 => Some(FileViewMode::Icon),
                        2 => Some(FileViewMode::List),
                        3 => Some(FileViewMode::Detail),
                        _ => None,
                    };
                    if let Some(mode) = target {
                        if let Some(cb) = &on_view_mode {
                            cb(mode, window, cx);
                        }
                    } else if let Some(cb) = &cb {
                        cb(window, cx);
                    }
                })
                .child(glyph_element(
                    glyph,
                    icon_size,
                    color,
                    if i == 4 { 1.9 * s } else { 1.7 * s },
                ));
            toolbar = toolbar.child(button);
        }

        // ---- 组装
        // T57：golden 窗口无可见 1px 描边（边缘只是白色圆角面与投影的抗锯齿），
        // 旧实现的 9% 前景边框把内部内容整体内缩了 1px。
        div()
            .id(id)
            .relative()
            .w(fd_px(m.width))
            .h(fd_px(m.height))
            .rounded(fd_px(m.radius))
            .overflow_hidden()
            .bg(file_dialog_sidebar_bg(&p).to_hsla())
            .text_color(text)
            .child(content_layer)
            .child(sidebar_layer)
            .child(side_shadow_layer)
            .child(shadow_layer)
            .child(footer)
            .child(toolbar)
    }
}

// ---------------------------------------------------------------------------
// 测试（对齐截图测量 + 纯逻辑行为）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use theme::palette::standard_palette;

    fn palette(dark: bool) -> Palette {
        standard_palette(if dark {
            theme::ColorType::Dark
        } else {
            theme::ColorType::Light
        })
    }

    #[test]
    fn filedialog_metrics_match_golden_screenshot() {
        // DFileDialog_1.png（1116×702，含 21px 阴影边）→ 内容 1074×658。
        let m = file_dialog_metrics(1.0, false);
        assert_eq!((m.width, m.height, m.radius), (1074.0, 658.0, 18.0));
        // 工具条 58 + 20px 阴影；侧栏 163.5。
        assert_eq!((m.toolbar.h, m.toolbar_shadow.h), (58.0, 20.0));
        assert_eq!(m.sidebar.w, 163.5);
        assert_eq!((m.content.x, m.content.y), (163.5, 58.0));
        // 页脚：1 + 35 + 53 + 42 + 12 = 143，顶 515。
        assert_eq!(m.footer.h, 143.0);
        assert!((m.footer.y - 515.0).abs() < 1e-9);
        // 计数行 35 / 标题行 53 / 名称行 42。
        assert_eq!((m.count_row.h, m.title_row.h), (35.0, 53.0));
        assert_eq!(m.name_label.x, 13.5);
        // 名称编辑框 82.5..732；取消 746..897；保存 909..1063。
        assert_eq!(m.name_edit.x, 82.5);
        assert_eq!(m.name_edit.w, 649.5);
        assert_eq!((m.cancel.x, m.cancel.w), (746.0, 151.0));
        assert_eq!((m.accept.x, m.accept.w), (909.0, 154.0));
        assert_eq!(m.accept.y, 604.0);
        // 清除圆钮 26，右距 7。
        assert_eq!(m.clear.w, 26.0);
        assert!((m.clear.right() - (m.name_edit.right() - 7.0)).abs() < 1e-9);
        // 无格式行。
        assert!(m.format_box.is_none());
        // home 36×36@ (12,11)；返回/前进胶囊 86×42@ (68,8)。
        assert_eq!((m.home.x, m.home.y, m.home.w, m.home.h), (12.0, 11.0, 36.0, 36.0));
        assert_eq!((m.nav.x, m.nav.y, m.nav.w, m.nav.h), (68.0, 8.0, 86.0, 42.0));
        // 滑杆 143×29，右距 18。
        assert_eq!((m.slider.w, m.slider.h), (143.0, 29.0));
        assert!((m.slider.right() - (1074.0 - 18.0)).abs() < 1e-9);
    }

    #[test]
    fn filedialog_metrics_filter_row_shifts_footer() {
        // DFileDialog_2.png：追加 12 + 42 的格式行，页脚整体上移；
        // 取消/保存改为按钮列上下堆叠（930..1084），输入框加宽到 918。
        let m = file_dialog_metrics(1.0, true);
        assert!(m.has_filters);
        assert_eq!(m.footer.h, 143.0 + 54.0);
        assert!((m.footer.y - (658.0 - 197.0)).abs() < 1e-9);
        let f = m.format_box.expect("format box");
        assert_eq!((f.x, f.y, f.h), (82.5, 604.0, 42.0));
        assert!((f.w - 812.5).abs() < 1e-9);
        assert_eq!(m.name_edit.y, 550.0);
        assert!((m.name_edit.w - 812.5).abs() < 1e-9);
        // _2.png：按钮列 x=909、宽 154；取消在名称行、保存在格式行。
        assert_eq!((m.cancel.x, m.cancel.y, m.cancel.w), (909.0, 550.0, 154.0));
        assert_eq!((m.accept.x, m.accept.y, m.accept.w), (909.0, 604.0, 154.0));
        // 清除钮跟随加宽后的编辑框右缘。
        assert!((m.clear.right() - (m.name_edit.right() - 7.0)).abs() < 1e-9);
        let l = m.format_label.expect("format label");
        assert_eq!((l.x, l.y), (13.5, 604.0));
        // 内容区变矮 54。
        let plain = file_dialog_metrics(1.0, false);
        assert!((plain.content.h - (m.content.h + 54.0)).abs() < 1e-9);
    }

    #[test]
    fn filedialog_metrics_scale_preview() {
        // gallery 0.72 预览（800 宽内容区里放得下）。
        let m = file_dialog_metrics(0.72, false);
        assert!((m.width - 773.28).abs() < 1e-9);
        assert!((m.height - 473.76).abs() < 1e-9);
        assert!((m.radius - 12.96).abs() < 1e-9);
        assert!((m.toolbar.h - 41.76).abs() < 1e-9);
        assert!((m.content.x - 117.72).abs() < 1e-9);
        assert!((m.name_edit.x - 59.4).abs() < 1e-9);
        assert!((m.card_w - 142.56).abs() < 1e-9);
    }

    #[test]
    fn filedialog_mode_labels() {
        assert_eq!(file_dialog_title(FileDialogMode::OpenFile), "打开文件");
        assert_eq!(file_dialog_title(FileDialogMode::SaveFile), "保存文件");
        assert_eq!(file_dialog_title(FileDialogMode::Directory), "选择目录");
        assert_eq!(file_name_label(FileDialogMode::OpenFile), "文件名");
        assert_eq!(file_name_label(FileDialogMode::SaveFile), "保存为");
        assert_eq!(file_name_label(FileDialogMode::Directory), "目录");
        assert_eq!(file_accept_text(FileDialogMode::OpenFile), "打开");
        assert_eq!(file_accept_text(FileDialogMode::SaveFile), "保存");
        assert_eq!(file_accept_text(FileDialogMode::Directory), "选择");
    }

    #[test]
    fn filedialog_count_text_matches_screenshot() {
        // 截图计数行 "7项"（无空格）。
        assert_eq!(file_count_text(7).as_ref(), "7项");
        assert_eq!(file_count_text(0).as_ref(), "0项");
    }

    #[test]
    fn filedialog_grid_columns_and_card_rects() {
        let m = file_dialog_metrics(1.0, false);
        // 内容区 910.5、边距 23.6、卡片 198 + 23.7：截图 4 列。
        assert_eq!(file_grid_columns(m.content.w, m.grid_padding, m.card_w, m.card_gap_x), 4);
        let first = file_grid_card_rect(&m, 0, 4);
        assert!((first.x - 187.1).abs() < 1e-9);
        assert!((first.y - 81.6).abs() < 1e-9);
        let fourth = file_grid_card_rect(&m, 3, 4);
        assert!((fourth.x - (187.1 + 3.0 * 221.7)).abs() < 1e-9);
        assert!(fourth.right() <= m.content.right() - m.grid_padding + 1e-9);
        // 第二行从 y=81.6+197.5+23.8=302.9 开始。
        let fifth = file_grid_card_rect(&m, 4, 4);
        assert!((fifth.y - 302.9).abs() < 1e-9);
        // 窄内容区至少 1 列。
        assert_eq!(file_grid_columns(100.0, 24.0, 197.5, 24.0), 1);
        assert_eq!(file_grid_columns(10.0, 24.0, 197.5, 24.0), 1);
    }

    #[test]
    fn filedialog_grid_hit_test() {
        let m = file_dialog_metrics(1.0, false);
        let r = file_grid_card_rect(&m, 2, 4);
        assert_eq!(
            file_grid_index_at(&m, 4, 9, r.x + r.w / 2.0, r.y + r.h / 2.0),
            Some(2)
        );
        // 卡片间隙/边距不命中。
        assert_eq!(file_grid_index_at(&m, 4, 9, r.right() - 1.0, r.y + 1.0), Some(2));
        assert_eq!(file_grid_index_at(&m, 4, 9, 100.0, 300.0), None);
        // 超出条目数不命中（第 9 项不存在）。
        assert_eq!(file_grid_index_at(&m, 4, 2, r.x + 1.0, r.y + 1.0), None);
    }

    #[test]
    fn filedialog_sidebar_hit_test() {
        let m = file_dialog_metrics(1.0, false);
        // 列表顶 62、行高 42.25。
        assert_eq!(file_sidebar_index_at(&m, 40.0, 62.0), Some(0));
        assert_eq!(file_sidebar_index_at(&m, 40.0, 104.0), Some(0));
        assert_eq!(file_sidebar_index_at(&m, 40.0, 104.3), Some(1));
        let row10_top = 62.0 + file_sidebar_row_offset(10);
        assert_eq!(file_sidebar_index_at(&m, 40.0, row10_top + 41.0), Some(10));
        // 回收站后（行 8 底 442.25）与 SnapDrop 后（行 9 底 486.5）各有 2px 分隔槽。
        assert_eq!(file_sidebar_index_at(&m, 40.0, 443.0), None);
        assert_eq!(file_sidebar_index_at(&m, 40.0, 487.0), None);
        // 列表上方 / 侧栏外 / 超出 11 项。
        assert_eq!(file_sidebar_index_at(&m, 40.0, 61.0), None);
        assert_eq!(file_sidebar_index_at(&m, 200.0, 110.0), None);
        assert_eq!(file_sidebar_index_at(&m, 40.0, row10_top + 42.25), None);
    }

    #[test]
    fn filedialog_sidebar_labels_and_paths() {
        assert_eq!(FD_SIDEBAR_COUNT, 11);
        #[allow(deprecated)]
        let labels: Vec<&str> = FileSidebarKey::ALL.iter().map(|k| k.label()).collect();
        // T19：label_key 与旧中文标签一一对应（zh-CN 值 = 旧基线）。
        assert_eq!(
            FileSidebarKey::Recent.label_key(),
            "dtk.file_dialog.sidebar.recent"
        );
        assert_eq!(
            labels,
            vec![
                "最近访问",
                "主文件夹",
                "桌面",
                "文档",
                "图片",
                "视频",
                "音乐",
                "下载",
                "回收站",
                "SnapDrop",
                "计算机"
            ]
        );
        for (i, key) in FileSidebarKey::ALL.iter().enumerate() {
            assert_eq!(key.index(), i);
            assert_eq!(FileSidebarKey::from_index(i), Some(*key));
        }
        assert_eq!(FileSidebarKey::from_index(11), None);
        let home = Path::new("/home/zero");
        assert_eq!(FileSidebarKey::Home.default_path(home), PathBuf::from("/home/zero"));
        assert_eq!(
            FileSidebarKey::Downloads.default_path(home),
            PathBuf::from("/home/zero/Downloads")
        );
        assert_eq!(FileSidebarKey::Computer.default_path(home), PathBuf::from("/"));
        assert_eq!(
            FileSidebarKey::Trash.default_path(home),
            PathBuf::from("/home/zero/.local/share/Trash/files")
        );
        // 分隔线：回收站后 / SnapDrop 后。
        assert!(FileSidebarKey::Trash.separator_after());
        assert!(FileSidebarKey::SnapDrop.separator_after());
        assert!(!FileSidebarKey::Home.separator_after());
    }

    /// T12：FileDialog 文件类型图标全部可由内嵌包解析（不依赖系统图标链）。
    #[test]
    fn file_icons_resolve() {
        // entry_icon_name 的全部映射名（目录 10 + 扩展名 8）必须在内嵌集合里。
        let dir_icons = [
            "folder-desktop", "folder-documents", "folder-downloads", "folder-music",
            "folder-pictures", "folder-videos", "folder-recent", "user-trash",
            "network-workgroup", "computer", "folder",
        ];
        let file_icons = [
            "image-x-generic", "audio-x-generic", "video-x-generic", "application-pdf",
            "application-x-archive", "application-json", "text-plain",
        ];
        let bundled = icons::bundled_icon_names();
        for name in dir_icons.iter().chain(file_icons.iter()) {
            assert!(
                bundled.binary_search(name).is_ok(),
                "FileDialog 图标 {name} 未内嵌（跨平台会渲染空盒子）"
            );
        }
        // 实际映射逐项复核：条目名 → 图标名 → 内嵌命中。
        let samples = [
            ("Desktop", true), ("文档", true), ("下载", true), ("音乐", true),
            ("图片", true), ("视频", true), ("Recent", true), ("Trash", true),
            ("SnapDrop", true), ("Computer", true), ("hello", true),
            ("a.png", false), ("b.mp3", false), ("c.mkv", false), ("d.pdf", false),
            ("e.zip", false), ("f.json", false), ("g.rs", false),
        ];
        for (name, is_dir) in samples {
            let kind = if is_dir {
                FileEntryKind::Dir
            } else {
                FileEntryKind::File
            };
            let icon = entry_icon_name(name, kind);
            assert!(
                bundled.binary_search(&icon).is_ok(),
                "{name} → {icon} 未内嵌"
            );
        }
    }

    #[test]
    fn filedialog_xdg_user_dirs_resolve_localized_names() {
        let root = std::env::temp_dir().join(format!(
            "dtk-filedialog-xdg-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(root.join("桌面")).unwrap();
        std::fs::create_dir_all(root.join(".config")).unwrap();
        std::fs::write(
            root.join(".config/user-dirs.dirs"),
            "# generated\nXDG_DESKTOP_DIR=\"$HOME/桌面\"\nXDG_DOWNLOAD_DIR=\"$HOME/下载\"\n",
        )
        .unwrap();
        assert_eq!(xdg_user_dir(&root, "DESKTOP"), Some(root.join("桌面")));
        assert_eq!(xdg_user_dir(&root, "DOWNLOAD"), Some(root.join("下载")));
        assert_eq!(xdg_user_dir(&root, "MUSIC"), None);
        assert_eq!(
            FileSidebarKey::Desktop.resolve_path(&root),
            Some(root.join("桌面"))
        );
        // 不存在的目录回退英文名（即使不存在也返回 primary）。
        assert_eq!(
            FileSidebarKey::Music.resolve_path(&root),
            Some(root.join("Music"))
        );
        assert_eq!(FileSidebarKey::Home.resolve_path(&root), Some(root.clone()));
        assert_eq!(
            FileSidebarKey::Computer.resolve_path(&root),
            Some(PathBuf::from("/"))
        );
        // 回收站：Linux 可解析，其他平台按不可用返回 None。
        assert_eq!(
            FileSidebarKey::Trash.resolve_path(&root).is_some(),
            cfg!(target_os = "linux")
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn filedialog_glyphs_are_well_formed() {
        let glyphs = [
            FileGlyph::Recent,
            FileGlyph::Home,
            FileGlyph::Desktop,
            FileGlyph::Documents,
            FileGlyph::Pictures,
            FileGlyph::Videos,
            FileGlyph::Music,
            FileGlyph::Downloads,
            FileGlyph::Trash,
            FileGlyph::SnapDrop,
            FileGlyph::Computer,
            FileGlyph::Search,
            FileGlyph::Grid,
            FileGlyph::List,
            FileGlyph::Detail,
            FileGlyph::Close,
            FileGlyph::ChevronLeft,
            FileGlyph::ChevronRight,
            FileGlyph::ChevronDown,
            FileGlyph::House,
            FileGlyph::ClearX,
        ];
        for glyph in glyphs {
            let (strokes, fills) = glyph_paths(glyph);
            assert!(
                !strokes.is_empty() || !fills.is_empty(),
                "{glyph:?} 没有路径"
            );
            for cmd in strokes.iter().chain(fills.iter()) {
                let pts: Vec<(f64, f64)> = match *cmd {
                    PathCmd::MoveTo(x, y) | PathCmd::LineTo(x, y) => vec![(x, y)],
                    PathCmd::CubicTo(a, b, c, d, e, f) => vec![(a, b), (c, d), (e, f)],
                    PathCmd::Close => vec![],
                };
                for (x, y) in pts {
                    assert!(
                        (-0.5..=20.5).contains(&x) && (-0.5..=20.5).contains(&y),
                        "{glyph:?} 坐标越界 ({x}, {y})"
                    );
                }
            }
        }
        // 侧栏字形映射完整。
        for key in FileSidebarKey::ALL {
            let (s, f) = glyph_paths(key.glyph());
            assert!(!s.is_empty() || !f.is_empty());
        }
    }

    #[test]
    fn filedialog_glob_match_qt_semantics() {
        assert!(glob_match("*.png", "a.png"));
        assert!(glob_match("*.png", "A.PNG"));
        assert!(!glob_match("*.png", "a.jpg"));
        assert!(glob_match("a?c.txt", "abc.txt"));
        assert!(!glob_match("a?c.txt", "ac.txt"));
        assert!(glob_match("*", "任意名称.md"));
        assert!(glob_match("image-*", "image-x-generic"));
        assert!(!glob_match("image-*", "text-plain"));
    }

    #[test]
    fn filedialog_filter_parse_and_match() {
        let f = FileFilter::parse("图片文件 (*.png *.jpg)");
        assert_eq!(f.label.as_ref(), "图片文件");
        assert_eq!(
            f.patterns.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
            vec!["*.png", "*.jpg"]
        );
        assert!(f.matches("logo.png"));
        assert!(f.matches("LOGO.JPG"));
        assert!(!f.matches("readme.txt"));
        // 无描述/无模式。
        let bare = FileFilter::parse("*.txt");
        assert_eq!(bare.label.as_ref(), "*.txt");
        assert!(bare.matches("a.txt"));
        let all = FileFilter::parse("所有文件");
        assert!(all.matches("anything"));
    }

    #[test]
    fn filedialog_filter_entries_keeps_directories() {
        let entries = vec![
            FileEntry {
                name: "docs".into(),
                path: PathBuf::from("/x/docs"),
                kind: FileEntryKind::Dir,
                size: 0,
                icon: "folder".into(),
            },
            FileEntry {
                name: "a.png".into(),
                path: PathBuf::from("/x/a.png"),
                kind: FileEntryKind::File,
                size: 10,
                icon: "image-x-generic".into(),
            },
            FileEntry {
                name: "b.txt".into(),
                path: PathBuf::from("/x/b.txt"),
                kind: FileEntryKind::File,
                size: 20,
                icon: "text-plain".into(),
            },
        ];
        let filter = FileFilter::parse("图片 (*.png)");
        assert_eq!(filter_entry_indices(&entries, Some(&filter)), vec![0, 1]);
        assert_eq!(filter_entry_indices(&entries, None), vec![0, 1, 2]);
    }

    #[test]
    fn filedialog_entry_icons_follow_theme_names() {
        assert_eq!(entry_icon_name("Desktop", FileEntryKind::Dir), "folder-desktop");
        assert_eq!(entry_icon_name("Documents", FileEntryKind::Dir), "folder-documents");
        assert_eq!(entry_icon_name("Videos", FileEntryKind::Dir), "folder-videos");
        assert_eq!(entry_icon_name("random", FileEntryKind::Dir), "folder");
        assert_eq!(entry_icon_name("a.png", FileEntryKind::File), "image-x-generic");
        assert_eq!(entry_icon_name("a.MP4", FileEntryKind::File), "video-x-generic");
        assert_eq!(entry_icon_name("a.flac", FileEntryKind::File), "audio-x-generic");
        assert_eq!(entry_icon_name("a.pdf", FileEntryKind::File), "application-pdf");
        assert_eq!(entry_icon_name("a.tar", FileEntryKind::File), "application-x-archive");
        assert_eq!(entry_icon_name("a.json", FileEntryKind::File), "application-json");
        assert_eq!(entry_icon_name("a.rs", FileEntryKind::File), "text-plain");
    }

    #[test]
    fn filedialog_format_size_units() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1024), "1 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(1024 * 1024), "1 MB");
        assert_eq!(format_size(5 * 1024 * 1024 + 512 * 1024), "5.5 MB");
        assert_eq!(format_size(200 * 1024), "200 KB");
        assert_eq!(format_size(3 * 1024 * 1024 * 1024), "3 GB");
    }

    #[test]
    fn filedialog_scan_directory_sorts_and_hides() {
        let root = std::env::temp_dir().join(format!(
            "dtk-filedialog-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(root.join("beta")).unwrap();
        std::fs::create_dir_all(root.join("Alpha")).unwrap();
        std::fs::write(root.join("b.txt"), b"hello").unwrap();
        std::fs::write(root.join("a.PNG"), b"png").unwrap();
        std::fs::write(root.join(".hidden"), b"x").unwrap();

        let entries = scan_directory(&root, false).unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_ref()).collect();
        // 目录优先（不区分大小写），其后文件；隐藏项不出现。
        assert_eq!(names, vec!["Alpha", "beta", "a.PNG", "b.txt"]);
        assert!(entries[0].is_dir());
        assert!(!entries[2].is_dir());
        assert_eq!(entries[3].size, 5);
        assert_eq!(entries[3].display_size().as_ref(), "5 B");
        assert_eq!(entries[0].display_size().as_ref(), "");

        let all = scan_directory(&root, true).unwrap();
        assert_eq!(all.len(), 5);

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn filedialog_history_back_forward_truncates() {
        let mut h = FileHistory::new("/a");
        assert_eq!(h.current(), Some(Path::new("/a")));
        assert!(!h.can_back() && !h.can_forward());
        h.push("/b");
        h.push("/c");
        assert_eq!(h.len(), 3);
        assert!(h.can_back());
        assert_eq!(h.back(), Some(Path::new("/b")));
        assert!(h.can_back() && h.can_forward());
        assert_eq!(h.forward(), Some(Path::new("/c")));
        assert_eq!(h.forward(), None);
        // 返回后新导航截断前向。
        h.back();
        h.push("/d");
        assert_eq!(h.len(), 3);
        assert!(!h.can_forward());
        assert_eq!(h.current(), Some(Path::new("/d")));
        // 相同目录不重复入栈。
        h.push("/d");
        assert_eq!(h.len(), 3);
    }

    #[test]
    fn filedialog_joined_path() {
        assert_eq!(
            joined_path(Path::new("/home/zero"), "a.txt"),
            Some(PathBuf::from("/home/zero/a.txt"))
        );
        assert_eq!(
            joined_path(Path::new("/home/zero"), "  a b.txt  "),
            Some(PathBuf::from("/home/zero/a b.txt"))
        );
        assert_eq!(
            joined_path(Path::new("/home/zero"), "/etc/hosts"),
            Some(PathBuf::from("/etc/hosts"))
        );
        assert_eq!(joined_path(Path::new("/home/zero"), "   "), None);
        assert_eq!(joined_path(Path::new("/home/zero"), ""), None);
    }

    #[test]
    fn filedialog_view_mode_cycles() {
        assert_eq!(FileViewMode::default(), FileViewMode::Icon);
        assert_eq!(FileViewMode::Icon.next(), FileViewMode::List);
        assert_eq!(FileViewMode::List.next(), FileViewMode::Detail);
        assert_eq!(FileViewMode::Detail.next(), FileViewMode::Icon);
        assert_eq!(FileViewMode::Icon.glyph(), FileGlyph::Grid);
        assert_eq!(FileViewMode::List.glyph(), FileGlyph::List);
        assert_eq!(FileViewMode::Detail.glyph(), FileGlyph::Detail);
    }

    #[test]
    fn filedialog_colors_light_and_dark() {
        let light = palette(false);
        let dark = palette(true);
        assert_eq!(file_dialog_text_color(&light), rgb8(FD_TEXT_LIGHT));
        assert_eq!(file_dialog_text_color(&dark), rgb8(FD_TEXT_DARK));
        assert_eq!(file_dialog_selected_color(&light), rgb8(FD_SELECTED));
        assert_eq!(
            file_dialog_accept_colors(&light),
            (rgb8(FD_ACCEPT_TOP_LIGHT), rgb8(FD_ACCEPT_BOTTOM_LIGHT))
        );
        assert_ne!(file_dialog_accept_colors(&light), file_dialog_accept_colors(&dark));
        // 视觉层次：内容区比侧栏/卡片暗（浅色），深色相反。
        assert!(file_dialog_content_bg(&light) != file_dialog_sidebar_bg(&light));
        assert!(file_dialog_content_bg(&dark) != file_dialog_sidebar_bg(&dark));
        // 边框/分隔线是前景叠层，alpha < 1。
        assert!(file_dialog_border(&light).a < 1.0);
        assert!(file_dialog_separator(&dark).a < 1.0);
        assert_eq!(file_dialog_title_color(&light), rgb8((0, 0, 0)));
    }

    #[test]
    fn filedialog_entry_construction_reads_metadata() {
        // 用当前 crate 的 Cargo.toml 验证真实文件元数据。
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let entry = FileEntry::from_path(&manifest);
        assert_eq!(entry.name.as_ref(), "Cargo.toml");
        assert!(!entry.is_dir());
        assert!(entry.size > 0);
        assert_eq!(entry.icon.as_ref(), "text-plain");
        assert!(entry.display_size().as_ref().ends_with("B"));
    }
}


