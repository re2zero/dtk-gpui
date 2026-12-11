//! DTK 文件视图状态栏族（T34）——文件视图状态栏的 GPUI 版本。
//!
//! 规格：
//! - 状态栏固定高 30（sizeHint 虽取 max(32, ...)，但固定高优先）；背景角色
//!   Window；顶部 1px 横线（3px 槽）；下方 HBox 间距 0、边距 (0,0,4,1)；
//!   tip 标签最小宽 30、四周边距 0、居中、水平伸展 + 垂直伸展。
//! - 文案模板：`%1 item` / `%1 items` / `%1 item selected` / `%1 items selected` /
//!   `%1 folder selected (contains %2)` / `%1 folders selected (contains %2)` /
//!   `%1 file selected (%2)` / `%1 files selected (%2)` / `%1 folder selected`；
//!   拼接规则：文件夹段在前、文件段在后，中间用半角逗号且无空格；
//!   不扫描子项数（网络位置）时改口为 “%1 folder selected”/“%1 item(s) selected”。
//! - 加载指示：spinner 16×16（默认隐藏），与 tip 同置于居中容器（HBox 间距 5）；
//!   右侧缩放滑杆固定宽 120、范围 [0, maximum]（初值 maximum=1、pageStep=1、
//!   tickInterval=1），默认隐藏；滑杆前有一个最大宽 120、固定高 30 的占位
//!   widget（stretch=0，实际宽度约 0，仅作上限约束）。
//! - 尺寸格式：单位 `" B".." TB"`、1024 进制、精度 1；小数尾零与孤立小数点
//!   去掉；选择项里的文件大小都走它。
//!
//! 已知简化：contains（所选文件夹的子项数）由调用方异步扫描后回填；
//! 扫描属于应用/IO 层，本控件只接收统计结果（[`FileViewStatusBarState::set_folder_contains`]），
//! 不在此处跑 IO。缩放滑杆的交互态由调用方的 `Entity<SliderState>` 提供，
//! 控件只按状态显示/隐藏。

use gpui_kit::component::slider::SliderState;
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, ElementId, Entity, IntoElement, RenderOnce, TextAlign, Window,
};

use theme::color::DtkColor;
use theme::ActiveDtkTheme;

use crate::dialogs::{dialog_line_color, HorizontalLine, LINE_SLOT_SIZE};
use crate::i18n;
use crate::progress::Spinner;
use crate::selectors::Slider;

// ---------------------------------------------------------------------------
// 规格常量（单测锚点）
// ---------------------------------------------------------------------------

/// 状态栏总高：固定 30px。
pub const STATUS_BAR_HEIGHT: f64 = 30.0;
/// 主 HBox 右边距（外边距 0,0,4,1）。
pub const STATUS_BAR_RIGHT_MARGIN: f64 = 4.0;
/// 主 HBox 下边距（同上）。
pub const STATUS_BAR_BOTTOM_MARGIN: f64 = 1.0;
/// 居中容器（spinner + tip）的 HBox 间距。
pub const STATUS_BAR_CENTER_SPACING: f64 = 5.0;
/// tip 最小宽。
pub const STATUS_BAR_TIP_MIN_WIDTH: f64 = 30.0;
/// tip 字号：应用默认字体（本机 12pt = 16px @96dpi，与列表行文本同档）。
pub const STATUS_BAR_TIP_FONT_SIZE: f64 = 16.0;
/// 加载指示尺寸。
pub const STATUS_BAR_SPINNER_SIZE: f64 = 16.0;
/// 缩放滑杆固定宽。
pub const STATUS_BAR_SCALING_SLIDER_WIDTH: f64 = 120.0;
/// 缩放占位 widget 的最大宽。
pub const STATUS_BAR_SCALING_STRETCH_MAX_WIDTH: f64 = 120.0;
/// 缩放占位 widget 的固定高。
pub const STATUS_BAR_SCALING_STRETCH_HEIGHT: f64 = 30.0;
/// 缩放滑杆初值上限（最小 0）。
pub const STATUS_BAR_SCALING_INITIAL_MAX: i32 = 1;

/// 状态栏内容区高度 = 总高 − 顶部横线槽高（30 − 3）。
pub const STATUS_BAR_CONTENT_HEIGHT: f64 = STATUS_BAR_HEIGHT - LINE_SLOT_SIZE;

// ---------------------------------------------------------------------------
// 文案模板
// ---------------------------------------------------------------------------

/// 状态栏的 9 条文案模板（`%{...}` 命名占位）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusBarStrings {
    pub only_one_item_counted: String,
    pub counted: String,
    pub only_one_item_selected: String,
    pub selected: String,
    pub select_folders: String,
    pub select_only_one_folder: String,
    pub select_files: String,
    pub select_only_one_file: String,
    pub selected_network_only_one_folder: String,
}

impl StatusBarStrings {
    /// 从 i18n 目录（`dtk.status_bar.*`）取当前语言模板。
    pub fn from_i18n() -> Self {
        Self {
            only_one_item_counted: i18n::t("dtk.status_bar.only_one_item_counted"),
            counted: i18n::t("dtk.status_bar.counted"),
            only_one_item_selected: i18n::t("dtk.status_bar.only_one_item_selected"),
            selected: i18n::t("dtk.status_bar.selected"),
            select_folders: i18n::t("dtk.status_bar.select_folders"),
            select_only_one_folder: i18n::t("dtk.status_bar.select_only_one_folder"),
            select_files: i18n::t("dtk.status_bar.select_files"),
            select_only_one_file: i18n::t("dtk.status_bar.select_only_one_file"),
            selected_network_only_one_folder: i18n::t(
                "dtk.status_bar.selected_network_only_one_folder",
            ),
        }
    }
}

impl Default for StatusBarStrings {
    fn default() -> Self {
        Self::from_i18n()
    }
}

/// 替换模板中的 `%{name}` 占位（rust-i18n 的占位语法；缺参保持原样）。
pub fn fill_template(template: &str, args: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (name, value) in args {
        out = out.replace(&format!("%{{{name}}}"), value);
    }
    out
}

/// 条目数文案：`%1 item`（1）/ `%1 items`（其余）。
pub fn count_message(strings: &StatusBarStrings, count: usize) -> String {
    if count == 1 {
        fill_template(&strings.only_one_item_counted, &[("count", count.to_string())])
    } else {
        fill_template(&strings.counted, &[("count", count.to_string())])
    }
}

/// 选中摘要文案：文件夹段在前、文件段在后，中间用半角逗号且无空格。
///
/// - `file_size` 为所选普通文件字节数之和，用 [`format_size`]；
/// - `folder_contains` 为所选文件夹一层内的子项数（由调用方扫描后回填）；
/// - `show_contains == false` 时（网络位置跳过扫描）文件夹/文件段都改口为
///   不带 contains 的短文案。
pub fn selection_message(
    strings: &StatusBarStrings,
    file_count: usize,
    folder_count: usize,
    file_size: i64,
    folder_contains: u64,
    show_contains: bool,
) -> String {
    let contains_text = |count: u64| -> String {
        if count == 1 {
            fill_template(&strings.only_one_item_counted, &[("count", count.to_string())])
        } else {
            fill_template(&strings.counted, &[("count", count.to_string())])
        }
    };

    let mut selected_folders = if folder_count == 1 && folder_contains == 1 {
        fill_template(
            &strings.select_only_one_folder,
            &[("count", folder_count.to_string()), ("contains", contains_text(folder_contains))],
        )
    } else if folder_count == 1 && folder_contains != 1 {
        fill_template(
            &strings.select_only_one_folder,
            &[("count", folder_count.to_string()), ("contains", contains_text(folder_contains))],
        )
    } else if folder_count > 1 && folder_contains == 1 {
        fill_template(
            &strings.select_folders,
            &[("count", folder_count.to_string()), ("contains", contains_text(folder_contains))],
        )
    } else if folder_count > 1 && folder_contains != 1 {
        fill_template(
            &strings.select_folders,
            &[("count", folder_count.to_string()), ("contains", contains_text(folder_contains))],
        )
    } else {
        String::new()
    };
    if !selected_folders.is_empty() && !show_contains {
        selected_folders = fill_template(
            &strings.selected_network_only_one_folder,
            &[("count", folder_count.to_string())],
        );
    }

    let mut selected_files = if file_count == 1 {
        fill_template(
            &strings.select_only_one_file,
            &[("count", file_count.to_string()), ("size", format_size(file_size))],
        )
    } else if file_count > 1 {
        fill_template(
            &strings.select_files,
            &[("count", file_count.to_string()), ("size", format_size(file_size))],
        )
    } else {
        String::new()
    };
    if !selected_files.is_empty() && !show_contains {
        selected_files = if file_count > 1 {
            fill_template(&strings.selected, &[("count", file_count.to_string())])
        } else {
            fill_template(&strings.only_one_item_selected, &[("count", file_count.to_string())])
        };
    }

    if selected_folders.is_empty() {
        selected_files
    } else if selected_files.is_empty() {
        selected_folders
    } else {
        // 拼接规则：逗号后无空格。
        format!("{selected_folders},{selected_files}")
    }
}

// ---------------------------------------------------------------------------
// 尺寸格式化
// ---------------------------------------------------------------------------

/// 去掉小数部分的尾零；若只剩小数点则连小数点一起去掉。
///
/// 语义按 QString（UTF-16 字符数）实现；输入来自数字格式化，实际为 ASCII。
pub fn size_string(s: &str) -> String {
    let Some(begin) = s.chars().position(|c| c == '.') else {
        return s.to_string();
    };
    let mut chars: Vec<char> = s.chars().collect();
    while chars.len() - 1 > begin {
        if chars.last().is_none_or(|c| *c != '0') {
            return chars.into_iter().collect();
        }
        chars.pop();
    }
    chars.pop();
    chars.into_iter().collect()
}

/// 尺寸格式化参数：保留单位、精度 1、单位表 `B/KB/MB/GB/TB`。
///
/// 注意 1024 进制下“先判断 <1024 再进位”的顺序：`1048575` 显示
/// `1024 KB` 而不是 `1 MB`（保持该行为）。
pub fn format_size(num: i64) -> String {
    let num = num.max(0);
    let units = [" B", " KB", " MB", " GB", " TB"];
    let mut file_size = num as f64;
    let mut unit = units[0];
    let mut i = 1;
    while i < units.len() {
        if file_size < 1024.0 {
            break;
        }
        unit = units[i];
        file_size /= 1024.0;
        i += 1;
    }
    format!("{}{}", size_string(&format!("{file_size:.1}")), unit)
}

// ---------------------------------------------------------------------------
// 状态
// ---------------------------------------------------------------------------

/// 状态栏显示状态。
///
/// 纯数据、无 gpui 上下文依赖，可直接单测；UI 侧把它放进 Entity 或按需重建。
#[derive(Clone, Debug)]
pub struct FileViewStatusBarState {
    file_count: usize,
    folder_count: usize,
    file_size: i64,
    folder_contains: u64,
    show_contains: bool,
    tip: String,
    loading: bool,
    scaling_visible: bool,
    scaling_max: i32,
    scaling_value: i32,
}

impl Default for FileViewStatusBarState {
    fn default() -> Self {
        Self::new()
    }
}

impl FileViewStatusBarState {
    pub fn new() -> Self {
        Self {
            file_count: 0,
            folder_count: 0,
            file_size: 0,
            folder_contains: 0,
            show_contains: true,
            // 初始文本 = 0 项。
            tip: count_message(&StatusBarStrings::from_i18n(), 0),
            loading: false,
            scaling_visible: false,
            scaling_max: STATUS_BAR_SCALING_INITIAL_MAX,
            scaling_value: 0,
        }
    }

    /// 选中项变化：contains 扫描尚未回填（先置 0，待扫描结果回填）。
    pub fn item_selected(&mut self, file_count: usize, folder_count: usize, file_size: i64) {
        self.file_count = file_count;
        self.folder_count = folder_count;
        self.file_size = file_size;
        self.folder_contains = 0;
        self.show_contains = true;
        self.update_status_message();
    }

    /// 同上，但 contains 已由调用方扫描得到。
    pub fn item_selected_with_contains(
        &mut self,
        file_count: usize,
        folder_count: usize,
        file_size: i64,
        folder_contains: u64,
    ) {
        self.item_selected(file_count, folder_count, file_size);
        self.folder_contains = folder_contains;
        self.update_status_message();
    }

    /// contains 扫描的增量结果。
    pub fn set_folder_contains(&mut self, folder_contains: u64) {
        self.folder_contains = folder_contains;
        self.update_status_message();
    }

    /// 网络位置等无法扫描子项数的场景。
    pub fn set_show_contains(&mut self, show: bool) {
        self.show_contains = show;
        self.update_status_message();
    }

    /// `itemCounted(count)`：直接显示条目总数（加载完成/空目录）。
    pub fn item_counted(&mut self, count: usize) {
        self.tip = count_message(&StatusBarStrings::from_i18n(), count);
    }

    /// 由当前计数重算 tip。
    pub fn update_status_message(&mut self) {
        self.tip = selection_message(
            &StatusBarStrings::from_i18n(),
            self.file_count,
            self.folder_count,
            self.file_size,
            self.folder_contains,
            self.show_contains,
        );
    }

    /// 显示 spinner 并把 tip 换成提示，空串回退 “Loading...”。
    pub fn show_loading_indicator(&mut self, tip: &str) {
        self.loading = true;
        self.tip = if tip.is_empty() {
            i18n::t("dtk.status_bar.loading")
        } else {
            tip.to_string()
        };
    }

    /// 停止 spinner 并清空 tip。
    pub fn hide_loading_indicator(&mut self) {
        self.loading = false;
        self.tip.clear();
    }

    /// 重置滑杆：上限 = 图标尺寸档位数 − 1。
    pub fn reset_scaling_slider(&mut self, step_count: i32) {
        self.scaling_max = step_count.max(0);
        self.scaling_value = self.scaling_value.clamp(0, self.scaling_max);
    }

    /// 同时控制滑杆与右侧占位的显隐。
    pub fn set_scaling_visible(&mut self, visible: bool) {
        self.scaling_visible = visible;
    }

    /// 设置滑杆值（调用方从滑杆同步；越界自动收敛）。
    pub fn set_scaling_value(&mut self, value: i32) {
        self.scaling_value = value.clamp(0, self.scaling_max);
    }

    pub fn tip(&self) -> &str {
        &self.tip
    }

    pub fn loading(&self) -> bool {
        self.loading
    }

    pub fn scaling_visible(&self) -> bool {
        self.scaling_visible
    }

    pub fn scaling_max(&self) -> i32 {
        self.scaling_max
    }

    /// 隐藏时仍返回值（初值 1 之前为 0）。
    pub fn scaling_value(&self) -> i32 {
        self.scaling_value
    }

    pub fn file_count(&self) -> usize {
        self.file_count
    }

    pub fn folder_count(&self) -> usize {
        self.folder_count
    }

    pub fn file_size(&self) -> i64 {
        self.file_size
    }

    pub fn folder_contains(&self) -> u64 {
        self.folder_contains
    }
}

// ---------------------------------------------------------------------------
// 控件
// ---------------------------------------------------------------------------

/// 文件视图状态栏：顶部横线 + 居中 tip（左侧可带 spinner）+ 右侧缩放滑杆。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct FileViewStatusBar {
    id: ElementId,
    state: FileViewStatusBarState,
    scaling_slider: Option<Entity<SliderState>>,
}

impl FileViewStatusBar {
    pub fn new(id: impl Into<ElementId>, state: &FileViewStatusBarState) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            scaling_slider: None,
        }
    }

    /// 绑定真实 DSlider（缩放滑杆）。不绑定时即使 `scaling_visible` 也只显示
    /// tip/spinner（测试与纯展示场景）。
    pub fn scaling_slider(mut self, slider: &Entity<SliderState>) -> Self {
        self.scaling_slider = Some(slider.clone());
        self
    }

    /// 状态栏背景（QFrame 背景角色 Window）。
    pub fn background_color(p: &theme::palette::Palette) -> DtkColor {
        p.window()
    }

    /// tip 文本色：缺省 WindowText。
    pub fn tip_color(p: &theme::palette::Palette) -> DtkColor {
        p.window_text()
    }
}

impl RenderOnce for FileViewStatusBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let line_color = dialog_line_color(&p);
        let text_color = Self::tip_color(&p).to_hsla();
        let background = Self::background_color(&p).to_hsla();
        let state = self.state;
        let show_slider = state.scaling_visible() && self.scaling_slider.is_some();

        div()
            .id(self.id)
            .w_full()
            .h(px(STATUS_BAR_HEIGHT as f32))
            .flex()
            .flex_col()
            .bg(background)
            .child(
                HorizontalLine::new("fileview-statusbar-line")
                    .color(line_color)
                    .slot(LINE_SLOT_SIZE),
            )
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .items_center()
                    .pr(px(STATUS_BAR_RIGHT_MARGIN as f32))
                    .pb(px(STATUS_BAR_BOTTOM_MARGIN as f32))
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .justify_center()
                            .items_center()
                            .gap(px(STATUS_BAR_CENTER_SPACING as f32))
                            .when(state.loading(), |d| {
                                d.child(
                                    Spinner::new("fileview-statusbar-spinner")
                                        .size(STATUS_BAR_SPINNER_SIZE),
                                )
                            })
                            .child(
                                div()
                                    .min_w(px(STATUS_BAR_TIP_MIN_WIDTH as f32))
                                    .text_size(px(STATUS_BAR_TIP_FONT_SIZE as f32))
                                    .text_color(text_color)
                                    .text_align(TextAlign::Center)
                                    .child(state.tip().to_string()),
                            ),
                    )
                    .when(show_slider, |d| {
                        let slider = self.scaling_slider.as_ref().expect("show_slider implies Some");
                        d.child(
                            Slider::new(slider)
                                .length(STATUS_BAR_SCALING_SLIDER_WIDTH)
                                .label("ScaleSlider"),
                        )
                    }),
            )
    }
}

// ---------------------------------------------------------------------------
// 单测
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// 英文模板（不依赖进程 locale）。
    fn english() -> StatusBarStrings {
        StatusBarStrings {
            only_one_item_counted: "%{count} item".into(),
            counted: "%{count} items".into(),
            only_one_item_selected: "%{count} item selected".into(),
            selected: "%{count} items selected".into(),
            select_folders: "%{count} folders selected (contains %{contains})".into(),
            select_only_one_folder: "%{count} folder selected (contains %{contains})".into(),
            select_files: "%{count} files selected (%{size})".into(),
            select_only_one_file: "%{count} file selected (%{size})".into(),
            selected_network_only_one_folder: "%{count} folder selected".into(),
        }
    }

    #[test]
    fn fileview_statusbar_metrics() {
        assert_eq!(STATUS_BAR_HEIGHT, 30.0);
        assert_eq!(STATUS_BAR_CONTENT_HEIGHT, 27.0);
        assert_eq!(STATUS_BAR_RIGHT_MARGIN, 4.0);
        assert_eq!(STATUS_BAR_BOTTOM_MARGIN, 1.0);
        assert_eq!(STATUS_BAR_CENTER_SPACING, 5.0);
        assert_eq!(STATUS_BAR_TIP_MIN_WIDTH, 30.0);
        assert_eq!(STATUS_BAR_SPINNER_SIZE, 16.0);
        assert_eq!(STATUS_BAR_SCALING_SLIDER_WIDTH, 120.0);
        assert_eq!(STATUS_BAR_SCALING_STRETCH_MAX_WIDTH, 120.0);
        assert_eq!(STATUS_BAR_SCALING_STRETCH_HEIGHT, 30.0);
    }

    #[test]
    fn fileview_statusbar_size_string() {
        assert_eq!(size_string("1.0"), "1");
        assert_eq!(size_string("1.5"), "1.5");
        assert_eq!(size_string("1.50"), "1.5");
        assert_eq!(size_string("100"), "100");
        assert_eq!(size_string("0.0"), "0");
        assert_eq!(size_string("1024.0"), "1024");
        assert_eq!(size_string("1.25"), "1.25");
    }

    #[test]
    fn fileview_statusbar_format_size() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        // 1024 进制“先判断再进位”的顺序：1048575 → 1023.999… → 1024.0 → "1024 KB"。
        assert_eq!(format_size(1_048_575), "1024 KB");
        assert_eq!(format_size(1_048_576), "1 MB");
        assert_eq!(format_size(1_073_741_824), "1 GB");
        // 负值告警后归零。
        assert_eq!(format_size(-5), "0 B");
    }

    #[test]
    fn fileview_statusbar_count_message() {
        assert_eq!(count_message(&english(), 0), "0 items");
        assert_eq!(count_message(&english(), 1), "1 item");
        assert_eq!(count_message(&english(), 12), "12 items");
    }

    #[test]
    fn fileview_statusbar_selection_files() {
        let s = english();
        assert_eq!(selection_message(&s, 1, 0, 1536, 0, true), "1 file selected (1.5 KB)");
        assert_eq!(selection_message(&s, 3, 0, 2048, 0, true), "3 files selected (2 KB)");
        // 未选中任何东西 → 空串。
        assert_eq!(selection_message(&s, 0, 0, 0, 0, true), "");
    }

    #[test]
    fn fileview_statusbar_selection_folders_with_contains() {
        let s = english();
        assert_eq!(
            selection_message(&s, 0, 1, 0, 1, true),
            "1 folder selected (contains 1 item)"
        );
        assert_eq!(
            selection_message(&s, 0, 1, 0, 5, true),
            "1 folder selected (contains 5 items)"
        );
        assert_eq!(
            selection_message(&s, 0, 2, 0, 1, true),
            "2 folders selected (contains 1 item)"
        );
        assert_eq!(
            selection_message(&s, 0, 2, 0, 0, true),
            "2 folders selected (contains 0 items)"
        );
    }

    #[test]
    fn fileview_statusbar_selection_combined_comma_no_space() {
        let s = english();
        assert_eq!(
            selection_message(&s, 2, 1, 1024, 3, true),
            "1 folder selected (contains 3 items),2 files selected (1 KB)"
        );
    }

    #[test]
    fn fileview_statusbar_selection_network_short_forms() {
        let s = english();
        // show_contains=false：文件夹段恒用单数模板。
        assert_eq!(selection_message(&s, 0, 2, 0, 0, false), "2 folder selected");
        assert_eq!(selection_message(&s, 2, 0, 0, 0, false), "2 items selected");
        assert_eq!(selection_message(&s, 1, 0, 0, 0, false), "1 item selected");
        assert_eq!(
            selection_message(&s, 1, 1, 0, 0, false),
            "1 folder selected,1 item selected"
        );
    }

    #[test]
    fn fileview_statusbar_state_counts_and_selection() {
        let mut state = FileViewStatusBarState::new();
        assert_eq!(state.tip(), count_message(&StatusBarStrings::from_i18n(), 0));

        state.item_counted(12);
        assert_eq!(state.tip(), count_message(&StatusBarStrings::from_i18n(), 12));

        state.item_selected(2, 1, 1024);
        assert_eq!(
            state.tip(),
            selection_message(&StatusBarStrings::from_i18n(), 2, 1, 1024, 0, true)
        );
        assert_eq!(state.folder_contains(), 0);

        state.set_folder_contains(3);
        assert_eq!(state.folder_contains(), 3);
        assert_eq!(
            state.tip(),
            selection_message(&StatusBarStrings::from_i18n(), 2, 1, 1024, 3, true)
        );

        state.set_show_contains(false);
        assert_eq!(
            state.tip(),
            selection_message(&StatusBarStrings::from_i18n(), 2, 1, 1024, 3, false)
        );
        assert_eq!(state.file_count(), 2);
        assert_eq!(state.folder_count(), 1);
        assert_eq!(state.file_size(), 1024);
    }

    #[test]
    fn fileview_statusbar_state_loading_indicator() {
        let mut state = FileViewStatusBarState::new();
        assert!(!state.loading());

        state.show_loading_indicator("Scanning…");
        assert!(state.loading());
        assert_eq!(state.tip(), "Scanning…");

        state.show_loading_indicator("");
        assert_eq!(state.tip(), i18n::t("dtk.status_bar.loading"));

        state.hide_loading_indicator();
        assert!(!state.loading());
        assert_eq!(state.tip(), "");
    }

    #[test]
    fn fileview_statusbar_state_scaling_slider() {
        let mut state = FileViewStatusBarState::new();
        assert_eq!(state.scaling_max(), STATUS_BAR_SCALING_INITIAL_MAX);
        assert!(!state.scaling_visible());

        state.reset_scaling_slider(41); // icon_size_levels().len() - 1
        assert_eq!(state.scaling_max(), 41);

        state.set_scaling_visible(true);
        assert!(state.scaling_visible());

        state.set_scaling_value(7);
        assert_eq!(state.scaling_value(), 7);

        // 越界收敛到 [0, max]。
        state.set_scaling_value(99);
        assert_eq!(state.scaling_value(), 41);
        state.set_scaling_value(-3);
        assert_eq!(state.scaling_value(), 0);

        // 上限缩小时当前值随之下调（等价 QSlider::setMaximum）。
        state.set_scaling_value(30);
        state.reset_scaling_slider(10);
        assert_eq!(state.scaling_value(), 10);
    }

    #[test]
    fn fileview_statusbar_i18n_strings_present() {
        let s = StatusBarStrings::from_i18n();
        for (key, value) in [
            ("only_one_item_counted", &s.only_one_item_counted),
            ("counted", &s.counted),
            ("only_one_item_selected", &s.only_one_item_selected),
            ("selected", &s.selected),
            ("select_folders", &s.select_folders),
            ("select_only_one_folder", &s.select_only_one_folder),
            ("select_files", &s.select_files),
            ("select_only_one_file", &s.select_only_one_file),
            ("selected_network_only_one_folder", &s.selected_network_only_one_folder),
        ] {
            assert!(!value.is_empty(), "missing i18n template {key}");
            assert_ne!(*value, format!("dtk.status_bar.{key}"), "untranslated key {key}");
        }
        assert!(!i18n::t("dtk.status_bar.loading").is_empty());
    }
}
