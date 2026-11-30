//! DTK 控件库（T10-T28 逐族实现）。
//!
//! 实现三分法：A=gpui-kit 组件+DTK 主题覆盖；B=gpui base 原语拼装；
//! C=纯自研 custom element。像素规格见 `.relay/PLAN.md` 关键规格速查。

pub mod buttons;
pub mod dialogs;
pub mod inputs;
pub mod listview;
pub mod progress;
pub mod scrollbar;
pub mod selectors;
pub mod treeview;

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

pub use inputs::{
    EchoMode, FileDialogMode, SpinBoxLogic, SuggestSideButton, file_chooser_edit, line_edit,
    line_edit_height_for, new_echo, password_edit, search_edit, side_button_width_for, spin_box,
    sync_password_masked, text_edit, ICON_FOLDER_OPEN, ICON_PASSWORD_HIDE, ICON_PASSWORD_SHOW,
    ICON_SEARCH, SEARCH_ICON_EDITING_X,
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
