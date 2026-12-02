//! 无障碍（AT-SPI / AccessKit）基础层（M12/T1）。
//!
//! gpui-pre 0.3.14 的 `StatefulInteractiveElement` 已提供 `role` /
//! `accessibility_id` / `aria_*` 构造器；本模块只补 DTK 侧约定，避免每个控件
//! 各自拼 id/文案：
//!
//! - **三件套**：[`A11yExt::a11y`] 一次设置 `role` + `accessibility_id` +
//!   `aria_label`。调用前元素仍需 `.id(ElementId)`——GPUI 只为带 id 的交互
//!   元素生成 a11y 节点，`ElementId` 是进程内键，`accessibility_id` 才是
//!   暴露给 AT-SPI 的稳定标识。
//! - **id 规范**：[`id`] 生成 `dtk.<area>.<name>`（小写点分，如
//!   `dtk.titlebar.close`），同一 a11y 树内必须唯一；QA 的 AT-SPI 用例按它
//!   定位控件（Qt 侧对应 `objectName`/`AccessibleId`）。
//! - **文案**：[`label`] / [`label_with`] 只接受 `dtk.a11y.*` 键
//!   （`widgets/locales/{en,zh-CN}.yml`，`scripts/gate-i18n.sh` 校验键集）；
//!   图标控件无显式文案时用 [`label_or_icon`] 回退图标名。
//!
//! 运行时验证口径：TestPlatform 未实现 `a11y_init`，`debug_a11y_tree_json`
//! 不能做 CI 门禁；真实 AT-SPI 抽查见 `docs/a11y.md`（T4）。

use gpui_kit::{SharedString, StatefulInteractiveElement};

pub use gpui_kit::{Orientation, Role, Toggled};

/// a11y id 的命名空间前缀（与 i18n key 的 `dtk.` 同源）。
pub const ID_NAMESPACE: &str = "dtk";

/// 图标按钮的兜底名（显式文案与图标名都缺失时）。
pub const KEY_ICON_BUTTON: &str = "dtk.a11y.icon_button";
pub const KEY_TITLEBAR_MENU: &str = "dtk.a11y.titlebar.menu";
pub const KEY_TITLEBAR_MINIMIZE: &str = "dtk.a11y.titlebar.minimize";
pub const KEY_TITLEBAR_MAXIMIZE: &str = "dtk.a11y.titlebar.maximize";
pub const KEY_TITLEBAR_RESTORE: &str = "dtk.a11y.titlebar.restore";
pub const KEY_TITLEBAR_CLOSE: &str = "dtk.a11y.titlebar.close";
pub const KEY_TITLEBAR_QUIT_FULL: &str = "dtk.a11y.titlebar.quit_full";
pub const KEY_TITLEBAR_SIDEBAR_TOGGLE: &str = "dtk.a11y.titlebar.sidebar_toggle";
pub const KEY_CHECKBOX: &str = "dtk.a11y.checkbox";
pub const KEY_RADIO: &str = "dtk.a11y.radio";
pub const KEY_SWITCH: &str = "dtk.a11y.switch";
pub const KEY_SLIDER: &str = "dtk.a11y.slider";
pub const KEY_INPUT_TEXT: &str = "dtk.a11y.input.text";
pub const KEY_INPUT_PASSWORD: &str = "dtk.a11y.input.password";
pub const KEY_INPUT_SEARCH: &str = "dtk.a11y.input.search";
pub const KEY_INPUT_FILE: &str = "dtk.a11y.input.file";
pub const KEY_INPUT_SPIN: &str = "dtk.a11y.input.spin";
pub const KEY_INPUT_TEXTAREA: &str = "dtk.a11y.input.textarea";
pub const KEY_INPUT_CLEAR: &str = "dtk.a11y.input.clear";
pub const KEY_DIALOG: &str = "dtk.a11y.dialog";
pub const KEY_DIALOG_CLOSE: &str = "dtk.a11y.dialog.close";
pub const KEY_ALERT: &str = "dtk.a11y.alert";
pub const KEY_LIST: &str = "dtk.a11y.list";
pub const KEY_TREE: &str = "dtk.a11y.tree";
pub const KEY_TAB_BAR: &str = "dtk.a11y.tab_bar";
pub const KEY_TAB_ADD: &str = "dtk.a11y.tab.add";
pub const KEY_TAB_CLOSE: &str = "dtk.a11y.tab.close";
pub const KEY_PROGRESS: &str = "dtk.a11y.progress";
pub const KEY_SCROLL_VERTICAL: &str = "dtk.a11y.scroll.vertical";
pub const KEY_SCROLL_HORIZONTAL: &str = "dtk.a11y.scroll.horizontal";

/// 全部 a11y 文案键（`gate-i18n` 之外的自证：双目录都能解析出非 key 的值）。
pub const LABEL_KEYS: &[&str] = &[
    KEY_ICON_BUTTON,
    KEY_TITLEBAR_MENU,
    KEY_TITLEBAR_MINIMIZE,
    KEY_TITLEBAR_MAXIMIZE,
    KEY_TITLEBAR_RESTORE,
    KEY_TITLEBAR_CLOSE,
    KEY_TITLEBAR_QUIT_FULL,
    KEY_TITLEBAR_SIDEBAR_TOGGLE,
    KEY_CHECKBOX,
    KEY_RADIO,
    KEY_SWITCH,
    KEY_SLIDER,
    KEY_INPUT_TEXT,
    KEY_INPUT_PASSWORD,
    KEY_INPUT_SEARCH,
    KEY_INPUT_FILE,
    KEY_INPUT_SPIN,
    KEY_INPUT_TEXTAREA,
    KEY_INPUT_CLEAR,
    KEY_DIALOG,
    KEY_DIALOG_CLOSE,
    KEY_ALERT,
    KEY_LIST,
    KEY_TREE,
    KEY_TAB_BAR,
    KEY_TAB_ADD,
    KEY_TAB_CLOSE,
    KEY_PROGRESS,
    KEY_SCROLL_VERTICAL,
    KEY_SCROLL_HORIZONTAL,
];

/// 构造 AT-SPI `accessibility_id`：`dtk.<area>.<name>`。
///
/// `area` 是控件族（`titlebar`/`buttons`/`inputs`…），`name` 是树内稳定、
/// 小写连字符的语义名（`close`/`suggest`…）。同一 a11y 树内多实例时由调用方
/// 追加序号（如 `item-3`），本函数不做去重。
pub fn id(area: &str, name: &str) -> SharedString {
    debug_assert!(
        !area.is_empty() && !name.is_empty(),
        "a11y id 的 area/name 不能为空"
    );
    debug_assert!(
        !area.chars().any(char::is_whitespace) && !name.chars().any(char::is_whitespace),
        "a11y id 不应包含空白字符: {area:?}/{name:?}"
    );
    format!("{ID_NAMESPACE}.{area}.{name}").into()
}

/// 取 `dtk.a11y.*` 文案（当前 locale，缺 key 回退 en）。
pub fn label(key: &str) -> SharedString {
    crate::i18n::t(key).into()
}

/// 带参数文案（`%{name}` 占位）。
pub fn label_with(key: &str, args: &[(&str, String)]) -> SharedString {
    crate::i18n::t_with(key, args).into()
}

/// 标签回退链：显式文案 → 图标名 → [`KEY_ICON_BUTTON`]。
///
/// 图标控件（`IconButton`/`FloatingButton`）没有文案字段时，用
/// `DtkIcon::name()` 作为可读名，避免 AT 只播报「按钮」。
pub fn label_or_icon(explicit: Option<&str>, icon_name: Option<&str>) -> SharedString {
    fn non_empty(s: &str) -> bool {
        !s.trim().is_empty()
    }
    explicit
        .filter(|s| non_empty(s))
        .map(|s| SharedString::from(s.to_owned()))
        .or_else(|| {
            icon_name
                .filter(|s| non_empty(s))
                .map(|s| SharedString::from(s.to_owned()))
        })
        .unwrap_or_else(|| label(KEY_ICON_BUTTON))
}

/// DTK a11y 构造器扩展：把上游 `role` / `accessibility_id` / `aria_*`
/// 收成 `a11y_*` 前缀，便于静态门禁（T4）按前缀扫描。
///
/// 用法：
/// ```ignore
/// use crate::a11y::{self, A11yExt as _};
///
/// div()
///     .id(id)
///     .a11y(a11y::Role::Button, a11y::id("titlebar", "close"), a11y::label(a11y::KEY_TITLEBAR_CLOSE))
/// ```
pub trait A11yExt: StatefulInteractiveElement + Sized {
    /// 设置 AccessKit 角色（`gpui_kit::Role`，即 `accesskit::Role`）。
    fn a11y_role(self, role: Role) -> Self {
        self.role(role)
    }

    /// 设置暴露给 AT-SPI 的稳定标识（调用方用 [`id`] 生成）。
    fn a11y_id(self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id(id)
    }

    /// 设置可访问名（应来自 [`label`]/[`label_or_icon`]）。
    fn a11y_label(self, label: impl Into<SharedString>) -> Self {
        self.aria_label(label)
    }

    /// 按 `dtk.a11y.*` 键设置可访问名。
    fn a11y_label_key(self, key: &str) -> Self {
        self.aria_label(label(key))
    }

    /// 设置可访问描述（AT 在名称/角色/值之后播报）。
    fn a11y_description(self, description: impl Into<SharedString>) -> Self {
        self.aria_description(description)
    }

    /// 按 `dtk.a11y.*` 键设置可访问描述。
    fn a11y_description_key(self, key: &str) -> Self {
        self.aria_description(label(key))
    }

    /// 开关/复选状态（`Toggled::True/False`；三态半选由调用方直接传
    /// [`Toggled::Mixed`]）。
    fn a11y_toggled(self, checked: bool) -> Self {
        self.aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        })
    }

    /// 选中状态（Tab/列表项等）。
    fn a11y_selected(self, selected: bool) -> Self {
        self.aria_selected(selected)
    }

    /// 展开状态（树节点/折叠面板等）。
    fn a11y_expanded(self, expanded: bool) -> Self {
        self.aria_expanded(expanded)
    }

    /// 三件套一次设置：role + accessibility_id + label。
    fn a11y(
        self,
        role: Role,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.role(role).accessibility_id(id).aria_label(label)
    }
}

impl<T: StatefulInteractiveElement> A11yExt for T {}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::InteractiveElement as _;

    #[test]
    fn a11y_id_uses_namespace_and_dot_path() {
        assert_eq!(&*id("titlebar", "close"), "dtk.titlebar.close");
        assert_eq!(&*id("inputs", "password"), "dtk.inputs.password");
    }

    #[test]
    fn a11y_label_keys_exist_in_both_locales() {
        // 显式 locale，避免与 i18n.rs 测试的全局 locale 切换并发竞争。
        for key in LABEL_KEYS {
            for locale in ["en", "zh-CN"] {
                let value = rust_i18n::t!(*key, locale = locale).to_string();
                assert_ne!(value, *key, "{key} 在 {locale} 目录缺失");
                assert!(!value.trim().is_empty(), "{key} 在 {locale} 为空翻译");
            }
        }
    }

    #[test]
    fn a11y_label_keys_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for key in LABEL_KEYS {
            assert!(seen.insert(*key), "重复的 a11y 文案键: {key}");
        }
    }

    #[test]
    fn a11y_label_or_icon_fallback_chain() {
        // 显式文案优先。
        assert_eq!(&*label_or_icon(Some("保存"), Some("document_save")), "保存");
        // 显式文案空白 → 图标名。
        assert_eq!(&*label_or_icon(Some("  "), Some("document_save")), "document_save");
        // 两者都缺 → 通用「图标按钮」。
        assert_eq!(label_or_icon(None, None), label(KEY_ICON_BUTTON));
        assert_eq!(label_or_icon(Some(""), Some(" ")), label(KEY_ICON_BUTTON));
    }

    /// 编译自证：`A11yExt` 可在 `div()` 上链式组合（a11y 节点由 GPUI 渲染期
    /// 生成；TestPlatform 未实现 a11y_init，不能在单测里 dump 树）。
    #[test]
    fn a11y_trait_builds_element_chain() {
        let _el = gpui_kit::div()
            .id("a11y-test")
            .a11y(
                Role::Button,
                id("test", "button"),
                label(KEY_ICON_BUTTON),
            )
            .a11y_role(Role::Button)
            .a11y_label_key(KEY_ICON_BUTTON)
            .a11y_toggled(true)
            .a11y_selected(false)
            .a11y_expanded(true);
    }
}
