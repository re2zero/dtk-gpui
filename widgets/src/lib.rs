//! DTK 控件库（T10-T28 逐族实现）。
//!
//! 实现三分法：A=gpui-kit 组件+DTK 主题覆盖；B=gpui base 原语拼装；
//! C=纯自研 custom element。像素规格见 `.relay/PLAN.md` 关键规格速查。

mod flags;

pub mod about;
pub mod alert;
pub mod buttons;
pub mod dialogs;
pub mod drawer;
pub mod edits;
pub mod effects;
pub mod filedialog;
pub mod floating;
pub mod imageviewer;
pub mod inputs;
pub mod listview;
pub mod progress;
pub mod scrollbar;
pub mod selectors;
pub mod sizemode;
pub mod tabbar;
pub mod tooltip;
pub mod treeview;
pub mod window;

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

pub use dialogs::{
    dialog_button_gap, dialog_frame_color, dialog_height_for, dialog_icon_size_for,
    dialog_line_color, dialog_message_color, dialog_separator_height_for, dialog_title_color,
    dialog_titlebar_height_for, dialog_width_for, input_dialog_button_specs, Dialog, DialogButton,
    DialogButtonKind, Frame, HorizontalLine, InputDialog, VerticalLine, DIALOG_BORDER_RADIUS,
    DIALOG_BUTTON_MARGIN, DIALOG_BUTTON_SPACING, DIALOG_CLOSE_ICON_SIZE, DIALOG_CLOSE_RADIUS,
    DIALOG_CLOSE_SIZE, DIALOG_CONTENT_MARGIN, DIALOG_CONTENT_SPACING, DIALOG_DEFAULT_HEIGHT,
    DIALOG_DEFAULT_WIDTH, DIALOG_ICON_SIZE, DIALOG_ICON_SIZE_COMPACT, DIALOG_MESSAGE_ALPHA,
    DIALOG_MESSAGE_FONT_SIZE, DIALOG_SEPARATOR_HEIGHT, DIALOG_SEPARATOR_HEIGHT_COMPACT,
    DIALOG_SEPARATOR_WIDTH, DIALOG_TEXT_LINE_HEIGHT, DIALOG_TEXT_SPACING, DIALOG_TITLE_ALPHA,
    DIALOG_TITLEBAR_HEIGHT, DIALOG_TITLEBAR_HEIGHT_COMPACT, DIALOG_TITLE_FONT_SIZE,
    INPUT_DIALOG_CANCEL_TEXT, INPUT_DIALOG_OK_TEXT,
};

pub use drawer::{
    add_expand, arrow_icon_name, collapse_targets, drawer_content_height, drawer_frame_color,
    drawer_height, drawer_radius_for, drawer_separator_blended, drawer_separator_color,
    ease_in_quad, header_height_for, next_expand_id, remove_expand, set_animation_duration,
    set_animation_enabled, set_expand, set_expanded_separator_visible, set_id,
    set_separator_visible, switch_slot_size, switch_slot_top, toggle_expand, ArrowLineDrawer,
    Drawer, DrawerGroupState, DrawerState, HeaderLine, SwitchLineExpand, CONTENT_HEADER_HEIGHT,
    DRAWER_ANIMATION_MS, DRAWER_ARROW_ICON_SIZE, DRAWER_BORDER_WIDTH, DRAWER_HEADER_FONT_SIZE,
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
    EchoMode, FileDialogMode, SpinBoxLogic, SuggestSideButton, file_chooser_edit, line_edit,
    line_edit_height_for, new_echo, password_edit, search_edit, side_button_width_for, spin_box,
    sync_password_masked, text_edit, ICON_FOLDER_OPEN, ICON_PASSWORD_HIDE, ICON_PASSWORD_SHOW,
    ICON_SEARCH, SEARCH_ICON_EDITING_X,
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
    CheckBox, RadioButton, SwitchButton, TriState, CHECKBOX_INDICATOR_SIZE, RADIO_INDICATOR_SIZE,
    SELECTOR_DISABLED_OPACITY, SELECTOR_SPACING, SLIDER_GROOVE_HEIGHT, slider, slider_handle_size,
    slider_ratio, slider_snap, slider_tick_positions, switch_groove_color,
    switch_groove_size_for, switch_handle_off_color, switch_handle_size_for,
};
pub use listview::{
    BackgroundType, CornerRadii, ItemPosition, ListView, ListViewState, BOUNCE_BACK_MS,
    BOUNCE_FORWARD_MS, LIST_ICON_SIZE, LIST_ITEM_HEIGHT, LIST_ITEM_WIDTH, bounce_delta,
    delegate_margins, in_quart, item_background_hover, item_corner_radii, item_position,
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
pub use treeview::{
    BackgroundGroup, ChevronDir, FlatRow, GroupBox, HeaderView, SortIndicator, TreeNode, TreeView,
    TreeViewState, BRANCH_SIZE, GROUPBOX_LABEL_HEIGHT, GROUPBOX_LABEL_SPACING, GROUPBOX_LABEL_X,
    GROUPBOX_RADIUS, HEADER_SECTION_HEIGHT, HEADER_SECTION_PADDING, TREE_INDENT, TREE_ROW_HEIGHT,
    chevron_points, flatten_tree, group_corner_radii, group_item_spacing, group_margins_default,
    groupbox_background_y, groupbox_top_padding, header_sort_arrow, layout_spacing_for,
};
pub use scrollbar::{
    ScrollArea, ScrollAreaState, ScrollBar, ScrollBarPhase, SCROLLBAR_ACTIVE_WIDTH,
    SCROLLBAR_HIDE_DURATION_MS, SCROLLBAR_HIDE_OPACITY, SCROLLBAR_HIDE_PAUSE_MS,
    SCROLLBAR_MIN_HANDLE, SCROLLBAR_PADDING, SCROLLBAR_WIDTH, handle_length, handle_offset,
    pos_ratio, scrollbar_bg, scrollbar_inside_border, scrollbar_outside_border,
    scrollbar_total_width, view_ratio,
};
pub use tabbar::{
    TabBar, TabBarState, TabItem, TAB_ADD_BUTTON_SIZE, TAB_ADD_GAP, TAB_BAR_HEIGHT,
    TAB_CLOSE_CIRCLE, TAB_CLOSE_EXTRA, TAB_CLOSE_RIGHT_MARGIN, TAB_CLOSE_SIZE, TAB_DRAG_DISTANCE,
    TAB_FLASH_LOOP_MS, TAB_FLASH_MS, TAB_FONT_FAMILY, TAB_FONT_SIZE, TAB_HIT_HEIGHT,
    TAB_HIT_TOP, TAB_ICON_GAP, TAB_ICON_SIZE, TAB_PAINT_INSET_X, TAB_PAINT_INSET_Y,
    TAB_WIDTH_BASE, drag_preview_order, flash_opacity, layout_tab_rects, measure_text_width,
    moved_tab_index, remap_index, selected_after_remove, tab_close_rect, tab_close_visible,
    tab_index_at, tab_insert_index, tab_mask_color, tab_paint_rect, tab_width,
};
pub use imageviewer::{
    FitMode, ImageRect, ImageViewer, ImageViewerState, CROP_MASK_ALPHA, MAX_SCALE_FACTOR,
    MIN_SCALE_FACTOR, VIEWER_DEFAULT_HEIGHT, VIEWER_DEFAULT_WIDTH, WHEEL_ANGLE_DIVISOR,
    WHEEL_ANGLE_PER_NOTCH, WHEEL_ZOOM_BASE, auto_fit_is_widget, clamp_pan, clamp_scale,
    crop_pixels, display_rect, effective_scale, fit_scale, next_rotation, normalize_crop_rect,
    rotated_dims, wheel_zoom_factor, zoom_pan,
};
pub use tooltip::{
    ArrowDirection, ArrowRectangle, ArrowSpec, HoverToolTip, PathCmd, ToolTip, ToolTipState,
    ARROW_BORDER_ALPHA, ARROW_BORDER_WIDTH, ARROW_HEIGHT, ARROW_MARGIN, ARROW_RADIUS,
    ARROW_ROUND_STYLE_HEIGHT, ARROW_ROUND_STYLE_WIDTH, ARROW_SHADOW_ALPHA, ARROW_SHADOW_BLEED,
    ARROW_SHADOW_BLUR, ARROW_SHADOW_OFFSET_Y, ARROW_SIDE_SIZE, ARROW_WIDTH,
    TOOLTIP_FONT_SIZE, TOOLTIP_FRAME_RADIUS, TOOLTIP_LINE_HEIGHT, TOOLTIP_MAX_WIDTH,
    TOOLTIP_PADDING_X, TOOLTIP_SHADOW_BLEED, TOOLTIP_SHOW_DELAY_MS, arrow_content_offset,
    arrow_cross, arrow_path, arrow_rectangle, arrow_shadow_layers, arrow_size, arrow_tip,
    hide_tooltip, schedule_tooltip, show_tooltip, tooltip_size,
};
pub use floating::{
    FLOATING_BORDER_ALPHA_DARK, FLOATING_BORDER_ALPHA_LIGHT, FLOATING_WINDOW_RADIUS,
    FloatingWidget, MESSAGE_ACTION_HEIGHT, MESSAGE_ANIMATED_SPACING, MESSAGE_ANIMATION_MS,
    MESSAGE_BOTTOM_GAP_ANIMATED, MESSAGE_CLOSE_SIZE, MESSAGE_CONTENT_MARGIN,
    MESSAGE_EXTRA_TEXT_WIDTH, MESSAGE_FONT_FAMILY, MESSAGE_FONT_SIZE, MESSAGE_ICON_SIZE,
    MESSAGE_LINE_HEIGHT, MESSAGE_MAX_TRANSIENT, MESSAGE_PADDING, MESSAGE_SPACING,
    MESSAGE_TIMER_MS, MessageManager, MessageManagerState, MessageSpec, MessageType,
    clear_messages, close_message, ease_out_cubic, floating_border_color, floating_box_shadow,
    floating_frame_radius_for, floating_shadow_margins_for, floating_shadow_offset_y_for,
    floating_shadow_radius_for, floating_size_for, manager_bottom_offset_for,
    manager_content_width_for, message_action_height_for, message_action_width_for,
    message_cap_allows, message_close_size_for, message_content_height_for, message_height_for,
    message_icon_size_for, message_spacing_for, message_width_for, remove_message, send_message,
    send_message_with_cap,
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
    menu_box_shadow, menu_height_for, menu_rect, menu_separator_color, menu_text_color,
    menu_width_for_text, reset_titlebar_button_flags, tint_glyph, titlebar_center_insets,
    titlebar_height_for,
    titlebar_height_with_setting, titlebar_icon_size_for, titlebar_left_width,
    titlebar_right_width, titlebar_separator_color, titlebar_shadow_alpha,
    titlebar_shadow_gradient, window_border_color, window_box_shadow, window_button_background,
    window_button_glyph_color, window_button_size_for, window_radius_for, window_shell_metrics,
    with_quit_full, Titlebar, TitlebarMenu, TitlebarMenuItem, WindowButton, WindowFrame,
    WindowGlyph, MENU_ARROW_HEIGHT, MENU_ARROW_WIDTH, MENU_BORDER_ALPHA, MENU_FONT_SIZE,
    MENU_ITEM_HEIGHT, MENU_ITEM_MARGIN_X, MENU_LINE_HEIGHT, MENU_PADDING_Y, MENU_RADIUS,
    MENU_SEPARATOR_ALPHA, MENU_SEPARATOR_HEIGHT, MENU_TEXT_INSET, MENU_TEXT_RIGHT,
    TITLEBAR_FONT_SIZE, TITLEBAR_HEIGHT, TITLEBAR_HEIGHT_COMPACT, TITLEBAR_ICON_SIZE,
    TITLEBAR_ICON_SIZE_COMPACT, TITLEBAR_ICON_SLOT, TITLEBAR_LINE_HEIGHT,
    TITLEBAR_SIDEBAR_BUTTON, TITLEBAR_SEPARATOR_ALPHA, TITLEBAR_SHADOW_ALPHA_DARK,
    TITLEBAR_SHADOW_ALPHA_LIGHT, TITLEBAR_SHADOW_HEIGHT, WINDOW_BORDER_ALPHA,
    WINDOW_BORDER_WIDTH, WINDOW_BUTTON_OVERLAY_ALPHA, WINDOW_RADIUS, WINDOW_SHADOW_ALPHA,
    WINDOW_SHADOW_ALPHA_ACTIVE, WINDOW_SHADOW_MARGIN, WINDOW_SHADOW_OFFSET_Y,
    WINDOW_SHADOW_RADIUS,
};
