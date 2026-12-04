//! T9：BitFun web-ui 的 gpui 宿主侧。
//!
//! 前端（BitFun `src/web-ui`，业务代码零改动）经 Vite alias 把 `@tauri-apps/*`
//! 换成薄适配模块；适配模块把命令请求打成
//! `window.ipc.postMessage({id, method:"invoke", params:{cmd, args}})`
//! （wry 原生 IPC 通道），本模块在 [`super::webview`] 的 `BridgeOptions.ipc_hook`
//! 里把命令分发到宿主。
//!
//! 这里只实现让 web-ui 启动/渲染所需的最小命令面 + 可观测性通道（host.log /
//! event.*）；其余命令回 `null` 并在宿主日志里记名（完整的业务后端不在 T9
//! 机制验证范围内）。命令名与 Tauri 侧保持同构（`plugin:dialog|open` 等），
//! 一一对应关系见 `.relay/notes/web-source-compat.md`。

use std::sync::Arc;

use gpui_kit::App;
use serde_json::{json, Value};
use theme::ActiveDtkTheme;

use dtk_gpui::webview::bridge::capability::IpcRequest;
use dtk_gpui::webview::bridge::{BridgeOptions, IpcHook};

/// 宿主调试初始化脚本：页面 console.warn/error、未捕获异常/拒绝转发到
/// `host.log`（`window.ipc` 由 lb-wry 在初始化脚本之前安装）。
pub(crate) const CONSOLE_FORWARD_SCRIPT: &str = r#"
(function () {
  function send(level, message) {
    try {
      if (window.ipc && window.ipc.postMessage) {
        window.ipc.postMessage(JSON.stringify({
          id: "host-log",
          method: "host.log",
          params: { level: level, message: String(message) }
        }));
      }
    } catch (_) {}
  }
  ["error", "warn"].forEach(function (level) {
    var original = console[level];
    console[level] = function () {
      try {
        var parts = Array.prototype.map.call(arguments, function (arg) {
          if (typeof arg === "string") return arg;
          try { return JSON.stringify(arg); } catch (_) { return String(arg); }
        });
        send(level, parts.join(" "));
      } catch (_) {}
      return original.apply(console, arguments);
    };
  });
  window.addEventListener("error", function (event) {
    send("error", "[uncaught] " + (event.message || "") + " @ "
      + (event.filename || "") + ":" + (event.lineno || 0));
  });
  window.addEventListener("unhandledrejection", function (event) {
    var reason = event.reason;
    send("error", "[unhandledrejection] " + String(reason && reason.stack || reason));
  });
  // 宿主 → 页面事件通道自检：宿主推送的 dtk:event 原样回写 host.log。
  window.addEventListener("dtk:event", function (event) {
    var detail = event.detail || {};
    send("info", "[host-event] " + detail.event + " " + JSON.stringify(detail.payload));
  });
  send("info", "[gpui-host] init script installed; origin=" + location.origin);
})();
"#;

/// 宿主桥选项：ipc 透传口 + console 转发脚本。
pub(crate) fn bridge_options() -> BridgeOptions {
    let hook: IpcHook = Arc::new(|request, cx| Some(handle_request(request, cx)));
    BridgeOptions {
        ipc_hook: Some(hook),
        notification_hook: None,
        initialization_scripts: vec![CONSOLE_FORWARD_SCRIPT.to_string()],
    }
}

fn handle_request(request: &IpcRequest, cx: &mut App) -> Value {
    match request.method.as_str() {
        "invoke" => {
            let cmd = request
                .params
                .get("cmd")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let args = request.params.get("args").cloned().unwrap_or(Value::Null);
            eprintln!("bitfun-host: invoke {cmd} args={args}");
            handle_invoke(&cmd, &args, cx)
        }
        "host.log" => {
            let level = request
                .params
                .get("level")
                .and_then(Value::as_str)
                .unwrap_or("info");
            let message = request
                .params
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("");
            match level {
                "error" => eprintln!("[error] bitfun-web: {message}"),
                "warn" => eprintln!("[warn] bitfun-web: {message}"),
                _ => eprintln!("bitfun-web: {message}"),
            }
            Value::Null
        }
        "event.listen" => {
            eprintln!("bitfun-host: event.listen {:?}", request.params);
            json!({"ok": true})
        }
        "event.emit" => {
            eprintln!("bitfun-host: event.emit {}", request.params);
            Value::Null
        }
        "window.scaleFactor" => json!(1.0),
        "window.theme" => json!(if cx.dtk_is_dark() { "dark" } else { "light" }),
        "window.isMaximized" | "window.isFullscreen" => json!(false),
        "window.isVisible" => json!(true),
        "window.outerSize" | "window.innerSize" => json!({"width": 1600, "height": 1000}),
        "window.outerPosition" | "window.innerPosition" => json!({"x": 0, "y": 0}),
        "window.currentMonitor" => json!({
            "name": Value::Null,
            "width": 1920,
            "height": 1080,
            "x": 0,
            "y": 0,
            "scaleFactor": 1.0
        }),
        "window.cursorPosition" => json!({"x": 0, "y": 0}),
        "path.dir" => path_dir(request.params.get("kind").and_then(Value::as_str)),
        other => {
            // window.hide/show/setTitle/… 等无副作用命令直接成功。
            eprintln!("[debug] bitfun-host: method {other} -> null");
            Value::Null
        }
    }
}

fn home_dir() -> String {
    std::env::var("HOME").unwrap_or_else(|_| "/root".to_string())
}

fn path_dir(kind: Option<&str>) -> Value {
    let home = home_dir();
    let value = match kind.unwrap_or("home") {
        "home" => home.clone(),
        "download" => format!("{home}/Downloads"),
        "desktop" => format!("{home}/Desktop"),
        "document" => format!("{home}/Documents"),
        "picture" => format!("{home}/Pictures"),
        "video" => format!("{home}/Videos"),
        "audio" => format!("{home}/Music"),
        "appData" => format!("{home}/.local/share/openbitfun"),
        "appConfig" => format!("{home}/.config/openbitfun"),
        "appCache" => format!("{home}/.cache/openbitfun"),
        "log" => format!("{home}/.local/share/openbitfun/logs"),
        _ => "/tmp".to_string(),
    };
    json!(value)
}

/// `invoke` 命令分发（Tauri 命令名 → 宿主应答）。
///
/// 未实现命令统一回 `null`：前端启动路径大量探测可选能力，未实现的命令让
/// Promise 解决、由业务层按空值降级；宿主日志完整记录命令名与参数。
fn handle_invoke(cmd: &str, args: &Value, _cx: &mut App) -> Value {
    match cmd {
        // 启动快照：无工作区的干净状态（前端据此渲染空工作台）。
        "initialize_workspace_startup_state" => json!({
            "cleanupRemovedCount": 0,
            "currentWorkspace": Value::Null,
            "recentWorkspaces": [],
            "openedWorkspaces": [],
            "assistantWorkspaces": [],
            "primaryAssistantWorkspaceId": Value::Null,
            "legacyRemoteWorkspace": Value::Null
        }),
        "get_app_state" => json!({
            "status": {"isInitialized": true, "hasError": false},
            "version": "1.0.12",
            "uptime": 1
        }),
        "get_config" => {
            let path = args
                .get("request")
                .and_then(|request| request.get("path"))
                .and_then(Value::as_str);
            match path {
                // 外观选择：未配置 → 前端回退 system 外观。
                Some("appearance.selection") => Value::Null,
                Some(path) => {
                    eprintln!("bitfun-host: get_config({path}) 未实现，回 not found");
                    // 让 ConfigAPI 的 isMissingConfigPath 走空值降级。
                    return json!(null);
                }
                None => json!({}),
            }
        }
        "get_configs" => {
            let paths = args
                .get("request")
                .and_then(|request| request.get("paths"))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let map: serde_json::Map<String, Value> = paths
                .iter()
                .filter_map(|p| p.as_str().map(|p| (p.to_string(), Value::Null)))
                .collect();
            Value::Object(map)
        }
        "set_config" | "reset_config" => Value::Null,
        "list_persisted_sessions_page" => json!({
            "sessions": [],
            "next_cursor": Value::Null,
            "total": 0
        }),
        // 观察者/邮箱类命令按前端期望的容器类型回空。
        "list_miniapps" | "miniapp_worker_list_running" | "miniapp_market_installed_origins" => json!([]),
        "miniapp_presentation" => json!({"ok": false, "reason": "gpui-webview host"}),
        "list_pending_permission_requests" => json!([]),
        "dispatch_list_jobs" => json!([]),
        "subscribe_permission_requests" => Value::Null,
        "get_runtime_logging_info" => json!({
            "level": "info",
            "consoleForwarding": true,
            "fileLogging": false
        }),
        "i18n_get_current_language" => json!("zh-CN"),
        "debug_devtools_available" => json!(false),
        "computer_use_control_status" => json!({
            "supported": false,
            "enabled": false,
            "reason": "gpui-webview host"
        }),
        "account_github_info" => Value::Null,
        "get_version" | "app.getVersion" => json!("1.0.12"),
        "plugin:log|log" => {
            let level = args.get("level").and_then(Value::as_str).unwrap_or("info");
            let message = args.get("message").and_then(Value::as_str).unwrap_or("");
            match level {
                "error" => eprintln!("[error] bitfun-log: {message}"),
                "warn" => eprintln!("[warn] bitfun-log: {message}"),
                _ => eprintln!("bitfun-log: {message}"),
            }
            Value::Null
        }
        "plugin:dialog|open" | "plugin:dialog|save" => Value::Null,
        "plugin:dialog|ask" | "plugin:dialog|confirm" => json!(false),
        "plugin:dialog|message" => Value::Null,
        "plugin:opener|openUrl" | "plugin:opener|openPath" | "plugin:opener|revealItemInDir" => {
            eprintln!("bitfun-host: opener {args}");
            Value::Null
        }
        "plugin:clipboard|readText" => json!(""),
        "plugin:clipboard|writeText" => Value::Null,
        "plugin:fs|readTextFile" => {
            let path = args.get("path").and_then(Value::as_str).unwrap_or("");
            json!(std::fs::read_to_string(path).unwrap_or_default())
        }
        "plugin:fs|writeTextFile" | "plugin:fs|writeFile" => {
            eprintln!("bitfun-host: fs write 未实现（T9 机制验证不做持久化）: {args}");
            Value::Null
        }
        "show_main_window" | "toggle_main_window_fullscreen" => Value::Null,
        "update_app_status" => Value::Null,
        other => {
            eprintln!("bitfun-host: 未实现命令 {other}（回 null）args={args}");
            Value::Null
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_dirs_use_home() {
        let value = path_dir(Some("download"));
        let text = value.as_str().unwrap();
        assert!(text.ends_with("/Downloads"), "{text}");
        assert_eq!(path_dir(None), json!(home_dir()));
    }

    #[test]
    fn console_forward_script_is_iife() {
        // 与 T6 同类回归：初始化脚本必须是合法 IIFE（缺 () 会静默失效）。
        let script = CONSOLE_FORWARD_SCRIPT.trim();
        assert!(script.starts_with("(function ()"));
        assert!(script.ends_with("})();"));
        assert!(script.contains("window.ipc.postMessage"));
    }
}
