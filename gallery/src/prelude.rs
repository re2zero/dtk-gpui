//! gallery 公共导入前奏。
//!
//! 拆分前 `main.rs` 是单模块，所有页面共享同一份 `use`。拆成组件模块后
//! 统一经 `use crate::prelude::*;` 取用，避免每个页面重复长导入表。

#![allow(unused_imports)]

pub(crate) use std::path::PathBuf;
pub(crate) use std::process::Command;
pub(crate) use std::sync::Arc;
pub(crate) use std::time::Duration;

pub(crate) use gpui_kit::component::input::{InputState, TextareaState};
pub(crate) use gpui_kit::component::slider::SliderState;
pub(crate) use gpui_kit::prelude::*;
pub(crate) use gpui_kit::{
    px, size, Bounds, Context, IntoElement, Render, SharedString, Window, WindowBounds,
    WindowOptions,
};
pub(crate) use icons::{DtkIcon, DtkIconState};
pub(crate) use theme::{ActiveDtkTheme, ColorType, DtkTheme};
pub(crate) use widgets::{
    default_window_buttons, file_accept_text, file_chooser_edit, filter_entry_indices, joined_path,
    line_edit, password_edit, scan_directory, search_edit, spin_box, text_edit,
    titlebar_height_for, titlebar_shadow_gradient, AboutDialog, ArrowLineDrawer, BackgroundType,
    ButtonBox, ButtonBoxButton, CheckBox, CircleProgress, ColoredProgressBar, ComboBox,
    CommandLinkButton,
    CrumbEdit, Dialog, DialogButton, Drawer, FileDialog, FileDialogMode, FileEntry, FileFilter,
    FileHistory, FileSidebarKey, FileViewMode, FloatingButton, Frame, HeaderLine, HorizontalLine,
    IconButton, ImageViewer, IndeterminateProgressBar, InputDialog, Ipv4LineEdit, KeySequenceEdit,
    LicenseDialog, LicenseInfo, LicensePage, ListView, ProgressBar, PushButton, RadioButton,
    SegmentedControl, Slider, Spinner, SpinnerSize, SwitchButton, SwitchLineExpand, TabBar, TabItem,
    TickDirection,
    TickEffect, Titlebar, TitlebarMenu, TitlebarMenuItem, ToolButton, VerticalLine, WindowButton,
    WindowFrame, CONTENTS_MARGINS, CONTENTS_SPACING,
};

pub(crate) use crate::ui::{label_caption, section};
