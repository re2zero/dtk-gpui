//! DTK 控件库（T10-T28 逐族实现）。
//!
//! 实现三分法：A=gpui-kit 组件+DTK 主题覆盖；B=gpui base 原语拼装；
//! C=纯自研 custom element。像素规格见 `.relay/PLAN.md` 关键规格速查。

mod flags;

// i18n! 须在 crate root 展开（生成 _rust_i18n_t 后端）；目录 widgets/locales/。
rust_i18n::i18n!("locales", fallback = "en");

pub mod a11y;
pub mod about;
pub mod alert;
pub mod buttons;
pub mod combobox;
pub mod comet;
pub mod dialogs;
pub mod drawer;
pub mod edits;
pub mod effects;
pub mod filedialog;
pub mod fileview_statusbar;
pub mod floating;
pub mod i18n;
pub mod iconview;
pub mod imageviewer;
pub mod inputs;
pub mod listview;
pub mod motion;
pub mod platform_paths;
pub mod progress;
pub mod scrollbar;
pub mod segmented;
pub mod selectors;
pub mod sizemode;
pub mod tabbar;
pub mod tooltip;
pub mod treeview;
pub mod window;
pub mod window_effects;
#[cfg(target_os = "linux")]
pub mod window_shape;

// a11y 语义层（M12）：控件用 `A11yExt` 统一设置 role/id/label。
pub use a11y::A11yExt;

// 动效语义组件（M13）：presence / selection_indicator / animated_number / collapse。
pub use motion::{
    AnimatedNumber, Collapse, IndicatorRect, Presence, PresenceState, SelectionIndicator,
    collapse_height, format_number, format_percent, lerp_rect, rect_for_selected,
};

// ABOUT_*_TIP 已 deprecated（T19 key 化）；兼容期保留 re-export。
#[allow(deprecated)]
pub use about::{
    about_acknowledgement_text, about_columns, about_label_color, about_link_color,
    about_red_dot_color, about_title_color, license_back_button_color, license_back_button_hover,
    license_line_color, license_row_hover, license_row_is_alternate, license_row_layers,
    license_text_color, license_text_width, AboutDialog, LicenseComponent, LicenseDialog,
    LicenseInfo, LicenseInfoError, LicensePage, ABOUT_ACKNOWLEDGEMENTS_TIP,
    ABOUT_ACKNOWLEDGEMENT_TEXT, ABOUT_COMPANY_GAP,
    ABOUT_CONTENT_MARGIN, ABOUT_COLUMN_GAP, ABOUT_DESCRIPTION_TIP, ABOUT_DIALOG_HEIGHT,
    ABOUT_DIALOG_WIDTH, ABOUT_FEATURE_GAP, ABOUT_FEATURE_TEXT, ABOUT_HOMEPAGE_TIP,
    ABOUT_LABEL_FONT_SIZE, ABOUT_LABEL_LINE_HEIGHT, ABOUT_LEFT_STRETCH, ABOUT_LEFT_TOP,
    ABOUT_LICENSE_TIP, ABOUT_LINK_ALPHA, ABOUT_LINK_B, ABOUT_LINK_G, ABOUT_LINK_R,
    ABOUT_LOGO_GAP, ABOUT_LOGO_SIZE, ABOUT_LOGO_SLOT_HEIGHT, ABOUT_MAIN_HEIGHT,
    ABOUT_OPEN_SOURCE_WORDS, ABOUT_PRODUCT_FONT_SIZE, ABOUT_PRODUCT_GAP,
    ABOUT_PRODUCT_LINE_HEIGHT, ABOUT_PRODUCT_NAME_HEIGHT, ABOUT_RED_DOT_DIAMETER,
    ABOUT_RED_DOT_SIZE, ABOUT_RIGHT_MARGIN, ABOUT_RIGHT_STRETCH, ABOUT_SECTION_GAP,
    ABOUT_TEXT_WIDTH, ABOUT_TIP_FONT_SIZE, ABOUT_TIP_LINE_HEIGHT, ABOUT_TITLEBAR_HEIGHT,
    ABOUT_TITLE_ALPHA, ABOUT_TITLE_FONT_SIZE, ABOUT_TITLE_LINE_HEIGHT, ABOUT_VERSION_TIP,
    LICENSE_BACK_BUTTON_SIZE, LICENSE_BACK_BUTTON_TOP, LICENSE_BACK_GLYPH_H,
    LICENSE_BACK_GLYPH_W, LICENSE_BODY_FONT_SIZE, LICENSE_BODY_GAP, LICENSE_BODY_LINE_HEIGHT,
    LICENSE_DETAIL_MARGIN, LICENSE_DIALOG_HEIGHT, LICENSE_DIALOG_WIDTH, LICENSE_LINE_SLOT_HEIGHT,
    LICENSE_META_FONT_SIZE, LICENSE_META_LINE_HEIGHT, LICENSE_NAME_FONT_SIZE,
    LICENSE_NAME_GAP, LICENSE_NAME_LINE_HEIGHT, LICENSE_ROW_ARROW_H, LICENSE_ROW_ARROW_RIGHT,
    LICENSE_ROW_ARROW_SLOT, LICENSE_ROW_ARROW_W, LICENSE_ROW_FONT_SIZE, LICENSE_ROW_HEIGHT,
    LICENSE_ROW_LINE_HEIGHT, LICENSE_ROW_TEXT_LEFT, LICENSE_TITLE, LICENSE_TITLEBAR_GAP,
    LICENSE_TITLEBAR_HEIGHT, LICENSE_TITLEBAR_MARGIN,
};

pub use alert::{
    AlertControl, AlertMessageAlignment, AlertState, alert_background, alert_box_shadow,
    alert_color, alert_line_edit, alert_message_color, alert_message_gap_for,
    alert_message_max_width, alert_shadow_margins_for, alert_shadow_offset_y_for,
    alert_shadow_radius_for, alert_spin_box, alert_tooltip_background, alert_tooltip_border,
    alert_tooltip_radius_for, hide_alert_message, set_alert, show_alert_message, ALERT_COLOR,
    ALERT_DEFAULT_DURATION_MS, ALERT_FONT_SIZE, ALERT_MAX_WIDTH_INSET,
};

// INPUT_DIALOG_*_TEXT / input_dialog_button_specs 已 deprecated（T19 key 化）；
// 兼容期保留 re-export（#[allow] 必须挂在整条 use 上，花括号内不允许属性）。
#[allow(deprecated)]
pub use dialogs::{
    dialog_button_gap, dialog_frame_color, dialog_height_for, dialog_icon_size_for,
    dialog_line_color, dialog_message_color, dialog_separator_height_for, dialog_title_color,
    dialog_titlebar_height_for, dialog_width_for, input_dialog_button_spec_keys,
    input_dialog_button_specs, line_offset_in_slot,
    Dialog, DialogButton, DialogButtonKind, Frame, HorizontalLine, InputDialog, VerticalLine,
    CONTENTS_MARGINS, CONTENTS_SPACING, DIALOG_BORDER_RADIUS, DIALOG_BUTTON_MARGIN, DIALOG_BUTTON_SPACING, DIALOG_CLOSE_ICON_SIZE, DIALOG_CLOSE_RADIUS,
    DIALOG_CLOSE_SIZE, DIALOG_CONTENT_MARGIN, DIALOG_CONTENT_SPACING, DIALOG_DEFAULT_HEIGHT,
    DIALOG_DEFAULT_WIDTH, DIALOG_ICON_SIZE, DIALOG_ICON_SIZE_COMPACT, DIALOG_MESSAGE_ALPHA,
    DIALOG_MESSAGE_FONT_SIZE, DIALOG_SEPARATOR_HEIGHT, DIALOG_SEPARATOR_HEIGHT_COMPACT,
    DIALOG_SEPARATOR_WIDTH, DIALOG_TEXT_LINE_HEIGHT, DIALOG_TEXT_SPACING, DIALOG_TITLE_ALPHA,
    LINE_SLOT_SIZE,
    DIALOG_TITLEBAR_HEIGHT, DIALOG_TITLEBAR_HEIGHT_COMPACT, DIALOG_TITLE_FONT_SIZE,
    INPUT_DIALOG_CANCEL_TEXT, INPUT_DIALOG_OK_TEXT,
};

pub use drawer::{
    add_expand, arrow_icon_name, collapse_targets, drawer_bottom_separator_visible,
    drawer_content_height, drawer_frame_color, drawer_height, drawer_radius_for,
    drawer_separator_blended, drawer_separator_color, ease_in_quad, header_height_for,
    next_expand_id, remove_expand, set_animation_duration, set_animation_enabled, set_expand,
    set_expanded_separator_visible, set_id, set_separator_visible, switch_slot_size,
    switch_slot_top, toggle_expand, ArrowLineDrawer, Drawer, DrawerGroupState, DrawerState,
    HeaderLine, SwitchLineExpand, CONTENT_HEADER_HEIGHT, DRAWER_ANIMATION_MS,
    DRAWER_ARROW_ICON_SIZE, DRAWER_ARROW_POINTS, DRAWER_ARROW_STROKE_WIDTH,
    DRAWER_BORDER_WIDTH, DRAWER_HEADER_BLEED, DRAWER_HEADER_FONT_SIZE,
    DRAWER_HEADER_LINE_HEIGHT, DRAWER_SEPARATOR_HEIGHT, EXPAND_HEADER_HEIGHT,
    HEADER_LEFT_MARGIN, HEADER_RIGHT_MARGIN, SWITCH_FOCUS_MARGIN,
};
pub use edits::{
    append_crumbs, crumb_frame_margins, crumb_gradient, crumb_intrinsic_size, crumb_panel_margin,
    crumb_radius_for, crumb_visual_size, ipv4_focus, ipv4_from_text, ipv4_masked_text,
    ipv4_segment_is_valid, ipv4_text, key_label_background, key_label_min_height_for,
    key_label_shadow, key_sequence_parts, key_sequence_start_recording, key_sequence_text,
    parse_key_sequence, qt_key_name, qt_modifier_names, remove_crumb_at, replace_writing,
    set_ipv4_masked, simplify_text, split_crumb_text, Crumb, CrumbEdit, CrumbEditState,
    CrumbTagColor, Ipv4LineEdit, Ipv4LineEditState, KeySequenceEdit, KeySequenceEditState,
    KeySequenceEvent, CRUMB_DEFAULT_SPLITTER, CRUMB_EDIT_FONT_SIZE, CRUMB_EDIT_LINE_HEIGHT,
    CRUMB_GRADIENTS, CRUMB_GRADIENT_COUNT, CRUMB_OBJECT_LEFT_MARGIN, CRUMB_OBJECT_TOP_MARGIN,
    IPV4_SEGMENT_COUNT, IPV4_SEGMENT_PATTERN, KEY_SEQUENCE_FONT_SIZE, KEY_SEQUENCE_HINT,
    KEY_SEQUENCE_HINT_FONT_SIZE, KEY_SEQUENCE_LINE_HEIGHT, KEY_SEQUENCE_MAX_KEYS,
};
pub use inputs::{
    EchoMode, FileDialogMode, SpinBoxLogic, SuggestSideButton, file_chooser_edit,
    file_chooser_edit_with, line_edit, line_edit_height_for, line_edit_with, new_echo,
    password_edit, password_edit_with, search_edit, search_edit_with, side_button_width_for,
    spin_box, spin_box_with, sync_password_masked, text_edit, text_edit_with, ICON_FOLDER_OPEN,
    ICON_PASSWORD_HIDE, ICON_PASSWORD_SHOW, ICON_SEARCH, SEARCH_ICON_EDITING_X,
};
pub use effects::{
    CircleProgress, TickDirection, TickEffect, WaterProgressState, circle_chunk_sweep_deg,
    circle_default_background_color, circle_default_chunk_color, circle_progress_geometry,
    circle_progress_ratio, start_water_progress, stop_water_progress, tick_duration_ms,
    tick_offsets, water_back_offset, water_box_shadow, water_front_offset, water_gradient_end,
    water_gradient_start, water_image_size, water_level_y, water_percent_font, water_pop_color,
    water_pop_x, water_pop_y, water_progress, water_text_font, water_wave_color, wave_y_at,
    CIRCLE_DEFAULT_LINE_WIDTH, CIRCLE_DEFAULT_VALUE, TICK_DEFAULT_SPEED, WATER_ANIMATION_CYCLE_S,
    WATER_BACK_SPEED, WATER_FRONT_SPEED, WATER_IMAGE_HEIGHT_RATIO, WATER_IMAGE_WIDTH_RATIO,
    WATER_MIN_SIZE, WATER_POPS, WATER_POP_SPEED, WATER_SVG_HEIGHT, WATER_SVG_WIDTH,
    WATER_TIMER_MS, WAVE_Y_TABLE,
};
pub use comet::{
    comet_particle, comet_particle_count, comet_playhead_x, comet_ratio_at, comet_track_inset,
    start_comet_progress, stop_comet_progress, CometParticle, CometProgress, CometProgressState,
    COMET_DEFAULT_HEIGHT, COMET_DEFAULT_WIDTH, COMET_DOT_GAP, COMET_DRAG_PARTICLES_PER_SECOND,
    COMET_MAX_PARTICLES, COMET_PARTICLES_PER_SECOND, COMET_TIMER_MS, COMET_TRACK_INSET_RATIO,
};
pub use filedialog::{
    FileDialog, FileDialogMetrics, FileEntry, FileEntryKind, FileFilter, FileGlyph, FileHistory,
    FileSidebarKey, FileViewMode, entry_icon_name, file_accept_text, file_count_text,
    file_dialog_accept_colors, file_dialog_border, file_dialog_button_bg, file_dialog_chrome_bg,
    file_dialog_clear_circle, file_dialog_content_bg, file_dialog_edit_bg,
    file_dialog_footer_bg, file_dialog_metrics, file_dialog_selected_color,
    file_dialog_selection_bg, file_dialog_separator, file_dialog_sidebar_bg,
    file_dialog_slider_track, file_dialog_text_color, file_dialog_tile_bg, file_dialog_title,
    file_dialog_title_color, file_grid_card_rect, file_grid_columns, file_grid_index_at,
    file_name_label, file_sidebar_index_at, filter_entry_indices, format_size, glob_match,
    glyph_paths, joined_path, scan_directory, sort_file_entries, xdg_user_dir, DialogRect,
    FD_HEIGHT, FD_WIDTH, FD_RADIUS,
};
pub use selectors::{
    CheckBox, RadioButton, Slider, SliderOrientation, SwitchButton, TriState,
    CHECKBOX_CHECKED_RADIUS, CHECKBOX_CHECKED_SIZE, CHECKBOX_INDICATOR_SIZE, RADIO_INDICATOR_SIZE,
    SELECTOR_DISABLED_OPACITY, SELECTOR_LEFT_INSET, SELECTOR_ROW_HEIGHT, SELECTOR_SPACING,
    SLIDER_GROOVE_HEIGHT, SLIDER_HANDLE_LENGTH, SLIDER_HANDLE_THICKNESS, SLIDER_ICON_SIZE,
    SLIDER_MARGIN, SLIDER_ROW_HEIGHT, SLIDER_TICK_LENGTH, SLIDER_TICK_STRIP_HEIGHT,
    SWITCH_FOCUS_RESERVE, slider, slider_handle_offset, slider_handle_size, slider_ratio,
    slider_snap, slider_tick_positions, slider_tick_x, switch_button_size_for, switch_groove_color,
    switch_groove_size_for, switch_handle_off_color, switch_handle_size_for,
};
pub use listview::{
    BackgroundType, CornerRadii, ItemPosition, ListView, ListViewState, BOUNCE_BACK_MS,
    BOUNCE_FORWARD_MS, LIST_ICON_SIZE, LIST_ITEM_HEIGHT, LIST_ITEM_WIDTH, bounce_delta,
    delegate_margins, in_quart, item_background_hover, item_corner_radii, item_position,
};
pub use iconview::{
    IconItemState, IconRect, IconView, IconViewItem, IconViewState, DEFAULT_ICON_GRID_WIDTH_LEVEL,
    DEFAULT_ICON_SIZE_LEVEL, ICON_GRID_DENSITY_MAX, ICON_GRID_DENSITY_MIN, ICON_GRID_DENSITY_STEP,
    ICON_HORIZONTAL_MARGIN, ICON_MODE_BACK_RADIUS_COEFFICIENT, ICON_MODE_COLUMN_PADDING,
    ICON_MODE_ICON_SPACING, ICON_MODE_RECT_RADIUS, ICON_MODE_TEXT_PADDING, ICON_SIZE_LARGE_STEP,
    ICON_SIZE_MAX, ICON_SIZE_MIDDLE, ICON_SIZE_MIN, ICON_SIZE_NORMAL_STEP, ICON_TEXT_LINE_HEIGHT,
    ICON_TEXT_SIZE, ICON_VIEW_SPACING, icon_background_radius, icon_column_count,
    icon_column_margin, icon_grid_densities, icon_grid_pitch, icon_grid_width_for_level,
    icon_horizontal_margin, icon_item_background_color, icon_item_background_rect,
    icon_item_base_height, icon_item_height, icon_item_icon_rect, icon_item_label_rect,
    icon_item_rect, icon_item_width, icon_size_for_level, icon_size_levels,
    icon_vertical_top_margin, qcolor_lighter,
};
pub use fileview_statusbar::{
    count_message, fill_template, selection_message, size_string, FileViewStatusBar,
    FileViewStatusBarState, StatusBarStrings, STATUS_BAR_BOTTOM_MARGIN,
    STATUS_BAR_CENTER_SPACING, STATUS_BAR_CONTENT_HEIGHT, STATUS_BAR_HEIGHT,
    STATUS_BAR_RIGHT_MARGIN, STATUS_BAR_SCALING_INITIAL_MAX, STATUS_BAR_SCALING_SLIDER_WIDTH,
    STATUS_BAR_SCALING_STRETCH_HEIGHT, STATUS_BAR_SCALING_STRETCH_MAX_WIDTH,
    STATUS_BAR_SPINNER_SIZE, STATUS_BAR_TIP_FONT_SIZE, STATUS_BAR_TIP_MIN_WIDTH,
};
pub use progress::{
    ColoredProgressBar, IndeterminateProgressBar, ProgressBar, Spinner, SpinnerSize,
    INDETERMINATE_BLOCK_WIDTH, INDETERMINATE_SPOT_MS, INDETERMINATE_SPOT_WIDTH,
    INDETERMINATE_SPEED, PROGRESS_HEIGHT, PROGRESS_RADIUS, PROGRESS_WIDTH,
    SPINNER_TRAIL_OPACITIES, colored_progress_color, indeterminate_block_cycle_ms,
    indeterminate_block_x, indeterminate_block_border_color, indeterminate_radius,
    indeterminate_spot_color, indeterminate_spot_x, indeterminate_track_color,
    progress_fill_ratio, progress_gradient_color, progress_shadow_color, progress_track_color,
    spinner_circle_positions, spinner_cycle_ms, spinner_geometry,
};
pub use buttons::{
    ButtonBox, ButtonBoxButton, BrushRole, BrushState, ButtonColors, ButtonKind, CommandLinkButton,
    FloatingButton, IconButton, PushButton, SuggestButton, ToolButton, WarningButton,
    button_box_alphas, button_minimized_size_for, button_geometry, disabled_color,
    frame_radius_for, generated_brush, resolve_button_colors,
};
pub use combobox::{
    COMBO_ARROW_WIDTH, COMBO_DEFAULT_WIDTH, COMBO_ITEM_HEIGHT, COMBO_MAX_VISIBLE_ITEMS,
    COMBO_POPUP_GAP, COMBO_POPUP_PADDING, COMBO_POPUP_RADIUS, COMBO_TEXT_LEFT, COMBO_TEXT_RIGHT,
    ComboBox, ComboBoxModel, ComboBoxState, EditableComboBox, EditableComboBoxState,
    combo_popup_shadow,
};
pub use segmented::{
    SEGMENT_GAP, SEGMENT_HEIGHT, SEGMENT_MIN_WIDTH, SEGMENT_RADIUS, SEGMENT_TEXT_PADDING,
    SegmentedControl, SegmentedControlState, SegmentedModel,
};
pub use treeview::{
    BackgroundGroup, ChevronDir, FlatRow, GroupBox, HeaderView, SortIndicator, TreeNode, TreeView,
    TreeViewState, GROUPBOX_LABEL_HEIGHT, GROUPBOX_LABEL_X, GROUPBOX_RADIUS, HEADER_ARROW_MARGIN,
    HEADER_ARROW_W, HEADER_ARROW_ZONE, HEADER_SECTION_BG_DARK, HEADER_SECTION_HEIGHT,
    HEADER_SEPARATOR_DARK, HEADER_SEPARATOR_H, HEADER_SEPARATOR_LIGHT, HEADER_SEPARATOR_TOP,
    TREE_INDENT, TREE_ROW_HEIGHT, TREE_TEXT_INSET, branch_arrow, chevron_points,
    flatten_tree, group_corner_radii, group_item_spacing, group_margins_default,
    groupbox_background_y, groupbox_top_padding, header_sort_arrow, layout_spacing_for,
};
pub use scrollbar::{
    ScrollArea, ScrollAreaState, ScrollBar, ScrollBarPhase, ScrollDrag,
    SCROLLBAR_FADE_DURATION_MS, SCROLLBAR_FADE_PAUSE_MS, SCROLLBAR_FADE_TICK_MS,
    SCROLLBAR_FADE_TOTAL_MS, SCROLLBAR_HANDLE_MARGIN, SCROLLBAR_HANDLE_SPACING,
    SCROLLBAR_MIN_HANDLE, SCROLLBAR_STRIP_WIDTH, fade_opacity, handle_cross_offset,
    handle_length, handle_offset, handle_thickness, pos_ratio, reveal_scrollbar, scrollbar_fill,
    scrollbar_inside_border, scrollbar_outside_border, view_ratio,
};
// TAB_FONT_FAMILY 已 deprecated（T7 系统字体默认）；兼容期保留 re-export。
#[allow(deprecated)]
pub use tabbar::{
    TabBar, TabBarState, TabItem, TAB_ADD_BUTTON_SIZE, TAB_ADD_GAP, TAB_BAR_HEIGHT,
    TAB_CLOSE_CIRCLE, TAB_CLOSE_EXTRA, TAB_CLOSE_RIGHT_MARGIN, TAB_CLOSE_SIZE, TAB_DRAG_DISTANCE,
    TAB_DRAG_OUT_MARGIN, TAB_FLASH_LOOP_MS, TAB_FLASH_MS, TAB_FONT_FAMILY, TAB_FONT_SIZE,
    TAB_HIT_HEIGHT, TAB_HIT_TOP, TAB_ICON_GAP, TAB_ICON_SIZE, TAB_ITEM_MAX_WIDTH,
    TAB_ITEM_MIN_WIDTH, TAB_PAINT_INSET_X, TAB_PAINT_INSET_Y, TAB_WIDTH_BASE, DragEnd,
    drag_out_of_bar, drag_preview_order,
    flash_opacity, layout_tab_rects, measure_text_width, moved_tab_index, remap_index,
    selected_after_remove, tab_close_rect, tab_close_visible, tab_index_at, tab_insert_index,
    tab_mask_color, tab_paint_rect, tab_width,
};
pub use imageviewer::{
    FitMode, GifAnimation, ImageRect, ImageViewer, ImageViewerState, CROP_MASK_ALPHA,
    GIF_MAX_DELAY_MS, GIF_MIN_DELAY_MS, GIF_ZERO_DELAY_MS, MAX_SCALE_FACTOR,
    MIN_SCALE_FACTOR, VIEWER_DEFAULT_HEIGHT, VIEWER_DEFAULT_WIDTH, WHEEL_ANGLE_DIVISOR,
    WHEEL_ANGLE_PER_LINE, WHEEL_ANGLE_PER_NOTCH, WHEEL_ZOOM_BASE, auto_fit_is_widget,
    clamp_pan, clamp_scale,
    crop_pixels, decode_gif, display_rect, effective_scale, fit_scale, next_rotation,
    normalize_crop_rect,
    lines_to_angle, resize_nearest, rotated_dims, snap_origin, start_gif_animation,
    stop_gif_animation, sync_gif_playing, wheel_zoom_factor, zoom_pan,
    zoom_pan_from_rect,
};
pub use tooltip::{
    ArrowDirection, ArrowRectangle, ArrowSpec, HoverToolTip, PathCmd, ToolTip, ToolTipState,
    ARROW_BORDER_ALPHA, ARROW_BORDER_ALPHA_EFFECTIVE, ARROW_BORDER_WIDTH, ARROW_HEIGHT,
    ARROW_MARGIN, ARROW_RADIUS, ARROW_ROUND_STYLE_HEIGHT, ARROW_ROUND_STYLE_WIDTH,
    ARROW_SHADOW_ALPHA, ARROW_SHADOW_BLEED, ARROW_SHADOW_BLUR, ARROW_SHADOW_OFFSET_Y,
    ARROW_SIDE_SIZE, ARROW_WIDTH, TOOLTIP_FONT_SIZE, TOOLTIP_FRAME_RADIUS, TOOLTIP_LINE_HEIGHT,
    TOOLTIP_MAX_WIDTH, TOOLTIP_PADDING_X, TOOLTIP_PADDING_Y, TOOLTIP_SHADOW_ALPHA,
    TOOLTIP_SHADOW_BLEED, TOOLTIP_SHADOW_BLUR, TOOLTIP_SHADOW_OFFSET_Y, TOOLTIP_SHOW_DELAY_MS,
    arrow_content_offset, arrow_cross, arrow_path, arrow_rectangle, arrow_shadow_layers,
    arrow_shadow_layers_with_alpha, arrow_size, arrow_tip, hide_tooltip, schedule_tooltip,
    show_tooltip, tooltip_size,
};
#[allow(deprecated)]
pub use floating::{
    FLOATING_BORDER_ALPHA_DARK, FLOATING_BORDER_ALPHA_LIGHT, FLOATING_SHADOW_ALPHA,
    FLOATING_WINDOW_RADIUS, FloatingWidget, MESSAGE_ACTION_HEIGHT, MESSAGE_ANIMATED_SPACING,
    MESSAGE_ANIMATION_MS, MESSAGE_BOTTOM_GAP_ANIMATED, MESSAGE_CLOSE_SIZE, MESSAGE_CONTENT_MARGIN,
    MESSAGE_EXTRA_TEXT_WIDTH, MESSAGE_FONT_FAMILY, MESSAGE_FONT_SIZE, MESSAGE_ICON_SIZE,
    MESSAGE_LINE_HEIGHT, MESSAGE_MAX_TRANSIENT, MESSAGE_PADDING, MESSAGE_RADIUS_EXTRA,
    MESSAGE_SPACING, MESSAGE_TIMER_MS, MessageManager, MessageManagerState, MessageSpec,
    MessageType, clear_messages, close_message, ease_out_cubic, floating_border_color,
    floating_box_shadow, floating_frame_radius_for, floating_shadow_margins_for,
    floating_shadow_offset_y_for, floating_shadow_radius_for, floating_size_for,
    manager_bottom_offset_for, manager_content_width_for, message_action_height_for,
    message_action_width_for, message_cap_allows, message_close_size_for,
    message_content_height_for, message_height_for, message_icon_gap_for, message_icon_size_for,
    message_radius_extra_allocation, message_spacing_for, message_width_for, remove_message,
    send_message, send_message_with_cap,
};

pub use sizemode::{
    DSizeMode, SizeMode, button_minimized_size, device_pixels, dialog_button_line_height,
    dialog_icon_size, element, floating_button_frame_margin, floating_button_icon_size,
    floating_button_size, floating_widget_radius, floating_widget_shadow_margins,
    floating_widget_shadow_offset_y, floating_widget_shadow_radius, frame_radius,
    icon_button_icon_size, icon_layer_ratio, icon_pixel_size, is_compact, key_label_min_height,
    layout_margin, layout_spacing, line_edit_icon_size, line_edit_side_button_width,
    menu_button_indicator, message_action_height, message_close_size, message_icon_size,
    normalize_device_scale, preview_px, slider_control_thickness, slider_length, snap_to_device, switch_button_groove_size, switch_button_handle_size,
    titlebar_height, titlebar_icon_size, titlebar_window_button_size, tooltip_frame_radius,
    top_level_window_radius,
};

pub use window::{
    decode_glyph, default_window_buttons, fg_overlay, glyph_image, menu_border_color,
    menu_box_shadow, menu_height_for, menu_panel_color, menu_rect, menu_separator_color,
    menu_text_color, menu_width_for_items, menu_width_for_items_for, menu_width_for_text,
    reset_titlebar_button_flags,
    tint_glyph, titlebar_center_insets,
    titlebar_height_for,
    titlebar_height_with_setting, titlebar_icon_size_for, titlebar_left_width,
    titlebar_right_width, titlebar_separator_color, titlebar_shadow_alpha,
    titlebar_shadow_color, titlebar_shadow_gradient, titlebar_sidebar_strip_color,
    window_border_color, window_box_shadow,
    window_button_background,
    window_button_glyph_color, window_button_size_for, window_is_screen_filled,
    live_window_radius,
    window_radius_for, window_shell_metrics,
    with_quit_full, Titlebar, TitlebarMenu, TitlebarMenuItem, WindowButton, WindowFrame,
    WindowGlyph, MENU_ARROW_HEIGHT, MENU_ARROW_WIDTH, MENU_BORDER_ALPHA, MENU_FONT_SIZE,
    MENU_ITEM_HEIGHT,
    MENU_ITEM_MARGIN_X, MENU_ITEM_RADIUS, MENU_LINE_HEIGHT, MENU_MIN_WIDTH, MENU_PADDING_Y,
    MENU_PANEL_ALPHA, MENU_RADIUS, MENU_SEPARATOR_ALPHA, MENU_SEPARATOR_ALPHA_DARK,
    MENU_SEPARATOR_HEIGHT, MENU_SUBMENU_EXTRA, MENU_TEXT_INSET, MENU_TEXT_RIGHT, MENU_ARROW_TOP,
    TITLEBAR_FRAME_RADIUS, TITLEBAR_ICON_OFFSET, TITLEBAR_LAYOUT_SPACING,
    MENU_TEXT_TOP, MENU_WIDTH_PADDING,
    TITLEBAR_FONT_SIZE, TITLEBAR_HEIGHT, TITLEBAR_HEIGHT_COMPACT, TITLEBAR_ICON_SIZE,
    TITLEBAR_ICON_SIZE_COMPACT, TITLEBAR_ICON_SLOT, TITLEBAR_LINE_HEIGHT,
    TITLEBAR_SIDEBAR_BUTTON, TITLEBAR_SEPARATOR_ALPHA, TITLEBAR_SHADOW_ALPHA_DARK,
    TITLEBAR_SHADOW_ALPHA_LIGHT, TITLEBAR_SHADOW_HEIGHT, WINDOW_BORDER_ALPHA,
    WINDOW_BORDER_WIDTH, WINDOW_BUTTON_OVERLAY_ALPHA, WINDOW_RADIUS, WINDOW_SHADOW_ALPHA,
    WINDOW_SHADOW_ALPHA_ACTIVE, WINDOW_SHADOW_MARGIN, WINDOW_SHADOW_OFFSET_Y,
    WINDOW_SHADOW_RADIUS,
};
