//! 系统亮暗偏好探测（应用层职责；theme crate 只接收注入结果）。
//!
//! DTK 的真实来源是 DConfig `org.deepin.dtk.preference` 的 `themeType`
//! （0 跟随系统 / 1 浅色 / 2 深色）与桌面外观的 `Global_Theme`。这里按
//! DDE → freedesktop → GTK 环境变量逐级回退，全部失败时按浅色处理。

use std::process::Command;

/// 读取 DConfig 的字符串项（`dde-dconfig get`）。
fn dconfig(app: &str, resource: &str, key: &str) -> Option<String> {
    let out = Command::new("dde-dconfig")
        .args(["get", "-a", app, "-r", resource, "-k", key])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .trim_matches('"')
            .to_string(),
    )
}

fn gsettings(schema: &str, key: &str) -> Option<String> {
    let out = Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .trim_matches('\'')
            .to_string(),
    )
}

/// 系统当前是否偏好深色。
pub(crate) fn prefers_dark() -> bool {
    // DDE 桌面：Global_Theme = custom.light / custom.dark / bloom-dark …
    if let Some(theme) = dconfig(
        "org.deepin.dde.appearance",
        "org.deepin.dde.appearance",
        "Global_Theme",
    ) {
        let theme = theme.to_ascii_lowercase();
        if theme.contains("dark") {
            return true;
        }
        if theme.contains("light") {
            return false;
        }
    }
    // freedesktop 配色偏好（GNOME / KDE 等）。
    if let Some(scheme) = gsettings("org.gnome.desktop.interface", "color-scheme") {
        let scheme = scheme.to_ascii_lowercase();
        if scheme.contains("prefer-dark") {
            return true;
        }
        if scheme.contains("default") || scheme.contains("prefer-light") {
            return false;
        }
    }
    // 最后回退：GTK 主题名与环境变量。
    if let Some(theme) = gsettings("org.gnome.desktop.interface", "gtk-theme") {
        if theme.to_ascii_lowercase().contains("dark") {
            return true;
        }
    }
    std::env::var("GTK_THEME")
        .map(|theme| theme.to_ascii_lowercase().contains("dark"))
        .unwrap_or(false)
}
