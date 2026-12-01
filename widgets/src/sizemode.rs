//! 尺寸模式（`DSizeMode`）与 HiDPI 的单一真值表。
//!
//! DTK 的紧凑模式只有一个入口：`DSizeModeHelper::element(compact, normal)`
//! （`.reference/dtkwidget/include/util/dsizemode.h`），它读
//! `DGuiApplicationHelper::isCompactMode()`；所有受尺寸模式影响的像素值都来自
//! `DStyle::pixelMetric` 的 `element(...)` 分支（`dstyle.cpp:1645-1725`）。
//! 本模块把这些分支收敛成一张表，供各控件族在渲染时按 `SizeMode` 取值：
//!
//! | 来源 | 紧凑 | 普通 |
//! | --- | --- | --- |
//! | PM_FrameRadius | 6 | 8 |
//! | PM_ButtonMinimizedSize（**仅最小高**） | 24 | 36 |
//! | PM_SwitchButtonHandle W×H | 24×20 | 30×24 |
//! | PM_FloatingWidgetShadowRadius / VOffset | 4 / 2 | 8 / 4 |
//! | PM_Layout*Spacing | 2 | 5 |
//! | PM_SliderLength / ControlThickness | 16 / 20 | 20 / 24 |
//! | PM_MenuButtonIndicator | 8 | 12 |
//! | PM_TabBarTabH/VSpace | 12 | 16 |
//! | Layout 边距（= PM_FrameRadius） | 6 | 8 |
//! | dlineedit_p iconSize / defaultButtonWidth | 18 / 28 | 24 / 40 |
//! | dtitlebar iconSize / titlebarHeight | 24 / 40 | 32 / 50 |
//! | DDialog 按钮竖线高 | 20 | 30 |
//! | DKeyLabel minHeight | 18 | 24 |
//! | DFloatingMessage icon / close | 20 / 20 | 30 / 32 |
//!
//! 控件级实测（T59 探针 sizeHint，16px 应用字体行高 24）：
//!
//! | 控件 | 紧凑 | 普通 |
//! | --- | --- | --- |
//! | QPushButton 高（宽 = advance + 24/28） | 28 | 36 |
//! | QLineEdit / DLineEdit 高 | 30 | 36 |
//! | DIconButton 外框（icon 16） | 28 | 36 |
//! | DSpinBox 高 | 34 | 40 |
//! | QProgressBar 高（文本 / 无文本） | 36 / 12 | 40 / 16 |
//! | DSlider 行高 / 柄 | 28 / 16×20 | 32 / 20×24 |
//! | DSwitchButton 外框 | 48×28 | 58×32 |
//! | DTitlebar 高 | 40 | 50 |
//! | DTabBar 条高 / 标签宽基数 | 32 / 46 | 40 / 50 |
//! | DMenu 宽增量 / 项高 | 52 / 32 | 60 / 32 |
//!
//! 与尺寸模式无关的固定值（PM_TopLevelWindowRadius 18、PM_ContentsMargins 10、
//! PM_FocusBorderWidth 2、PM_ToolTipLabelWidth 300、Switch 轨道 40×20/50×24）
//! 也一并集中在此，避免散落在各控件。
//!
//! # HiDPI
//!
//! DTK/Qt 的像素规格都是**逻辑像素**，物理像素 = 逻辑 × devicePixelRatio。
//! gpui 的 `px()` 同样是逻辑单位、由窗口自行缩放，因此控件几何不需要手工乘
//! dpr；需要对齐的是「取整」环节：
//! - DCI 图标层选择用 `ceil(dpr)`、目标位图尺寸用 `round(逻辑 × dpr)`
//!   （`icons::layout::IconSet::find_scalable_layer`）；
//! - 离屏/预览缩放（about 0.75、filedialog 0.72）应四舍五入到物理像素，
//!   而不是截断（[`preview_px`]）；
//! - 1px 发丝线在分数缩放（1.25/1.5）下需要落到设备像素栅格（[`snap_to_device`]）。
//!
//! 全局当前模式仍在 `theme::state::DtkTheme`（对应 `DGuiApplicationHelper`
//! 单例），可用 `D_DTK_SIZEMODE=1` 或 [`theme::state::SizeMode::from_env`] 初始化。

pub use theme::state::SizeMode;

pub use theme::state::SizeMode as DSizeMode;

/// `DSizeModeHelper::element(compact, normal)` 的等价自由函数。
pub fn element<T>(mode: SizeMode, compact: T, normal: T) -> T {
    match mode {
        SizeMode::Compact => compact,
        SizeMode::Normal => normal,
    }
}

/// `DGuiApplicationHelper::isCompactMode()`。
pub fn is_compact(mode: SizeMode) -> bool {
    mode == SizeMode::Compact
}

/// `element(is_compact, is_normal)` 的便捷布尔转换。
pub fn bool_element(mode: SizeMode) -> bool {
    is_compact(mode)
}

// ---------------------------------------------------------------------------
// DStyle::pixelMetric（尺寸模式相关）
// ---------------------------------------------------------------------------

/// `PM_FrameRadius`：紧凑 6 / 普通 8（dstyle.cpp:1659）。
pub fn frame_radius(mode: SizeMode) -> f64 {
    element(mode, 6.0, 8.0)
}

/// `PM_TopLevelWindowRadius`：恒 18（dstyle.cpp:1660，与尺寸模式无关）。
pub fn top_level_window_radius() -> f64 {
    18.0
}

/// `PM_ContentsMargins` / `PM_ContentsSpacing`：恒 10（dstyle.cpp:1708）。
pub fn contents_margins() -> f64 {
    10.0
}

/// `PM_FocusBorderWidth`：恒 2（dstyle.cpp:1647）。
pub fn focus_border_width() -> f64 {
    2.0
}

/// `PM_FocusBorderSpacing`：恒 2（dstyle.cpp:1648）。
pub fn focus_border_spacing() -> f64 {
    2.0
}

/// `PM_ButtonMinimizedSize`：紧凑 24 / 普通 36（dstyle.cpp:1711）。
pub fn button_minimized_size(mode: SizeMode) -> f64 {
    element(mode, 24.0, 36.0)
}

/// `PM_SwitchButtonHandleWidth` / `PM_SwithcButtonHandleHeight`：
/// 紧凑 24×20 / 普通 30×24（dstyle.cpp:1684-1687）。
pub fn switch_button_handle_size(mode: SizeMode) -> (f64, f64) {
    element(mode, (24.0, 20.0), (30.0, 24.0))
}

/// Switch 轨道尺寸：紧凑 40×20 / 普通 50×24（DTK CT_SwitchButton 同值；
/// 轨道宽 = 柄宽 × 5/3，高 = 柄高）。
pub fn switch_button_groove_size(mode: SizeMode) -> (f64, f64) {
    element(mode, (40.0, 20.0), (50.0, 24.0))
}

/// `PM_FloatingWidgetRadius`：缺省 TopLevelWindowRadius 18（与模式无关）。
pub fn floating_widget_radius() -> f64 {
    top_level_window_radius()
}

/// `PM_FloatingWidgetShadowRadius`：紧凑 4 / 普通 8（dstyle.cpp:1695）。
pub fn floating_widget_shadow_radius(mode: SizeMode) -> f64 {
    element(mode, 4.0, 8.0)
}

/// `PM_FloatingWidgetShadowHOffset`：恒 0。
pub fn floating_widget_shadow_offset_x() -> f64 {
    0.0
}

/// `PM_FloatingWidgetShadowVOffset`：紧凑 2 / 普通 4（dstyle.cpp:1700）。
pub fn floating_widget_shadow_offset_y(mode: SizeMode) -> f64 {
    element(mode, 2.0, 4.0)
}

/// `PM_FloatingWidgetShadowMargins` =
/// `(shadowRadius + max(hOffset, vOffset)) / 2`：紧凑 3 / 普通 6。
pub fn floating_widget_shadow_margins(mode: SizeMode) -> f64 {
    let r = floating_widget_shadow_radius(mode);
    let off = floating_widget_shadow_offset_x().max(floating_widget_shadow_offset_y(mode));
    (r + off) / 2.0
}

/// `PM_IconButtonIconSize`：普通 12；`FloatingButton` 特征 20（dstyle.cpp:1674）。
pub fn icon_button_icon_size() -> f64 {
    12.0
}

/// `PM_IconButtonIconSize` 的 FloatingButton 分支。
pub fn floating_button_icon_size() -> f64 {
    20.0
}

/// `PM_FloatingButtonFrameMargin`：恒 3（dstyle.cpp:2291）。
pub fn floating_button_frame_margin() -> f64 {
    3.0
}

/// `CT_IconButton` FloatingButton 尺寸：
/// `element(36+2m, 48+2m)` = 紧凑 42 / 普通 54（dstyle.cpp:1813）。
/// `m` = [`floating_button_frame_margin`]（阴影预留边 3）。
pub fn floating_button_size(mode: SizeMode) -> f64 {
    let m = floating_button_frame_margin();
    element(mode, 36.0 + 2.0 * m, 48.0 + 2.0 * m)
}

/// `PM_LayoutLeft/Right/Top/BottomMargin` = `PM_FrameRadius`：6 / 8。
pub fn layout_margin(mode: SizeMode) -> f64 {
    frame_radius(mode)
}

/// `PM_LayoutHorizontal/VerticalSpacing`：紧凑 2 / 普通 5（dstyle.cpp:2232）。
pub fn layout_spacing(mode: SizeMode) -> f64 {
    element(mode, 2.0, 5.0)
}

/// `PM_SliderLength` / `PM_ScrollBarExtent`：紧凑 16 / 普通 20（dstyle.cpp:2245）。
pub fn slider_length(mode: SizeMode) -> f64 {
    element(mode, 16.0, 20.0)
}

/// `PM_SliderControlThickness`：紧凑 20 / 普通 24（dstyle.cpp:2248）。
pub fn slider_control_thickness(mode: SizeMode) -> f64 {
    element(mode, 20.0, 24.0)
}

/// 水平滑条手柄尺寸 = 长度 × 厚度：紧凑 16×20 / 普通 20×24。
pub fn slider_handle_size(mode: SizeMode) -> (f64, f64) {
    (slider_length(mode), slider_control_thickness(mode))
}

/// `PM_MenuButtonIndicator`：紧凑 8 / 普通 `QCommonStyle` 默认（T59 探针：
/// Qt 6.8 的默认值是 **12**，不是源码注释暗示的 14）。
pub fn menu_button_indicator(mode: SizeMode) -> f64 {
    element(mode, 8.0, 12.0)
}

/// `PM_ToolTipLabelWidth`：恒 300。
pub fn tooltip_max_width() -> f64 {
    300.0
}

// ---------------------------------------------------------------------------
// Qt QStyle 项（DStyle 覆写/直通；T59 探针两模式实测）
// ---------------------------------------------------------------------------

/// `PM_FrameMargins` = `PM_ShadowRadius + max(HOffset, VOffset)` = 1。
pub fn frame_margins() -> f64 {
    1.0
}

/// `PM_ShadowRadius`：恒 0。
pub fn shadow_radius() -> f64 {
    0.0
}

/// `PM_ShadowHOffset`：恒 0。
pub fn shadow_h_offset() -> f64 {
    0.0
}

/// `PM_ShadowVOffset`：恒 1。
pub fn shadow_v_offset() -> f64 {
    1.0
}

/// `PM_ContentsSpacing`：恒 10（列表项间距；DTK 布局 spacing 另有 2/5）。
pub fn contents_spacing() -> f64 {
    10.0
}

/// `PM_IndicatorWidth/Height`、`PM_ExclusiveIndicatorWidth/Height`：恒 16。
pub fn indicator_size() -> f64 {
    16.0
}

/// `PM_SliderTickmarkOffset`：恒 14。
pub fn slider_tickmark_offset() -> f64 {
    14.0
}

/// `PM_ScrollBarSliderMin`：恒 36。
pub fn scrollbar_slider_min() -> f64 {
    36.0
}

/// `PM_LineEditIconSize`（Qt ≥ 6.2）：恒 20。
pub fn line_edit_icon_pixel_size() -> f64 {
    20.0
}

/// `PM_LineEditIconMargin`：恒 3。
pub fn line_edit_icon_margin() -> f64 {
    3.0
}

/// `PM_SmallIconSize`：恒 14。
pub fn small_icon_size() -> f64 {
    14.0
}

/// `PM_ButtonIconSize`：恒 16。
pub fn button_icon_size() -> f64 {
    16.0
}

/// `PM_ListViewIconSize` / `PM_LargeIconSize`：恒 24。
pub fn list_view_icon_size() -> f64 {
    24.0
}

/// `PM_IconViewIconSize`：恒 32。
pub fn icon_view_icon_size() -> f64 {
    32.0
}

/// `PM_ToolBarIconSize`：恒 16。
pub fn toolbar_icon_size() -> f64 {
    16.0
}

/// `PM_ButtonMargin`：恒 8。
pub fn button_margin() -> f64 {
    8.0
}

/// `PM_DefaultFrameWidth`：恒 1。
pub fn default_frame_width() -> f64 {
    1.0
}

/// `PM_MenuBarItemSpacing`：恒 6。
pub fn menu_bar_item_spacing() -> f64 {
    6.0
}

/// `PM_MenuBarHMargin`：恒 10。
pub fn menu_bar_h_margin() -> f64 {
    10.0
}

/// `PM_MenuBarVMargin`：恒 6。
pub fn menu_bar_v_margin() -> f64 {
    6.0
}

/// `PM_MenuHMargin`：恒 0。
pub fn menu_h_margin() -> f64 {
    0.0
}

/// `PM_MenuVMargin`：实测恒 **8**（6.7.47 二进制；`.reference` 源码的
/// `PM_TopLevelWindowRadius`（18）分支在该版本未生效）。
pub fn menu_v_margin() -> f64 {
    8.0
}

/// `PM_ScrollView_ScrollBarOverlap`：恒 true。
pub fn scroll_view_scrollbar_overlap() -> bool {
    true
}

/// `PM_TabBarTabHSpace` / `PM_TabBarTabVSpace`：紧凑 12 / 普通 16。
///
/// **T59 探针新发现**：这组值不在 `DSizeModeHelper` 调用点里——发行版 Qt 给
/// `QCommonStyle` 层也接了尺寸模式，`.reference/dtkwidget` 源码看不到该分支。
pub fn tab_bar_h_space(mode: SizeMode) -> f64 {
    element(mode, 12.0, 16.0)
}

/// `PM_TabBarTabVSpace`：紧凑 12 / 普通 16（同上）。
pub fn tab_bar_v_space(mode: SizeMode) -> f64 {
    element(mode, 12.0, 16.0)
}

/// `PM_TabBarBaseHeight`：恒 1。
pub fn tab_bar_base_height() -> f64 {
    1.0
}

/// `PM_TabBarTabOverlap`：恒 0。
pub fn tab_bar_tab_overlap() -> f64 {
    0.0
}

/// `PM_TabBarTabHSpace` + 34（chameleon 标签内边距/图标盒的常数部分）：
/// 紧凑 46 / 普通 50。探针：`Tab 1`（advance 50）标签宽 96 / 100。
pub fn tab_width_base(mode: SizeMode) -> f64 {
    tab_bar_h_space(mode) + 34.0
}

/// `DTabBar` 条高：紧凑 32 / 普通 40（标签 hint 28 / 36，另加 4 条命中留白）。
pub fn tab_bar_height(mode: SizeMode) -> f64 {
    element(mode, 32.0, 40.0)
}

/// `DTabBar` 命中高：条高 − 4（紧凑 28 / 普通 36，顶部内缩 2）。
pub fn tab_hit_height(mode: SizeMode) -> f64 {
    tab_bar_height(mode) - 4.0
}

/// `DMenu` 面板宽增量：紧凑 52 / 普通 60；`max(162, 文本 + extra)`。
pub fn menu_width_extra(mode: SizeMode) -> f64 {
    element(mode, 52.0, 60.0)
}

/// `DMenu` 项高：恒 32（探针：短菜单 162×48 = 2×8 padding + 32）。
pub fn menu_item_height() -> f64 {
    32.0
}

// ---------------------------------------------------------------------------
// 控件私有规格（DSizeModeHelper 调用点）
// ---------------------------------------------------------------------------

/// `DLineEdit` 右侧图标尺寸（dlineedit_p.h `iconSize()`）：18 / 24。
pub fn line_edit_icon_size(mode: SizeMode) -> f64 {
    element(mode, 18.0, 24.0)
}

/// `DLineEdit` 右侧特征钮宽（dlineedit_p.h `defaultButtonWidth`）：28 / 40。
pub fn line_edit_side_button_width(mode: SizeMode) -> f64 {
    element(mode, 28.0, 40.0)
}

/// DTitlebar 高度（dtitlebar.cpp:1012）：40 / 50。
pub fn titlebar_height(mode: SizeMode) -> f64 {
    element(mode, 40.0, 50.0)
}

/// DTitlebar 应用图标尺寸（dtitlebar.cpp:84）：24 / 32。
pub fn titlebar_icon_size(mode: SizeMode) -> f64 {
    element(mode, 24.0, 32.0)
}

/// DTitlebar 展开按钮宽度（dtitlebar.cpp:85）：48 / 48（与模式无关）。
pub fn titlebar_expand_button_size() -> f64 {
    48.0
}

/// DTitlebar 三键尺寸：等于标题栏高度（40 / 50）。
pub fn titlebar_window_button_size(mode: SizeMode) -> f64 {
    titlebar_height(mode)
}

/// DDialog 按钮之间的竖线高度（ddialog.cpp:612）：20 / 30。
pub fn dialog_button_line_height(mode: SizeMode) -> f64 {
    element(mode, 20.0, 30.0)
}

/// DDialog 标题栏图标尺寸（沿用 dtitlebar `element(24, 32)`）：24 / 32。
pub fn dialog_icon_size(mode: SizeMode) -> f64 {
    element(mode, 24.0, 32.0)
}

/// DKeyLabel 最小高度（dkeysequenceedit.cpp:368）：18 / 24。
/// 注意这是 `setMinimumHeight`，标签实际高度取 `max(最小高, 行高+2边框)`。
pub fn key_label_min_height(mode: SizeMode) -> f64 {
    element(mode, 18.0, 24.0)
}

/// DFloatingMessage 图标尺寸（dfloatingmessage.cpp:56）：20 / 30。
pub fn message_icon_size(mode: SizeMode) -> f64 {
    element(mode, 20.0, 30.0)
}

/// DDialogCloseButton 图标尺寸（dfloatingmessage.cpp:80）：20 / 32。
pub fn message_close_size(mode: SizeMode) -> f64 {
    element(mode, 20.0, 32.0)
}

/// DFloatingMessage 动作按钮高（DPushButton = PM_ButtonMinimizedSize）：24 / 36。
pub fn message_action_height(mode: SizeMode) -> f64 {
    button_minimized_size(mode)
}

/// DToolTip 圆角（PM_FrameRadius）：6 / 8。
pub fn tooltip_frame_radius(mode: SizeMode) -> f64 {
    frame_radius(mode)
}

// ---------------------------------------------------------------------------
// 控件级尺寸（T59 探针 sizeHint 真值，DTK 6.7.47 + 本机 12pt 应用字体）
// ---------------------------------------------------------------------------

/// 本机应用字体行高：Source Han Sans SC 12pt（16px）→ `QFontMetrics::height()` = 24。
pub const APP_FONT_LINE_HEIGHT: f64 = 24.0;

/// QPushButton 横向内边距（宽 = 文本 advance + 2×padding）：紧凑 12 / 普通 14。
pub fn push_button_h_padding(mode: SizeMode) -> f64 {
    element(mode, 12.0, 14.0)
}

/// QPushButton 高 = `max(PM_ButtonMinimizedSize, 行高 + 4)`。
///
/// **关键真值（T59）**：`PM_ButtonMinimizedSize` 24/36 只是**最小高**，不是
/// 按钮实际高度——16px 字体下 Qt sizeHint 是紧凑 **28** / 普通 36。
pub fn push_button_height(mode: SizeMode, line_height: f64) -> f64 {
    button_minimized_size(mode).max(line_height + 4.0)
}

/// QLineEdit / DLineEdit 高 = `max(PM_ButtonMinimizedSize, 行高 + 6)`：
/// 16px 字体 → 紧凑 **30** / 普通 36（紧凑 24 同样只是最小高）。
pub fn line_edit_height(mode: SizeMode, line_height: f64) -> f64 {
    button_minimized_size(mode).max(line_height + 6.0)
}

/// DIconButton 外框 = `max(PM_ButtonMinimizedSize, iconSize + 12)`：
/// icon 16 → 紧凑 28 / 普通 36；icon 32 → 44（两模式相同，最小值不再生效）。
pub fn icon_button_size(mode: SizeMode, icon_size: f64) -> f64 {
    button_minimized_size(mode).max(icon_size + 12.0)
}

/// DSpinBox 高 = 行编辑高 + 4：紧凑 34 / 普通 40。
pub fn spin_box_height(mode: SizeMode, line_height: f64) -> f64 {
    line_edit_height(mode, line_height) + 4.0
}

/// QProgressBar 高（200 宽探针）：有文本 40/36、无文本 16/12。
///
/// 高度随 `PM_SliderControlThickness`（24/20）整体 −4：文本态 = 厚度 + 16，
/// 无文本态 = 厚度 − 8。
pub fn progress_bar_height(mode: SizeMode, text_visible: bool) -> f64 {
    let thickness = slider_control_thickness(mode);
    if text_visible {
        thickness + 16.0
    } else {
        thickness - 8.0
    }
}

/// DSlider 行高（cross 轴）= `PM_SliderControlThickness + 8`：紧凑 28 / 普通 32。
pub fn slider_row_height(mode: SizeMode) -> f64 {
    slider_control_thickness(mode) + 8.0
}

/// DSwitchButton 外框 = 轨道 + 8（focusRect 预留）：紧凑 48×28 / 普通 58×32。
pub fn switch_button_size(mode: SizeMode) -> (f64, f64) {
    let (w, h) = switch_button_groove_size(mode);
    (w + 8.0, h + 8.0)
}

/// DButtonBox 段内边距（段宽 = advance + 2×padding − 框边距）：紧凑 8 / 普通 10。
pub fn button_box_segment_padding(mode: SizeMode) -> f64 {
    element(mode, 8.0, 10.0)
}

// ---------------------------------------------------------------------------
// HiDPI
// ---------------------------------------------------------------------------

/// 规范化 device scale：非有限/非正一律回退 1（gpui 的 `scale_factor` 语义）。
pub fn normalize_device_scale(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// 逻辑像素对齐到设备像素栅格：`round(v·s)/s`。
///
/// Qt 的 1px 发丝线/分隔线在 1.25/1.5 倍缩放下需要落整设备像素，否则会
/// 时隐时现或糊成 2px；`snap_to_device(1.0, 1.25) = 0.8`（= 1 物理像素）。
pub fn snap_to_device(value: f64, device_scale: f64) -> f64 {
    theme::scale::snap_to_device(value, device_scale)
}

/// 逻辑像素换算为设备像素并取整（`round(v·s)`）。
pub fn device_pixels(value: f64, device_scale: f64) -> f64 {
    theme::scale::device_px(value, device_scale)
}

/// DCI 图标目标位图边长：`round(逻辑尺寸 × dpr)`，至少 1px。
/// 与 `icons::lookup` 的 `(size × dpr).round()` 同源。
pub fn icon_pixel_size(logical_size: f64, device_scale: f64) -> u32 {
    device_pixels(logical_size, device_scale).max(1.0) as u32
}

/// DCI 图标层选择用的比例上限：`ceil(dpr)`（`findScalableLayer` 语义）。
pub fn icon_layer_ratio(device_scale: f64) -> u32 {
    normalize_device_scale(device_scale).ceil().max(1.0) as u32
}

/// 预览缩放（about 0.75 / filedialog 0.72）的四舍五入逻辑像素。
///
/// 旧实现对 `f64 as f32` 直接截断，0.5 以下的尾数会丢一个逻辑像素；
/// 统一改为四舍五入，保证同比例下所有几何/图标尺寸一致。
pub fn preview_px(value: f64, scale: f64) -> f32 {
    (value * normalize_device_scale(scale)).round() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn both() -> [SizeMode; 2] {
        [SizeMode::Compact, SizeMode::Normal]
    }

    #[test]
    fn sizemode_element_matches_dsizemodehelper() {
        // DSizeModeHelper::element(t1, t2)：紧凑取 t1，普通取 t2
        for mode in both() {
            assert_eq!(element(mode, 6, 8), if mode == SizeMode::Compact { 6 } else { 8 });
            assert_eq!(is_compact(mode), mode == SizeMode::Compact);
        }
        assert_eq!(element(SizeMode::Compact, "紧凑", "普通"), "紧凑");
        assert_eq!(element(SizeMode::Normal, "紧凑", "普通"), "普通");
    }

    #[test]
    fn sizemode_pixel_metrics_table() {
        // dstyle.cpp pixelMetric 的 element 分支（紧凑 / 普通）
        assert_eq!(frame_radius(SizeMode::Compact), 6.0);
        assert_eq!(frame_radius(SizeMode::Normal), 8.0);
        assert_eq!(button_minimized_size(SizeMode::Compact), 24.0);
        assert_eq!(button_minimized_size(SizeMode::Normal), 36.0);
        assert_eq!(switch_button_handle_size(SizeMode::Compact), (24.0, 20.0));
        assert_eq!(switch_button_handle_size(SizeMode::Normal), (30.0, 24.0));
        assert_eq!(switch_button_groove_size(SizeMode::Compact), (40.0, 20.0));
        assert_eq!(switch_button_groove_size(SizeMode::Normal), (50.0, 24.0));
        assert_eq!(floating_widget_shadow_radius(SizeMode::Compact), 4.0);
        assert_eq!(floating_widget_shadow_radius(SizeMode::Normal), 8.0);
        assert_eq!(floating_widget_shadow_offset_y(SizeMode::Compact), 2.0);
        assert_eq!(floating_widget_shadow_offset_y(SizeMode::Normal), 4.0);
        assert_eq!(floating_widget_shadow_margins(SizeMode::Compact), 3.0);
        assert_eq!(floating_widget_shadow_margins(SizeMode::Normal), 6.0);
        assert_eq!(layout_margin(SizeMode::Compact), 6.0);
        assert_eq!(layout_margin(SizeMode::Normal), 8.0);
        assert_eq!(layout_spacing(SizeMode::Compact), 2.0);
        assert_eq!(layout_spacing(SizeMode::Normal), 5.0);
        assert_eq!(slider_length(SizeMode::Compact), 16.0);
        assert_eq!(slider_length(SizeMode::Normal), 20.0);
        assert_eq!(slider_control_thickness(SizeMode::Compact), 20.0);
        assert_eq!(slider_control_thickness(SizeMode::Normal), 24.0);
        assert_eq!(slider_handle_size(SizeMode::Compact), (16.0, 20.0));
        assert_eq!(slider_handle_size(SizeMode::Normal), (20.0, 24.0));
        assert_eq!(menu_button_indicator(SizeMode::Compact), 8.0);
        assert_eq!(menu_button_indicator(SizeMode::Normal), 12.0);
        assert_eq!(floating_button_size(SizeMode::Compact), 42.0);
        assert_eq!(floating_button_size(SizeMode::Normal), 54.0);
    }

    #[test]
    fn sizemode_fixed_metrics_ignore_mode() {
        // 与尺寸模式无关的固定值（DTK 只有一条取值）
        for mode in both() {
            assert_eq!(top_level_window_radius(), 18.0);
            assert_eq!(contents_margins(), 10.0);
            assert_eq!(contents_spacing(), 10.0);
            assert_eq!(focus_border_width(), 2.0);
            assert_eq!(focus_border_spacing(), 2.0);
            assert_eq!(frame_margins(), 1.0);
            assert_eq!(shadow_radius(), 0.0);
            assert_eq!(shadow_h_offset(), 0.0);
            assert_eq!(shadow_v_offset(), 1.0);
            assert_eq!(indicator_size(), 16.0);
            assert_eq!(slider_tickmark_offset(), 14.0);
            assert_eq!(scrollbar_slider_min(), 36.0);
            assert_eq!(line_edit_icon_pixel_size(), 20.0);
            assert_eq!(line_edit_icon_margin(), 3.0);
            assert_eq!(small_icon_size(), 14.0);
            assert_eq!(button_icon_size(), 16.0);
            assert_eq!(list_view_icon_size(), 24.0);
            assert_eq!(icon_view_icon_size(), 32.0);
            assert_eq!(toolbar_icon_size(), 16.0);
            assert_eq!(button_margin(), 8.0);
            assert_eq!(default_frame_width(), 1.0);
            assert_eq!(menu_bar_item_spacing(), 6.0);
            assert_eq!(menu_bar_h_margin(), 10.0);
            assert_eq!(menu_bar_v_margin(), 6.0);
            assert_eq!(menu_h_margin(), 0.0);
            assert_eq!(menu_v_margin(), 8.0);
            assert!(scroll_view_scrollbar_overlap());
            assert_eq!(tab_bar_base_height(), 1.0);
            assert_eq!(tab_bar_tab_overlap(), 0.0);
            assert_eq!(menu_item_height(), 32.0);
            assert_eq!(icon_button_icon_size(), 12.0);
            assert_eq!(floating_button_icon_size(), 20.0);
            assert_eq!(floating_button_frame_margin(), 3.0);
            assert_eq!(tooltip_max_width(), 300.0);
            assert_eq!(floating_widget_radius(), 18.0);
            assert_eq!(floating_widget_shadow_offset_x(), 0.0);
            assert_eq!(titlebar_expand_button_size(), 48.0);
            assert_eq!(titlebar_icon_size(mode), titlebar_icon_size(mode));
        }
    }

    #[test]
    fn sizemode_tab_and_menu_metrics_from_t59_probe() {
        assert_eq!(tab_bar_h_space(SizeMode::Compact), 12.0);
        assert_eq!(tab_bar_h_space(SizeMode::Normal), 16.0);
        assert_eq!(tab_bar_v_space(SizeMode::Compact), 12.0);
        assert_eq!(tab_bar_v_space(SizeMode::Normal), 16.0);
        // 探针：`Tab 1`（advance 50）标签宽 96 / 100。
        assert_eq!(tab_width_base(SizeMode::Compact), 46.0);
        assert_eq!(tab_width_base(SizeMode::Normal), 50.0);
        assert_eq!(tab_bar_height(SizeMode::Compact), 32.0);
        assert_eq!(tab_bar_height(SizeMode::Normal), 40.0);
        assert_eq!(tab_hit_height(SizeMode::Compact), 28.0);
        assert_eq!(tab_hit_height(SizeMode::Normal), 36.0);
        assert_eq!(menu_width_extra(SizeMode::Compact), 52.0);
        assert_eq!(menu_width_extra(SizeMode::Normal), 60.0);
    }

    #[test]
    fn sizemode_widget_level_heights_from_t59_probe() {
        // T59 探针（DTK 6.7.47，16px 应用字体行高 24）：
        // PM_ButtonMinimizedSize 24/36 只是最小高，实际控件高按各自内容公式。
        let line = APP_FONT_LINE_HEIGHT;
        assert_eq!(APP_FONT_LINE_HEIGHT, 24.0);
        assert_eq!(push_button_height(SizeMode::Compact, line), 28.0);
        assert_eq!(push_button_height(SizeMode::Normal, line), 36.0);
        assert_eq!(push_button_h_padding(SizeMode::Compact), 12.0);
        assert_eq!(push_button_h_padding(SizeMode::Normal), 14.0);
        assert_eq!(line_edit_height(SizeMode::Compact, line), 30.0);
        assert_eq!(line_edit_height(SizeMode::Normal, line), 36.0);
        assert_eq!(icon_button_size(SizeMode::Compact, 16.0), 28.0);
        assert_eq!(icon_button_size(SizeMode::Normal, 16.0), 36.0);
        assert_eq!(icon_button_size(SizeMode::Compact, 32.0), 44.0);
        assert_eq!(icon_button_size(SizeMode::Normal, 32.0), 44.0);
        assert_eq!(spin_box_height(SizeMode::Compact, line), 34.0);
        assert_eq!(spin_box_height(SizeMode::Normal, line), 40.0);
        assert_eq!(progress_bar_height(SizeMode::Compact, true), 36.0);
        assert_eq!(progress_bar_height(SizeMode::Normal, true), 40.0);
        assert_eq!(progress_bar_height(SizeMode::Compact, false), 12.0);
        assert_eq!(progress_bar_height(SizeMode::Normal, false), 16.0);
        assert_eq!(slider_row_height(SizeMode::Compact), 28.0);
        assert_eq!(slider_row_height(SizeMode::Normal), 32.0);
        assert_eq!(switch_button_size(SizeMode::Compact), (48.0, 28.0));
        assert_eq!(switch_button_size(SizeMode::Normal), (58.0, 32.0));
        assert_eq!(button_box_segment_padding(SizeMode::Compact), 8.0);
        assert_eq!(button_box_segment_padding(SizeMode::Normal), 10.0);
        // 字体更大时最小高不再生效：行高 35 → 39（两模式相同）。
        assert_eq!(push_button_height(SizeMode::Compact, 35.0), 39.0);
        assert_eq!(push_button_height(SizeMode::Normal, 35.0), 39.0);
        assert_eq!(line_edit_height(SizeMode::Compact, 35.0), 41.0);
        assert_eq!(line_edit_height(SizeMode::Normal, 35.0), 41.0);
    }

    /// T16 验收：发丝线/描边在 1/1.25/1.5/2 倍下对齐设备像素栅格
    /// （物理宽必为整数——不发虚、不重叠采样；0.5 物理像素的半格
    /// 按 round-half-up 归并到相邻整格，1.5x 下 1px 线 = 2 物理像素）。
    #[test]
    fn fractional_scale_hairlines_align_to_device_grid() {
        for dpr in [1.0, 1.25, 1.5, 2.0] {
            let phys = snap_to_device(1.0, dpr) * dpr;
            assert!(
                (phys - phys.round()).abs() < 1e-9,
                "dpr={dpr}: 1px 发丝线物理宽 {phys} 必须落在整设备像素"
            );
        }
        // 具体值锚定（round-half-up；整数倍下逻辑宽保持不变——2x 的 1px
        // 逻辑线本就落在 2 物理像素整格，无需改写）。
        assert_eq!(snap_to_device(1.0, 1.0), 1.0); // 1 物理像素
        assert_eq!(snap_to_device(1.0, 1.25), 0.8); // 1 物理像素
        assert_eq!(snap_to_device(1.0, 1.5), 4.0 / 3.0); // 2 物理像素
        assert_eq!(snap_to_device(1.0, 2.0), 1.0); // 2 物理像素
        // 粗线/分隔线：靠到最近的设备像素。
        assert_eq!(snap_to_device(2.0, 1.25), 2.4); // 3 物理像素
        assert_eq!(snap_to_device(2.0, 1.5), 2.0); // 3 物理像素
        // device_px 同步锚定（1.25/1.5 常见分数缩放整像素落点）。
        assert_eq!(device_pixels(1.0, 1.25), 1.0);
        assert_eq!(device_pixels(16.0, 1.5), 24.0);
    }

    #[test]
    fn font_metrics_line_height_injection_anchored_to_constant() {
        // T6 注入语义：主题默认回退行高与 APP_FONT_LINE_HEIGHT 锚定一致
        // （theme::font::TextMetrics::fallback 24 = DTK 基准 16px Noto 行高），
        // 控件有 cx 时用 cx.dtk_line_height() 注入同一条公式。
        assert_eq!(APP_FONT_LINE_HEIGHT, 24.0);
        assert_eq!(theme::font::TextMetrics::fallback().line_height, APP_FONT_LINE_HEIGHT);
        assert_eq!(
            theme::font::FontConfig::system().effective_line_height(&theme::font::TextMetrics::fallback()),
            APP_FONT_LINE_HEIGHT
        );
        // 显式行高优先于度量。
        let c = theme::font::FontConfig {
            line_height: Some(30.0),
            ..Default::default()
        };
        assert_eq!(c.effective_line_height(&theme::font::TextMetrics::fallback()), 30.0);
        // 注入公式传导：按钮 = max(PM 最小高, 行高 + 4)。
        assert_eq!(push_button_height(SizeMode::Compact, 30.0), 34.0);
        assert_eq!(push_button_height(SizeMode::Normal, 30.0), 36.0);
    }

    #[test]
    fn sizemode_widget_private_specs() {
        // dlineedit_p.h / dtitlebar.cpp / dkeysequenceedit.cpp / dfloatingmessage.cpp
        assert_eq!(line_edit_icon_size(SizeMode::Compact), 18.0);
        assert_eq!(line_edit_icon_size(SizeMode::Normal), 24.0);
        assert_eq!(line_edit_side_button_width(SizeMode::Compact), 28.0);
        assert_eq!(line_edit_side_button_width(SizeMode::Normal), 40.0);
        assert_eq!(titlebar_height(SizeMode::Compact), 40.0);
        assert_eq!(titlebar_height(SizeMode::Normal), 50.0);
        assert_eq!(titlebar_icon_size(SizeMode::Compact), 24.0);
        assert_eq!(titlebar_icon_size(SizeMode::Normal), 32.0);
        assert_eq!(titlebar_window_button_size(SizeMode::Compact), 40.0);
        assert_eq!(titlebar_window_button_size(SizeMode::Normal), 50.0);
        assert_eq!(dialog_button_line_height(SizeMode::Compact), 20.0);
        assert_eq!(dialog_button_line_height(SizeMode::Normal), 30.0);
        assert_eq!(dialog_icon_size(SizeMode::Compact), 24.0);
        assert_eq!(dialog_icon_size(SizeMode::Normal), 32.0);
        assert_eq!(key_label_min_height(SizeMode::Compact), 18.0);
        assert_eq!(key_label_min_height(SizeMode::Normal), 24.0);
        assert_eq!(message_icon_size(SizeMode::Compact), 20.0);
        assert_eq!(message_icon_size(SizeMode::Normal), 30.0);
        assert_eq!(message_close_size(SizeMode::Compact), 20.0);
        assert_eq!(message_close_size(SizeMode::Normal), 32.0);
        assert_eq!(message_action_height(SizeMode::Compact), 24.0);
        assert_eq!(message_action_height(SizeMode::Normal), 36.0);
        assert_eq!(tooltip_frame_radius(SizeMode::Compact), 6.0);
        assert_eq!(tooltip_frame_radius(SizeMode::Normal), 8.0);
    }

    #[test]
    fn sizemode_every_switch_family_has_two_values() {
        // 防回归：任何“全量取值切换”的族都必须在两模式下给出不同值
        let pairs: [(f64, f64); 12] = [
            (frame_radius(SizeMode::Compact), frame_radius(SizeMode::Normal)),
            (button_minimized_size(SizeMode::Compact), button_minimized_size(SizeMode::Normal)),
            (layout_margin(SizeMode::Compact), layout_margin(SizeMode::Normal)),
            (layout_spacing(SizeMode::Compact), layout_spacing(SizeMode::Normal)),
            (slider_length(SizeMode::Compact), slider_length(SizeMode::Normal)),
            (slider_control_thickness(SizeMode::Compact), slider_control_thickness(SizeMode::Normal)),
            (line_edit_icon_size(SizeMode::Compact), line_edit_icon_size(SizeMode::Normal)),
            (line_edit_side_button_width(SizeMode::Compact), line_edit_side_button_width(SizeMode::Normal)),
            (titlebar_height(SizeMode::Compact), titlebar_height(SizeMode::Normal)),
            (titlebar_icon_size(SizeMode::Compact), titlebar_icon_size(SizeMode::Normal)),
            (message_icon_size(SizeMode::Compact), message_icon_size(SizeMode::Normal)),
            (message_close_size(SizeMode::Compact), message_close_size(SizeMode::Normal)),
        ];
        for (compact, normal) in pairs {
            assert_ne!(compact, normal, "尺寸模式取值未切换");
        }
    }

    #[test]
    fn sizemode_hidpi_snap_and_device_pixels() {
        // 1x 原样
        assert_eq!(snap_to_device(8.0, 1.0), 8.0);
        assert_eq!(device_pixels(8.4, 1.0), 8.0);
        // 2x：整逻辑像素仍是整设备像素
        assert_eq!(snap_to_device(8.0, 2.0), 8.0);
        // 1.25x：1px 发丝线对齐到 0.8 逻辑 = 1 物理像素
        assert!((snap_to_device(1.0, 1.25) - 0.8).abs() < 1e-12);
        assert_eq!(device_pixels(1.0, 1.25), 1.0);
        // 1.5x：1px → 2 物理像素（round(1.5)）
        assert_eq!(device_pixels(1.0, 1.5), 2.0);
        assert!((snap_to_device(1.0, 1.5) - 2.0 / 1.5).abs() < 1e-12);
        // 非有限/非正 scale 回退 1
        assert_eq!(snap_to_device(3.0, 0.0), 3.0);
        assert_eq!(snap_to_device(3.0, f64::NAN), 3.0);
        assert_eq!(device_pixels(3.2, -2.0), 3.0);
    }

    #[test]
    fn sizemode_hidpi_icon_sizes() {
        // DCI：目标位图 = round(逻辑 × dpr)，层比例 = ceil(dpr)
        assert_eq!(icon_pixel_size(16.0, 1.0), 16);
        assert_eq!(icon_pixel_size(16.0, 1.25), 20); // 20.0
        assert_eq!(icon_pixel_size(16.0, 1.5), 24); // 24.0
        assert_eq!(icon_pixel_size(16.0, 2.0), 32);
        assert_eq!(icon_pixel_size(16.0, 2.4), 38); // 38.4 → 38
        assert_eq!(icon_pixel_size(0.4, 1.0), 1);
        assert_eq!(icon_layer_ratio(1.0), 1);
        assert_eq!(icon_layer_ratio(1.25), 2);
        assert_eq!(icon_layer_ratio(2.0), 2);
        assert_eq!(icon_layer_ratio(2.4), 3);
        assert_eq!(icon_layer_ratio(0.0), 1);
    }

    #[test]
    fn sizemode_preview_scaling_rounds() {
        // 预览缩放不再截断：773.28 → 773、0.4 → 0、0.5 → 1（四舍五入）
        assert_eq!(preview_px(1074.0, 0.72), 773.0);
        assert_eq!(preview_px(0.4, 1.0), 0.0);
        assert_eq!(preview_px(0.5, 1.0), 1.0);
        assert_eq!(preview_px(1.5, 1.0), 2.0);
        assert_eq!(preview_px(100.0, 0.75), 75.0);
        assert_eq!(preview_px(10.0, 0.0), 10.0); // scale 回退 1
    }
}
