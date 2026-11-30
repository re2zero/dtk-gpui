//! DTK 输入族（T11）——DLineEdit/DPasswordEdit/DSearchEdit/DFileChooserEdit/
//! DSpinBox/DTextEdit。
//!
//! 实现策略：编辑内核用 gpui-kit `Input`/`Textarea`（DTK 调色板已
//! 经 `theme::theme_json` 映射进 gpui-kit 主题，底色/边框/圆角随亮暗切换），
//! 本 crate 负责把 DTK 像素规格与特征装饰（suggest 眼钮、搜索前缀、文件选择
//! 后钮、数字步进）套上去。DSpinBox 的 stepper 与 gpui-kit 内置排布不同
//! （DTK 要求编辑区右侧两个独立方钮），故自绘按钮并直接读写 InputState。
//!
//! 真值来源：
//! - 输入框高：`dstyle.cpp` PM_ButtonMinimizedSize 24/36（DTK 控件统一最小高）。
//! - 右侧特征钮宽：`dlineedit_p.h` defaultButtonWidth = DSizeModeHelper(28, 40)。
//! - 眼钮：`dpasswordedit.cpp`——DSuggestButton 形态 + SP_ShowPassword/HidePassword
//!   切换 echoMode（DTK 的 findQIcon 名为 password_show/password_hide，本机 bloom
//!   未内置，取语义近似的 visibility/view-hidden）。
//! - 搜索框：`dsearchedit.cpp`——空闲态 20px 放大镜 + 占位文本按含 12px 尾距
//!   的组居中（视觉左偏 6px，t65 真值）；聚焦 200ms OutCubic 滑到 x=10，
//!   action 图标落位 x=3、文本左缘 30；文本非空仅保留 action 图标。
//! - 文件选择框：`dfilechooseredit.cpp`——LineEdit + DSuggestButton（SP_DirOpenIcon
//!   → folder-open）。
//! - DSpinBox：`dspinbox.cpp`——内部即 DLineEdit + 上下步进（QSpinBox 语义）。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, linear_color_stop, linear_gradient, point, px, relative, Animation,
    AnimationExt as _, App, ClickEvent, ElementId, Entity, Focusable as _, IntoElement,
    PathBuilder, RenderOnce, SharedString, Window,
};

use icons::DtkIcon;
use theme::palette::{ColorGroup, Role};
use theme::state::SizeMode;
use theme::ActiveDtkTheme;

use crate::buttons::{child_id, resolve_button_colors, BrushState, ButtonKind};

/// 眼钮显示态图标（DTK SP_ShowPassword → findQIcon("password_show")，本机近似）。
pub const ICON_PASSWORD_SHOW: &str = "visibility";
/// 眼钮隐藏态图标（DTK SP_HidePassword → findQIcon("password_hide")，本机近似）。
pub const ICON_PASSWORD_HIDE: &str = "view-hidden";
/// 搜索框图标（DTK SP_IndicatorSearch → DIconTheme::findQIcon("search_indicator")；
/// 本机 bloom 主题无 search_indicator，取同形 search）。
pub const ICON_SEARCH: &str = "search";
/// 空闲/编辑态放大镜边长（dsearchedit.cpp `iconbtn->setIconSize(QSize(20, 20))`）。
pub const SEARCH_ICON_SIZE: f64 = 20.0;
/// 空闲态图标与占位文本间距（`center_layout->setSpacing(6)`）。
pub const SEARCH_ICON_TEXT_GAP: f64 = 6.0;
/// 空闲态组尾占位（`center_layout->addSpacing(12 / devicePixelRatio)`，dpr=1 时 12）。
/// 组按含尾距的宽度居中，视觉内容因此比线编辑中心左偏 6px（Qt quirk，t65）。
pub const SEARCH_GROUP_TRAILING: f64 = 12.0;
/// 搜索占位文本字体（应用字体 16px；行高 24）。
pub const SEARCH_FONT_FAMILY: &str = "Noto Sans CJK SC";
pub const SEARCH_FONT_SIZE: f64 = 16.0;
pub const SEARCH_LINE_HEIGHT: f64 = 24.0;
/// 编辑态 action 图标左缘（PM_LineEditIconMargin=3，t65 图标字形 x=5 起）。
pub const SEARCH_EDIT_ICON_X: f64 = 3.0;
/// 编辑态文本左缘 = margin 3 + (iconSize 20 + 6) + 1px 边框 = 30（t65 caret x=30）。
pub const SEARCH_EDIT_TEXT_LEFT: f64 = 30.0;
/// 聚焦滑动动画时长（dsearchedit.cpp `ANI_DURATION`）。
pub const SEARCH_ANIMATION_MS: u64 = 200;
/// 搜索框编辑态图标 x（dsearchedit.cpp 动画终点 `QPoint(10, y)`）。
pub const SEARCH_ICON_EDITING_X: f64 = 10.0;

/// 空闲态图标组宽 = 图标 20 + 间距 6 + 文本宽 + 尾部占位 12。
pub fn search_group_width(text_width: f64) -> f64 {
    SEARCH_ICON_SIZE + SEARCH_ICON_TEXT_GAP + text_width + SEARCH_GROUP_TRAILING
}

/// 空闲态图标组左缘（组含尾距整体居中；t65 320 宽 / 搜索 → 125）。
pub fn search_group_x(container_width: f64, text_width: f64) -> f64 {
    (container_width - search_group_width(text_width)) / 2.0
}

/// 聚焦动画中图标组左缘：OutCubic 200ms，起点=空闲组左缘，终点 x=10。
pub fn search_focus_anim_x(container_width: f64, text_width: f64, progress: f32) -> f64 {
    let p = crate::floating::ease_out_cubic(progress.clamp(0.0, 1.0)) as f64;
    let start = search_group_x(container_width, text_width);
    start * (1.0 - p) + SEARCH_ICON_EDITING_X * p
}

/// 聚焦动画交叉淡入淡出：前 65% 只显示滑动组，末 35% 换成交付态
/// （Qt 在动画结束后瞬切 iconWidget→action；此处以尾部交叉淡化近似）。
/// 返回 (滑动组不透明度, 交付态不透明度)。
pub fn search_focus_crossfade(progress: f32) -> (f32, f32) {
    let q = ((progress - 0.65) / 0.35).clamp(0.0, 1.0);
    (1.0 - q, q)
}
/// 文件选择钮图标（DTK SP_DirOpenIcon 系）。
pub const ICON_FOLDER_OPEN: &str = "folder-open";

/// DTK 内置 `search_indicator_20px.svg`（dtkgui util/icons）的路径数据。
///
/// Qt 的 `DIconTheme::findQIcon("search_indicator")` 在 bloom 主题缺失时命中
/// 这个内置资源（t65：20px 盒内字形墨迹 x=2..18、环厚 1.2、柄圆帽）。
/// bloom 的 XDG `search` 字形只有 12px，尺寸不符，故按内置 SVG 光栅化。
const SEARCH_INDICATOR_PATH: &str = "M6.6,-1.77635684e-15 C10.2450793,-1.77635684e-15 \
13.2,2.9549207 13.2,6.6 C13.2,8.2063613 12.6261237,9.6786865 11.6722057,10.8231412 \
L16.4242641,15.5757359 C16.6585786,15.8100505 16.6585786,16.1899495 16.4242641,16.4242641 \
C16.1899495,16.6585786 15.8100505,16.6585786 15.5757359,16.4242641 L15.5757359,16.4242641 \
L10.8231412,11.6722057 C9.6786865,12.6261237 8.2063613,13.2 6.6,13.2 \
C2.9549207,13.2 -1.77635684e-15,10.2450793 -1.77635684e-15,6.6 \
C-1.77635684e-15,2.9549207 2.9549207,-1.77635684e-15 6.6,-1.77635684e-15 Z \
M6.6,1.2 C3.6176624,1.2 1.2,3.6176624 1.2,6.6 C1.2,9.5823376 3.6176624,12 6.6,12 \
C9.5823376,12 12,9.5823376 12,6.6 C12,3.6176624 9.5823376,1.2 6.6,1.2 Z";

/// 按前景色生成内置 search_indicator SVG（fill-opacity = 调色板 alpha）。
fn search_indicator_svg(color: theme::DtkColor) -> String {
    let c = |v: f64| (v * 255.0).round() as u32;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"
viewBox="0 0 20 20"><g transform="translate(2,2)"><path fill="#{:02X}{:02X}{:02X}"
fill-opacity="{:.6}" fill-rule="nonzero" d="{}"/></g></svg>"##,
        c(color.r),
        c(color.g),
        c(color.b),
        color.a,
        SEARCH_INDICATOR_PATH
    )
}

/// 内置 search_indicator 按 (颜色, 目标像素) 光栅化并缓存（同 DtkIcon 的
/// CPU 预缩放：物理尺寸 = 逻辑尺寸 × dpr，绘制 1:1）。
fn search_indicator_image(
    color: theme::DtkColor,
    size: f64,
    dpr: f64,
) -> Option<std::sync::Arc<gpui_kit::RenderImage>> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    type Key = (u32, u32, u32, u32, u32);
    static CACHE: OnceLock<Mutex<HashMap<Key, Arc<gpui_kit::RenderImage>>>> = OnceLock::new();
    let target = (size * dpr).round().max(1.0) as u32;
    let rgba = |v: f64| (v * 255.0).round() as u32;
    let key = (rgba(color.r), rgba(color.g), rgba(color.b), rgba(color.a), target);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return Some(hit);
    }
    let svg = search_indicator_svg(color);
    let frame = icons::render::rasterize_svg(svg.as_bytes(), None, target)?;
    let render = Arc::new(gpui_kit::RenderImage::new(vec![icons::render::to_gpui_frame(
        frame,
    )]));
    if let Ok(mut m) = cache.lock() {
        m.insert(key, render.clone());
    }
    Some(render)
}

/// search 放大镜元素（内置 search_indicator，按 WindowText 着色）。
fn search_indicator(color: theme::DtkColor, size: f64, dpr: f64) -> gpui_kit::AnyElement {
    use gpui_kit::IntoElement as _;
    match search_indicator_image(color, size, dpr) {
        Some(render) => gpui_kit::img(render)
            .w(px(size as f32))
            .h(px(size as f32))
            .into_any_element(),
        None => DtkIcon::from_theme(ICON_SEARCH)
            .size(px(size as f32))
            .color(color.to_hsla())
            .into_any_element(),
    }
}

/// DTK 单行输入高 = `max(PM_ButtonMinimizedSize, 行高 + 6)`。
///
/// T59 探针：16px 应用字体下 QLineEdit/DLineEdit sizeHint 高 = 紧凑 **30** /
/// 普通 36；PM 值 24/36 只是最小高。
pub fn line_edit_height_for(mode: SizeMode) -> f64 {
    crate::sizemode::line_edit_height(mode, crate::sizemode::APP_FONT_LINE_HEIGHT)
}

/// 输入框右侧特征钮宽（dlineedit_p.h defaultButtonWidth = element(28, 40)）。
pub fn side_button_width_for(mode: SizeMode) -> f64 {
    crate::sizemode::line_edit_side_button_width(mode)
}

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
        let h = line_edit_height_for(cx.dtk_theme().size_mode());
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
pub fn line_edit(state: &Entity<InputState>, cx: &App) -> Input {
    let h = line_edit_height_for(cx.dtk_theme().size_mode());
    // 注意：Input 自带同名 inherent `h()`（多行专用），必须走 Styled::h 才能
    // 覆盖 gpui-kit 默认 input_h(Size::Medium)=32，否则紧凑 24 不生效。
    gpui_kit::Styled::h(Input::new(state), px(h as f32)).bg(input_fill(cx))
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
    let h = line_edit_height_for(cx.dtk_theme().size_mode());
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
        .child(gpui_kit::Styled::h(Input::new(state), px(h as f32)).bg(input_fill(cx)).flex_1())
        .child(eye.into_any_element())
        .into_any_element()
}


/// DTK 内置 `button_edit-clear` 30px SVG（light）：QLineEdit 清除钮的
/// `SP_LineEditClearButton` → `DIconTheme::findQIcon("button_edit-clear")`。
/// 26×22 的 side widget 内缩放 20px 绘制；t65 白圆 14px + #838C9C X。
const SEARCH_CLEAR_LIGHT_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="30" height="30" viewBox="0 0 30 30">
  <defs>
    <circle id="button_clear-b" cx="11" cy="11" r="11"/>
    <filter id="button_clear-a" width="209.1%" height="209.1%" x="-54.5%" y="-36.4%" filterUnits="objectBoundingBox">
      <feMorphology in="SourceAlpha" operator="dilate" radius="1" result="shadowSpreadOuter1"/>
      <feOffset dy="4" in="shadowSpreadOuter1" result="shadowOffsetOuter1"/>
      <feGaussianBlur in="shadowOffsetOuter1" result="shadowBlurOuter1" stdDeviation="3"/>
      <feComposite in="shadowBlurOuter1" in2="SourceAlpha" operator="out" result="shadowBlurOuter1"/>
      <feColorMatrix in="shadowBlurOuter1" values="0 0 0 0 0   0 0 0 0 0   0 0 0 0 0  0 0 0 0.05 0"/>
    </filter>
  </defs>
  <g fill="none" fill-rule="evenodd" transform="translate(4 4)">
    <use fill="#000" filter="url(#button_clear-a)" xlink:href="#button_clear-b"/>
    <circle cx="11" cy="11" r="11.5" fill="#FFF" stroke="#000" stroke-opacity=".05"/>
    <path fill="#536076" d="M7.64644661,7.64643911 C7.84170876,7.45117696 8.15829124,7.45117696 8.35355339,7.64643911 L8.35355339,7.64643911 L11,10.2929925 L13.6464466,7.64643911 C13.820013,7.47287276 14.0894374,7.45358761 14.2843055,7.58858366 L14.3535534,7.64643911 C14.5488155,7.84170126 14.5488155,8.15828374 14.3535534,8.35354589 L14.3535534,8.35354589 L11.707,10.9999925 L14.3535534,13.6464391 C14.5271197,13.8200055 14.5464049,14.0894299 14.4114088,14.284298 L14.3535534,14.3535459 C14.1582912,14.548808 13.8417088,14.548808 13.6464466,14.3535459 L13.6464466,14.3535459 L11,11.7069925 L8.35355339,14.3535459 C8.17998704,14.5271122 7.91056264,14.5463974 7.7156945,14.4114013 L7.64644661,14.3535459 C7.45118446,14.1582837 7.45118446,13.8417013 7.64644661,13.6464391 L7.64644661,13.6464391 L10.293,10.9999925 L7.64644661,8.35354589 C7.47288026,8.17997954 7.45359511,7.91055514 7.58859116,7.715687 Z"/>
  </g>
</svg>
"##;
/// 同上（dark）：#7A7A7A→#626262 渐变圆 + #C0C6D4 X。
const SEARCH_CLEAR_DARK_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="30" height="30" viewBox="0 0 30 30">
  <defs>
    <linearGradient id="button_clear_dark-c" x1="50%" x2="50%" y1="0%" y2="95.653%">
      <stop offset="0%" stop-color="#7A7A7A"/>
      <stop offset="100%" stop-color="#626262"/>
    </linearGradient>
    <circle id="button_clear_dark-b" cx="11" cy="11" r="11"/>
    <filter id="button_clear_dark-a" width="163.6%" height="163.6%" x="-31.8%" y="-22.7%" filterUnits="objectBoundingBox">
      <feOffset dy="2" in="SourceAlpha" result="shadowOffsetOuter1"/>
      <feGaussianBlur in="shadowOffsetOuter1" result="shadowBlurOuter1" stdDeviation="2"/>
      <feComposite in="shadowBlurOuter1" in2="SourceAlpha" operator="out" result="shadowBlurOuter1"/>
      <feColorMatrix in="shadowBlurOuter1" values="0 0 0 0 0   0 0 0 0 0   0 0 0 0 0  0 0 0 0.05 0"/>
    </filter>
  </defs>
  <g fill="none" fill-rule="evenodd" transform="translate(4 4)">
    <use fill="#000" filter="url(#button_clear_dark-a)" xlink:href="#button_clear_dark-b"/>
    <use fill="#000" fill-opacity=".08" xlink:href="#button_clear_dark-b"/>
    <circle cx="11" cy="11" r="10.5" fill="url(#button_clear_dark-c)" stroke="#FFF" stroke-linejoin="square" stroke-opacity=".03"/>
    <path fill="#C0C6D4" d="M7.64644661,7.64643911 C7.84170876,7.45117696 8.15829124,7.45117696 8.35355339,7.64643911 L8.35355339,7.64643911 L11,10.2929925 L13.6464466,7.64643911 C13.820013,7.47287276 14.0894374,7.45358761 14.2843055,7.58858366 L14.3535534,7.64643911 C14.5488155,7.84170126 14.5488155,8.15828374 14.3535534,8.35354589 L14.3535534,8.35354589 L11.707,10.9999925 L14.3535534,13.6464391 C14.5271197,13.8200055 14.5464049,14.0894299 14.4114088,14.284298 L14.3535534,14.3535459 C14.1582912,14.548808 13.8417088,14.548808 13.6464466,14.3535459 L13.6464466,14.3535459 L11,11.7069925 L8.35355339,14.3535459 C8.17998704,14.5271122 7.91056264,14.5463974 7.7156945,14.4114013 L7.64644661,14.3535459 C7.45118446,14.1582837 7.45118446,13.8417013 7.64644661,13.6464391 L7.64644661,13.6464391 L10.293,10.9999925 L7.64644661,8.35354589 C7.47288026,8.17997954 7.45359511,7.91055514 7.58859116,7.715687 Z"/>
  </g>
</svg>
"##;

/// 清除钮图标按 (亮暗, 目标像素) 光栅化缓存。
fn search_clear_image(dark: bool, dpr: f64) -> Option<std::sync::Arc<gpui_kit::RenderImage>> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    type Key = (bool, u32);
    static CACHE: OnceLock<Mutex<HashMap<Key, Arc<gpui_kit::RenderImage>>>> = OnceLock::new();
    let target = (SEARCH_ICON_SIZE * dpr).round().max(1.0) as u32;
    let key = (dark, target);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return Some(hit);
    }
    let svg = if dark { SEARCH_CLEAR_DARK_SVG } else { SEARCH_CLEAR_LIGHT_SVG };
    let frame = icons::render::rasterize_svg(svg.as_bytes(), None, target)?;
    let render = Arc::new(gpui_kit::RenderImage::new(vec![icons::render::to_gpui_frame(
        frame,
    )]));
    if let Ok(mut m) = cache.lock() {
        m.insert(key, render.clone());
    }
    Some(render)
}

/// 编辑态清除钮：26×22 side widget（右距 3），20px 图标居中；
/// 点击 = DSearchEdit::_q_clearFocus（清文本 + 退出编辑态）。
fn search_clear_button(
    id: ElementId,
    state: &Entity<InputState>,
    dark: bool,
    dpr: f64,
    top: f32,
) -> gpui_kit::AnyElement {
    let mut btn = div()
        .id(id)
        .absolute()
        .right(px(SEARCH_EDIT_ICON_X as f32))
        .top(px(top))
        .w(px((SEARCH_ICON_SIZE + 6.0) as f32))
        .h(px((SEARCH_ICON_SIZE + 2.0) as f32))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click({
            let state = state.clone();
            move |_, window, cx| {
                state.update(cx, |s, cx| s.clean(window, cx));
                // _q_clearFocus：清空后退出编辑态（回到空闲居中）。
                window.blur(cx);
            }
        });
    if let Some(render) = search_clear_image(dark, dpr) {
        btn = btn.child(
            gpui_kit::img(render)
                .w(px(SEARCH_ICON_SIZE as f32))
                .h(px(SEARCH_ICON_SIZE as f32)),
        );
    }
    btn.into_any_element()
}

/// `DSearchEdit`：搜索输入（dsearchedit.cpp）。
///
/// 三态：
/// - **空闲**（未聚焦且无文本）：20px 放大镜 + 占位文本居中；图标组包含
///   12px 尾部占位（`addSpacing(12/dpr)`），视觉内容比中心左偏 6px。
/// - **聚焦/编辑**：action 图标固定 x=3，文本（caret）左缘 30；文本为空时
///   显示占位文本（PlaceholderText 40%）。聚焦瞬间 200ms OutCubic 把空闲
///   图标组从居中位置滑到 x=10，末 35% 交叉淡入交付态。
/// - **有文本**：仅 action 图标，清除钮由 gpui-kit Input 提供。
///
/// 占位文本由本组件绘制（Qt 的 QLabel 与 lineEdit placeholder 分离），
/// `state` 请以空 placeholder 构造，避免与内核绘制重叠。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct SearchEdit {
    id: ElementId,
    state: Entity<InputState>,
    placeholder: SharedString,
}

impl SearchEdit {
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        placeholder: impl Into<SharedString>,
    ) -> Self {
        Self { id: id.into(), state: state.clone(), placeholder: placeholder.into() }
    }
}

impl RenderOnce for SearchEdit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let h = line_edit_height_for(cx.dtk_theme().size_mode());
        let p = cx.dtk_palette().clone();
        let (text, focused) = {
            let state = self.state.read(cx);
            (state.value().to_string(), state.focus_handle(cx).is_focused(window))
        };
        // QLabel sizeHint 用整数字体 advance；shape_line 可能给 31.x（CJK 16px
        // 字形侧留白），向上取整才能复刻 Qt 的组宽 70 / 左缘 125（t65）。
        let text_w =
            crate::tabbar::measure_text_width(window, &self.placeholder, SEARCH_FONT_FAMILY, SEARCH_FONT_SIZE)
                .ceil();
        let group_w = search_group_width(text_w);
        let label_color = p.window_text().to_hsla();
        let placeholder_color = p.placeholder_text().to_hsla();
        let window_color = p.window_text();
        let dpr = f64::from(window.scale_factor());
        let name = self.placeholder.clone();
        let editing = focused || !text.is_empty();
        let idle = !editing;

        let icon = {
            move || search_indicator(window_color, SEARCH_ICON_SIZE, dpr)
        };
        let label = {
            let name = name.clone();
            move || {
                div()
                    .h(px(SEARCH_LINE_HEIGHT as f32))
                    .flex()
                    .items_center()
                    .text_size(px(SEARCH_FONT_SIZE as f32))
                    .line_height(px(SEARCH_LINE_HEIGHT as f32))
                    .text_color(label_color)
                    .child(name.clone())
            }
        };

        let top24 = ((h - SEARCH_LINE_HEIGHT) / 2.0) as f32;
        // 编辑态 action 按钮高 = iconSize + 2（QLineEditPrivate::sideWidgetParameters），
        // 图标在 22px 按钮内居中：正常 y=7、紧凑 y=4（t65 墨迹 9..25 / 6..22）。
        let action_top = ((h - (SEARCH_ICON_SIZE + 2.0)) / 2.0) as f32;
        let group_half = (group_w / 2.0) as f32;

        let mut input = gpui_kit::Styled::h(Input::new(&self.state), px(h as f32))
            .bg(input_fill(cx))
            .w_full();
        if editing {
            input = input.pl(px(SEARCH_EDIT_TEXT_LEFT as f32));
        }

        let mut root = div().relative().w_full().h(px(h as f32)).child(input);

        // 清除钮：文本非空时显示（DSTyle SP_LineEditClearButton，26×22 @右距 3）。
        if !text.is_empty() {
            root = root.child(search_clear_button(
                child_id(&self.id, "search-clear"),
                &self.state,
                cx.dtk_is_dark(),
                dpr,
                action_top,
            ));
        }

        if idle {
            // 空闲：组（含 12px 尾距）整体居中 → 左缘 = 0.5W - G/2。
            root = root.child(
                div()
                    .absolute()
                    .left(relative(0.5))
                    .ml(px(-group_half))
                    .top(px(top24))
                    .h(px(SEARCH_LINE_HEIGHT as f32))
                    .flex()
                    .items_center()
                    .child(icon())
                    .child(div().w(px(SEARCH_ICON_TEXT_GAP as f32)))
                    .child(label()),
            );
        } else if focused && text.is_empty() {
            // 聚焦空文本：200ms OutCubic 滑动 + 尾部交叉淡入交付态。
            let icon2 = icon.clone();
            let label2 = label.clone();
            let name_copy = name.clone();
            root = root.child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w_full()
                    .h(px(h as f32))
                    .with_animation(
                        child_id(&self.id, "search-focus"),
                        Animation::new(Duration::from_millis(SEARCH_ANIMATION_MS)),
                        move |el, t| {
                            let p = crate::floating::ease_out_cubic(t);
                            // 绝对左缘 x(p) = start·(1-p) + 10·p，start = 0.5W - G/2；
                            // 父宽未知，拆成 left=0.5W(1-p) + ml(-G/2(1-p)+10p)。
                            let left = relative((0.5 * (1.0 - p)) as f32);
                            let ml = -group_half * (1.0 - p) + SEARCH_ICON_EDITING_X as f32 * p;
                            let (slide_a, dest_a) = search_focus_crossfade(p);
                            el.child(
                                div()
                                    .absolute()
                                    .left(left)
                                    .ml(px(ml))
                                    .top(px(top24))
                                    .h(px(SEARCH_LINE_HEIGHT as f32))
                                    .flex()
                                    .items_center()
                                    .opacity(slide_a)
                                    .child(icon2())
                                    .child(div().w(px(SEARCH_ICON_TEXT_GAP as f32)))
                                    .child(label2()),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(SEARCH_EDIT_ICON_X as f32))
                                    .top(px(action_top))
                                    .w(px(SEARCH_ICON_SIZE as f32))
                                    .h(px(SEARCH_ICON_SIZE as f32))
                                    .opacity(dest_a)
                                    .child(icon2()),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(SEARCH_EDIT_TEXT_LEFT as f32))
                                    .top(px(top24))
                                    .h(px(SEARCH_LINE_HEIGHT as f32))
                                    .flex()
                                    .items_center()
                                    .text_size(px(SEARCH_FONT_SIZE as f32))
                                    .line_height(px(SEARCH_LINE_HEIGHT as f32))
                                    .text_color(placeholder_color)
                                    .opacity(dest_a)
                                    .child(name_copy.clone()),
                            )
                        },
                    ),
            );
        } else {
            // 编辑/有文本：action 图标常驻 x=3。
            root = root.child(
                div()
                    .absolute()
                    .left(px(SEARCH_EDIT_ICON_X as f32))
                    .top(px(action_top))
                    .w(px(SEARCH_ICON_SIZE as f32))
                    .h(px(SEARCH_ICON_SIZE as f32))
                    .child(icon()),
            );
        }
        root
    }
}

/// `DSearchEdit` 便捷构造（占位文本 = 空闲态标签）。
pub fn search_edit(
    id: impl Into<ElementId>,
    state: &Entity<InputState>,
    placeholder: impl Into<SharedString>,
) -> SearchEdit {
    SearchEdit::new(id, state, placeholder)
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
    let h = line_edit_height_for(cx.dtk_theme().size_mode());
    let btn = SuggestSideButton::new(child_id(&id.into(), "chooser"), DtkIcon::from_theme(ICON_FOLDER_OPEN))
        .on_click(on_choose);
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .h(px(h as f32))
        .child(gpui_kit::Styled::h(Input::new(state), px(h as f32)).bg(input_fill(cx)).flex_1())
        .child(btn.into_any_element())
        .into_any_element()
}

/// DSpinBox 高 = 行编辑高 + 4。
///
/// T38 探针（普通）：Qt DSpinBox sizeHint 141×40（并非行输入的 36）。
/// T59 探针（紧凑）：129×34 —— 行输入 30 + 4，旧值 28 偏小。
pub fn spin_box_height_for(mode: SizeMode) -> f64 {
    crate::sizemode::spin_box_height(mode, crate::sizemode::APP_FONT_LINE_HEIGHT)
}

/// `DSpinBox`：数字输入 + 右侧两个独立步进方钮（dspinbox.cpp：
/// 内部即 DLineEdit + QSpinBox 的 stepper，视觉由 chameleon 的 CC_SpinBox 绘制）。
///
/// T63 探针（DTK 6.7.47 二进制 + 本机 X11，320 宽）真值：
///
/// | 项 | 紧凑 | 普通 |
/// | --- | --- | --- |
/// | 控件高 / 方钮边长 | 34 / **32** | 40 / **38** |
/// | 编辑区可见宽（320 宽时） | 233 | 221 |
/// | 编辑区→上钮间隙 | 13 | 13 |
/// | 上钮→下钮间隙 | 10 | 10 |
/// | 上/下钮 subControlRect | 31×31 | 37×37 |
/// | caret 折线（V 半宽 × 线宽） | 4 × 1 | 5 × 1 |
///
/// 方钮面板 = `PE_PanelButtonBevel`（raised）：垂直渐变 `Light→Dark`
/// （light #E6E6E6→#E3E3E3 / dark #484848→#414141）+ 1px `FrameBorder`
/// 描边（黑 12% / 白 25%）+ `PM_FrameRadius` 圆角；caret 为 DStyle
/// `drawArrowElement` 的两条 1px 斜线（WindowText 70%）。
///
/// gpui-kit NumberInput 的 stepper 是「左减右加」或「右侧竖排」，无法重排成
/// DTK 的横向双钮，因此这里自绘按钮并直接读写 [`InputState`] 文本
/// （[`SpinBoxLogic`] 提供 QSpinBox 语义的步进/截断）。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct SpinBox {
    id: ElementId,
    state: Entity<InputState>,
    min: i64,
    max: i64,
    step: i64,
    edit_bg: Option<gpui_kit::Hsla>,
}

impl SpinBox {
    /// Qt QSpinBox 默认范围 [0, 99]、步长 1。
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            min: 0,
            max: 99,
            step: 1,
            edit_bg: None,
        }
    }

    /// 设置范围（QSpinBox::setRange）。
    pub fn range(mut self, min: i64, max: i64) -> Self {
        self.min = min;
        self.max = max.max(min);
        self
    }

    /// 设置步长（QSpinBox::setSingleStep，最小 1）。
    pub fn step(mut self, step: i64) -> Self {
        self.step = step.max(1);
        self
    }

    /// 覆盖编辑区底色（DAlertControl::setAlert 改内部 DLineEdit 的 Button 角色，
    /// 步进钮不受影响）。
    pub fn edit_bg(mut self, bg: gpui_kit::Hsla) -> Self {
        self.edit_bg = Some(bg);
        self
    }
}

impl RenderOnce for SpinBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = cx.dtk_theme().size_mode();
        let h = spin_box_height_for(mode);
        let edit_h = spin_button_size_for(mode);
        let fill = self.edit_bg.unwrap_or_else(|| input_fill(cx));

        let edit = gpui_kit::Styled::h(Input::new(&self.state), px(edit_h as f32))
            .bg(fill)
            .w_full();

        let up = SpinStepButton::new(
            child_id(&self.id, "spin-up"),
            true,
            self.state.clone(),
            (self.min, self.max),
            self.step,
        )
        .margin_left(SPIN_EDIT_BUTTON_GAP);
        let down = SpinStepButton::new(
            child_id(&self.id, "spin-down"),
            false,
            self.state.clone(),
            (self.min, self.max),
            self.step,
        )
        .margin_left(SPIN_BUTTON_GAP);

        div()
            .id(self.id)
            .flex()
            .items_start()
            .h(px(h as f32))
            .w_full()
            .child(div().flex_1().h(px(h as f32)).flex().items_center().child(edit))
            .child(up)
            .child(down)
    }
}

/// 编辑区→上钮的透明缝（T63 实测 13px，两种尺寸模式相同）。
pub const SPIN_EDIT_BUTTON_GAP: f64 = 13.0;
/// 上钮→下钮的透明缝（T63 实测 10px，两种尺寸模式相同）。
pub const SPIN_BUTTON_GAP: f64 = 10.0;

/// `DSpinBox` 构造入口（默认 [0,99]、步长 1）。
pub fn spin_box(id: impl Into<ElementId>, state: &Entity<InputState>) -> SpinBox {
    SpinBox::new(id, state)
}

/// 步进方钮边长（T63：SC 37/31 + 1px bevel → 38/32）。
pub fn spin_button_size_for(mode: SizeMode) -> f64 {
    match mode {
        SizeMode::Compact => 32.0,
        SizeMode::Normal => 38.0,
    }
}

/// caret 折线半宽（T63：普通 5 / 紧凑 4；V 高与半宽相同）。
pub fn spin_caret_half_width_for(mode: SizeMode) -> f64 {
    match mode {
        SizeMode::Compact => 4.0,
        SizeMode::Normal => 5.0,
    }
}

/// 编辑区在给定总宽下的宽度（T63 布局闭包：总宽 − 13 − 10 − 2×方钮）。
pub fn spin_edit_width(total: f64, mode: SizeMode) -> f64 {
    total - SPIN_EDIT_BUTTON_GAP - SPIN_BUTTON_GAP - 2.0 * spin_button_size_for(mode)
}

/// 点击步进钮后的文本：解析当前文本 → stepBy → 截断到范围（QSpinBox 语义）。
///
/// 解析失败（空/非整数）按 Qt 的空值起点 0 处理，再被范围截断。
pub fn spin_step_text(text: &str, (min, max): (i64, i64), step: i64, delta: i64) -> String {
    let mut logic = SpinBoxLogic::new().with_range(min, max).with_step(step);
    if let Some(v) = logic.parse_text(text) {
        logic.value = v;
    }
    logic.step_by(delta);
    logic.value.to_string()
}

/// 单个步进方钮：`PE_PanelButtonBevel` 渐变面板 + 1px FrameBorder + caret 折线。
#[derive(Clone, gpui_kit::IntoElement)]
struct SpinStepButton {
    id: ElementId,
    up: bool,
    state: Entity<InputState>,
    range: (i64, i64),
    step: i64,
    margin_left: f64,
}

impl SpinStepButton {
    fn new(
        id: impl Into<ElementId>,
        up: bool,
        state: Entity<InputState>,
        range: (i64, i64),
        step: i64,
    ) -> Self {
        Self { id: id.into(), up, state, range, step, margin_left: 0.0 }
    }

    fn margin_left(mut self, margin: f64) -> Self {
        self.margin_left = margin;
        self
    }
}

impl RenderOnce for SpinStepButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let mode = cx.dtk_theme().size_mode();
        let side = spin_button_size_for(mode);
        let radius = crate::sizemode::frame_radius(mode);
        let half = spin_caret_half_width_for(mode);
        // PE_PanelButtonBevel（raised）：垂直 Light→Dark 渐变。
        let light = p.q(ColorGroup::Normal, Role::Light).to_hsla();
        let dark = p.q(ColorGroup::Normal, Role::Dark).to_hsla();
        let bg = linear_gradient(
            180.0,
            linear_color_stop(light, 0.0),
            linear_color_stop(dark, 1.0),
        );
        let border = p.frame_border().to_hsla();
        // caret 颜色 = WindowText（DTK 内置箭头按 WindowText 70% 着色）。
        let ink = p.window_text().to_hsla();
        let up = self.up;
        let state = self.state.clone();
        let range = self.range;
        let step = self.step;

        let caret = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                // T63 经验标定：折线尖点 (w/2−1, h/2+2−half−1)，臂端 y=h/2+2，
                // 两条 1px 斜线（gpui 路径栅格与 Qt 相差约 1px，按实测对齐；
                // 竖直方向比 x 半宽多半格，弥补栅格吸附）。
                let cx = f32::from(bounds.origin.x) + w / 2.0 - 1.0;
                let bottom = f32::from(bounds.origin.y) + h / 2.0 + 2.0;
                let apex = bottom - half as f32 - 1.0;
                let half = half as f32;
                let pts = if up {
                    [
                        point(px(cx - half), px(bottom)),
                        point(px(cx), px(apex)),
                        point(px(cx + half), px(bottom)),
                    ]
                } else {
                    [
                        point(px(cx - half), px(apex)),
                        point(px(cx), px(bottom)),
                        point(px(cx + half), px(apex)),
                    ]
                };
                // DStyle drawArrowElement 是两条独立 drawLine（butt 端帽）。
                for (a, b) in [(pts[0], pts[1]), (pts[1], pts[2])] {
                    let mut pb = PathBuilder::stroke(px(1.0));
                    pb.move_to(a);
                    pb.line_to(b);
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, ink);
                    }
                }
            },
        )
        .size_full();

        div()
            .id(self.id)
            .flex_shrink_0()
            .ml(px(self.margin_left as f32))
            .w(px(side as f32))
            .h(px(side as f32))
            .rounded(px(radius as f32))
            .bg(bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                let text = state.read(cx).value().to_string();
                let next = spin_step_text(&text, range, step, if up { 1 } else { -1 });
                if next != text {
                    state.update(cx, |s, cx| s.set_value(next, window, cx));
                }
            })
            .child(caret)
    }
}

/// `DTextEdit`：多行文本（DTK 高度交给调用方布局，auto-grow 由 Textarea 承担）。
/// 底色 = Button（T38 探针：DTextEdit 未聚焦填充与单行一致，非 Base 白）。
pub fn text_edit(state: &Entity<TextareaState>, cx: &App) -> Textarea {
    Textarea::new(state).bg(input_fill(cx))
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
        assert_eq!(line_edit_height_for(SizeMode::Compact), 30.0);
        assert_eq!(line_edit_height_for(SizeMode::Normal), 36.0);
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
    fn search_indicator_rasterizes_builtin_geometry() {
        // 内置 search_indicator_20px：translate(2,2) + 环 R6.6/5.4 + 柄；
        // 20px 画布墨迹覆盖 x=2..18（17px，t65 Qt 字形）。
        let color = theme::DtkColor::rgba(0.0, 0.0, 0.0, 178.0 / 255.0);
        let svg = search_indicator_svg(color);
        let frame = icons::render::rasterize_svg(svg.as_bytes(), None, 20)
            .expect("内置 search_indicator SVG 应可光栅化");
        let img = frame.buffer();
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
        for (x, y, p) in img.enumerate_pixels() {
            if p.0[3] > 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
        assert_eq!((x0, y0, x1, y1), (2, 2, 18, 18));
        // 环心 (8.6,8.6) 附近应是空心（alpha 低），环壁不透明。
        assert!(img.get_pixel(8, 8).0[3] < 32);
        assert!(img.get_pixel(2, 8).0[3] > 128);
    }

    #[test]
    fn search_idle_layout_matches_t65() {
        // t65（320 宽、占位「搜索」advance 32）：iconWidget x=125/宽 70，
        // 图标 20 @(125,6)，label 32×24 @(151,6)，组尾 addSpacing 12。
        assert_eq!(search_group_width(32.0), 70.0);
        assert_eq!(search_group_x(320.0, 32.0), 125.0);
        // 视觉内容（去 12px 尾距）中心比控件中心左偏 6px
        assert_eq!(search_group_x(320.0, 32.0) + (70.0 - 12.0) / 2.0, 154.0);
        // 紧凑高 30 时组顶 y=(30-24)/2=3、图标 y=5（t65 compact）
        assert_eq!((30.0 - SEARCH_LINE_HEIGHT) / 2.0, 3.0);
        assert_eq!((30.0 - SEARCH_ICON_SIZE) / 2.0, 5.0);
        assert_eq!((36.0 - SEARCH_LINE_HEIGHT) / 2.0, 6.0);
        assert_eq!((36.0 - SEARCH_ICON_SIZE) / 2.0, 8.0);
        // 编辑态 action 图标盒高 iconSize+2=22，居中：正常 y=7 / 紧凑 y=4，
        // 字形墨迹再内缩 2px（t65 聚焦墨迹 9..25 / 6..22）。
        assert_eq!((36.0 - (SEARCH_ICON_SIZE + 2.0)) / 2.0, 7.0);
        assert_eq!((30.0 - (SEARCH_ICON_SIZE + 2.0)) / 2.0, 4.0);
    }

    #[test]
    fn search_focus_geometry_matches_t65() {
        // 编辑态 action 图标 x=3、文本/caret 左缘 30（t65）。
        assert_eq!(SEARCH_EDIT_ICON_X, 3.0);
        assert_eq!(SEARCH_EDIT_TEXT_LEFT, 30.0);
        // 动画终点 x=10（dsearchedit.cpp），起点=空闲组左缘，OutCubic。
        assert_eq!(SEARCH_ICON_EDITING_X, 10.0);
        assert_eq!(search_focus_anim_x(320.0, 32.0, 0.0), 125.0);
        assert_eq!(search_focus_anim_x(320.0, 32.0, 1.0), 10.0);
        // 中点用 OutCubic：t=0.5 → p=0.875，x=125*0.125+10*0.875=24.375
        assert!((search_focus_anim_x(320.0, 32.0, 0.5) - 24.375).abs() < 1e-9);
        // 交叉淡化：0..0.65 只有滑动组，1.0 只有交付态
        assert_eq!(search_focus_crossfade(0.0), (1.0, 0.0));
        assert_eq!(search_focus_crossfade(0.65), (1.0, 0.0));
        assert_eq!(search_focus_crossfade(1.0), (0.0, 1.0));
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
    fn spin_layout_matches_t63_oracle() {
        // t63 探针（DTK 6.7.47，320 宽）：控件高 40/34、方钮 38/32、
        // 间隙 13/10；编辑区 = 320 − 13 − 10 − 2×方钮。
        assert_eq!(spin_box_height_for(SizeMode::Normal), 40.0);
        assert_eq!(spin_box_height_for(SizeMode::Compact), 34.0);
        assert_eq!(spin_button_size_for(SizeMode::Normal), 38.0);
        assert_eq!(spin_button_size_for(SizeMode::Compact), 32.0);
        assert_eq!(spin_edit_width(320.0, SizeMode::Normal), 221.0);
        assert_eq!(spin_edit_width(320.0, SizeMode::Compact), 233.0);
        // caret 折线半宽：普通 5、紧凑 4（V 高 = 半宽）
        assert_eq!(spin_caret_half_width_for(SizeMode::Normal), 5.0);
        assert_eq!(spin_caret_half_width_for(SizeMode::Compact), 4.0);
        // 编辑区面板高 = 方钮高（控件上下各留 1px）
        assert_eq!(spin_button_size_for(SizeMode::Normal), 38.0);
    }

    #[test]
    fn spin_step_text_matches_qspinbox() {
        // 点击步进：解析 → stepBy → 截断；空/非数字按 0 起点处理
        assert_eq!(spin_step_text("", (0, 99), 1, 1), "1");
        assert_eq!(spin_step_text("5", (0, 99), 1, 1), "6");
        assert_eq!(spin_step_text("99", (0, 99), 1, 1), "99");
        assert_eq!(spin_step_text("0", (0, 99), 1, -1), "0");
        assert_eq!(spin_step_text(" 7 ", (0, 99), 5, 1), "12");
        assert_eq!(spin_step_text("abc", (2, 5), 1, -1), "2");
        assert_eq!(spin_step_text("4", (2, 5), 1, 1), "5");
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
        // 眼钮/搜索/目录图标在本机 bloom（含继承链）可解析
        for name in [
            ICON_PASSWORD_SHOW,
            ICON_PASSWORD_HIDE,
            ICON_SEARCH,
            ICON_FOLDER_OPEN,
        ] {
            let found = icons::lookup::find_xdg_icon(name, "bloom", 16)
                .or_else(|| icons::lookup::find_xdg_icon(name, "bloom-dark", 16));
            assert!(found.is_some(), "icon {name} 未解析");
        }
    }
}
