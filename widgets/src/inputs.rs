//! DTK 输入族（T11）——DLineEdit/DPasswordEdit/DSearchEdit/DFileChooserEdit/
//! DSpinBox/DTextEdit。
//!
//! 实现策略：编辑内核用 gpui-kit `Input`/`Textarea`/`NumberInput`（DTK 调色板已
//! 经 `theme::theme_json` 映射进 gpui-kit 主题，底色/边框/圆角随亮暗切换），
//! 本 crate 负责把 DTK 像素规格与特征装饰（suggest 眼钮、搜索前缀、文件选择
//! 后钮、数字步进）套上去。
//!
//! 真值来源：
//! - 输入框高：`dstyle.cpp` PM_ButtonMinimizedSize 24/36（DTK 控件统一最小高）。
//! - 右侧特征钮宽：`dlineedit_p.h` defaultButtonWidth = DSizeModeHelper(28, 40)。
//! - 眼钮：`dpasswordedit.cpp`——DSuggestButton 形态 + SP_ShowPassword/HidePassword
//!   切换 echoMode（DTK 的 findQIcon 名为 password_show/password_hide，本机 bloom
//!   未内置，取语义近似的 visibility/view-hidden）。
//! - 搜索框：`dsearchedit.cpp`——search_indicator 前缀图标 + 编辑态清除。
//!   已知简化：DTK 空闲态图标/文本居中、聚焦后图标 OutCubic 滑到 x=10；此处
//!   图标常驻 x=10（滑动/居中动画待后续任务补）。
//! - 文件选择框：`dfilechooseredit.cpp`——LineEdit + DSuggestButton（SP_DirOpenIcon
//!   → folder-open）。
//! - DSpinBox：`dspinbox.cpp`——内部即 DLineEdit + 上下步进（QSpinBox 语义）。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::input::{Input, InputState, NumberInput, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, ClickEvent, ElementId, Entity, IntoElement, RenderOnce, SharedString, Window,
};

use icons::DtkIcon;
use theme::state::SizeMode;
use theme::ActiveDtkTheme;
use theme::font::DtkThemeFontExt;

use crate::a11y;
use crate::buttons::{child_id, resolve_button_colors, BrushState, ButtonKind};

/// 旧调用点的缺省 a11y 名：输入实体 id（`*_with` 会再补 `dtk.<kind>.` 前缀）。
fn default_a11y_name<T: 'static>(state: &Entity<T>) -> SharedString {
    state.entity_id().to_string().into()
}

/// 眼钮显示态图标（DTK SP_ShowPassword → findQIcon("password_show")，本机近似）。
pub const ICON_PASSWORD_SHOW: &str = "visibility";
/// 眼钮隐藏态图标（DTK SP_HidePassword → findQIcon("password_hide")，本机近似）。
pub const ICON_PASSWORD_HIDE: &str = "view-hidden";
/// 搜索框前缀图标（DTK SP_IndicatorSearch → findQIcon("search_indicator")）。
pub const ICON_SEARCH: &str = "search";
/// 文件选择钮图标（DTK SP_DirOpenIcon 系）。
pub const ICON_FOLDER_OPEN: &str = "folder-open";

/// DTK 单行输入高 = `max(PM_ButtonMinimizedSize, 行高 + 6)`。
///
/// T59 探针：16px 应用字体下 QLineEdit/DLineEdit sizeHint 高 = 紧凑 **30** /
/// 普通 36；PM 值 24/36 只是最小高。
/// T6：行高注入——主题行高（显式 > 度量 > 回退 24，默认与
/// `APP_FONT_LINE_HEIGHT` 一致，像素基线不变）。
pub fn line_edit_height_for(cx: &App) -> f64 {
    crate::sizemode::line_edit_height(cx.dtk_theme().size_mode(), cx.dtk_line_height())
}

/// 输入框右侧特征钮宽（dlineedit_p.h defaultButtonWidth = element(28, 40)）。
pub fn side_button_width_for(mode: SizeMode) -> f64 {
    crate::sizemode::line_edit_side_button_width(mode)
}

/// 搜索框编辑态图标 x（dsearchedit.cpp 动画终点 `QPoint(10, y)`）。
pub const SEARCH_ICON_EDITING_X: f64 = 10.0;

/// 密码显隐状态机（dpasswordedit.cpp `_q_toggleEchoMode`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EchoMode {
    /// 密文（QLineEdit::Password，DTK 初始态）。
    #[default]
    Password,
    /// 明文（QLineEdit::Normal）。
    Normal,
}

impl EchoMode {
    /// 点击眼钮后的新状态。
    pub fn toggled(self) -> Self {
        match self {
            EchoMode::Password => EchoMode::Normal,
            EchoMode::Normal => EchoMode::Password,
        }
    }

    /// 眼钮当前应显示的图标名（密文时提示"显示密码"）。
    pub fn icon_name(self) -> &'static str {
        match self {
            EchoMode::Password => ICON_PASSWORD_SHOW,
            EchoMode::Normal => ICON_PASSWORD_HIDE,
        }
    }

    /// 是否掩码渲染。
    pub fn is_masked(self) -> bool {
        self == EchoMode::Password
    }
}

/// DSpinBox 数值逻辑（QSpinBox 语义：setValue 截断到范围、stepBy 不回绕）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinBoxLogic {
    pub value: i64,
    pub min: i64,
    pub max: i64,
    pub step: i64,
}

impl SpinBoxLogic {
    /// Qt 默认范围 [0, 99]、步长 1。
    pub fn new() -> Self {
        Self { value: 0, min: 0, max: 99, step: 1 }
    }

    pub fn with_range(mut self, min: i64, max: i64) -> Self {
        self.min = min;
        self.max = max;
        self.value = self.value.clamp(min, max);
        self
    }

    pub fn with_step(mut self, step: i64) -> Self {
        self.step = step.max(1);
        self
    }

    /// `setValue`：截断到 [min, max]。
    pub fn set_value(&mut self, v: i64) {
        self.value = v.clamp(self.min, self.max);
    }

    /// `stepBy(n)`：正向上行到 max 截停，负向下行到 min 截停，不回绕。
    pub fn step_by(&mut self, n: i64) {
        let delta = self.step * n;
        self.value = if delta >= 0 {
            (self.value + delta).min(self.max)
        } else {
            (self.value + delta).max(self.min)
        };
    }

    /// 文本解析（QSpinBox::valueFromText 的无区域设置简化：trim 后取整数）。
    pub fn parse_text(&self, text: &str) -> Option<i64> {
        text.trim().parse::<i64>().ok().map(|v| v.clamp(self.min, self.max))
    }
}

impl Default for SpinBoxLogic {
    fn default() -> Self {
        Self::new()
    }
}

/// 文件对话框模式（DFileChooserEdit::fileDialogConf 的对话框种类）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileDialogMode {
    /// 选择已存在文件（getOpenFileName）。
    #[default]
    OpenFile,
    /// 保存为新文件（getSaveFileName）。
    SaveFile,
    /// 选择目录（getExistingDirectory）。
    Directory,
}

impl FileDialogMode {
    /// 对话框标题（gallery 陈列用）。
    pub fn title(self) -> &'static str {
        match self {
            FileDialogMode::OpenFile => "打开文件",
            FileDialogMode::SaveFile => "保存文件",
            FileDialogMode::Directory => "选择目录",
        }
    }
}

// ---------------------------------------------------------------------------
// DTK suggest 方形特征钮（眼钮 / 文件选择钮的统一形态）
// ---------------------------------------------------------------------------

/// suggest 渐变方形钮：输入框右侧的 DSuggestButton 形态（宽 28/40，全高）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct SuggestSideButton {
    id: ElementId,
    icon: Option<DtkIcon>,
    label: Option<SharedString>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl SuggestSideButton {
    pub fn new(id: impl Into<ElementId>, icon: DtkIcon) -> Self {
        Self { id: id.into(), icon: Some(icon), label: None, on_click: None }
    }

    pub fn with_label(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), icon: None, label: Some(label.into()), on_click: None }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SuggestSideButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.dtk_is_dark();
        let p = cx.dtk_palette().clone();
        let normal = resolve_button_colors(ButtonKind::Suggest, BrushState::Normal, &p, dark);
        let hover = resolve_button_colors(ButtonKind::Suggest, BrushState::Hover, &p, dark);
        let press = resolve_button_colors(ButtonKind::Suggest, BrushState::Press, &p, dark);
        let w = side_button_width_for(cx.dtk_theme().size_mode());
        let h = line_edit_height_for(cx);
        // dlineedit_p.h iconSize()：紧凑 18 / 普通 24
        let icon_side = crate::sizemode::line_edit_icon_size(cx.dtk_theme().size_mode());
        let fg = p.highlighted_text().to_hsla();

        let content = match self.icon {
            Some(icon) => icon.color(fg).size(px(icon_side as f32)).into_any_element(),
            None => div()
                .text_color(fg)
                .text_size(px(14.))
                .child(self.label.unwrap_or_default())
                .into_any_element(),
        };

        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .w(px(w as f32))
            .h(px(h as f32))
            .rounded(px(crate::sizemode::frame_radius(cx.dtk_theme().size_mode()) as f32)) // T38：suggest 侧钮圆角 = PM_FrameRadius
            .bg(normal.bg)
            .text_color(fg)
            .cursor_pointer()
            .hover(move |s| s.bg(hover.bg))
            .active(move |s| s.bg(press.bg))
            .when_some(self.on_click, |d, cb| d.on_click(move |e, w, cx| cb(e, w, cx)))
            .child(content)
    }
}

/// DPasswordEdit 眼钮：suggest 方钮 + 回应式图标（密文 visibility / 明文 view-hidden）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct PasswordEyeButton {
    id: ElementId,
    state: Entity<InputState>,
    echo: Rc<Cell<EchoMode>>,
}

impl RenderOnce for PasswordEyeButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let icon = DtkIcon::from_theme(self.echo.get().icon_name());
        let echo = self.echo.clone();
        let state = self.state.clone();
        SuggestSideButton::new(self.id, icon).on_click(move |_, window, cx| {
            // dpasswordedit.cpp _q_toggleEchoMode：切 echo mode + 换图标
            let next = echo.get().toggled();
            echo.set(next);
            state.update(cx, |s, cx| s.set_masked(next.is_masked(), window, cx));
        })
    }
}

// ---------------------------------------------------------------------------
// 六种输入控件构造（gpui-kit 内核 + DTK 规格/装饰）
// ---------------------------------------------------------------------------

/// DTK 输入面板填充（PE_PanelLineEdit 未聚焦 = Button 底无描边；T38 探针实测，
/// gpui-kit 内核 bg 走 theme.background/248 与 Qt 不符，用静态 refine 覆盖）。
fn input_fill(cx: &App) -> gpui_kit::Hsla {
    cx.dtk_palette().button().to_hsla()
}

/// `DLineEdit`：DTK 单行输入（高 24/36，圆角/配色走 DTK 主题映射）。
///
/// 旧调用点（dialogs.rs 等）无 id 参数：a11y 用实体 id + 通用「文本输入框」文案。
pub fn line_edit(state: &Entity<InputState>, cx: &App) -> Input {
    line_edit_with(
        state,
        default_a11y_name(state),
        a11y::label(a11y::KEY_INPUT_TEXT),
        cx,
    )
}

/// 带 a11y 标识的行编辑（T3）：`id` 是语义短名（函数补 `dtk.line_edit.` 前缀），
/// `label` 为可访问名。
pub fn line_edit_with(
    state: &Entity<InputState>,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Input {
    let h = line_edit_height_for(cx);
    // 注意：Input 自带同名 inherent `h()`（多行专用），必须走 Styled::h 才能
    // 覆盖 gpui-kit 默认 input_h(Size::Medium)=32，否则紧凑 24 不生效。
    gpui_kit::Styled::h(Input::new(state), px(h as f32))
        .bg(input_fill(cx))
        .accessibility_id(a11y::id("line_edit", &id.into()))
        .aria_label(label)
}

/// 新建显隐状态句柄（初始密文）。调用方持有（Gallery 等保留实体）。
pub fn new_echo() -> Rc<Cell<EchoMode>> {
    Rc::new(Cell::new(EchoMode::Password))
}

/// 把句柄同步进输入内核（初始化时调用一次；`echo.toggled()` 后需再次同步）。
pub fn sync_password_masked(
    state: &Entity<InputState>,
    echo: &Rc<Cell<EchoMode>>,
    window: &mut Window,
    cx: &mut App,
) {
    let masked = echo.get().is_masked();
    state.update(cx, |s, cx| s.set_masked(masked, window, cx));
}

/// `DPasswordEdit`：密文输入 + suggest 眼钮（点击切换密文/明文）。
///
/// `echo` 句柄由调用方持有；眼钮每帧从句柄读状态换图标（回应式）。
/// T38 探针：编辑填充与侧钮之间有 10px 透明缝（Qt 结构 = 独立两件，非连续填充），
/// 侧钮不能走 suffix（suffix 在填充内部），必须外置为兄弟元素。
pub fn password_edit(
    state: &Entity<InputState>,
    echo: &Rc<Cell<EchoMode>>,
    cx: &App,
) -> gpui_kit::AnyElement {
    password_edit_with(
        state,
        echo,
        default_a11y_name(state),
        a11y::label(a11y::KEY_INPUT_PASSWORD),
        cx,
    )
}

/// 带 a11y 标识的密码输入（T3）。`id` 是语义短名（函数补 `dtk.password.` 前缀）。
pub fn password_edit_with(
    state: &Entity<InputState>,
    echo: &Rc<Cell<EchoMode>>,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    cx: &App,
) -> gpui_kit::AnyElement {
    let h = line_edit_height_for(cx);
    let eye = PasswordEyeButton {
        id: ElementId::named_usize("dtk-password-eye", 0),
        state: state.clone(),
        echo: echo.clone(),
    };
    div()
        .flex()
        .items_center()
        .gap(px(10.0)) // T38 探针：填充 270 + 缝 10 + 钮 40
        .h(px(h as f32))
        .child(
            gpui_kit::Styled::h(Input::new(state), px(h as f32))
                .bg(input_fill(cx))
                .accessibility_id(a11y::id("password", &id.into()))
                .aria_label(label)
                .flex_1(),
        )
        .child(eye.into_any_element())
        .into_any_element()
}

/// `DSearchEdit`：搜索输入——search 前缀图标 + 可清除。
pub fn search_edit(state: &Entity<InputState>, cx: &App) -> Input {
    search_edit_with(
        state,
        default_a11y_name(state),
        a11y::label(a11y::KEY_INPUT_SEARCH),
        cx,
    )
}

/// 带 a11y 标识的搜索输入（T3）：`id` 为语义短名（补 `dtk.search.` 前缀）。
pub fn search_edit_with(
    state: &Entity<InputState>,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Input {
    let h = line_edit_height_for(cx);
    gpui_kit::Styled::h(Input::new(state), px(h as f32))
        .bg(input_fill(cx))
        .accessibility_id(a11y::id("search", &id.into()))
        .aria_label(label)
        .cleanable(true)
        .prefix(
            div()
                .flex()
                .items_center()
                .px(px(SEARCH_ICON_EDITING_X as f32))
                .child(DtkIcon::from_theme(ICON_SEARCH).size(px(16.0))),
        )
}

/// `DFileChooserEdit`：路径输入 + suggest 目录钮（侧钮外置，同 DPasswordEdit）。
///
/// `on_choose` 在点击目录钮时触发（真实文件对话框由应用层打开）。
pub fn file_chooser_edit(
    id: impl Into<ElementId>,
    state: &Entity<InputState>,
    cx: &App,
    on_choose: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui_kit::AnyElement {
    file_chooser_edit_with(
        id,
        a11y::label(a11y::KEY_INPUT_FILE),
        state,
        cx,
        on_choose,
    )
}

/// 带 a11y 名的文件选择输入（T3）：a11y id 由元素 id 派生
/// （`dtk.file_chooser.<element-id>`），与侧钮 keyed 状态同源。
pub fn file_chooser_edit_with(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    state: &Entity<InputState>,
    cx: &App,
    on_choose: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui_kit::AnyElement {
    let h = line_edit_height_for(cx);
    let element_id: ElementId = id.into();
    let a11y_id = a11y::id("file_chooser", &element_id.to_string());
    let btn = SuggestSideButton::new(child_id(&element_id, "chooser"), DtkIcon::from_theme(ICON_FOLDER_OPEN))
        .on_click(on_choose);
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .h(px(h as f32))
        .child(
            gpui_kit::Styled::h(Input::new(state), px(h as f32))
                .bg(input_fill(cx))
                .accessibility_id(a11y_id)
                .aria_label(label)
                .flex_1(),
        )
        .child(btn.into_any_element())
        .into_any_element()
}

/// DSpinBox 高 = 行编辑高 + 4。
///
/// T38 探针（普通）：Qt DSpinBox sizeHint 141×40（并非行输入的 36）。
/// T59 探针（紧凑）：129×34 —— 行输入 30 + 4，旧值 28 偏小。
/// T6：行高注入，同 [`line_edit_height_for`]。
pub fn spin_box_height_for(cx: &App) -> f64 {
    crate::sizemode::spin_box_height(cx.dtk_theme().size_mode(), cx.dtk_line_height())
}

/// `DSpinBox`：数字输入 + 上下步进（dspinbox.cpp：内部即 DLineEdit + 步进钮）。
///
/// T38 已知差异：Qt 形态 = 编辑区（约 221 宽）+ 右侧两个独立 38×38 圆角方钮
/// （caret-up/caret-down，间隙 13/10）；gpui-kit NumberInput 的 stepper 布局内置
/// 无法重排（读写内核数值也无公开 API），此处仅对齐高度/底色/聚焦描边，
/// 按钮排布留待上游支持或 fork（见 known-issues）。
pub fn spin_box(state: &Entity<InputState>, cx: &App) -> NumberInput {
    spin_box_with(state, a11y::label(a11y::KEY_INPUT_SPIN), cx)
}

/// 带可访问名的数字输入（T3）。
///
/// 上游 gpui-kit `NumberInput` 只提供 `accessibility_label`，没有
/// `accessibility_id`（T3 审计结论，见 `.relay/PLAN.md`）；id 缺口按上游限制
/// 记录，T4 静态门禁对 `spin_box` 家族只要求 label。
pub fn spin_box_with(
    state: &Entity<InputState>,
    label: impl Into<SharedString>,
    cx: &App,
) -> NumberInput {
    let h = spin_box_height_for(cx);
    NumberInput::new(state)
        .stepper(true)
        .h(px(h as f32))
        .bg(input_fill(cx))
        .accessibility_label(label)
}

/// `DTextEdit`：多行文本（DTK 高度交给调用方布局，auto-grow 由 Textarea 承担）。
/// 底色 = Button（T38 探针：DTextEdit 未聚焦填充与单行一致，非 Base 白）。
pub fn text_edit(state: &Entity<TextareaState>, cx: &App) -> Textarea {
    text_edit_with(
        state,
        default_a11y_name(state),
        a11y::label(a11y::KEY_INPUT_TEXTAREA),
        cx,
    )
}

/// 带 a11y 标识的多行文本（T3）：`id` 为语义短名（补 `dtk.text_edit.` 前缀）。
pub fn text_edit_with(
    state: &Entity<TextareaState>,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Textarea {
    Textarea::new(state)
        .bg(input_fill(cx))
        .accessibility_id(a11y::id("text_edit", &id.into()))
        .aria_label(label)
}

// ---------------------------------------------------------------------------
// 测试：几何真值 / echo 状态机 / spin 语义 / 对话框模式
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_edit_height_matches_pixel_metric() {
        // T59 探针：高 = max(PM_ButtonMinimizedSize 24/36, 行高 24 + 6) → 30 / 36
        // T6：函数改为注入主题行高；无 cx 的像素锚定走 sizemode 纯函数，
        // 主题默认回退行高与 APP_FONT_LINE_HEIGHT 相同（24）。
        let line = crate::sizemode::APP_FONT_LINE_HEIGHT;
        assert_eq!(crate::sizemode::line_edit_height(SizeMode::Compact, line), 30.0);
        assert_eq!(crate::sizemode::line_edit_height(SizeMode::Normal, line), 36.0);
        // 行高更大时最小高不再生效（35 + 6 = 41）
        assert_eq!(crate::sizemode::line_edit_height(SizeMode::Compact, 35.0), 41.0);
        assert_eq!(crate::sizemode::line_edit_height(SizeMode::Normal, 35.0), 41.0);
    }

    #[test]
    fn side_button_width_matches_dlineedit_p() {
        // dlineedit_p.h defaultButtonWidth = DSizeModeHelper::element(28, 40)
        assert_eq!(side_button_width_for(SizeMode::Compact), 28.0);
        assert_eq!(side_button_width_for(SizeMode::Normal), 40.0);
    }

    #[test]
    fn echo_mode_toggle_machine() {
        // dpasswordedit：初始密文，点击切换
        let m = EchoMode::default();
        assert_eq!(m, EchoMode::Password);
        assert!(m.is_masked());
        assert_eq!(m.icon_name(), ICON_PASSWORD_SHOW);
        let m = m.toggled();
        assert_eq!(m, EchoMode::Normal);
        assert!(!m.is_masked());
        assert_eq!(m.icon_name(), ICON_PASSWORD_HIDE);
        let m = m.toggled();
        assert_eq!(m, EchoMode::Password);
    }

    #[test]
    fn search_icon_editing_x() {
        // dsearchedit.cpp：编辑态图标动画终点 x=10
        assert_eq!(SEARCH_ICON_EDITING_X, 10.0);
    }

    #[test]
    fn spin_box_set_value_clamps() {
        let mut sb = SpinBoxLogic::new().with_range(0, 10);
        sb.set_value(5);
        assert_eq!(sb.value, 5);
        sb.set_value(-3);
        assert_eq!(sb.value, 0);
        sb.set_value(99);
        assert_eq!(sb.value, 10);
    }

    #[test]
    fn spin_box_step_no_wrap() {
        // QSpinBox::stepBy 到边界截停，不回绕
        let mut sb = SpinBoxLogic::new().with_range(0, 10).with_step(3);
        sb.set_value(9);
        sb.step_by(1);
        assert_eq!(sb.value, 10);
        sb.step_by(1);
        assert_eq!(sb.value, 10);
        sb.set_value(1);
        sb.step_by(-1);
        assert_eq!(sb.value, 0);
        sb.step_by(-5);
        assert_eq!(sb.value, 0);
        // 步长下限保护
        let sb = SpinBoxLogic::new().with_step(0);
        assert_eq!(sb.step, 1);
    }

    #[test]
    fn spin_box_default_and_parse() {
        // Qt QSpinBox 默认 [0, 99] 步长 1
        let sb = SpinBoxLogic::default();
        assert_eq!((sb.min, sb.max, sb.step), (0, 99, 1));
        let mut sb = SpinBoxLogic::new().with_range(10, 20);
        assert_eq!(sb.parse_text(" 15 "), Some(15));
        assert_eq!(sb.parse_text("5"), Some(10)); // 解析即截断
        assert_eq!(sb.parse_text("abc"), None);
    }

    #[test]
    fn spin_box_range_normalizes_initial_value() {
        let sb = SpinBoxLogic { value: 50, min: 0, max: 99, step: 1 }.with_range(0, 10);
        assert_eq!(sb.value, 10);
    }

    #[test]
    fn file_dialog_modes() {
        // DFileChooserEdit 三种对话框
        assert_eq!(FileDialogMode::default(), FileDialogMode::OpenFile);
        assert_ne!(FileDialogMode::OpenFile, FileDialogMode::SaveFile);
        assert_ne!(FileDialogMode::SaveFile, FileDialogMode::Directory);
        assert!(!FileDialogMode::Directory.title().is_empty());
    }

    #[test]
    fn icon_names_resolve_via_theme_chain() {
        // 眼钮/搜索/目录四个名字必须是可解析的 XDG 图标名：临时目录造一棵
        // 最小主题树（bloom-dark Inherits=bloom）验证解析机制，CI 无 bloom 也跑
        //（真机 bloom 上的实际命中由 icons::lookup 的守卫测试覆盖）。
        let root = std::env::temp_dir().join(format!(
            "dtk-inputs-icons-fixture-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        for name in [
            ICON_PASSWORD_SHOW,
            ICON_PASSWORD_HIDE,
            ICON_SEARCH,
            ICON_FOLDER_OPEN,
        ] {
            let p = root.join("bloom/actions/24").join(format!("{name}.svg"));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, b"<svg/>").unwrap();
        }
        std::fs::create_dir_all(root.join("bloom-dark")).unwrap();
        std::fs::write(
            root.join("bloom-dark/index.theme"),
            "[Icon Theme]\nInherits=bloom\n",
        )
        .unwrap();

        for name in [
            ICON_PASSWORD_SHOW,
            ICON_PASSWORD_HIDE,
            ICON_SEARCH,
            ICON_FOLDER_OPEN,
        ] {
            // 与生产调用点同形：先 bloom，miss 再 bloom-dark（继承链仍回 bloom）
            let found = icons::lookup::find_xdg_icon_in(&root, name, "bloom", 16)
                .or_else(|| icons::lookup::find_xdg_icon_in(&root, name, "bloom-dark", 16));
            let path = found.unwrap_or_else(|| panic!("icon {name} 未解析"));
            assert!(
                path.ends_with(format!("bloom/actions/24/{name}.svg")),
                "{path:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
