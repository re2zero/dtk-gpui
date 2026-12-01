//! DTK 关于/许可对话框（T26）——DAboutDialog / DLicenseDialog。
//!
//! 真值来源：`dtkwidget` 源码（daboutdialog.cpp / dlicensedialog.cpp /
//! dabstractdialog.cpp / ddialog.cpp）+ 本机 DTK 6.7.47 X11 oracle 实测
//! （light/dark；QWidget::grab 逐像素 + 控件几何 dump）。
//!
//! - **DAboutDialog**（daboutdialog.cpp）：固定 540×290 的 DDialog 变体。
//!   标题栏 50（仅关闭钮；窗口标题为空），DDialog 标题内容区
//!   （TitleLabel，T5 Medium、BrightText α.9、居中）在标题栏下方；正文
//!   左右边距 10、底 10。主体 HBox：左列 stretch 2（10px 顶距 → logo 128
//!   被压缩到 106 高槽位 → 8 → 产品名 max 50 高 → 16 → 公司 logo →
//!   3 → 弹簧），20px 间隔，右列 stretch 3（可滚动，滚动条 hidden）：
//!   Version(T10 Thin) / 版本(T8) / Features 链 / 9 / Homepage(T10) /
//!   链接(T8, rgba(0,129,255,.9)) / 10 / Description(T10) / 描述(280 宽,
//!   T8, 换行) / 10 / Acknowledgements(T10) / 致谢(280) / 10 / License(T10)
//!   / 许可(280)。oracle 实测左列 200、右列 300（520 内容宽 2:3、间隔 20）。
//!   注意 quirk：两个 QScrollArea 被传入一个**默认构造的 QPalette**
//!   （仅把 Window 设透明），于是列内 QLabel 的 WindowText 变成不透明
//!   黑/白（而非 DPalette 的 70%）——实测文本合成色为纯黑/纯白，tip 的
//!   细体 Thin 仅因笔画覆盖率显得浅。标题 α.9、产品名 BrightText。
//! - **DLicenseDialog**（dlicensedialog.cpp + dtkcore dlicenseinfo.cpp）：
//!   DAbstractDialog 固定 900×800。DTitlebar 50（透明底、无菜单、标题
//!   「Open-Source Software」居中、标题栏左边距 10 → 返回钮 36×36 at
//!   (10,7)，详情页才可见），主布局 0 边距，标题栏与内容之间 5px
//!   （QLayout 默认 spacing）。内容两页：列表页 = DListView（行高 40、
//!   文本左 20、行背景 ItemBackground 3% + 奇数行再叠 AlternateBase
//!   2.7%、行圆角 8、右缘 10 处 12×12 槽内 5×10 细箭头）；详情页 =
//!   QScrollArea（滚动条 hidden），内容边距 20：组件名 T4=20 Bold、16、
//!   DHorizontalLine 3px 槽（1px 线居中，ObviousBackground 10%）、16、
//!   版本 T6=14 DemiBold、版权 T6 DemiBold、40、许可正文 T6 14、行高 20。
//!   列表项点击进详情，返回钮回列表并复位滚动；hide 时复位到列表。
//!   DLicenseInfo：license JSON 数组（name/version/copyright/license 四
//!   字符串字段），正文从 `<搜索路径>/<license>.txt` 或
//!   `/usr/share/spdx-license/<license>.txt` 读取。
//!
//! 本文件两个组件都是「已渲染的卡面」（与 [`crate::dialogs::Dialog`] 同一
//! 用法），不是独立 OS 窗口；`scale` 仅用于 gallery 预览（缺省 1.0 即
//! native 规格）。模糊背景（DAbstractDialog 的 BehindWindowBlend）按项目
//! 约定后置，卡面用 Window 底色平替。

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    canvas, div, point, px, AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement,
    PathBuilder, Pixels, SharedString, TextAlign, Window,
};

use theme::color::{adjust_color, blend_color, DtkColor};
use theme::palette::{ColorGroup, Palette, Role};
use theme::ActiveDtkTheme;

use crate::buttons::child_id;
use crate::dialogs::dialog_line_color;

// ---------------------------------------------------------------------------
// DAboutDialog 规格常量（daboutdialog.cpp + oracle 实测）
// ---------------------------------------------------------------------------

/// 对话框固定宽（`setFixedSize(540, 290)`）。
pub const ABOUT_DIALOG_WIDTH: f64 = 540.0;
/// 对话框固定高。
pub const ABOUT_DIALOG_HEIGHT: f64 = 290.0;
/// 标题栏高（DTitlebar / DDialog）。
pub const ABOUT_TITLEBAR_HEIGHT: f64 = 50.0;
/// 内容布局左右边距（`contentLayout->setContentsMargins(10, 0, 10, 0)`）。
pub const ABOUT_CONTENT_MARGIN: f64 = 10.0;
/// 左右两列间隔（`mainLayout->addSpacing(20)`）。
pub const ABOUT_COLUMN_GAP: f64 = 20.0;
/// 左列 stretch（`addLayout(leftVLayout, 2)`）。
pub const ABOUT_LEFT_STRETCH: f64 = 2.0;
/// 右列 stretch（`addWidget(rightScrollArea, 3)`）。
pub const ABOUT_RIGHT_STRETCH: f64 = 3.0;
/// 产品图标原始尺寸（`icon.pixmap(QSize(128, 128))`）。
pub const ABOUT_LOGO_SIZE: f64 = 128.0;
/// logo 槽位实际高度（oracle：固定窗口下 QLabel 被压到 106）。
pub const ABOUT_LOGO_SLOT_HEIGHT: f64 = 106.0;
/// 左列顶部内距（`leftVLayout->setContentsMargins(0, 10, 0, 0)`）。
pub const ABOUT_LEFT_TOP: f64 = 10.0;
/// logo 与产品名之间（`addSpacing(8)`）。
pub const ABOUT_LOGO_GAP: f64 = 8.0;
/// 产品名区域最大高（`productNameScrollArea->setMaximumHeight(50)`）。
pub const ABOUT_PRODUCT_NAME_HEIGHT: f64 = 50.0;
/// 产品名与公司 logo 之间（`addSpacing(16)`）。
pub const ABOUT_PRODUCT_GAP: f64 = 16.0;
/// 公司 logo 之后的间距（`addSpacing(3)`）。
pub const ABOUT_COMPANY_GAP: f64 = 3.0;
/// 主体行高（oracle：左列 10+106+8+50+16+3 = 193）。
pub const ABOUT_MAIN_HEIGHT: f64 = 193.0;
/// 右列 Version 与 Features 之间的间距（`addSpacing(9)`）。
pub const ABOUT_FEATURE_GAP: f64 = 9.0;
/// 右列每组之间的间距（`addSpacing(10)`）。
pub const ABOUT_SECTION_GAP: f64 = 10.0;
/// 描述/致谢/许可文本固定宽（`setFixedWidth(280)`）。
pub const ABOUT_TEXT_WIDTH: f64 = 280.0;
/// 右列内容右边距（`rightVLayout->setContentsMargins(0, 0, 10, 0)`）。
pub const ABOUT_RIGHT_MARGIN: f64 = 10.0;
/// 标题字号（DDialog TitleLabel：DFontSizeManager T5；T50 探针 18px）。
pub const ABOUT_TITLE_FONT_SIZE: f64 = 18.0;
/// 标题行高（T50 探针：QLabel 几何 27；T5 18px 行高 1.5）。
pub const ABOUT_TITLE_LINE_HEIGHT: f64 = 27.0;
/// 产品名字号（T5 Medium；T50 探针 18px）。
pub const ABOUT_PRODUCT_FONT_SIZE: f64 = 18.0;
/// 产品名行高（T5 fontMetrics 26）。
pub const ABOUT_PRODUCT_LINE_HEIGHT: f64 = 26.0;
/// 小标题字号（T10 Thin；T50 探针 12px）。
pub const ABOUT_TIP_FONT_SIZE: f64 = 12.0;
/// 小标题行高（T10 的 fontMetrics 高；T50 探针 QLabel 18）。
pub const ABOUT_TIP_LINE_HEIGHT: f64 = 18.0;
/// 正文字号（T8；T50 探针 14px）。
pub const ABOUT_LABEL_FONT_SIZE: f64 = 14.0;
/// 正文行高（T8 的 fontMetrics 高；T50 探针 QLabel 21）。
pub const ABOUT_LABEL_LINE_HEIGHT: f64 = 21.0;
/// 标题透明度（BrightText 透明度 -10%）。
pub const ABOUT_TITLE_ALPHA: f64 = 0.9;
/// 链接色（`websiteLinkTemplate`：rgba(0, 129, 255, 0.9)）。
pub const ABOUT_LINK_R: f64 = 0.0;
/// 链接色 G（129/255）。
pub const ABOUT_LINK_G: f64 = 129.0 / 255.0;
/// 链接色 B。
pub const ABOUT_LINK_B: f64 = 1.0;
/// 链接透明度。
pub const ABOUT_LINK_ALPHA: f64 = 0.9;
/// Features 红点外框（DRedPointLabel 10×10）。
pub const ABOUT_RED_DOT_SIZE: f64 = 10.0;
/// 红点实心圆直径（`QRectF(0, 0, 4, 4)`）。
pub const ABOUT_RED_DOT_DIAMETER: f64 = 4.0;

/// 「Version」小标题（`QObject::tr("Version")`，oracle 未加载翻译）。
/// T19 i18n key：渲染走 `widgets::i18n::t(ABOUT_VERSION_KEY)`。
pub const ABOUT_VERSION_KEY: &str = "dtk.about.version";

#[deprecated(note = "改用 ABOUT_VERSION_KEY + widgets::i18n::t()；下一里程碑删除")]
pub const ABOUT_VERSION_TIP: &str = "Version";
/// 「Homepage」小标题。
/// T19 i18n key：渲染走 `widgets::i18n::t(ABOUT_HOMEPAGE_KEY)`。
pub const ABOUT_HOMEPAGE_KEY: &str = "dtk.about.homepage";

#[deprecated(note = "改用 ABOUT_HOMEPAGE_KEY + widgets::i18n::t()；下一里程碑删除")]
pub const ABOUT_HOMEPAGE_TIP: &str = "Homepage";
/// 「Description」小标题。
/// T19 i18n key：渲染走 `widgets::i18n::t(ABOUT_DESCRIPTION_KEY)`。
pub const ABOUT_DESCRIPTION_KEY: &str = "dtk.about.description";

#[deprecated(note = "改用 ABOUT_DESCRIPTION_KEY + widgets::i18n::t()；下一里程碑删除")]
pub const ABOUT_DESCRIPTION_TIP: &str = "Description";
/// 「Acknowledgements」小标题。
/// T19 i18n key：渲染走 `widgets::i18n::t(ABOUT_ACKNOWLEDGEMENTS_KEY)`。
pub const ABOUT_ACKNOWLEDGEMENTS_KEY: &str = "dtk.about.acknowledgements";

#[deprecated(note = "改用 ABOUT_ACKNOWLEDGEMENTS_KEY + widgets::i18n::t()；下一里程碑删除")]
pub const ABOUT_ACKNOWLEDGEMENTS_TIP: &str = "Acknowledgements";
/// 「License」小标题。
/// T19 i18n key：渲染走 `widgets::i18n::t(ABOUT_LICENSE_KEY)`。
pub const ABOUT_LICENSE_KEY: &str = "dtk.about.license";

#[deprecated(note = "改用 ABOUT_LICENSE_KEY + widgets::i18n::t()；下一里程碑删除")]
pub const ABOUT_LICENSE_TIP: &str = "License";
/// Features 链接文本。
pub const ABOUT_FEATURE_TEXT: &str = "Features";
/// 默认致谢文本。
pub const ABOUT_ACKNOWLEDGEMENT_TEXT: &str = "Sincerely appreciate the open-source software used.";
/// `setLicenseEnabled(true)` 时致谢里被替换成链接的词。
pub const ABOUT_OPEN_SOURCE_WORDS: &str = "open-source software";

/// 左右两列宽度：内容宽扣掉间隔后按 2:3 分配（oracle：520 → 200/300）。
pub fn about_columns(content_width: f64) -> (f64, f64) {
    let usable = (content_width - ABOUT_COLUMN_GAP).max(0.0);
    let unit = usable / (ABOUT_LEFT_STRETCH + ABOUT_RIGHT_STRETCH);
    (unit * ABOUT_LEFT_STRETCH, unit * ABOUT_RIGHT_STRETCH)
}

/// 标题色：BrightText 透明度 -10%（light 黑 90% / dark 白 90%）。
pub fn about_title_color(p: &Palette) -> DtkColor {
    adjust_color(bright_text(p), 0, 0, 0, 0, 0, 0, -10)
}

/// 列内文本色：oracle 实测为不透明 BrightText（QScrollArea 被传入默认
/// QPalette 的 quirk，见模块注释），不是 DPalette WindowText 的 70%。
pub fn about_label_color(p: &Palette) -> DtkColor {
    bright_text(p)
}

/// 链接色：rgba(0, 129, 255, 0.9)（写死在 websiteLinkTemplate 里）。
pub fn about_link_color() -> DtkColor {
    DtkColor::rgba(ABOUT_LINK_R, ABOUT_LINK_G, ABOUT_LINK_B, ABOUT_LINK_ALPHA)
}

/// Features 红点颜色 #FF0000。
pub fn about_red_dot_color() -> DtkColor {
    DtkColor::rgba(1.0, 0.0, 0.0, 1.0)
}

/// `setLicenseEnabled(true)` 后的致谢文本（把 "open-source software" 换成链接）。
pub fn about_acknowledgement_text(_license_enabled: bool) -> SharedString {
    // 纯文本版本；`license_enabled` 时渲染层把 "open-source software" 单独
    // 着色成链接（与 C++ setLicenseEnabled 的富文本替换等价）。
    SharedString::from(ABOUT_ACKNOWLEDGEMENT_TEXT)
}

fn bright_text(p: &Palette) -> DtkColor {
    p.q(ColorGroup::Normal, Role::BrightText)
}

// ---------------------------------------------------------------------------
// DAboutDialog
// ---------------------------------------------------------------------------

/// `DAboutDialog`：DTK 关于对话框卡面（540×290）。
///
/// 内容全部由 builder 提供（对应 C++ 的 setProductIcon/setProductName/...）；
/// `close`/`link` 回调由调用方决定语义（gallery 用它做显示切换）。
#[derive(gpui_kit::IntoElement)]
pub struct AboutDialog {
    id: ElementId,
    scale: f64,
    title: Option<SharedString>,
    product_icon: Option<AnyElement>,
    product_name: SharedString,
    version: SharedString,
    description: SharedString,
    website_name: SharedString,
    website_link: SharedString,
    feature: Option<SharedString>,
    feature_dot: bool,
    acknowledgement: Option<SharedString>,
    acknowledgement_visible: bool,
    acknowledgement_link: bool,
    license: Option<SharedString>,
    company_logo: Option<AnyElement>,
    close_visible: bool,
    on_close: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_link: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
}

impl AboutDialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            scale: 1.0,
            title: None,
            product_icon: None,
            product_name: SharedString::default(),
            version: SharedString::default(),
            description: SharedString::default(),
            website_name: SharedString::from("deepin.org"),
            website_link: SharedString::from("https://www.deepin.org/"),
            feature: None,
            feature_dot: false,
            acknowledgement: Some(SharedString::from(ABOUT_ACKNOWLEDGEMENT_TEXT)),
            acknowledgement_visible: true,
            acknowledgement_link: false,
            license: None,
            company_logo: None,
            close_visible: true,
            on_close: None,
            on_link: None,
        }
    }

    /// 预览缩放（gallery 用；缺省 1.0 = native 540×290，所有尺寸/字号等比）。
    pub fn scale(mut self, scale: f64) -> Self {
        self.scale = scale;
        self
    }

    /// `setWindowTitle` → DDialog 标题（内容区 TitleLabel，居中）。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `setProductIcon`：产品图标（原生 128×128，超出 106 高槽位的部分裁切）。
    /// 用 [`Self::scale`] 预览时请由调用方把图标尺寸按同一比例缩小
    /// （元素无法被组件缩放；gallery 传 `128 × scale`）。
    pub fn product_icon(mut self, icon: impl IntoElement) -> Self {
        self.product_icon = Some(icon.into_any_element());
        self
    }

    /// `setProductName`（T5 Medium，居中）。
    pub fn product_name(mut self, name: impl Into<SharedString>) -> Self {
        self.product_name = name.into();
        self
    }

    /// `setVersion`。
    pub fn version(mut self, version: impl Into<SharedString>) -> Self {
        self.version = version.into();
        self
    }

    /// `setDescription`（280 宽自动换行）。
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// `setWebsiteName`。
    pub fn website_name(mut self, name: impl Into<SharedString>) -> Self {
        self.website_name = name.into();
        self
    }

    /// `setWebsiteLink`。
    pub fn website_link(mut self, link: impl Into<SharedString>) -> Self {
        self.website_link = link.into();
        self
    }

    /// Features 链接（`DApplication::featureDisplayDialog()` 非空时可见）。
    pub fn feature(mut self, label: impl Into<SharedString>) -> Self {
        self.feature = Some(label.into());
        self
    }

    /// 是否显示 Features 红点（DConfig featureUpdated）。
    pub fn feature_dot(mut self, visible: bool) -> Self {
        self.feature_dot = visible;
        self
    }

    /// 自定义致谢文本（缺省为 `ABOUT_ACKNOWLEDGEMENT_TEXT`）。
    pub fn acknowledgement(mut self, text: impl Into<SharedString>) -> Self {
        self.acknowledgement = Some(text.into());
        self
    }

    /// `setAcknowledgementVisible`。
    pub fn acknowledgement_visible(mut self, visible: bool) -> Self {
        self.acknowledgement_visible = visible;
        self
    }

    /// `setLicenseEnabled`：致谢中的 "open-source software" 变成链接。
    pub fn acknowledgement_link(mut self, enabled: bool) -> Self {
        self.acknowledgement_link = enabled;
        self
    }

    /// `setLicense`（非空才显示 License 组）。
    pub fn license(mut self, license: impl Into<SharedString>) -> Self {
        self.license = Some(license.into());
        self
    }

    /// `setCompanyLogo`（产品名下方）。
    pub fn company_logo(mut self, logo: impl IntoElement) -> Self {
        self.company_logo = Some(logo.into_any_element());
        self
    }

    /// 关闭钮可见性（DDialog 缺省可见）。
    pub fn close_visible(mut self, visible: bool) -> Self {
        self.close_visible = visible;
        self
    }

    /// 关闭钮点击。
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// 链接点击（website / acknowledgement / feature 共用，参数为链接地址）。
    pub fn on_link(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_link = Some(Rc::new(handler));
        self
    }

    /// native 宽（scale 后）。
    pub fn native_width(&self) -> f64 {
        ABOUT_DIALOG_WIDTH * self.scale
    }

    /// native 高（scale 后）。
    pub fn native_height(&self) -> f64 {
        ABOUT_DIALOG_HEIGHT * self.scale
    }
}

impl RenderOnce for AboutDialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let s = self.scale;
        let id = self.id.clone();
        let title_color = about_title_color(&p).to_hsla();
        let label_color = about_label_color(&p).to_hsla();
        let link_color = about_link_color().to_hsla();
        // 预览缩放四舍五入到整数逻辑像素（原生 1.0 无变化）
        let px_s = |v: f64| px(crate::sizemode::preview_px(v, s));
        let line = dialog_line_color(&p).to_hsla();

        // ---- 标题栏：空标题 + 右缘关闭钮（50×50，12px X）
        let mut titlebar = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h(px_s(ABOUT_TITLEBAR_HEIGHT))
            .flex_shrink_0()
            .child(div().flex_1());
        if self.close_visible {
            titlebar = titlebar.child(close_button(
                child_id(&id, "close"),
                ABOUT_TITLEBAR_HEIGHT * s,
                12.0 * s,
                p.button_text().to_hsla(),
                line,
                self.on_close.clone(),
            ));
        }

        // ---- 标题（DDialog TitleLabel）
        let mut body = div()
            .flex()
            .flex_col()
            .w_full()
            .px(px_s(ABOUT_CONTENT_MARGIN));
        if let Some(title) = self.title.clone() {
            body = body.child(
                div()
                    .w_full()
                    .h(px_s(ABOUT_TITLE_LINE_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px_s(ABOUT_TITLE_FONT_SIZE))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px_s(ABOUT_TITLE_LINE_HEIGHT))
                    .text_align(TextAlign::Center)
                    .text_color(title_color)
                    .child(title),
            );
        }

        // ---- 左列：logo / 产品名 / 公司 logo / 弹簧
        let (left_w, right_w) = about_columns((ABOUT_DIALOG_WIDTH - 2.0 * ABOUT_CONTENT_MARGIN) * s);
        let mut left = div()
            .w(px(left_w as f32))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .pt(px_s(ABOUT_LEFT_TOP));
        let has_icon = self.product_icon.is_some();
        left = left.child(
            div()
                .w_full()
                .h(px_s(if has_icon { ABOUT_LOGO_SLOT_HEIGHT } else { 0.0 }))
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .children(self.product_icon),
        );
        left = left.child(div().h(px_s(ABOUT_LOGO_GAP)));
        left = left.child(
            div()
                .w_full()
                .h(px_s(ABOUT_PRODUCT_NAME_HEIGHT))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px_s(ABOUT_PRODUCT_FONT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .line_height(px_s(ABOUT_PRODUCT_LINE_HEIGHT))
                .text_align(TextAlign::Center)
                .text_color(label_color)
                .child(self.product_name.clone()),
        );
        left = left.child(div().h(px_s(ABOUT_PRODUCT_GAP)));
        if let Some(logo) = self.company_logo {
            left = left.child(div().w_full().flex().justify_center().child(logo));
        }
        left = left.child(div().h(px_s(ABOUT_COMPANY_GAP)));
        left = left.child(div().flex_1());

        // ---- 右列：可滚动（滚动条隐藏；wheel 可滚）
        let on_link = self.on_link.clone();
        let link_id = id.clone();
        let link_label = move |id_suffix: &'static str,
                               text: SharedString,
                               url: SharedString,
                               cb: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>| {
            let mut el = div()
                .id(child_id(&link_id, id_suffix))
                .h(px_s(ABOUT_LABEL_LINE_HEIGHT))
                .flex()
                .items_center()
                .text_size(px_s(ABOUT_LABEL_FONT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .line_height(px_s(ABOUT_LABEL_LINE_HEIGHT))
                .text_color(link_color)
                .cursor_pointer()
                .child(text);
            if let Some(cb) = cb {
                let url = url.clone();
                el = el.on_click(move |_: &ClickEvent, w, cx| cb(url.as_ref(), w, cx));
            }
            el
        };
        let tip = move |text: SharedString| {
            div()
                .h(px_s(ABOUT_TIP_LINE_HEIGHT))
                .flex()
                .items_center()
                .text_size(px_s(ABOUT_TIP_FONT_SIZE))
                .font_weight(FontWeight::THIN)
                .line_height(px_s(ABOUT_TIP_LINE_HEIGHT))
                .text_color(label_color)
                .child(text)
        };
        let label = move |text: SharedString| {
            div()
                .w(px_s(ABOUT_TEXT_WIDTH))
                .text_size(px_s(ABOUT_LABEL_FONT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .line_height(px_s(ABOUT_LABEL_LINE_HEIGHT))
                .text_color(label_color)
                .child(text)
        };

        let mut right_col = div()
            .w_full()
            .flex()
            .flex_col()
            .pr(px_s(ABOUT_RIGHT_MARGIN))
            .child(tip(crate::i18n::t(ABOUT_VERSION_KEY).into()))
            .child(
                div()
                    .h(px_s(ABOUT_LABEL_LINE_HEIGHT))
                    .flex()
                    .items_center()
                    .text_size(px_s(ABOUT_LABEL_FONT_SIZE))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px_s(ABOUT_LABEL_LINE_HEIGHT))
                    .text_color(label_color)
                    .child(self.version.clone()),
            );
        if let Some(feature) = self.feature.clone() {
            let mut feature_row = div().h(px_s(ABOUT_LABEL_LINE_HEIGHT)).flex().flex_row();
            let feature_el =
                link_label("feature-link", feature, self.website_link.clone(), on_link.clone());
            feature_row = feature_row.child(feature_el);
            if self.feature_dot {
                feature_row = feature_row.child(red_dot(child_id(&id, "feature-dot"), s));
            }
            right_col = right_col.child(feature_row);
        }
        right_col = right_col
            .child(div().h(px_s(ABOUT_FEATURE_GAP)))
            .child(tip(crate::i18n::t(ABOUT_HOMEPAGE_KEY).into()))
            .child(link_label(
                "website-link",
                self.website_name.clone(),
                self.website_link.clone(),
                on_link.clone(),
            ))
            .child(div().h(px_s(ABOUT_SECTION_GAP)))
            .child(tip(crate::i18n::t(ABOUT_DESCRIPTION_KEY).into()))
            .child(label(self.description.clone()));
        if self.acknowledgement_visible {
            right_col = right_col.child(div().h(px_s(ABOUT_SECTION_GAP)));
            right_col = right_col.child(tip(crate::i18n::t(ABOUT_ACKNOWLEDGEMENTS_KEY).into()));
            let ack_text = self
                .acknowledgement
                .clone()
                .unwrap_or_else(|| SharedString::from(ABOUT_ACKNOWLEDGEMENT_TEXT));
            if self.acknowledgement_link {
                // setLicenseEnabled：把 "open-source software" 画成链接。
                right_col = right_col.child(ack_with_link(
                    ack_text,
                    self.website_link.clone(),
                    px_s(ABOUT_TEXT_WIDTH),
                    px_s(ABOUT_LABEL_FONT_SIZE),
                    px_s(ABOUT_LABEL_LINE_HEIGHT),
                    label_color,
                    link_color,
                    on_link.clone(),
                ));
            } else {
                right_col = right_col.child(label(ack_text));
            }
        }
        if let Some(license) = self.license.clone() {
            if !license.is_empty() {
                right_col = right_col
                    .child(div().h(px_s(ABOUT_SECTION_GAP)))
                    .child(tip(crate::i18n::t(ABOUT_LICENSE_KEY).into()))
                    .child(label(license));
            }
        }
        right_col = right_col.child(div().flex_1());

        let right = div()
            .id(child_id(&id, "about-scroll"))
            .w(px(right_w as f32))
            .h(px_s(ABOUT_MAIN_HEIGHT))
            .flex_shrink_0()
            .overflow_y_scroll()
            .child(right_col);

        let main = div()
            .w_full()
            .h(px_s(ABOUT_MAIN_HEIGHT))
            .flex()
            .flex_row()
            .child(left)
            .child(div().w(px_s(ABOUT_COLUMN_GAP)))
            .child(right);

        div()
            .id(id)
            .flex()
            .flex_col()
            .w(px_s(ABOUT_DIALOG_WIDTH))
            .h(px_s(ABOUT_DIALOG_HEIGHT))
            .flex_shrink_0()
            .rounded(px_s(4.0))
            .overflow_hidden()
            .bg(p.window().to_hsla())
            .child(titlebar)
            .child(body.child(main))
    }
}

/// 「致谢」中含链接的文本：`Sincerely appreciate the <a>open-source software</a> used.`
fn ack_with_link(
    text: SharedString,
    url: SharedString,
    width: Pixels,
    font_size: Pixels,
    line_height: Pixels,
    color: Hsla,
    link_color: Hsla,
    on_link: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
) -> AnyElement {
    // Qt 端是 rich text 里的锚点；gpui 用行内 flex 近似（整段不换行地
    // 断成 前/链接/后 三段）。许可地址缺省沿用 website link。
    let mut rest = text.as_ref();
    let mut before = "";
    let mut after = "";
    if let Some(pos) = rest.find(ABOUT_OPEN_SOURCE_WORDS) {
        before = &rest[..pos];
        rest = &rest[pos + ABOUT_OPEN_SOURCE_WORDS.len()..];
        after = rest;
    }
    let mut line = div()
        .w(width)
        .flex()
        .flex_row()
        .flex_wrap()
        .text_size(font_size)
        .font_weight(FontWeight::MEDIUM)
        .line_height(line_height)
        .text_color(color)
        .child(before.to_string());
    let mut link = div()
        .id("about-ack-link")
        .text_color(link_color)
        .cursor_pointer()
        .child(ABOUT_OPEN_SOURCE_WORDS);
    if let Some(cb) = on_link {
        let url = url.clone();
        link = link.on_click(move |_: &ClickEvent, w, cx| cb(url.as_ref(), w, cx));
    }
    line = line.child(link).child(after.to_string());
    let _ = url;
    line.into_any_element()
}

/// 12px X 关闭钮（DTitlebar 关闭钮 50×50 热区，hover 10% 前景叠层）。
fn close_button(
    id: ElementId,
    size: f64,
    glyph: f64,
    glyph_color: Hsla,
    hover_color: Hsla,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
) -> AnyElement {
    let color = glyph_color;
    let hover_bg = hover_color;
    let mut el = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(size as f32))
        .h(px(size as f32))
        .flex_shrink_0()
        .rounded(px((size * 0.12) as f32))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(hover_bg))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    // DCI window_close 墨迹 10×10：12px 画布端点内缩 1.6（T50）。
                    let inset = px((glyph * (1.6 / 12.0)) as f32);
                    let (x0, y0) = (bounds.origin.x + inset, bounds.origin.y + inset);
                    let (x1, y1) = (
                        bounds.origin.x + px(glyph as f32) - inset,
                        bounds.origin.y + px(glyph as f32) - inset,
                    );
                    let mut path = PathBuilder::stroke(px((glyph * 0.1) as f32));
                    path.move_to(point(x0, y0));
                    path.line_to(point(x1, y1));
                    path.move_to(point(x1, y0));
                    path.line_to(point(x0, y1));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                },
            )
            .w(px(glyph as f32))
            .h(px(glyph as f32)),
        );
    if let Some(cb) = on_click {
        el = el.on_click(move |e, w, cx| cb(e, w, cx));
    }
    el.into_any_element()
}

/// DRedPointLabel：10×10 槽，左上角 4×4 红色圆 + 5% 黑描边。
fn red_dot(id: ElementId, scale: f64) -> AnyElement {
    let dot = about_red_dot_color().to_hsla();
    let ring = DtkColor::rgba(0.0, 0.0, 0.0, 0.05).to_hsla();
    div()
        .id(id)
        .w(px((ABOUT_RED_DOT_SIZE * scale) as f32))
        .h(px((ABOUT_RED_DOT_SIZE * scale) as f32))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let r = px((ABOUT_RED_DOT_DIAMETER * scale / 2.0) as f32);
                    let (cx, cy) = (bounds.origin.x + r, bounds.origin.y + r);
                    let (left, right) = (point(cx - r, cy), point(cx + r, cy));
                    let mut fill = PathBuilder::fill();
                    fill.move_to(left);
                    fill.arc_to(point(r, r), px(0.), false, true, right);
                    fill.arc_to(point(r, r), px(0.), false, true, left);
                    fill.close();
                    if let Ok(path) = fill.build() {
                        window.paint_path(path, dot);
                    }
                    let mut stroke = PathBuilder::stroke(px(1.));
                    stroke.move_to(left);
                    stroke.arc_to(point(r, r), px(0.), false, true, right);
                    stroke.arc_to(point(r, r), px(0.), false, true, left);
                    stroke.close();
                    if let Ok(path) = stroke.build() {
                        window.paint_path(path, ring);
                    }
                },
            )
            .w(px((ABOUT_RED_DOT_SIZE * scale) as f32))
            .h(px((ABOUT_RED_DOT_SIZE * scale) as f32)),
        )
        .into_any_element()
}

// ---------------------------------------------------------------------------
// DLicenseDialog 规格常量（dlicensedialog.cpp + oracle 实测）
// ---------------------------------------------------------------------------

/// 对话框固定宽（`setFixedSize(900, 800)`）。
pub const LICENSE_DIALOG_WIDTH: f64 = 900.0;
/// 对话框固定高。
pub const LICENSE_DIALOG_HEIGHT: f64 = 800.0;
/// 标题栏高（DTitlebar）。
pub const LICENSE_TITLEBAR_HEIGHT: f64 = 50.0;
/// 标题栏与内容之间的 QLayout spacing（oracle：列表从 y=55 开始）。
pub const LICENSE_TITLEBAR_GAP: f64 = 5.0;
/// 标题栏左边距（`setContentsMargins(10, 0, 0, 0)`）。
pub const LICENSE_TITLEBAR_MARGIN: f64 = 10.0;
/// 返回钮尺寸（oracle：36×36 at (10,7)）。
pub const LICENSE_BACK_BUTTON_SIZE: f64 = 36.0;
/// 返回钮垂直位置（(50 − 36) / 2 = 7）。
pub const LICENSE_BACK_BUTTON_TOP: f64 = 7.0;
/// 返回箭头字形（oracle 实测 6×10 细 chevron）。
pub const LICENSE_BACK_GLYPH_W: f64 = 6.0;
/// 返回箭头高。
pub const LICENSE_BACK_GLYPH_H: f64 = 10.0;
/// 列表行高（DListView delegate 实测）。
pub const LICENSE_ROW_HEIGHT: f64 = 40.0;
/// 行文本左缩进（oracle：x=20）。
pub const LICENSE_ROW_TEXT_LEFT: f64 = 20.0;
/// 行文本字号（app 默认字体 16px；T50 探针）。
pub const LICENSE_ROW_FONT_SIZE: f64 = 16.0;
/// 行文本行高（16px fontMetrics 24）。
pub const LICENSE_ROW_LINE_HEIGHT: f64 = 24.0;
/// 右缘箭头字形（5×10）。
pub const LICENSE_ROW_ARROW_W: f64 = 5.0;
/// 右缘箭头高。
pub const LICENSE_ROW_ARROW_H: f64 = 10.0;
/// 箭头槽（DViewItemAction 12×12）。
pub const LICENSE_ROW_ARROW_SLOT: f64 = 12.0;
/// 箭头槽右缘距列表右缘。
pub const LICENSE_ROW_ARROW_RIGHT: f64 = 10.0;
/// 详情页内容边距（`licenseLayout->setContentsMargins(20,20,20,20)`）。
pub const LICENSE_DETAIL_MARGIN: f64 = 20.0;
/// 组件名字号（T4 Bold；T50 探针 22px）。
pub const LICENSE_NAME_FONT_SIZE: f64 = 22.0;
/// 组件名行高（T4 的 fontMetrics 高；T50 探针 QLabel 32）。
pub const LICENSE_NAME_LINE_HEIGHT: f64 = 32.0;
/// DHorizontalLine 布局槽高（1px 线居中）。
pub const LICENSE_LINE_SLOT_HEIGHT: f64 = 3.0;
/// 组件名与分割线之间 / 分割线与版本之间（各 `addSpacing(16)`）。
pub const LICENSE_NAME_GAP: f64 = 16.0;
/// 版本/版权字号（T6 DemiBold；T50 探针 16px）。
pub const LICENSE_META_FONT_SIZE: f64 = 16.0;
/// 版本/版权行高（T50 探针 QLabel 24）。
pub const LICENSE_META_LINE_HEIGHT: f64 = 24.0;
/// 版权与许可正文之间（`addSpacing(40)`）。
pub const LICENSE_BODY_GAP: f64 = 40.0;
/// 许可正文字号（QLabel 默认字体；T50 探针 16px）。
pub const LICENSE_BODY_FONT_SIZE: f64 = 16.0;
/// 许可正文行高（16px fontMetrics 24）。
pub const LICENSE_BODY_LINE_HEIGHT: f64 = 24.0;

/// 标题栏标题（`QObject::tr("Open-Source Software")`）。
pub const LICENSE_TITLE: &str = "Open-Source Software";

/// 行号是否使用 AlternateBase 叠层（QListView alternatingRowColors：
/// 奇数行叠 AlternateBase，偶数行只有 ItemBackground 3%）。
pub fn license_row_is_alternate(row: usize) -> bool {
    row % 2 == 1
}

/// 行背景层：基底恒为 ItemBackground（3%），奇数行再叠 AlternateBase
/// （light 黑 7/255 / dark 黑 12/255）。
pub fn license_row_layers(p: &Palette, row: usize) -> (DtkColor, Option<DtkColor>) {
    let base = p.item_background();
    let alternate = license_row_is_alternate(row)
        .then(|| p.q(ColorGroup::Normal, Role::AlternateBase));
    (base, alternate)
}

/// 行悬停背景（DStyledItemDelegate：ItemBackground L∓10 / α+10）。
pub fn license_row_hover(p: &Palette, dark: bool) -> DtkColor {
    crate::listview::item_background_hover(p.item_background(), dark)
}

/// 详情页分割线颜色（DHorizontalLine = DPalette ObviousBackground 10%）。
pub fn license_line_color(p: &Palette) -> DtkColor {
    dialog_line_color(p)
}

/// 返回钮底色（DIconButton 常规态 = Button）。
pub fn license_back_button_color(p: &Palette) -> DtkColor {
    p.button()
}

/// 返回钮悬停底色（Button + 10% 前景叠层）。
pub fn license_back_button_hover(p: &Palette) -> DtkColor {
    let fg = p.window_text();
    blend_color(p.button(), DtkColor::rgba(fg.r, fg.g, fg.b, 0.1))
}

/// 许可对话框正文/列表文本色（WindowText 70%）。
pub fn license_text_color(p: &Palette) -> DtkColor {
    p.text()
}

/// 详情页正文可用宽（900 − 2×20）。
pub fn license_text_width(scale: f64) -> f64 {
    (LICENSE_DIALOG_WIDTH - 2.0 * LICENSE_DETAIL_MARGIN) * scale
}

// ---------------------------------------------------------------------------
// DLicenseInfo（dtkcore dlicenseinfo.cpp）
// ---------------------------------------------------------------------------

/// 一个组件的许可信息（`DLicenseInfo::DComponentInfo`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenseComponent {
    /// `name`。
    pub name: String,
    /// `version`。
    pub version: String,
    /// `copyright`。
    pub copyright: String,
    /// `license`（SPDX 名，正文文件名 = `<name>.txt`）。
    pub license: String,
}

impl LicenseComponent {
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        copyright: impl Into<String>,
        license: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            copyright: copyright.into(),
            license: license.into(),
        }
    }
}

/// `DLicenseInfo` 解析错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LicenseInfoError {
    /// 文件读取失败（`DLicenseInfo::loadFile`：打开失败）。
    Io,
    /// JSON 解析失败（`QJsonParseError`）。
    Json,
    /// 顶层不是数组。
    NotArray,
    /// 元素不是对象。
    NotObject,
    /// name/version/copyright/license 缺失或不是字符串。
    NotString,
}

/// `DLicenseInfo`：许可 JSON 数组 + SPDX 正文查找。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LicenseInfo {
    components: Vec<LicenseComponent>,
}

impl LicenseInfo {
    /// `loadContent`：JSON 数组，逐项要求四个字符串字段。
    pub fn parse(content: &str) -> Result<Self, LicenseInfoError> {
        let value: serde_json::Value =
            serde_json::from_str(content).map_err(|_| LicenseInfoError::Json)?;
        let array = value.as_array().ok_or(LicenseInfoError::NotArray)?;
        let mut components = Vec::with_capacity(array.len());
        for item in array {
            let object = item.as_object().ok_or(LicenseInfoError::NotObject)?;
            let field = |key: &str| {
                object
                    .get(key)
                    .and_then(|value| value.as_str())
                    .map(str::to_owned)
            };
            components.push(LicenseComponent::new(
                field("name").ok_or(LicenseInfoError::NotString)?,
                field("version").ok_or(LicenseInfoError::NotString)?,
                field("copyright").ok_or(LicenseInfoError::NotString)?,
                field("license").ok_or(LicenseInfoError::NotString)?,
            ));
        }
        Ok(Self { components })
    }

    /// `loadFile`：读文件后解析。
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, LicenseInfoError> {
        let content = std::fs::read_to_string(path).map_err(|_| LicenseInfoError::Io)?;
        Self::parse(&content)
    }

    /// `componentInfos()`。
    pub fn components(&self) -> &[LicenseComponent] {
        &self.components
    }

    /// `componentInfos().at(index)`。
    pub fn component(&self, index: usize) -> Option<&LicenseComponent> {
        self.components.get(index)
    }

    /// `componentInfos().size()`。
    pub fn len(&self) -> usize {
        self.components.len()
    }

    /// 是否没有任何组件。
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }

    /// `licenseContent`：先找 `search_path`，再找 `/usr/share/spdx-license`；
    /// 第一个成功打开的文件即为结果（C++ 在 open 成功后 break，空文件也算）。
    pub fn license_content(&self, license_name: &str, search_path: Option<&Path>) -> String {
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Some(path) = search_path {
            dirs.push(path.to_path_buf());
        }
        dirs.push(PathBuf::from("/usr/share/spdx-license"));
        for dir in dirs {
            let file = dir.join(format!("{license_name}.txt"));
            if let Ok(content) = std::fs::read_to_string(&file) {
                return content;
            }
        }
        String::new()
    }

    /// 便捷：按组件下标取正文。
    pub fn component_content(&self, index: usize, search_path: Option<&Path>) -> String {
        match self.component(index) {
            Some(component) => self.license_content(&component.license, search_path),
            None => String::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// DLicenseDialog
// ---------------------------------------------------------------------------

/// 许可对话框当前页。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LicensePage {
    /// 组件列表页（stacked index 0）。
    #[default]
    List,
    /// 详情页（stacked index 1），参数为组件下标。
    Detail(usize),
}

impl LicensePage {
    /// 是否为详情页。
    pub fn is_detail(&self) -> bool {
        matches!(self, LicensePage::Detail(_))
    }

    /// 详情页下标。
    pub fn detail_index(&self) -> Option<usize> {
        match self {
            LicensePage::Detail(index) => Some(*index),
            LicensePage::List => None,
        }
    }
}

/// `DLicenseDialog`：开源许可对话框卡面（900×800）。
///
/// 无状态设计：当前页/选中项由调用方持有（`page` + on_select/on_back 回调），
/// 与 Qt 的 `QStackedLayout` 两页一致。列表项点击 → 详情页；详情页返回钮
/// → 列表页（Qt 同时复位详情滚动位置；gpui 端切换页面时元素重建即复位）。
#[derive(gpui_kit::IntoElement)]
pub struct LicenseDialog {
    id: ElementId,
    scale: f64,
    title: SharedString,
    components: Vec<LicenseComponent>,
    texts: Vec<SharedString>,
    page: LicensePage,
    close_visible: bool,
    on_select: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
    on_back: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_close: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl LicenseDialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            scale: 1.0,
            title: SharedString::from(LICENSE_TITLE),
            components: Vec::new(),
            texts: Vec::new(),
            page: LicensePage::List,
            close_visible: true,
            on_select: None,
            on_back: None,
            on_close: None,
        }
    }

    /// 预览缩放（gallery 用；缺省 1.0 = native 900×800）。
    pub fn scale(mut self, scale: f64) -> Self {
        self.scale = scale;
        self
    }

    /// 标题栏标题（DTitlebar::setTitle("Open-Source Software")）。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// 组件列表（`DLicenseInfo::componentInfos()`）。
    pub fn components(mut self, components: Vec<LicenseComponent>) -> Self {
        self.components = components;
        self
    }

    /// 各组件的许可正文（与 `components` 同序；缺省为空串）。
    pub fn texts(mut self, texts: Vec<SharedString>) -> Self {
        self.texts = texts;
        self
    }

    /// 当前页（缺省列表页）。
    pub fn page(mut self, page: LicensePage) -> Self {
        self.page = page;
        self
    }

    /// 关闭钮可见性。
    pub fn close_visible(mut self, visible: bool) -> Self {
        self.close_visible = visible;
        self
    }

    /// 列表项点击（参数：组件下标）。
    pub fn on_select(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// 返回钮点击（返回列表页）。
    pub fn on_back(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_back = Some(Rc::new(handler));
        self
    }

    /// 关闭钮点击。
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for LicenseDialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let dark = cx.dtk_is_dark();
        let s = self.scale;
        let id = self.id.clone();
        // 预览缩放四舍五入到整数逻辑像素（原生 1.0 无变化）
        let px_s = |v: f64| px(crate::sizemode::preview_px(v, s));
        let text_color = license_text_color(&p).to_hsla();
        let line_color = license_line_color(&p).to_hsla();
        let detail = self.page.is_detail();
        let selected = self.page.detail_index().unwrap_or(0);

        // ---- 标题栏：返回钮（详情页）/ 居中标题 / 关闭钮
        let mut titlebar = div()
            .relative()
            .w_full()
            .h(px_s(LICENSE_TITLEBAR_HEIGHT))
            .flex_shrink_0();
        titlebar = titlebar.child(
            div()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .top(px(0.))
                .bottom(px(0.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px_s(16.0))
                .line_height(px_s(24.0))
                .text_color(text_color)
                .child(self.title.clone()),
        );
        if detail {
            let on_back = self.on_back.clone();
            let back_hover = license_back_button_hover(&p).to_hsla();
            let back_text = p.button_text().to_hsla();
            let mut back = div()
                .id(child_id(&id, "back"))
                .absolute()
                .left(px_s(LICENSE_TITLEBAR_MARGIN))
                .top(px_s(LICENSE_BACK_BUTTON_TOP))
                .w(px_s(LICENSE_BACK_BUTTON_SIZE))
                .h(px_s(LICENSE_BACK_BUTTON_SIZE))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px_s(8.0))
                .cursor_pointer()
                .bg(license_back_button_color(&p).to_hsla())
                .hover(move |style| style.bg(back_hover))
                .active(move |style| style.bg(back_hover))
                .child(chevron(
                    child_id(&id, "back-glyph"),
                    LICENSE_BACK_GLYPH_W * s,
                    LICENSE_BACK_GLYPH_H * s,
                    true,
                    back_text,
                ));
            if let Some(cb) = on_back {
                back = back.on_click(move |e, w, cx| cb(e, w, cx));
            }
            titlebar = titlebar.child(back);
        }
        if self.close_visible {
            titlebar = titlebar.child(
                div()
                    .absolute()
                    .right(px(0.))
                    .top(px(0.))
                    .child(close_button(
                        child_id(&id, "close"),
                        LICENSE_TITLEBAR_HEIGHT * s,
                        12.0 * s,
                        p.button_text().to_hsla(),
                        dialog_line_color(&p).to_hsla(),
                        self.on_close.clone(),
                    )),
            );
        }

        // ---- 内容：列表页 / 详情页（标题栏下 5px）
        let content: AnyElement = if !detail {
            let rows: Vec<AnyElement> = self
                .components
                .iter()
                .enumerate()
                .map(|(index, component)| {
                    let (base, alternate) = license_row_layers(&p, index);
                    let hover = license_row_hover(&p, dark).to_hsla();
                    let on_select = self.on_select.clone();
                    let mut row = div()
                        .id(child_id(&id, SharedString::from(format!("row-{index}"))))
                        .relative()
                        .w_full()
                        .h(px_s(LICENSE_ROW_HEIGHT))
                        .flex_shrink_0()
                        .rounded(px_s(8.0))
                        .cursor_pointer()
                        .bg(base.to_hsla())
                        .hover(move |style| style.bg(hover));
                    if let Some(alternate) = alternate {
                        row = row.child(
                            div()
                                .absolute()
                                .left(px(0.))
                                .right(px(0.))
                                .top(px(0.))
                                .bottom(px(0.))
                                .rounded(px_s(8.0))
                                .bg(alternate.to_hsla()),
                        );
                    }
                    row = row
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .h_full()
                                .pl(px_s(LICENSE_ROW_TEXT_LEFT))
                                .pr(px_s(LICENSE_ROW_ARROW_RIGHT + LICENSE_ROW_ARROW_SLOT))
                                .text_size(px_s(LICENSE_ROW_FONT_SIZE))
                                .line_height(px_s(LICENSE_ROW_LINE_HEIGHT))
                                .text_color(text_color)
                                .child(SharedString::from(component.name.clone())),
                        )
                        .child(
                            div()
                                .absolute()
                                .right(px_s(LICENSE_ROW_ARROW_RIGHT))
                                .top(px(((LICENSE_ROW_HEIGHT - LICENSE_ROW_ARROW_SLOT) / 2.0 * s) as f32))
                                .w(px_s(LICENSE_ROW_ARROW_SLOT))
                                .h(px_s(LICENSE_ROW_ARROW_SLOT))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(chevron(
                                    child_id(
                                        &id,
                                        SharedString::from(format!("row-arrow-{index}")),
                                    ),
                                    LICENSE_ROW_ARROW_W * s,
                                    LICENSE_ROW_ARROW_H * s,
                                    false,
                                    text_color,
                                )),
                        );
                    if let Some(cb) = on_select {
                        row = row.on_click(move |_: &ClickEvent, w, cx| cb(&index, w, cx));
                    }
                    row.into_any_element()
                })
                .collect();
            div()
                .id(child_id(&id, "list-scroll"))
                .w_full()
                .flex_1()
                .flex()
                .flex_col()
                // 组件多时可滚动（QListView 自身滚动；滚动条按 DTK 隐藏，
                // 且内容高 > 视口时才产生偏移）。
                .overflow_y_scroll()
                .children(rows)
                .into_any_element()
        } else {
            let component = self.components.get(selected);
            let name = component
                .map(|c| SharedString::from(c.name.clone()))
                .unwrap_or_default();
            let version = component
                .map(|c| SharedString::from(c.version.clone()))
                .unwrap_or_default();
            let copyright = component
                .map(|c| SharedString::from(c.copyright.clone()))
                .unwrap_or_default();
            let body = self
                .texts
                .get(selected)
                .cloned()
                .unwrap_or_default();
            let detail_col = div()
                .w_full()
                .flex()
                .flex_col()
                .px(px_s(LICENSE_DETAIL_MARGIN))
                .py(px_s(LICENSE_DETAIL_MARGIN))
                .child(
                    div()
                        .w_full()
                        .h(px_s(LICENSE_NAME_LINE_HEIGHT))
                        .flex()
                        .items_center()
                        .text_size(px_s(LICENSE_NAME_FONT_SIZE))
                        .font_weight(FontWeight::BOLD)
                        .line_height(px_s(LICENSE_NAME_LINE_HEIGHT))
                        .text_color(text_color)
                        .child(name),
                )
                .child(div().h(px_s(LICENSE_NAME_GAP)))
                .child(
                    div()
                        .w_full()
                        .h(px_s(LICENSE_LINE_SLOT_HEIGHT))
                        .flex()
                        .items_center()
                        .child(div().w_full().h(px(1.)).bg(line_color)),
                )
                .child(div().h(px_s(LICENSE_NAME_GAP)))
                .child(
                    div()
                        .w_full()
                        .h(px_s(LICENSE_META_LINE_HEIGHT))
                        .flex()
                        .items_center()
                        .text_size(px_s(LICENSE_META_FONT_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(px_s(LICENSE_META_LINE_HEIGHT))
                        .text_color(text_color)
                        .child(version),
                )
                .child(
                    div()
                        .w_full()
                        .h(px_s(LICENSE_META_LINE_HEIGHT))
                        .flex()
                        .items_center()
                        .text_size(px_s(LICENSE_META_FONT_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(px_s(LICENSE_META_LINE_HEIGHT))
                        .text_color(text_color)
                        .child(copyright),
                )
                .child(div().h(px_s(LICENSE_BODY_GAP)))
                .child(
                    div()
                        .w(px(license_text_width(s) as f32))
                        .text_size(px_s(LICENSE_BODY_FONT_SIZE))
                        .line_height(px_s(LICENSE_BODY_LINE_HEIGHT))
                        .text_color(text_color)
                        .child(body),
                )
                .child(div().flex_1());

            div()
                .id(child_id(&id, "detail-scroll"))
                .w_full()
                .flex_1()
                .overflow_y_scroll()
                .child(detail_col)
                .into_any_element()
        };

        div()
            .id(id)
            .flex()
            .flex_col()
            .w(px_s(LICENSE_DIALOG_WIDTH))
            .h(px_s(LICENSE_DIALOG_HEIGHT))
            .flex_shrink_0()
            .rounded(px_s(4.0))
            .overflow_hidden()
            .bg(p.window().to_hsla())
            .child(titlebar)
            .child(div().h(px_s(LICENSE_TITLEBAR_GAP)))
            .child(div().w_full().flex_1().flex().flex_col().child(content))
    }
}

/// 细 chevron 箭头（QStyle SP_ArrowBack / SP_ArrowForward 的 12px 形态）。
fn chevron(
    id: ElementId,
    width: f64,
    height: f64,
    back: bool,
    color: Hsla,
) -> AnyElement {
    div()
        .id(id)
        .w(px(width as f32))
        .h(px(height as f32))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let (x0, y0) = (bounds.origin.x, bounds.origin.y);
                    let (x1, y1) = (x0 + px(width as f32), y0 + px(height as f32));
                    let mid = point(
                        x0 + px((width / 2.0) as f32),
                        y0 + px((height / 2.0) as f32),
                    );
                    let mut path = PathBuilder::stroke(px(1.2));
                    if back {
                        path.move_to(point(x1, y0));
                        path.line_to(mid);
                        path.line_to(point(x1, y1));
                    } else {
                        path.move_to(point(x0, y0));
                        path.line_to(mid);
                        path.line_to(point(x0, y1));
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                },
            )
            .w(px(width as f32))
            .h(px(height as f32)),
        )
        .into_any_element()
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use theme::palette::standard_palette;

    fn palette(dark: bool) -> Palette {
        if dark {
            standard_palette(theme::ColorType::Dark)
        } else {
            standard_palette(theme::ColorType::Light)
        }
    }

    #[test]
    fn about_constants_match_daboutdialog() {
        // setFixedSize(540, 290)
        assert_eq!(ABOUT_DIALOG_WIDTH, 540.0);
        assert_eq!(ABOUT_DIALOG_HEIGHT, 290.0);
        // DTitlebar 50；内容左右 10；底 10（oracle）
        assert_eq!(ABOUT_TITLEBAR_HEIGHT, 50.0);
        assert_eq!(ABOUT_CONTENT_MARGIN, 10.0);
        // 左列布局：10 + 106 + 8 + 50 + 16 + 3 = 193（oracle）
        assert_eq!(ABOUT_LEFT_TOP, 10.0);
        assert_eq!(ABOUT_LOGO_SLOT_HEIGHT, 106.0);
        assert_eq!(ABOUT_LOGO_GAP, 8.0);
        assert_eq!(ABOUT_PRODUCT_NAME_HEIGHT, 50.0);
        assert_eq!(ABOUT_PRODUCT_GAP, 16.0);
        assert_eq!(ABOUT_COMPANY_GAP, 3.0);
        assert_eq!(
            ABOUT_LEFT_TOP
                + ABOUT_LOGO_SLOT_HEIGHT
                + ABOUT_LOGO_GAP
                + ABOUT_PRODUCT_NAME_HEIGHT
                + ABOUT_PRODUCT_GAP
                + ABOUT_COMPANY_GAP,
            ABOUT_MAIN_HEIGHT
        );
        // 主体 = 290 − 50 − 标题 27 − 底 20；右列视口即 193（T50 探针）
        assert_eq!(
            ABOUT_DIALOG_HEIGHT - ABOUT_TITLEBAR_HEIGHT,
            240.0
        );
        assert_eq!(ABOUT_MAIN_HEIGHT + ABOUT_TITLE_LINE_HEIGHT, 220.0);
    }

    #[test]
    fn about_columns_ratio() {
        // oracle：内容宽 520、间隔 20 → 左 200 / 右 300
        assert_eq!(about_columns(520.0), (200.0, 300.0));
        // 等比（2:3）
        let (l, r) = about_columns(1040.0);
        assert_eq!(l, 408.0);
        assert_eq!(r, 612.0);
        // 过窄时不出现负宽
        let (l, r) = about_columns(10.0);
        assert_eq!(l, 0.0);
        assert_eq!(r, 0.0);
    }

    #[test]
    fn about_typography_truth() {
        // TitleLabel T5=18 Medium / line 27；产品名同（T50 探针）
        assert_eq!(ABOUT_TITLE_FONT_SIZE, 18.0);
        assert_eq!(ABOUT_TITLE_LINE_HEIGHT, 27.0);
        assert_eq!(ABOUT_PRODUCT_FONT_SIZE, 18.0);
        assert_eq!(ABOUT_PRODUCT_LINE_HEIGHT, 26.0);
        // tips T10=12 Thin，行高 18（T50 探针 QLabel 几何）
        assert_eq!(ABOUT_TIP_FONT_SIZE, 12.0);
        assert_eq!(ABOUT_TIP_LINE_HEIGHT, 18.0);
        // 正文 T8=14，行高 21
        assert_eq!(ABOUT_LABEL_FONT_SIZE, 14.0);
        assert_eq!(ABOUT_LABEL_LINE_HEIGHT, 21.0);
        // 文本固定宽 280；右列右内距 10
        assert_eq!(ABOUT_TEXT_WIDTH, 280.0);
        assert_eq!(ABOUT_RIGHT_MARGIN, 10.0);
        // 3 + 300 = 303 ≤ 右列 300？——实际 280 + 10 = 290 内容宽
        assert_eq!(ABOUT_TEXT_WIDTH + ABOUT_RIGHT_MARGIN, 290.0);
    }

    #[test]
    fn about_colors_truth() {
        let light = palette(false);
        let dark = palette(true);
        // 标题：BrightText α.9（整数截断 229）
        assert_eq!(about_title_color(&light).to_hex(), "#000000E5");
        assert_eq!(about_title_color(&dark).to_hex(), "#FFFFFFE5");
        assert_eq!(ABOUT_TITLE_ALPHA, 0.9);
        // 列内文本：不透明 BrightText（QScrollArea 默认 palette quirk）
        assert_eq!(about_label_color(&light).to_hex(), "#000000");
        assert_eq!(about_label_color(&dark).to_hex(), "#FFFFFF");
        // 链接：rgba(0,129,255,0.9)
        let link = about_link_color();
        assert_eq!((link.r, link.g, link.b), (0.0, 129.0 / 255.0, 1.0));
        assert_eq!((link.a * 255.0).round() as i32, 230);
        assert_eq!(link.to_hex(), "#0081FFE6");
        // 红点 #FF0000
        assert_eq!(about_red_dot_color().to_hex(), "#FF0000");
        assert_eq!(ABOUT_RED_DOT_SIZE, 10.0);
        assert_eq!(ABOUT_RED_DOT_DIAMETER, 4.0);
    }

    #[test]
    fn about_builder_defaults() {
        let dialog = AboutDialog::new("about");
        assert_eq!(dialog.scale, 1.0);
        assert!(dialog.title.is_none());
        assert_eq!(dialog.website_name.as_ref(), "deepin.org");
        assert_eq!(dialog.website_link.as_ref(), "https://www.deepin.org/");
        assert_eq!(
            dialog.acknowledgement.as_ref().map(|s| s.as_ref()),
            Some(ABOUT_ACKNOWLEDGEMENT_TEXT)
        );
        assert!(dialog.acknowledgement_visible);
        assert!(!dialog.acknowledgement_link);
        assert!(dialog.license.is_none());
        assert!(dialog.close_visible);
        assert_eq!(dialog.native_width(), 540.0);
        assert_eq!(dialog.native_height(), 290.0);

        let dialog = AboutDialog::new("about2")
            .scale(0.8)
            .title("关于")
            .product_name("深度终端")
            .version("6.0.19")
            .description("描述")
            .website_name("深度科技")
            .website_link("https://www.deepin.org/")
            .feature(ABOUT_FEATURE_TEXT)
            .feature_dot(true)
            .acknowledgement_visible(false)
            .acknowledgement_link(true)
            .license("GPL-3.0-or-later")
            .close_visible(false);
        assert_eq!(dialog.scale, 0.8);
        assert_eq!(dialog.title.as_ref().map(|s| s.as_ref()), Some("关于"));
        assert_eq!(dialog.product_name.as_ref(), "深度终端");
        assert_eq!(dialog.native_width(), 432.0);
        assert_eq!(dialog.native_height(), 232.0);
        assert!(!dialog.close_visible);
        assert!(dialog.feature_dot);
        assert!(dialog.acknowledgement_link);
        assert_eq!(
            dialog.license.as_ref().map(|s| s.as_ref()),
            Some("GPL-3.0-or-later")
        );
        // 缺省英文文案（QObject::tr 未加载翻译时的 oracle 输出）
        assert_eq!(ABOUT_ACKNOWLEDGEMENT_TEXT, "Sincerely appreciate the open-source software used.");
        #[allow(deprecated)]
        {
            assert_eq!(ABOUT_VERSION_TIP, "Version");
            assert_eq!(ABOUT_HOMEPAGE_TIP, "Homepage");
            assert_eq!(ABOUT_DESCRIPTION_TIP, "Description");
            assert_eq!(ABOUT_ACKNOWLEDGEMENTS_TIP, "Acknowledgements");
            assert_eq!(ABOUT_LICENSE_TIP, "License");
        }
        // T19：key 与旧 tips 一一对应（en 值 = 旧基线）。
        assert_eq!(ABOUT_VERSION_KEY, "dtk.about.version");
        assert_eq!(ABOUT_LICENSE_KEY, "dtk.about.license");
        assert_eq!(ABOUT_FEATURE_TEXT, "Features");
        assert_eq!(ABOUT_OPEN_SOURCE_WORDS, "open-source software");
        // 两种 license_enabled 语义共享同一文本（链接化在渲染层）
        assert_eq!(
            about_acknowledgement_text(true),
            about_acknowledgement_text(false)
        );
    }

    #[test]
    fn license_constants_match_dlicensedialog() {
        // setFixedSize(900, 800)
        assert_eq!(LICENSE_DIALOG_WIDTH, 900.0);
        assert_eq!(LICENSE_DIALOG_HEIGHT, 800.0);
        // 标题栏 50 + QLayout 默认 spacing 5 → 列表 y=55
        assert_eq!(LICENSE_TITLEBAR_HEIGHT, 50.0);
        assert_eq!(LICENSE_TITLEBAR_GAP, 5.0);
        assert_eq!(
            LICENSE_TITLEBAR_HEIGHT + LICENSE_TITLEBAR_GAP,
            55.0
        );
        // 内容高 = 800 − 55 = 745
        assert_eq!(
            LICENSE_DIALOG_HEIGHT - LICENSE_TITLEBAR_HEIGHT - LICENSE_TITLEBAR_GAP,
            745.0
        );
        // 列表行：40 高、文本左 20、箭头槽 12 右缘 10
        assert_eq!(LICENSE_ROW_HEIGHT, 40.0);
        assert_eq!(LICENSE_ROW_TEXT_LEFT, 20.0);
        assert_eq!(LICENSE_ROW_ARROW_SLOT, 12.0);
        assert_eq!(LICENSE_ROW_ARROW_RIGHT, 10.0);
        assert_eq!(LICENSE_ROW_ARROW_W, 5.0);
        assert_eq!(LICENSE_ROW_ARROW_H, 10.0);
        // 返回钮 36×36 at (10,7)
        assert_eq!(LICENSE_BACK_BUTTON_SIZE, 36.0);
        assert_eq!(LICENSE_BACK_BUTTON_TOP, 7.0);
        assert_eq!(
            (LICENSE_TITLEBAR_HEIGHT - LICENSE_BACK_BUTTON_SIZE) / 2.0,
            LICENSE_BACK_BUTTON_TOP
        );
        assert_eq!(LICENSE_TITLEBAR_MARGIN, 10.0);
        assert_eq!(LICENSE_BACK_GLYPH_W, 6.0);
        assert_eq!(LICENSE_BACK_GLYPH_H, 10.0);
        assert_eq!(LICENSE_TITLE, "Open-Source Software");
    }

    #[test]
    fn license_detail_typography_and_geometry() {
        // 详情：边距 20，名称 T4=22 Bold 行高 32，16 + 3px 线槽 + 16（T50 探针）
        assert_eq!(LICENSE_DETAIL_MARGIN, 20.0);
        assert_eq!(LICENSE_NAME_FONT_SIZE, 22.0);
        assert_eq!(LICENSE_NAME_LINE_HEIGHT, 32.0);
        assert_eq!(LICENSE_LINE_SLOT_HEIGHT, 3.0);
        assert_eq!(LICENSE_NAME_GAP, 16.0);
        // oracle：名称 y=75、线 y=123（名称 32 高 + 16）
        let name_bottom = 75.0 + 32.0;
        assert_eq!(name_bottom + LICENSE_NAME_GAP, 123.0);
        // 版本/版权 T6=16 DemiBold，行高 24；与正文间隔 40（T50 探针）
        assert_eq!(LICENSE_META_FONT_SIZE, 16.0);
        assert_eq!(LICENSE_META_LINE_HEIGHT, 24.0);
        assert_eq!(LICENSE_BODY_GAP, 40.0);
        assert_eq!(LICENSE_BODY_FONT_SIZE, 16.0);
        assert_eq!(LICENSE_BODY_LINE_HEIGHT, 24.0);
        // 正文宽 = 900 − 40
        assert_eq!(license_text_width(1.0), 860.0);
        assert_eq!(license_text_width(0.8), 688.0);
    }

    #[test]
    fn license_row_alternation_truth() {
        let light = palette(false);
        let dark = palette(true);
        // 奇数行叠 AlternateBase，偶数行只有 ItemBackground
        assert!(!license_row_is_alternate(0));
        assert!(license_row_is_alternate(1));
        assert!(!license_row_is_alternate(2));
        assert!(license_row_is_alternate(3));
        // light：ItemBackground #00000007 + AlternateBase #00000007
        let (base, alt) = license_row_layers(&light, 0);
        assert_eq!(base.to_hex(), "#00000007");
        assert!(alt.is_none());
        let (_, alt) = license_row_layers(&light, 1);
        assert_eq!(alt.unwrap().to_hex(), "#00000007");
        // dark：ItemBackground #FFFFFF0C + AlternateBase #0000000C
        let (base, alt) = license_row_layers(&dark, 0);
        assert_eq!(base.to_hex(), "#FFFFFF0C");
        assert!(alt.is_none());
        let (_, alt) = license_row_layers(&dark, 1);
        assert_eq!(alt.unwrap().to_hex(), "#0000000C");
        // 悬停：α +10 / L ∓10（复用 ListView 真值）
        assert!(license_row_hover(&light, false).a > base.a);
        assert!(license_row_hover(&dark, true).a > license_row_layers(&dark, 0).0.a);
    }

    #[test]
    fn license_colors_truth() {
        let light = palette(false);
        let dark = palette(true);
        // 文本 = WindowText 70%（#000000B2 / #FFFFFFB2）
        assert_eq!(license_text_color(&light).to_hex(), "#000000B2");
        assert_eq!(license_text_color(&dark).to_hex(), "#FFFFFFB2");
        // 分割线 = ObviousBackground 10%
        assert_eq!(license_line_color(&light).to_hex(), "#00000019");
        assert_eq!(license_line_color(&dark).to_hex(), "#FFFFFF19");
        // 返回钮 = Button / hover = Button + 10% 前景
        assert_eq!(license_back_button_color(&light).to_hex(), "#E5E5E5");
        assert_eq!(license_back_button_color(&dark).to_hex(), "#444444");
        let hover = license_back_button_hover(&light);
        assert!(hover.r < light.button().r); // 压暗
        let hover_d = license_back_button_hover(&dark);
        assert!(hover_d.r > dark.button().r); // 提亮
    }

    #[test]
    fn license_page_semantics() {
        assert_eq!(LicensePage::default(), LicensePage::List);
        assert!(!LicensePage::List.is_detail());
        assert_eq!(LicensePage::List.detail_index(), None);
        assert!(LicensePage::Detail(2).is_detail());
        assert_eq!(LicensePage::Detail(2).detail_index(), Some(2));
        // List ≠ Detail(0)
        assert_ne!(LicensePage::List, LicensePage::Detail(0));

        let dialog = LicenseDialog::new("lic");
        assert_eq!(dialog.scale, 1.0);
        assert_eq!(dialog.title.as_ref(), LICENSE_TITLE);
        assert_eq!(dialog.page, LicensePage::List);
        assert!(dialog.close_visible);
        assert!(dialog.components.is_empty());
    }

    #[test]
    fn license_info_parse_ok() {
        let json = r#"[
            {"name":"dtkwidget","version":"6.7.47","copyright":"Copyright (C) UnionTech","license":"LGPL-3.0-or-later"},
            {"name":"Qt","version":"6.8.3","copyright":"Copyright (C) The Qt Company","license":"LGPL-3.0-only"}
        ]"#;
        let info = LicenseInfo::parse(json).unwrap();
        assert_eq!(info.len(), 2);
        assert!(!info.is_empty());
        assert_eq!(info.component(0).unwrap().name, "dtkwidget");
        assert_eq!(info.component(0).unwrap().version, "6.7.47");
        assert_eq!(info.component(0).unwrap().copyright, "Copyright (C) UnionTech");
        assert_eq!(info.component(0).unwrap().license, "LGPL-3.0-or-later");
        assert_eq!(info.component(1).unwrap().name, "Qt");
        assert!(info.component(2).is_none());
        // 空数组是合法的（C++ loadContent 返回 true）
        let empty = LicenseInfo::parse("[]").unwrap();
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
    }

    #[test]
    fn license_info_parse_errors() {
        assert_eq!(LicenseInfo::parse("{not json").unwrap_err(), LicenseInfoError::Json);
        assert_eq!(
            LicenseInfo::parse(r#"{"name":"x"}"#).unwrap_err(),
            LicenseInfoError::NotArray
        );
        assert_eq!(
            LicenseInfo::parse(r#"[1,2]"#).unwrap_err(),
            LicenseInfoError::NotObject
        );
        // 缺字段
        assert_eq!(
            LicenseInfo::parse(r#"[{"name":"x","version":"1","copyright":"c"}]"#).unwrap_err(),
            LicenseInfoError::NotString
        );
        // 字段不是字符串
        assert_eq!(
            LicenseInfo::parse(
                r#"[{"name":"x","version":1,"copyright":"c","license":"l"}]"#
            )
            .unwrap_err(),
            LicenseInfoError::NotString
        );
    }

    #[test]
    fn license_info_content_lookup() {
        let info = LicenseInfo::parse(
            r#"[{"name":"Lib","version":"1","copyright":"c","license":"MIT"}]"#,
        )
        .unwrap();

        // 临时搜索目录：优先于 /usr/share/spdx-license
        let dir = std::env::temp_dir().join(format!(
            "dtk-gpui-license-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("MIT.txt"), "MIT LICENSE TEXT\nsecond line\n").unwrap();
        let content = info.component_content(0, Some(&dir));
        assert_eq!(content, "MIT LICENSE TEXT\nsecond line\n");
        // 不同 license 名 → 空
        assert_eq!(info.license_content("Apache-2.0", Some(&dir)), "");
        // 不存在的下标 → 空
        assert_eq!(info.component_content(9, Some(&dir)), "");
        // 无搜索路径时回落到系统目录（可能为空；只验证不 panic 且类型正确）
        let fallback = info.license_content("MIT", None);
        assert!(fallback.is_empty() || !fallback.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn license_info_load_file() {
        let path = std::env::temp_dir().join(format!(
            "dtk-gpui-license-json-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::write(
            &path,
            r#"[{"name":"A","version":"1.0","copyright":"C","license":"MIT"}]"#,
        )
        .unwrap();
        let info = LicenseInfo::load_file(&path).unwrap();
        assert_eq!(info.len(), 1);
        assert_eq!(info.component(0).unwrap().name, "A");
        let _ = std::fs::remove_file(&path);

        // 文件不存在 → Io
        assert_eq!(
            LicenseInfo::load_file("/nonexistent/dtk-gpui-license.json").unwrap_err(),
            LicenseInfoError::Io
        );
    }

    #[test]
    fn license_components_builder() {
        let component = LicenseComponent::new("dtkwidget", "6.7.47", "C", "LGPL-3.0-or-later");
        assert_eq!(component.name, "dtkwidget");
        assert_eq!(component.license, "LGPL-3.0-or-later");
        let info = LicenseInfo::parse(
            r#"[{"name":"dtkwidget","version":"6.7.47","copyright":"C","license":"LGPL-3.0-or-later"}]"#,
        )
        .unwrap();
        assert_eq!(info.component(0), Some(&component));
        assert_eq!(info.components(), &[component.clone()]);

        let dialog = LicenseDialog::new("lic2")
            .scale(0.8)
            .title("开源软件")
            .components(info.components().to_vec())
            .texts(vec![SharedString::from("license body")])
            .page(LicensePage::Detail(0))
            .close_visible(false);
        assert_eq!(dialog.scale, 0.8);
        assert_eq!(dialog.title.as_ref(), "开源软件");
        assert_eq!(dialog.components.len(), 1);
        assert_eq!(dialog.texts.len(), 1);
        assert_eq!(dialog.page, LicensePage::Detail(0));
        assert!(!dialog.close_visible);
    }
}
