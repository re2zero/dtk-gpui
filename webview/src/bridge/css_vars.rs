//! bridge::css_vars —— DTK 主题 → 页面 CSS 变量脚本的纯逻辑生成（M6/T3）。
//!
//! 协议：`evaluate_script` 执行一段 IIFE，往 `document.documentElement.style`
//! 写 `--dtk-*` 变量：
//! - 颜色 = [`theme::Palette`] 具名角色 → `--dtk-color-<role>`（hex，带 alpha 时
//!   `#RRGGBBAA`，与 DTK adjustColor 真值同源）；
//! - 字体 = 族/等宽族/字号/行高 → `--dtk-font-*`（逻辑 px）；
//! - 圆角 = `--dtk-radius`（SizeMode.frame_radius，逻辑 px）；
//! - 缩放 = `--dtk-scale`（窗口 scale_factor，**无单位**，viewport 换算语义——
//!   不设页面 zoom，WebKitGTK 的 DPI 补偿由上游 `match_scale_factor` 承担）。
//!
//! 首推时机 = on_page_load `Finished`（该事件 ≠ 加载成功信号；页面脚本未就绪时
//! 容错：下一轮主题变更的 observe 会重推）。实时推送 = `observe_global::<DtkTheme>`。
//!
//! 全部函数为纯逻辑（无 App 依赖），单测覆盖。

use theme::{DtkColor, Palette};

/// i18n 事件名：`set_locale` 在页面 `window` 上派发的 CustomEvent。
pub const LOCALE_EVENT: &str = "dtk:locale";

/// 颜色 token 表：`--dtk-color-<css 名>` ← palette 具名角色。
const COLOR_TOKENS: &[(&str, fn(&Palette) -> DtkColor)] = &[
    ("--dtk-color-window", Palette::window),
    ("--dtk-color-window-text", Palette::window_text),
    ("--dtk-color-base", Palette::base),
    ("--dtk-color-button", Palette::button),
    ("--dtk-color-button-text", Palette::button_text),
    ("--dtk-color-highlight", Palette::highlight),
    ("--dtk-color-highlighted-text", Palette::highlighted_text),
    ("--dtk-color-placeholder-text", Palette::placeholder_text),
    ("--dtk-color-text-tips", Palette::text_tips),
    ("--dtk-color-text-title", Palette::text_title),
    ("--dtk-color-text-warning", Palette::text_warning),
    ("--dtk-color-item-background", Palette::item_background),
    ("--dtk-color-frame-border", Palette::frame_border),
    (
        "--dtk-color-frame-shadow-border",
        Palette::frame_shadow_border,
    ),
    (
        "--dtk-color-obvious-background",
        Palette::obvious_background,
    ),
];

/// 桥的纯输入快照：装配层从 `DtkTheme`/`Window` 采样得到，纯函数吃它产脚本。
#[derive(Clone, Debug)]
pub struct CssVarsInput {
    pub palette: Palette,
    /// 显式字体族；`None` = 系统 UI 字体（web 侧映射 system-ui 栈）。
    pub font_family: Option<String>,
    /// 显式等宽族；`None` = 平台等宽栈。
    pub mono_family: Option<String>,
    /// 逻辑 px 字号。
    pub font_size: f64,
    /// 逻辑 px 行高。
    pub line_height: f64,
    /// 逻辑 px 圆角（PM_FrameRadius）。
    pub radius: f64,
    /// 窗口 scale_factor（信息性，无单位）。
    pub scale: f64,
}

/// 生成整段 CSS 变量推送脚本（IIFE，一次 `evaluate_script` 搞定）。
pub fn css_vars(input: &CssVarsInput) -> String {
    let mut s = String::from("(function(){var s=document.documentElement.style;");
    for (name, get) in COLOR_TOKENS {
        s.push_str(&format!(
            "s.setProperty('{name}','{}');",
            get(&input.palette).to_hex()
        ));
    }
    s.push_str(&format!(
        "s.setProperty('--dtk-font-family',{});",
        js_quote(&css_font_family(input.font_family.as_deref()))
    ));
    s.push_str(&format!(
        "s.setProperty('--dtk-font-mono-family',{});",
        js_quote(&css_mono_family(input.mono_family.as_deref()))
    ));
    s.push_str(&format!(
        "s.setProperty('--dtk-font-size','{}px');",
        fmt_num(input.font_size)
    ));
    s.push_str(&format!(
        "s.setProperty('--dtk-font-line-height','{}px');",
        fmt_num(input.line_height)
    ));
    s.push_str(&format!(
        "s.setProperty('--dtk-radius','{}px');",
        fmt_num(input.radius)
    ));
    s.push_str(&format!(
        "s.setProperty('--dtk-scale','{}');",
        fmt_num(input.scale)
    ));
    s.push_str("})();");
    s
}

/// 生成 `dtk:locale` 事件派发脚本：`set_locale` 时页面据此响应语言切换。
pub fn locale_event(locale: &str) -> String {
    format!(
        "(function(){{window.dispatchEvent(new CustomEvent(\"{LOCALE_EVENT}\",{{detail:{{locale:{}}}}}));}})();",
        js_quote(locale)
    )
}

/// 字体族 → CSS font-family 列表：`None` = system-ui 栈（web 侧不认 gpui 的
/// `.SystemUIFont` 别名）；显式族放首位，系统栈兜底。
pub fn css_font_family(explicit: Option<&str>) -> String {
    match explicit {
        Some(family) => format!("'{}', system-ui, sans-serif", escape_css(family)),
        None => "system-ui, sans-serif".to_string(),
    }
}

/// 等宽族 → CSS font-family 列表。
pub fn css_mono_family(explicit: Option<&str>) -> String {
    match explicit {
        Some(family) => format!("'{}', ui-monospace, monospace", escape_css(family)),
        None => "ui-monospace, monospace".to_string(),
    }
}

/// 数值 → 紧凑字符串：16.0 → "16"，1.25 → "1.25"。
fn fmt_num(v: f64) -> String {
    let s = format!("{v}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// CSS 单引号串内的转义（`\` 与 `'`）。
fn escape_css(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// JS 单引号字面量：整体加引号并转义（`\`、`'`、换行）。
fn js_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out.push('\'');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use theme::ColorType;
    use theme::palette::standard_palette;

    fn input(palette: Palette) -> CssVarsInput {
        CssVarsInput {
            palette,
            font_family: None,
            mono_family: None,
            font_size: 16.0,
            line_height: 24.0,
            radius: 8.0,
            scale: 1.0,
        }
    }

    #[test]
    fn covers_all_tokens_and_iife_shape() {
        let script = css_vars(&input(standard_palette(ColorType::Light)));
        assert!(script.starts_with("(function(){"));
        assert!(script.ends_with("})();"));
        for (name, _) in COLOR_TOKENS {
            assert!(script.contains(&format!("'{name}'")), "missing {name}");
        }
        assert!(script.contains("'--dtk-font-family'"));
        assert!(script.contains("'--dtk-font-mono-family'"));
        assert!(script.contains("'--dtk-font-size'"));
        assert!(script.contains("'--dtk-font-line-height'"));
        assert!(script.contains("'--dtk-radius'"));
        assert!(script.contains("'--dtk-scale'"));
    }

    #[test]
    fn colors_follow_palette_hex() {
        let light = input(standard_palette(ColorType::Light));
        let dark = input(standard_palette(ColorType::Dark));
        let ls = css_vars(&light);
        let ds = css_vars(&dark);
        assert!(ls.contains(&format!(
            "'--dtk-color-window','{}'",
            standard_palette(ColorType::Light).window().to_hex()
        )));
        assert!(ds.contains(&format!(
            "'--dtk-color-window','{}'",
            standard_palette(ColorType::Dark).window().to_hex()
        )));
        assert_ne!(ls, ds, "亮暗脚本必须不同");
    }

    #[test]
    fn numbers_are_compact_with_units() {
        let script = css_vars(&input(standard_palette(ColorType::Light)));
        assert!(script.contains("'--dtk-font-size','16px');"));
        assert!(script.contains("'--dtk-font-line-height','24px');"));
        assert!(script.contains("'--dtk-radius','8px');"));
        assert!(script.contains("'--dtk-scale','1');"));
        let mut i = input(standard_palette(ColorType::Light));
        i.scale = 1.25;
        i.font_size = 16.5;
        let script = css_vars(&i);
        assert!(script.contains("'--dtk-scale','1.25');"));
        assert!(script.contains("'--dtk-font-size','16.5px');"));
    }

    #[test]
    fn family_none_maps_to_system_stacks() {
        assert_eq!(css_font_family(None), "system-ui, sans-serif");
        assert_eq!(css_mono_family(None), "ui-monospace, monospace");
        let script = css_vars(&input(standard_palette(ColorType::Light)));
        assert!(script.contains("system-ui"));
    }

    #[test]
    fn explicit_family_is_quoted_and_escaped() {
        assert_eq!(
            css_font_family(Some("Noto Sans CJK SC")),
            "'Noto Sans CJK SC', system-ui, sans-serif"
        );
        assert_eq!(
            css_font_family(Some("it's")),
            "'it\\'s', system-ui, sans-serif"
        );
        assert_eq!(
            css_mono_family(Some("a\\b")),
            "'a\\\\b', ui-monospace, monospace"
        );
    }

    #[test]
    fn locale_event_carries_escaped_detail() {
        let script = locale_event("zh_CN");
        assert!(script.contains("dtk:locale"));
        assert!(script.contains("'zh_CN'"));
        // 外层必须是合法 IIFE：`(function(){…})();`（回归：曾生成 `(function{…})();`）。
        assert!(script.starts_with("(function(){"), "{script}");
        assert!(script.ends_with(")();"), "{script}");
        let evil = locale_event("x');evil();('");
        assert!(!evil.contains("x');evil();"), "未转义：{evil}");
        assert!(evil.contains("x\\');"));
    }
}
