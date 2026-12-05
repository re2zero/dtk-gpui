//! WebView 演示页（M6/T5）——feature `webview` 门控。
//!
//! 内嵌静态 HTML 演示八件事（能力桥走 `dtk_gpui::webview::bridge`）：
//! 1. **亮暗实时**：GPUI 侧按钮切 `DtkTheme`，`observe_global` 实时推 CSS 变量，
//!    页面样式全部吃 `--dtk-*` 变量（无刷新变色）；
//! 2. **i18n**：GPUI 侧按钮 `set_locale` → 页面 `dtk:locale` 事件更新文案；
//! 3. **输入与 IME**：input/textarea 实测键盘链路——按键日志、composition
//!    预编辑事件、fcitx5 中文输入落地（焦点接线见 `webview/src/focus.rs`）；
//! 4. **ipc 往返（demo.ping）**：页面 → `ipc_hook` 透传口 → 宿主回显 + RTT，
//!    演示自定义能力的扩展位；
//! 5. **宿主推送事件**：GPUI 按钮 `dispatch_event("host.poke")` → 页面
//!    `dtk:event` 通道收事件并记日志（T9 适配模块 `listen` 同一条路）；
//! 6. **dialog.openFile**：页面按钮 → ipc → gpui 原生文件对话框 → 回显路径；
//! 7. **notification.push**：宿主日志面接收（无真实通知面时默认行为）；
//! 8. **白名单拒航**：内嵌 HTML（`BridgeLoad::Html`）仅放行初始文档
//!    `about:blank`，点外部链接无跳转即拒航生效。
//!
//! 上游硬规则 3：原生子视图盖住其 bounds 内一切 GPUI 内容——控制按钮区放页面
//! 顶部独立矩形，webview 区 `flex_1` 独占下方，两者不重叠。

use crate::prelude::*;
use gpui_kit::{App, IntoElement, Styled, div};

/// `demo.ping` 的宿主侧处理（ipc 透传口示例：回显消息 + 宿主时间戳）。
fn demo_ipc(request: &dtk_gpui::webview::bridge::capability::IpcRequest) -> serde_json::Value {
    match request.method.as_str() {
        "demo.ping" => {
            let message = request
                .params
                .get("message")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            serde_json::json!({
                "echo": message,
                "hostTs": std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0),
            })
        }
        _other => serde_json::json!(null),
    }
}

pub(crate) const DEMO_HTML: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<title>DTK WebView</title>
<style>
  html { color-scheme: light dark; }
  body {
    margin: 0; padding: 16px;
    background: var(--dtk-color-window, #F8F8F8);
    color: var(--dtk-color-window-text, rgba(0,0,0,.7));
    font-family: var(--dtk-font-family, system-ui, sans-serif);
    font-size: var(--dtk-font-size, 16px);
    line-height: var(--dtk-font-line-height, 24px);
  }
  h3 { color: var(--dtk-color-text-title, #000); margin: 0 0 12px; font-size: 18px; }
  .card {
    background: var(--dtk-color-base, #fff);
    border: 1px solid var(--dtk-color-frame-border, rgba(0,0,0,.05));
    border-radius: var(--dtk-radius, 8px);
    padding: 10px 12px; margin-bottom: 8px;
  }
  button {
    background: var(--dtk-color-button, #E5E5E5);
    color: var(--dtk-color-button-text, rgba(0,0,0,.8));
    border: 1px solid var(--dtk-color-frame-border, rgba(0,0,0,.05));
    border-radius: var(--dtk-radius, 8px);
    padding: 4px 14px; font: inherit; cursor: pointer;
  }
  input, textarea {
    background: var(--dtk-color-base, #fff);
    color: var(--dtk-color-window-text, rgba(0,0,0,.7));
    border: 1px solid var(--dtk-color-frame-border, rgba(0,0,0,.05));
    border-radius: var(--dtk-radius, 8px);
    padding: 4px 10px; font: inherit; width: 100%; box-sizing: border-box;
  }
  textarea { resize: vertical; min-height: 48px; }
  a { color: var(--dtk-color-highlight, #1F6EE7); }
  .tips { color: var(--dtk-color-text-tips, rgba(0,0,0,.6)); font-size: 13px; }
  .result { color: var(--dtk-color-text-title, #000); }
  .log {
    background: var(--dtk-color-window, #F8F8F8);
    border-radius: var(--dtk-radius, 8px);
    padding: 6px 8px; margin-top: 6px;
    font-family: var(--dtk-font-mono-family, monospace);
    font-size: 12px; white-space: pre-wrap; word-break: break-all;
    max-height: 96px; overflow: auto;
  }
</style>
</head>
<body>
  <h3>DTK WebView 演示页（内嵌 HTML）</h3>

  <div class="card">主题：<span id="theme" class="result">待 theme.get…</span>
    <div class="tips">亮暗由宿主实时推送 --dtk-* 变量（切宿主按钮无需刷新本页）。</div></div>

  <div class="card">语言：<span id="locale" class="result">待 dtk:locale 事件…</span></div>

  <div class="card">
    输入与 IME 测试（键盘焦点接线实测：fcitx5 中文预编辑/上屏）：
    <div style="margin-top:6px"><input id="ime-input" placeholder="点这里，先试英文，再切 fcitx 中文输入 nihao"></div>
    <div style="margin-top:6px"><textarea id="ime-area" placeholder="多行输入（textarea）也可试"></textarea></div>
    <div class="tips">值：<span id="ime-value" class="result">（空）</span></div>
    <div id="ime-log" class="log">（键盘/组合事件日志，最新在上）</div>
  </div>

  <div class="card">
    <button onclick="ping()">ipc 往返 demo.ping（透传口）</button>
    <span id="ping" class="result"></span>
  </div>

  <div class="card">
    <button onclick="openFile()">dialog.openFile</button>
    <span id="paths" class="result"></span>
    <button onclick="pushNotif()" style="margin-left:8px">notification.push</button>
    <span id="notif" class="result"></span>
  </div>

  <div class="card">宿主推送事件（dtk:event，点宿主"推送事件"按钮）：
    <div id="events" class="log">（宿主事件日志，最新在上）</div></div>

  <div class="card">
    <a href="https://example.com/" onclick="noteDenied()">外部链接 example.com（白名单应拒航）</a>
    <span id="denied" class="tips"></span>
  </div>

  <div class="card tips" id="env">
    scale=<span id="scale">?</span> radius=<span id="radius">?</span>
    dpr=<span id="dpr">?</span> viewport=<span id="viewport">?</span>
    （读取自 --dtk-scale / --dtk-radius 与页面环境）
  </div>

<script>
  let seq = 0;
  const pending = {};
  function call(method, params) {
    return new Promise((resolve, reject) => {
      const id = ++seq;
      pending[id] = { resolve, reject };
      window.ipc.postMessage(JSON.stringify({ id, method, params }));
    });
  }
  window.addEventListener("dtk:response", (e) => {
    const { id, result, error } = e.detail;
    const p = pending[id];
    if (!p) return;
    delete pending[id];
    error ? p.reject(new Error(error)) : p.resolve(result);
  });
  window.addEventListener("dtk:locale", (e) => {
    document.getElementById("locale").textContent = String(e.detail.locale);
  });
  const eventLog = [];
  window.addEventListener("dtk:event", (e) => {
    const { event, payload } = e.detail || {};
    eventLog.unshift(`[${new Date().toLocaleTimeString()}] ${event} ${JSON.stringify(payload)}`);
    if (eventLog.length > 4) eventLog.length = 4;
    document.getElementById("events").textContent = eventLog.join("\n");
  });
  function refresh() {
    call("theme.get").then((r) => {
      document.getElementById("theme").textContent = r.colorType;
    }).catch((e) => { document.getElementById("theme").textContent = "失败: " + e.message; });
    call("locale.get").then((r) => {
      document.getElementById("locale").textContent = r ?? "未设置";
    });
    const s = getComputedStyle(document.documentElement);
    document.getElementById("scale").textContent = s.getPropertyValue("--dtk-scale") || "?";
    document.getElementById("radius").textContent = s.getPropertyValue("--dtk-radius") || "?";
    document.getElementById("dpr").textContent = window.devicePixelRatio;
    document.getElementById("viewport").textContent =
      innerWidth + "x" + innerHeight + " @ " + location.protocol;
  }
  async function ping() {
    document.getElementById("ping").textContent = "…";
    const sent = performance.now();
    try {
      const r = await call("demo.ping", { message: "ping@" + Date.now() });
      const rtt = Math.round(performance.now() - sent);
      document.getElementById("ping").textContent =
        `echo=${r.echo} hostTs=${r.hostTs} RTT=${rtt}ms`;
    } catch (e) { document.getElementById("ping").textContent = "失败: " + e.message; }
  }
  async function openFile() {
    document.getElementById("paths").textContent = "…";
    try {
      const r = await call("dialog.openFile", { title: "DTK webview 演示：选择文件" });
      document.getElementById("paths").textContent = r.paths ? r.paths.join(", ") : "已取消";
    } catch (e) { document.getElementById("paths").textContent = "失败: " + e.message; }
  }
  async function pushNotif() {
    try {
      await call("notification.push", { title: "DTK", body: "来自 webview 演示页" });
      document.getElementById("notif").textContent = "已推送（看宿主日志/通知面）";
    } catch (e) { document.getElementById("notif").textContent = "失败: " + e.message; }
  }
  function noteDenied() {
    document.getElementById("denied").textContent = "点击后未跳转 = 白名单拒航生效";
  }
  // 输入与 IME 观测：按键 + composition 预编辑事件（中文输入法的可见证据）。
  const imeLog = [];
  function logImline(line) {
    imeLog.unshift(`[${new Date().toLocaleTimeString()}] ${line}`);
    if (imeLog.length > 6) imeLog.length = 6;
    document.getElementById("ime-log").textContent = imeLog.join("\n");
  }
  function bindImeObs(el, name) {
    el.addEventListener("keydown", (e) => logImline(`${name} keydown key=${e.key} code=${e.code}`));
    el.addEventListener("compositionstart", () => logImline(`${name} compositionstart`));
    el.addEventListener("compositionupdate", (e) => logImline(`${name} compositionupdate ${e.data}`));
    el.addEventListener("compositionend", (e) => logImline(`${name} compositionend ${e.data}`));
    el.addEventListener("input", () => {
      document.getElementById("ime-value").textContent = el.value || "（空）";
    });
  }
  bindImeObs(document.getElementById("ime-input"), "input");
  bindImeObs(document.getElementById("ime-area"), "textarea");
  refresh();
  // 宿主在 load Finished 后才推 CSS 变量——稍后重读一次让 scale/radius 显示真值。
  window.addEventListener("load", () => setTimeout(refresh, 200));
</script>
</body>
</html>"#;

pub(crate) fn build_webview_page(
    g: &mut crate::app::Gallery,
    window: &mut Window,
    cx: &mut Context<crate::app::Gallery>,
    p: &theme::Palette,
) -> gpui_kit::AnyElement {
    // 惰性创建：一次即可（原生视图生命周期归 DtkWebView；重渲染复用实体）。
    if g.webview.is_none() {
        // M6/T9：`DTK_WEBVIEW_SRC=<dist 目录>` 时加载前端源码构建产物
        // （自定义协议 + BitFun 命令路由）；否则加载内嵌演示页。
        let src_dist = std::env::var("DTK_WEBVIEW_SRC")
            .ok()
            .filter(|d| !d.trim().is_empty());
        let result = match &src_dist {
            Some(dist) => {
                let server = dtk_gpui::webview::bridge::assets::AssetServer::new(
                    std::path::PathBuf::from(dist),
                    "index.html",
                );
                dtk_gpui::webview::bridge::build_asset_dir(
                    crate::bitfun_host::bridge_options(),
                    server,
                    window,
                    cx,
                )
            }
            None => dtk_gpui::webview::bridge::build_html(
                embedded_demo_options(),
                DEMO_HTML,
                window,
                cx,
            ),
        };
        match result {
            Ok(web) => {
                // T9：宿主 → 页面事件通道自检（页面 init 脚本回写 host.log）。
                if src_dist.is_some() {
                    let web_for_event = web.clone();
                    cx.spawn(async move |_this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(1500))
                            .await;
                        web_for_event.update(cx, |this, cx| {
                            this.dispatch_event(
                                "host.ready",
                                &serde_json::json!({
                                    "origin": "dtkasset://localhost",
                                    "channel": "dtk:event"
                                }),
                                cx,
                            );
                        });
                    })
                    .detach();
                }
                g.webview = Some(web);
            }
            Err(error) => {
                return crate::pages::webview_notice_panel(
                    p,
                    "WebView 页创建失败",
                    &format!("webview 创建失败：{error:#}（Linux 须 X11/XWayland 会话）"),
                );
            }
        }
    }
    let Some(web) = g.webview.clone() else {
        return crate::pages::webview_notice_panel(p, "WebView 页创建失败", "webview 未创建");
    };

    let theme_btn = demo_button(p, "theme-toggle-btn", "亮暗切换", |_, cx| {
        let to = if cx.dtk_is_dark() {
            ColorType::Light
        } else {
            ColorType::Dark
        };
        DtkTheme::set_color_type(cx, to);
    });
    let locale_btn = demo_button(p, "locale-toggle-btn", "语言切换 zh_CN ⇄ en_US", {
        let web = web.clone();
        move |_, cx| {
            let next = match web.read(cx).locale() {
                Some("en_US") => "zh_CN",
                _ => "en_US",
            };
            web.update(cx, |w, cx| w.set_locale(next, cx));
        }
    });
    let hide_btn = demo_button(
        p,
        "webview-hide-btn",
        "隐藏/显示（离树须显式 hide）",
        {
            let web = web.clone();
            move |_, cx| {
                if web.read(cx).visible(cx) {
                    web.read(cx).hide(cx);
                } else {
                    web.read(cx).show(cx);
                }
            }
        },
    );
    let poke_btn = demo_button(p, "webview-poke-btn", "推送事件 host.poke", {
        let web = web.clone();
        move |_, cx| {
            static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            web.read(cx).dispatch_event(
                "host.poke",
                &serde_json::json!({ "seq": seq, "ts": std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis()).unwrap_or(0) }),
                cx,
            );
        }
    });

    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(12.))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.))
                .child(theme_btn)
                .child(locale_btn)
                .child(hide_btn)
                .child(poke_btn),
        )
        // 上游硬规则 3：此矩形内一切 GPUI 内容会被原生子视图盖住——只放 webview。
        .child(div().flex_1().min_h_0().child(web))
        .into_any_element()
}

/// 内嵌演示页的桥选项：`demo.ping` 走透传口（演示自定义能力扩展位）。
fn embedded_demo_options() -> dtk_gpui::webview::bridge::BridgeOptions {
    dtk_gpui::webview::bridge::BridgeOptions {
        ipc_hook: Some(Arc::new(|request, _cx| Some(demo_ipc(request)))),
        ..Default::default()
    }
}

/// 演示按钮：与侧边栏同款轻量样式（页面内一次性控件，不值得引完整 DButton）。
fn demo_button(
    p: &theme::Palette,
    id: &'static str,
    label: &str,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui_kit::AnyElement {
    div()
        .id(SharedString::from(id))
        .cursor_pointer()
        .rounded(px(6.))
        .px(px(12.))
        .py(px(4.))
        .text_size(px(13.))
        .bg(p.item_background().to_hsla())
        .text_color(p.text().to_hsla())
        .hover(|s| s.bg(p.button().to_hsla()))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(label.to_string())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::demo_ipc;
    use serde_json::json;

    #[test]
    fn demo_ping_echoes_message_and_host_ts() {
        let request = dtk_gpui::webview::bridge::capability::IpcRequest {
            id: json!(1),
            method: "demo.ping".into(),
            params: json!({"message": "hello"}),
        };
        let reply = demo_ipc(&request);
        assert_eq!(reply["echo"], "hello");
        assert!(reply["hostTs"].as_u64().unwrap() > 0);
    }

    #[test]
    fn demo_ipc_unknown_method_returns_null() {
        let request = dtk_gpui::webview::bridge::capability::IpcRequest {
            id: json!(2),
            method: "demo.nope".into(),
            params: serde_json::Value::Null,
        };
        assert_eq!(demo_ipc(&request), json!(null));
    }

    #[test]
    fn demo_html_has_ime_test_bench() {
        // 演示页必须带输入/IME 实测区与事件/往返通道（回归：演示过于简单的补全）。
        for needle in [
            "ime-input",
            "compositionstart",
            "demo.ping",
            "dtk:event",
            "dialog.openFile",
            "notification.push",
        ] {
            assert!(super::DEMO_HTML.contains(needle), "DEMO_HTML 缺 {needle}");
        }
    }
}
