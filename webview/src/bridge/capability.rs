//! bridge::capability —— `window.dtk` 能力桥协议（M6/T4）。
//!
//! 协议（无宏、无 Tauri 机制仿真，对接 T9 适配模块的宿主面）：
//! - **请求**：页面 `window.ipc.postMessage(JSON.stringify({id, method, params}))`
//!   （wry ipc 通道；宿主 `with_ipc_handler` 收 `Request<String>`，body 为 JSON）；
//! - **响应**：宿主 `evaluate_script` 在页面 `window` 派发 `dtk:response`
//!   CustomEvent，`detail:{id, result}` 或 `detail:{id, error}`（id 原样回传）；
//! - **首批方法**：
//!   - `theme.get` → `{colorType:"light"|"dark"}`；
//!   - `locale.get` → 字符串或 `null`（未 `set_locale` 时）；
//!   - `dialog.openFile` `{multiple?, title?}` → `{paths:[…]|null}`（null = 取消；
//!     对接 gpui `prompt_for_paths` 原生文件对话框，异步应答）；
//!   - `notification.push` `{title?, body?}` → `{ok:true}`（本库暂无 DTK 通知
//!     控件：默认仅日志，宿主经 [`super::BridgeOptions::notification_hook`]
//!     对接真实通知面）；
//! - **未知方法**：有透传口（[`super::BridgeOptions::ipc_hook`]，tauri-compat
//!   shim 接口位）转给它，`Some(result)` 回结果、`None` 回 error；无透传口回
//!   `error:"unknown method"`。
//!
//! 本文件全部为纯逻辑（解析/分类/应答脚本生成），单测覆盖；宿主分发在
//! [`super`] 的 `dispatch_ipc`。

use serde_json::{Value, json};

/// 响应事件名：宿主 → 页面的 `{id, result|error}` 回程通道。
pub const RESPONSE_EVENT: &str = "dtk:response";

/// 宿主 → 页面的事件推送通道（T9 适配模块 `listen` 的送达路径）。
pub const EVENT_CHANNEL: &str = "dtk:event";

pub const THEME_GET: &str = "theme.get";
pub const LOCALE_GET: &str = "locale.get";
pub const DIALOG_OPEN_FILE: &str = "dialog.openFile";
pub const NOTIFICATION_PUSH: &str = "notification.push";

/// 解析后的 ipc 请求。
#[derive(Debug, Clone, PartialEq)]
pub struct IpcRequest {
    /// 请求标识（原样回传；数字/字符串均可，缺省 null）。
    pub id: Value,
    /// 方法名，如 `"dialog.openFile"`。
    pub method: String,
    /// 参数对象（缺省 null）。
    pub params: Value,
}

/// 内置能力方法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    ThemeGet,
    LocaleGet,
    DialogOpenFile,
    NotificationPush,
}

/// 方法名 → 内置能力；其余（含非法）为 `None`，走透传口/报错。
pub fn classify(method: &str) -> Option<Method> {
    match method {
        THEME_GET => Some(Method::ThemeGet),
        LOCALE_GET => Some(Method::LocaleGet),
        DIALOG_OPEN_FILE => Some(Method::DialogOpenFile),
        NOTIFICATION_PUSH => Some(Method::NotificationPush),
        _ => None,
    }
}

/// 解析 ipc body：`{id?, method, params?}` 对象。
pub fn parse_ipc(body: &str) -> Result<IpcRequest, String> {
    let value: Value =
        serde_json::from_str(body).map_err(|error| format!("invalid JSON: {error}"))?;
    let object = value.as_object().ok_or("request must be a JSON object")?;
    let method = object
        .get("method")
        .and_then(Value::as_str)
        .ok_or("missing string field: method")?
        .to_string();
    Ok(IpcRequest {
        id: object.get("id").cloned().unwrap_or(Value::Null),
        method,
        params: object.get("params").cloned().unwrap_or(Value::Null),
    })
}

/// `dialog.openFile` 参数（容错默认：单选、无标题）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OpenFileParams {
    pub multiple: bool,
    pub title: Option<String>,
}

pub fn parse_open_file_params(params: &Value) -> OpenFileParams {
    OpenFileParams {
        multiple: params
            .get("multiple")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        title: params
            .get("title")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
    }
}

/// `notification.push` 参数（容错默认：空标题/正文）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PushNotificationParams {
    pub title: String,
    pub body: String,
}

pub fn parse_notification_params(params: &Value) -> PushNotificationParams {
    PushNotificationParams {
        title: params
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        body: params
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    }
}

/// 生成响应脚本：在页面派发 `dtk:response`，`detail:{id, result}` /
/// `detail:{id, error}`。id 以 JSON 字面量原样嵌入（数字保持数字）。
pub fn response_script(id: &Value, outcome: &Result<Value, String>) -> String {
    let id_literal = json_literal(id);
    let detail = match outcome {
        Ok(result) => format!("{{id:{id_literal},result:{}}}", json_literal(result)),
        Err(error) => format!("{{id:{id_literal},error:{}}}", json_literal(&json!(error))),
    };
    format!(
        "(function(){{window.dispatchEvent(new CustomEvent(\"{RESPONSE_EVENT}\",{{detail:{detail}}}));}})();"
    )
}

/// 生成事件推送脚本：在页面派发 `dtk:event`，`detail:{event, payload}`。
///
/// 适配模块的 `listen` 监听该通道并还原成 `{event, id, payload}` 回调形状。
pub fn event_script(event: &str, payload: &Value) -> String {
    let detail = json_literal(&json!({ "event": event, "payload": payload }));
    format!(
        "(function(){{window.dispatchEvent(new CustomEvent(\"{EVENT_CHANNEL}\",{{detail:{detail}}}));}})();"
    )
}

/// Value → 安全 JS 字面量：U+2028/2029 在 JSON 合法、在 JS 字符串里是行终止符，
/// 必须转义。
fn json_literal(value: &Value) -> String {
    let s = serde_json::to_string(value).unwrap_or_else(|_| "null".to_string());
    s.replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_ipc_full_and_minimal() {
        let req = parse_ipc(r#"{"id":7,"method":"theme.get","params":{"a":1}}"#).unwrap();
        assert_eq!(req.id, json!(7));
        assert_eq!(req.method, "theme.get");
        assert_eq!(req.params, json!({"a":1}));

        let req = parse_ipc(r#"{"method":"locale.get"}"#).unwrap();
        assert_eq!(req.id, Value::Null);
        assert_eq!(req.params, Value::Null);
    }

    #[test]
    fn parse_ipc_rejects_malformed() {
        assert!(parse_ipc("not json").is_err());
        assert!(parse_ipc(r#""string""#).is_err());
        assert!(parse_ipc(r#"{"id":1}"#).is_err(), "缺 method");
        assert!(parse_ipc(r#"{"method":42}"#).is_err(), "method 非字符串");
    }

    #[test]
    fn classify_covers_builtin_methods() {
        assert_eq!(classify("theme.get"), Some(Method::ThemeGet));
        assert_eq!(classify("locale.get"), Some(Method::LocaleGet));
        assert_eq!(classify("dialog.openFile"), Some(Method::DialogOpenFile));
        assert_eq!(
            classify("notification.push"),
            Some(Method::NotificationPush)
        );
        assert_eq!(classify("fs.read"), None);
        assert_eq!(classify(""), None);
    }

    #[test]
    fn classify_is_case_sensitive() {
        // 方法名契约是精确匹配：大小写/空白变体走透传口/报错，不静默匹配内置能力。
        assert_eq!(classify("Theme.get"), None);
        assert_eq!(classify("THEME.GET"), None);
        assert_eq!(classify("theme.get "), None, "尾随空白也是不同方法名");
    }

    #[test]
    fn parse_ipc_tolerates_scalar_and_structured_fields() {
        // params 非对象（标量/数组）原样透传——适配模块按约定取字段，桥不预判。
        let req = parse_ipc(r#"{"id":1,"method":"demo.echo","params":"raw"}"#).unwrap();
        assert_eq!(req.params, json!("raw"));
        let req = parse_ipc(r#"{"id":2,"method":"demo.echo","params":[1,2]}"#).unwrap();
        assert_eq!(req.params, json!([1, 2]));
        // id 允许复合 JSON（数字/字符串之外的形状原样回传）。
        let req = parse_ipc(r#"{"id":{"k":[1]},"method":"m"}"#).unwrap();
        assert_eq!(req.id, json!({"k": [1]}));
        let req = parse_ipc(r#"{"id":[7,"x"],"method":"m"}"#).unwrap();
        assert_eq!(req.id, json!([7, "x"]));
    }

    #[test]
    fn response_script_handles_object_ids_and_results() {
        // id/result 为对象/数组时 JSON 字面量保持结构（不做字符串化）。
        let script = response_script(&json!({"a":1}), &Ok(json!({"paths":["/x"]})));
        assert!(script.contains(r#"id:{"a":1}"#), "{script}");
        assert!(script.contains(r#"result:{"paths":["/x"]}"#), "{script}");
        let script = response_script(&json!([1]), &Err("m>".into()));
        assert!(script.contains(r#"id:[1]"#), "{script}");
        assert!(script.contains(r#"error:"m>""#), "{script}");
    }

    #[test]
    fn open_file_params_defaults_and_overrides() {
        assert_eq!(
            parse_open_file_params(&Value::Null),
            OpenFileParams {
                multiple: false,
                title: None
            }
        );
        assert_eq!(
            parse_open_file_params(&json!({"multiple":true,"title":"选择文件"})),
            OpenFileParams {
                multiple: true,
                title: Some("选择文件".into())
            }
        );
    }

    #[test]
    fn notification_params_tolerate_missing_fields() {
        assert_eq!(
            parse_notification_params(&Value::Null),
            PushNotificationParams::default()
        );
        assert_eq!(
            parse_notification_params(&json!({"title":"t","body":"b"})),
            PushNotificationParams {
                title: "t".into(),
                body: "b".into()
            }
        );
    }

    #[test]
    fn response_script_echoes_id_and_payload() {
        let script = response_script(&json!(3), &Ok(json!({"paths":null})));
        assert!(script.contains("dtk:response"));
        assert!(script.contains("id:3"));
        assert!(script.contains(r#"result:{"paths":null}"#));
        // 外层必须是合法 IIFE：`(function(){…})();`（回归：曾生成 `(function{…})();`）。
        assert!(script.starts_with("(function(){"), "{script}");
        assert!(script.ends_with(")();"), "{script}");

        let script = response_script(&json!("abc"), &Err("unknown method: x".into()));
        assert!(script.contains(r#"id:"abc""#));
        assert!(script.contains(r#"error:"unknown method: x""#));
    }

    #[test]
    fn response_script_escapes_line_separators() {
        // U+2028 裸字符会终止 JS 字符串——必须已转义。
        let script = response_script(&Value::Null, &Ok(json!("a\u{2028}b\u{2029}c")));
        assert!(script.contains("a\\u2028b\\u2029c"), "{script}");
        assert!(!script.contains('\u{2028}'));
    }

    #[test]
    fn event_script_wraps_event_and_payload() {
        let script = event_script("host.ready", &json!({"origin": "dtkasset://localhost"}));
        assert!(script.contains("dtk:event"), "{script}");
        assert!(script.contains(r#"event":"host.ready""#), "{script}");
        assert!(
            script.contains(r#""payload":{"origin":"dtkasset://localhost"}"#),
            "{script}"
        );
        assert!(script.starts_with("(function(){"), "{script}");
        assert!(script.ends_with(")();"), "{script}");
    }
}
