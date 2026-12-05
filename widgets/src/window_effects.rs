//! 窗口特效：复合器/模糊能力探测（`DWindowManagerHelper` 等价）与顶窗透明/
//! 背景模糊（`DMainWindow::setEnableBlurWindow` 等价）。
//!
//! 原版语义（deepin-terminal 6.5.22）：
//! - “窗口特效”= `DWindowManagerHelper::hasBlurWindow()`：有合成器且窗管
//!   支持背景模糊。特效关闭时终端不透明度强制 1.0
//!   （`termwidget.cpp setTermOpacity`）；设置里的“不透明度/背景模糊”两项
//!   按 `hasComposite()` 显隐（`service.cpp showHideOpacityAndBlurOptions`）。
//! - “背景模糊”= `mainwindow.cpp setEnableBlurWindow(Settings::backgroundBlur())`：
//!   实时给顶窗设置整窗模糊区。
//!
//! X11 实现：窗口按 `_NET_WM_CM_Sn`（XWayland 用扩展存在性）判定合成器；
//! 模糊能力看窗管是否注册了 `_KDE_NET_WM_BLUR_BEHIND_REGION`
//! （deepin-kwin/KWin 协议；xprop 实测系统 Dock/控制中心用的正是它）。
//! 顶窗 surface 用 32 位 ARGB + `WindowBackgroundAppearance::Transparent`，
//! 模糊区写上述属性。Wayland 由 gpui 的 `Blurred` 交给合成器
//! （ext-background-effect/kde-blur）。
//!
//! 没有合成器时（DDE 性能模式、Xvfb）返回“特效关闭”：窗口保持不透明、
//! 终端不透明度不生效——与 DXcb/DTK 的回退一致。

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

use gpui_kit::{App, Window, WindowBackgroundAppearance};
// raw-window-handle 是 widgets 的 Linux 门控依赖（Cargo.toml cfg 段）；
// 本文件的 wry 句柄转换只走 Linux 分支（非 Linux 全是 stub）。
#[cfg(target_os = "linux")]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(target_os = "linux")]
use x11rb::connection::{Connection as _, RequestConnection as _};
#[cfg(target_os = "linux")]
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
#[cfg(target_os = "linux")]
use x11rb::rust_connection::RustConnection;

/// 窗管模糊协议：模糊矩形列表（CARDINAL，x, y, width, height）。
const KDE_BLUR_ATOM: &str = "_KDE_NET_WM_BLUR_BEHIND_REGION";
/// deepin-kwin 私有模糊掩膜（DXcb 写 ROUNDED + MASK；系统应用目前用 KDE 键）。
const DEEPIN_BLUR_MASK_ATOM: &str = "_NET_WM_DEEPIN_BLUR_REGION_MASK";
/// deepin-kwin 私有圆角模糊掩膜（禁用模糊时一并清掉，避免残留）。
const DEEPIN_BLUR_ROUNDED_ATOM: &str = "_NET_WM_DEEPIN_BLUR_REGION_ROUNDED";

/// 窗口特效开关（Control Center）的探测间隔。
const EFFECT_POLL_INTERVAL: Duration = Duration::from_millis(500);

const UNKNOWN: u8 = 0;
const NO: u8 = 1;
const YES: u8 = 2;

/// 缓存“有合成器”。`UNKNOWN` 时首次调用同步探测。
static COMPOSITE: AtomicU8 = AtomicU8::new(UNKNOWN);
/// 缓存“窗管支持背景模糊”（= 原版“窗口特效”）。
static BLUR: AtomicU8 = AtomicU8::new(UNKNOWN);
/// 设置探测任务只启动一次。
static WATCHER_STARTED: AtomicBool = AtomicBool::new(false);

/// 一个顶窗上次提交的模糊区参数；未变化时不再发 X 请求。
#[derive(Clone, Copy, PartialEq)]
struct Applied {
    width: u32,
    height: u32,
    blur: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum WinKey {
    X11(u32),
    Wayland(usize),
}

#[derive(Default)]
struct EffectsState {
    #[cfg(target_os = "linux")]
    conn: Option<(RustConnection, usize)>,
    applied: HashMap<WinKey, Applied>,
}

thread_local! {
    /// gpui 的 X11 渲染在主线程；X 连接与窗口缓存都按线程持有。
    static STATE: RefCell<EffectsState> = RefCell::new(EffectsState::default());
}

/// 当前会话是否存在合成器（原版 `DWindowManagerHelper::hasComposite()`）。
pub fn has_composite() -> bool {
    cached().0
}

/// 当前会话的“窗口特效”是否开启（原版 `hasBlurWindow()`）。
///
/// 合成器存在且窗管支持背景模糊才算开启；没有合成器时终端不透明度不
/// 生效（`setTermOpacity` 强制 1.0）。Wayland 合成器总是可用，模糊交给
/// 合成器协议处理。
pub fn has_blur_window() -> bool {
    cached().1
}

/// 特效开启时应用设置里的不透明度，否则强制 100（完全不透明）。
pub fn effective_opacity(opacity: i32) -> i32 {
    opacity_for(has_blur_window(), opacity)
}

/// 终端区域是否要透出桌面（决定主窗根容器是否铺不透明底色）。
pub fn window_is_transparent(opacity: i32) -> bool {
    transparent_for(has_blur_window(), opacity)
}

fn opacity_for(effects: bool, opacity: i32) -> i32 {
    if effects { opacity.clamp(20, 100) } else { 100 }
}

fn transparent_for(effects: bool, opacity: i32) -> bool {
    effects && opacity.clamp(20, 100) < 100
}

/// 把设置里的不透明度/背景模糊同步到窗口表面与窗管。
///
/// 每帧调用即可：模糊区参数未变化时是纯内存比较，不发 X 请求。surface 的
/// alpha 模式每次都要提交——gpui 的 X11 渲染器是惰性创建的，首帧 render
/// 时它还不存在，`set_background_appearance` 只会记下状态；等渲染器建好
/// 后必须再调用一次才会真正切到 ARGB 混合（否则首帧的 Opaque 会一直留着）。
pub fn sync_window_effects(window: &mut Window, opacity: i32, blur: bool) {
    let effects = has_blur_window();
    let transparent = transparent_for(effects, opacity);
    let want_blur = effects && blur && transparent;
    // 有合成器时即使不透明度 100% 也保持 ARGB：根容器圆角需要 alpha 透出
    // 桌面（无合成器时圆角为 0，表面保持不透明）。
    let surface_transparent = has_composite() || transparent;
    let appearance = if surface_transparent && want_blur {
        WindowBackgroundAppearance::Blurred
    } else if surface_transparent {
        WindowBackgroundAppearance::Transparent
    } else {
        WindowBackgroundAppearance::Opaque
    };
    window.set_background_appearance(appearance);
    let Some(key) = window_key(window) else {
        return;
    };
    // 窗管模糊区用设备像素（与 X11 窗口几何一致），按 gpui 的换算方式
    // 从 viewport × scale 复算（同 window_shape）。
    let scale = window.scale_factor();
    let viewport = window.viewport_size();
    let width = (f32::from(viewport.width) * scale).round().max(0.0) as u32;
    let height = (f32::from(viewport.height) * scale).round().max(0.0) as u32;
    let wanted = Applied {
        width,
        height,
        blur: want_blur,
    };

    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.applied.get(&key) == Some(&wanted) {
            return;
        }
        let previous = state.applied.insert(key, wanted);
        if previous.is_none() {
            // 首帧 render 时 gpui 的 X11 渲染器还不存在（惰性创建，且创建时
            // 固定按 Opaque 建 surface）；这里补触发一帧，下一帧的
            // set_background_appearance 才会真正切到 ARGB 混合。
            window.refresh();
        }
        #[cfg(target_os = "linux")]
        if let WinKey::X11(x_window) = key {
            let had_blur = previous.is_some_and(|old| old.blur);
            if want_blur && width > 0 && height > 0 {
                update_blur_region(&mut state, x_window, width, height);
            } else if had_blur || previous.is_none() {
                clear_blur_region(&mut state, x_window);
            }
        }
        #[cfg(not(target_os = "linux"))]
        let _ = key;
    });
}

// ---------------------------------------------------------------------------
// 能力探测
// ---------------------------------------------------------------------------

/// 返回 (合成器, 窗口特效)，并写入缓存。
fn cached() -> (bool, bool) {
    let composite = COMPOSITE.load(Ordering::Relaxed);
    let blur = BLUR.load(Ordering::Relaxed);
    if composite != UNKNOWN && blur != UNKNOWN {
        return (composite == YES, blur == YES);
    }
    let probe = probe_effects();
    COMPOSITE.store(if probe.0 { YES } else { NO }, Ordering::Relaxed);
    BLUR.store(if probe.1 { YES } else { NO }, Ordering::Relaxed);
    probe
}

/// 启动窗口特效探测任务（每个进程一次）。
///
/// 每 500ms 在后台线程重新判定合成器/模糊能力；Control Center 切换窗口
/// 特效后，终端不透明度与设置项显隐实时生效（原版监听
/// `hasBlurWindowChanged`）。
pub fn ensure_watcher(cx: &mut App) {
    if WATCHER_STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    cx.spawn(async move |cx: &mut gpui_kit::AsyncApp| {
        loop {
            let probe = cx
                .background_executor()
                .spawn(async { probe_effects() })
                .await;
            let old_composite = COMPOSITE.load(Ordering::Relaxed);
            let old_blur = BLUR.load(Ordering::Relaxed);
            let new_composite = if probe.0 { YES } else { NO };
            let new_blur = if probe.1 { YES } else { NO };
            if old_composite != new_composite || old_blur != new_blur {
                COMPOSITE.store(new_composite, Ordering::Relaxed);
                BLUR.store(new_blur, Ordering::Relaxed);
                // 首次探测由渲染路径同步完成；这里只在缓存已有值时刷新，
                // 避免启动阶段多触发一帧。
                if old_composite != UNKNOWN || old_blur != UNKNOWN {
                    cx.refresh();
                }
            }
            cx.background_executor().timer(EFFECT_POLL_INTERVAL).await;
        }
    })
    .detach();
}

/// 探测 (合成器, 窗口特效)。
fn probe_effects() -> (bool, bool) {
    // Wayland 会话：每个 surface 都由合成器混合；模糊交给 gpui 的
    // `Blurred` 协议。XWayland 窗口同样始终被合成。
    if std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var_os("XDG_SESSION_TYPE").is_some_and(|t| t == "wayland")
    {
        return (true, true);
    }
    #[cfg(target_os = "linux")]
    {
        let Ok((conn, screen)) = x11rb::connect(None) else {
            return (false, false);
        };
        if !compositor_active(&conn, screen) {
            return (false, false);
        }
        let blur = atom_exists(&conn, KDE_BLUR_ATOM.as_bytes())
            || atom_exists(&conn, DEEPIN_BLUR_MASK_ATOM.as_bytes());
        (true, blur)
    }
    #[cfg(not(target_os = "linux"))]
    {
        (true, true)
    }
}

#[cfg(target_os = "linux")]
fn compositor_active(conn: &RustConnection, screen_num: usize) -> bool {
    // XWayland 由 Wayland 合成器混合，可能不持有 _NET_WM_CM_Sn 选择。
    if conn
        .extension_information("XWAYLAND")
        .ok()
        .flatten()
        .is_some()
    {
        return true;
    }
    let name = format!("_NET_WM_CM_S{screen_num}");
    let Some(atom) = intern_atom(conn, name.as_bytes(), true) else {
        return false;
    };
    match x11rb::protocol::xproto::get_selection_owner(conn, atom) {
        Ok(cookie) => matches!(cookie.reply(), Ok(reply) if reply.owner != x11rb::NONE),
        Err(_) => false,
    }
}

#[cfg(target_os = "linux")]
fn atom_exists(conn: &RustConnection, name: &[u8]) -> bool {
    intern_atom(conn, name, true).is_some()
}

#[cfg(target_os = "linux")]
fn intern_atom(conn: &RustConnection, name: &[u8], only_if_exists: bool) -> Option<u32> {
    let reply = x11rb::protocol::xproto::intern_atom(conn, only_if_exists, name)
        .ok()?
        .reply()
        .ok()?;
    (reply.atom != x11rb::NONE).then_some(reply.atom)
}

// ---------------------------------------------------------------------------
// X11：模糊区
// ---------------------------------------------------------------------------

/// 整窗模糊区：一个矩形 `(0, 0, width, height)`，CARD32 本机字节序。
///
/// 窗管（deepin-kwin/KWin）把该属性当作 `x, y, width, height` 四元组列表，
/// 与系统 Dock/控制中心的 xprop 观测一致。设备像素。
fn blur_region_data(width: u32, height: u32) -> [u8; 16] {
    let mut data = [0u8; 16];
    for (index, value) in [0u32, 0, width, height].into_iter().enumerate() {
        data[index * 4..index * 4 + 4].copy_from_slice(&value.to_ne_bytes());
    }
    data
}

#[cfg(target_os = "linux")]
fn update_blur_region(state: &mut EffectsState, x_window: u32, width: u32, height: u32) {
    let Some((conn, _screen)) = ensure_connection(state) else {
        return;
    };
    let Some(atom) = intern_atom(conn, KDE_BLUR_ATOM.as_bytes(), false) else {
        return;
    };
    let data = blur_region_data(width, height);
    let result = conn
        .change_property(
            x11rb::protocol::xproto::PropMode::REPLACE,
            x_window,
            atom,
            AtomEnum::CARDINAL,
            32,
            4,
            &data,
        )
        .map_err(|err| err.to_string())
        .and_then(|cookie| cookie.check().map_err(|err| err.to_string()));
    if let Err(err) = result {
        log::warn!("x11: 设置窗口模糊区失败（{err}）");
    }
    let _ = conn.flush();
}

#[cfg(target_os = "linux")]
fn clear_blur_region(state: &mut EffectsState, x_window: u32) {
    let Some((conn, _screen)) = ensure_connection(state) else {
        return;
    };
    for name in [
        KDE_BLUR_ATOM,
        DEEPIN_BLUR_MASK_ATOM,
        DEEPIN_BLUR_ROUNDED_ATOM,
    ] {
        let Some(atom) = intern_atom(conn, name.as_bytes(), true) else {
            continue;
        };
        if let Err(err) = conn
            .delete_property(x_window, atom)
            .map_err(|err| err.to_string())
            .and_then(|cookie| cookie.check().map_err(|err| err.to_string()))
        {
            log::warn!("x11: 清除窗口模糊区失败（{name}: {err}）");
        }
    }
    let _ = conn.flush();
}

#[cfg(target_os = "linux")]
fn ensure_connection(state: &mut EffectsState) -> Option<(&RustConnection, usize)> {
    if state.conn.is_none() {
        match x11rb::connect(None) {
            Ok((conn, screen)) => state.conn = Some((conn, screen)),
            Err(err) => {
                log::warn!("x11: 无法建立 X 连接设置窗口特效（{err}）");
                return None;
            }
        }
    }
    state.conn.as_ref().map(|(conn, screen)| (conn, *screen))
}

// 仅 Linux 实现：raw-window-handle 是 Linux 门控依赖。非 Linux 返回 None——
// apply() 在设置完背景外观后于 `let Some(key)` 处提前返回，无 WM 区跟踪。
#[cfg(target_os = "linux")]
fn window_key(window: &Window) -> Option<WinKey> {
    // `Window` 有同名固有方法返回 gpui 的 AnyWindowHandle，必须用 trait
    // 限定调用拿 raw-window-handle（与 window_shape 一致）。
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Xcb(handle) => Some(WinKey::X11(handle.window.get())),
        RawWindowHandle::Xlib(handle) => u32::try_from(handle.window).ok().map(WinKey::X11),
        RawWindowHandle::Wayland(handle) => Some(WinKey::Wayland(handle.surface.as_ptr() as usize)),
        _ => None,
    }
}

#[cfg(not(target_os = "linux"))]
fn window_key(_window: &Window) -> Option<WinKey> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 特效关闭时无论设置多少都按 100（完全不透明）渲染。
    #[test]
    fn opacity_follows_window_effects() {
        assert_eq!(opacity_for(false, 60), 100);
        assert_eq!(opacity_for(true, 60), 60);
        // 滑块范围 20..100，越界值钳制。
        assert_eq!(opacity_for(true, 0), 20);
        assert_eq!(opacity_for(true, 130), 100);
    }

    #[test]
    fn transparency_requires_effects_and_partial_opacity() {
        assert!(!transparent_for(false, 50));
        assert!(!transparent_for(true, 100));
        assert!(!transparent_for(true, 130));
        assert!(transparent_for(true, 50));
        assert!(transparent_for(true, 20));
    }

    /// 模糊区是整窗一个矩形，CARD32 按本机字节序。
    #[test]
    fn blur_region_is_full_window_quad() {
        let data = blur_region_data(1280, 800);
        let read = |index: usize| {
            u32::from_ne_bytes(data[index * 4..index * 4 + 4].try_into().unwrap())
        };
        assert_eq!([read(0), read(1), read(2), read(3)], [0, 0, 1280, 800]);
    }
}
