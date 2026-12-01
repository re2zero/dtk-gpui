//! 顶窗圆角：窗管装饰协议（抑制服务端标题栏）+ 系统圆角设置跟踪（对齐 DTK
//! DXcb 的 `windowRadius`）+ 顶窗几何变化检测（驱动过渡后补帧）。
//!
//! 圆角的**视觉**完全由客户端绘制（`WindowFrame` 的 `rounded` + AA 圆弧
//! 边框、标题栏/按钮的圆角底色）叠加在 ARGB 缓冲上，由合成器按 alpha
//! 混合——整条弧边是逐像素渐变。曾在此提交 XShape 1-bit 掩膜（羽化安全
//! 外推），真机实验证明有害无益：1-bit 掩膜没有半透明，切点之外的 AA
//! 渐变尾被整段裁掉，弧边发硬成锯齿；且最大化→还原后掩膜与重绘存在竞态，
//! 弧边会再次变硬（真机复现的"还原后锯齿"）。形状提交已整体移除，"自带
//! 装饰"改由属性声明（见下）。
//!
//! 抑制服务端装饰（SSD/双标题）的通道：
//!
//! 1. `_MOTIF_WM_HINTS`（flags=2, decorations=0）：所有主流窗管的通用开关；
//! 2. `_DEEPIN_FORCE_DECORATE=1` + `_DEEPIN_NO_TITLEBAR=1`：DXcb 与
//!    deepin-kwin 的私有协议（xprop 实测真实 DTK 应用窗口都带）。仅靠
//!    Motif hints，deepin-kwin 在最大化时仍会补画服务端标题栏。
//!
//! 没有 XShape 后合成器仍按 ARGB alpha 混合整个窗口，透明角正常透出桌面；
//! 无合成器时（DDE 性能模式）alpha 不参与混合、透明角发黑，由圆角探测
//! 返回 0（方角）兜底，与 DXcb 的回退一致。
//!
//! 圆角值来源与 DTK 一致：XSettings `DTK/WindowRadius`（Control Center 可调；
//! DXcb 读的正是这个键），上限 18（chameleon `qMin(theme->windowRadius(),
//! 18)`）。没有合成器时（DDE 性能模式/关闭窗口特效）返回 0 = 方角。设置
//! 变化由一个低频后台探测（500ms）发现并触发重绘，与 DTK 的
//! `windowRadiusChanged` 实时刷新等价。
//!
//! 另外，顶窗几何变化（最大化/还原/resize）后会在过渡结束时补一帧
//! （[`schedule_settle_repaint`]）：在 ARGB + NVIDIA + kwin 上出现过最大化
//! 后窗口只剩透明缓冲、直到下一次输入才重绘的现象；补一帧保证新尺寸的完整
//! 帧一定被呈现，也让布局按最终 viewport 再稳定一次。

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use gpui_kit::{App, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;

/// 系统圆角上限（`PM_TopLevelWindowRadius`；chameleon 把主题值钳到 18）。
const MAX_WINDOW_RADIUS: u32 = 18;
/// 没有 XSettings（非 DDE 桌面）时的回退值（DXcb 运行时实测 12）。
const FALLBACK_WINDOW_RADIUS: u32 = 12;
/// XSettings 键：DTK 顶窗圆角（dde-xsettings 发布）。
const XSETTINGS_RADIUS_KEY: &str = "DTK/WindowRadius";
/// 圆角设置变化的探测间隔。
const RADIUS_POLL_INTERVAL: Duration = Duration::from_millis(500);
/// 顶窗几何变化后补一帧的延迟（等合成器/窗管完成最大化、还原过渡）。
const SETTLE_REPAINT_DELAY: Duration = Duration::from_millis(150);
/// `AtomicU32` 的"尚未探测"哨兵（圆角最大 18，不会与真实值冲突）。
const RADIUS_UNSET: u32 = u32::MAX;

/// DTK/`windowRadius` 当前生效值（设备无关像素，0 = 方角）。
static RADIUS_PX: AtomicU32 = AtomicU32::new(RADIUS_UNSET);
/// 设置探测任务只启动一次。
static WATCHER_STARTED: AtomicBool = AtomicBool::new(false);
/// 已排队一次"过渡后补帧"，避免连续 resize 每帧都排任务。
static SETTLE_REPAINT_PENDING: AtomicBool = AtomicBool::new(false);

/// 一个 X11 顶窗最近一次记录的几何/圆角参数（设备像素）。
#[derive(Clone, Copy, PartialEq, Eq)]
struct Applied {
    width: u32,
    height: u32,
    radius: u16,
}

#[derive(Default)]
struct ShapeState {
    conn: Option<(RustConnection, usize)>,
    applied: HashMap<u32, Applied>,
}

thread_local! {
    /// gpui 的 X11 渲染在主线程；X 连接与几何缓存都按线程持有。
    static STATE: RefCell<ShapeState> = RefCell::new(ShapeState::default());
}

/// 当前系统顶窗圆角（逻辑像素）。
///
/// 优先级：没有合成器（性能模式）→ 0；XSettings `DTK/WindowRadius` → 该值
/// （钳到 0..=18）；无 XSettings（非 DDE）→ 12。结果缓存，变化由
/// [`ensure_watcher`] 后台探测。
pub fn current_window_radius() -> f64 {
    f64::from(current_radius_px())
}

fn current_radius_px() -> u32 {
    let cached = RADIUS_PX.load(Ordering::Relaxed);
    if cached != RADIUS_UNSET {
        return cached;
    }
    let value = probe_effective_radius();
    RADIUS_PX.store(value, Ordering::Relaxed);
    value
}

/// 启动设置探测任务（每个进程一次）。
///
/// 每 500ms 在后台线程读一次"合成器是否在 + XSettings 圆角"；变化时更新
/// 缓存并刷新所有窗口，使 Control Center 的圆角滑杆/性能模式开关实时生效。
pub fn ensure_watcher(cx: &mut App) {
    if WATCHER_STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    cx.spawn(async move |cx: &mut gpui_kit::AsyncApp| {
        let mut current = current_radius_px();
        loop {
            let probe = cx
                .background_executor()
                .spawn(async { probe_effective_radius() })
                .await;
            if probe != current {
                current = probe;
                RADIUS_PX.store(probe, Ordering::Relaxed);
                // AsyncApp::refresh → App::refresh_windows：让 WindowFrame 用
                // 新圆角重绘。
                cx.refresh();
            }
            cx.background_executor()
                .timer(RADIUS_POLL_INTERVAL)
                .await;
        }
    })
    .detach();
}

/// 记录顶窗的几何/圆角，首次见到窗口时写窗管装饰协议。
///
/// `radius` 是逻辑像素（0 = 方角）；内部按窗口 scale factor 换成设备像素。
/// 不再提交 XShape（模块注释），此处的记录只用于检测几何/圆角变化。
///
/// 幂等且廉价：同一窗口的几何与圆角未变化时直接返回 false，不发 X 请求。
/// 返回 true 表示几何/圆角变化，调用方据此安排过渡补帧。非 X11 平台
/// （Wayland/macOS）是空操作，返回 false。
pub fn sync_window_radius(window: &Window, radius: f64) -> bool {
    let Some(x_window) = x11_window_id(window) else {
        return false;
    };
    // 设备像素尺寸按 gpui 自己的算法（`to_device_pixels`：
    // round(logical × scale)，f32 运算）从 viewport 复算。
    let scale = window.scale_factor();
    let viewport = window.viewport_size();
    let device_w = (f32::from(viewport.width) * scale).round().max(0.0) as u32;
    let device_h = (f32::from(viewport.height) * scale).round().max(0.0) as u32;
    let radius_dev = (radius as f32 * scale).round().max(0.0) as u32;
    // X11 协议里窗口边长是 CARD16；0 尺寸（尚未布局）时等下一帧。
    if device_w == 0
        || device_h == 0
        || device_w > u32::from(u16::MAX)
        || device_h > u32::from(u16::MAX)
    {
        return false;
    }
    let wanted = Applied {
        width: device_w,
        height: device_h,
        radius: radius_dev.min(u32::from(u16::MAX)) as u16,
    };

    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let first_seen = !state.applied.contains_key(&x_window);
        if !first_seen && state.applied.get(&x_window) == Some(&wanted) {
            return false;
        }
        if state.conn.is_none() {
            match x11rb::connect(None) {
                Ok((conn, screen)) => state.conn = Some((conn, screen)),
                Err(err) => {
                    log::warn!("x11: 无法建立 X 连接记录窗口几何（{err}）");
                    return false;
                }
            }
        }
        let Some((conn, _screen)) = state.conn.as_mut() else {
            return false;
        };
        // 首次见到该窗口：对齐 DXcb 的窗管沟通协议。
        if first_seen {
            if let Err(err) = disable_server_decorations(conn, x_window) {
                log::warn!("x11: 设置 Motif WM hints 失败（{err}），窗管可能补画标题栏");
            }
            if let Err(err) = set_deepin_decorate_props(conn, x_window) {
                log::warn!("x11: 设置 _DEEPIN_* 装饰属性失败（{err}）");
            }
        }
        // XShape 形状提交已整体移除（模块注释）：SSD 由 Motif hints +
        // _DEEPIN_* 属性抑制；1-bit 掩膜只会裁掉 AA 渐变尾，且最大化→还原
        // 后与重绘竞态让弧边再次发硬。这里只记录几何，变化时驱动补帧。
        state.applied.insert(x_window, wanted);
        true
    })
}

/// 写 `_DEEPIN_FORCE_DECORATE = 1` 与 `_DEEPIN_NO_TITLEBAR = 1`。
///
/// 这是 DXcb 与 deepin-kwin 之间的私有协议（真实 DTK 应用窗口上都带着这对
/// 属性，xprop 实测文件管理器/控制中心）：向窗管声明"本窗口自带 client
/// 装饰、不要画服务端标题栏"。仅靠 Motif hints（decorations=0）在
/// deepin-kwin 上并不总是生效——最大化（radius 0，矩形形状）时仍会补画。
fn set_deepin_decorate_props(conn: &RustConnection, x_window: u32) -> Result<(), String> {
    let one = 1u32.to_ne_bytes();
    for name in ["_DEEPIN_FORCE_DECORATE", "_DEEPIN_NO_TITLEBAR"] {
        let Some(atom) = intern_atom(conn, name.as_bytes(), false) else {
            return Err(format!("intern {name} 失败"));
        };
        conn.change_property(
            x11rb::protocol::xproto::PropMode::REPLACE,
            x_window,
            atom,
            AtomEnum::CARDINAL,
            32,
            1,
            &one,
        )
        .map_err(|e| e.to_string())?
        .check()
        .map_err(|e| e.to_string())?;
    }
    conn.flush().map_err(|e| e.to_string())
}

/// 写 `_MOTIF_WM_HINTS`：flags = MWM_HINTS_DECORATIONS，decorations = 0。
///
/// 结构为 5 个 CARD32（flags / functions / decorations / input_mode / status），
/// 只需前两个语义位。所有主流窗管（含 deepin-kwin）都以它判定是否绘制
/// 服务端装饰。
fn disable_server_decorations(conn: &RustConnection, x_window: u32) -> Result<(), String> {
    let Some(atom) = intern_atom(conn, b"_MOTIF_WM_HINTS", false) else {
        return Err("intern _MOTIF_WM_HINTS 失败".into());
    };
    let data: [u32; 5] = [2, 0, 0, 0, 0]; // flags = MWM_HINTS_DECORATIONS; decorations = 0
    // change_property(format=32) 在这个版本吃原始字节流；CARD32 按本机字节序
    //（X 连接握手时已声明 byte_order）。
    let mut bytes = Vec::with_capacity(20);
    for v in data {
        bytes.extend_from_slice(&v.to_ne_bytes());
    }
    conn.change_property(
        x11rb::protocol::xproto::PropMode::REPLACE,
        x_window,
        atom,
        atom,
        32,
        5,
        &bytes,
    )
    .map_err(|e| e.to_string())?
    .check()
    .map_err(|e| e.to_string())?;
    conn.flush().map_err(|e| e.to_string())
}

/// 顶窗几何变化后补一帧（最大化/还原/resize 的收尾重绘）。
///
/// gpui 的 resize 回调会请求一次重绘，但真实桌面（ARGB + NVIDIA + kwin）上
/// 出现过最大化后窗口只剩透明缓冲、直到下一次输入才重绘的情况：服务端已经换
/// 了新尺寸，最后一帧却没有上屏。这里在过渡结束后（150ms）刷新一次所有窗口，
/// 确保新尺寸的完整帧被呈现，同时让 `WindowFrame` 按最终 viewport 再同步一次
/// 窗口几何。连续 resize 只排队一次，避免每帧都补。
pub fn schedule_settle_repaint(cx: &mut App) {
    if SETTLE_REPAINT_PENDING.swap(true, Ordering::Relaxed) {
        return;
    }
    cx.spawn(async move |cx: &mut gpui_kit::AsyncApp| {
        cx.background_executor()
            .timer(SETTLE_REPAINT_DELAY)
            .await;
        SETTLE_REPAINT_PENDING.store(false, Ordering::Relaxed);
        cx.refresh();
    })
    .detach();
}

fn x11_window_id(window: &Window) -> Option<u32> {
    // 注意：`Window` 有同名固有方法返回 gpui 的 AnyWindowHandle，
    // 必须用 trait 限定调用拿 raw-window-handle。
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Xcb(handle) => Some(handle.window.get()),
        RawWindowHandle::Xlib(handle) => Some(handle.window as u32),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 系统设置探测（XSettings / 合成器）
// ---------------------------------------------------------------------------

/// 读取"当前应生效"的圆角（设备无关像素）。
fn probe_effective_radius() -> u32 {
    let Ok((conn, screen_num)) = x11rb::connect(None) else {
        return FALLBACK_WINDOW_RADIUS;
    };
    // 性能模式：DDE 关闭窗口特效时合成器不持有 _NET_WM_CM_Sn → 方角。
    if !compositor_active(&conn, screen_num) {
        return 0;
    }
    match read_xsettings_radius(&conn) {
        Some(radius) => radius.min(MAX_WINDOW_RADIUS),
        None => FALLBACK_WINDOW_RADIUS,
    }
}

fn compositor_active(conn: &RustConnection, screen_num: usize) -> bool {
    let name = format!("_NET_WM_CM_S{screen_num}");
    let Some(atom) = intern_atom(conn, name.as_bytes(), true) else {
        return false;
    };
    match x11rb::protocol::xproto::get_selection_owner(conn, atom) {
        Ok(cookie) => matches!(cookie.reply(), Ok(reply) if reply.owner != x11rb::NONE),
        Err(_) => false,
    }
}

fn read_xsettings_radius(conn: &RustConnection) -> Option<u32> {
    let selection = intern_atom(conn, b"_XSETTINGS_S0", false)?;
    let owner = x11rb::protocol::xproto::get_selection_owner(conn, selection)
        .ok()?
        .reply()
        .ok()?
        .owner;
    if owner == x11rb::NONE {
        return None;
    }
    let property = intern_atom(conn, b"_XSETTINGS_SETTINGS", false)?;
    let reply = x11rb::protocol::xproto::get_property(
        conn,
        false,
        owner,
        property,
        AtomEnum::ANY,
        0,
        u32::MAX,
    )
    .ok()?
    .reply()
    .ok()?;
    if reply.format != 8 || reply.value.is_empty() {
        return None;
    }
    let value = parse_xsettings_int(&reply.value, XSETTINGS_RADIUS_KEY)?;
    u32::try_from(value).ok()
}

fn intern_atom(conn: &RustConnection, name: &[u8], only_if_exists: bool) -> Option<u32> {
    let reply = x11rb::protocol::xproto::intern_atom(conn, only_if_exists, name)
        .ok()?
        .reply()
        .ok()?;
    (reply.atom != x11rb::NONE).then_some(reply.atom)
}

fn align4(value: usize) -> usize {
    (value + 3) & !3
}

/// 从 XSettings 属性缓冲里取一个 INTEGER 项（找不到返回 None）。
///
/// 格式（XSETTINGS 协议，settings 数据，`byte-order` 0 = LSBFirst）：
/// `CARD8 order, CARD8 pad, CARD16 pad, CARD32 serial, CARD32 n`;
/// 每项 `CARD8 type, CARD8 pad, CARD16 name_len, name[]（4 字节对齐）,
/// CARD32 serial, value`；Integer 值 4 字节，String 为 `CARD32 len + data`，
/// Color 为 4×CARD16。
pub(crate) fn parse_xsettings_int(data: &[u8], key: &str) -> Option<i32> {
    if data.len() < 12 {
        return None;
    }
    let le = data[0] == 0;
    let read_u16 = |i: usize| -> Option<u16> {
        Some(if le {
            u16::from_le_bytes([*data.get(i)?, *data.get(i + 1)?])
        } else {
            u16::from_be_bytes([*data.get(i)?, *data.get(i + 1)?])
        })
    };
    let read_u32 = |i: usize| -> Option<u32> {
        Some(if le {
            u32::from_le_bytes([*data.get(i)?, *data.get(i + 1)?, *data.get(i + 2)?, *data.get(i + 3)?])
        } else {
            u32::from_be_bytes([*data.get(i)?, *data.get(i + 1)?, *data.get(i + 2)?, *data.get(i + 3)?])
        })
    };

    let count = usize::try_from(read_u32(8)?).ok()?;
    let mut pos = 12;
    for _ in 0..count {
        let ty = *data.get(pos)?;
        let name_len = usize::from(read_u16(pos + 2)?);
        pos += 4;
        let name = data.get(pos..pos + name_len)?;
        pos += align4(name_len);
        let _serial = read_u32(pos)?;
        pos += 4;
        let matches = name == key.as_bytes();
        match ty {
            0 => {
                let value = read_u32(pos)? as i32;
                pos += 4;
                if matches {
                    return Some(value);
                }
            }
            1 => {
                let len = usize::try_from(read_u32(pos)?).ok()?;
                pos += 4 + align4(len);
            }
            2 => {
                pos += 8;
            }
            _ => return None,
        }
        if pos > data.len() {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 按 XSETTINGS 格式拼一个只含 INTEGER 项的最小缓冲。
    fn xsettings_buffer(key: &str, value: i32) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&[0, 0, 0, 0]); // order(LSB) + pad + pad
        data.extend_from_slice(&7u32.to_le_bytes()); // serial
        data.extend_from_slice(&1u32.to_le_bytes()); // count
        data.push(0); // type = Integer
        data.push(0);
        data.extend_from_slice(&(key.len() as u16).to_le_bytes());
        data.extend_from_slice(key.as_bytes());
        while data.len() % 4 != 0 {
            data.push(0);
        }
        data.extend_from_slice(&1u32.to_le_bytes()); // setting serial
        data.extend_from_slice(&value.to_le_bytes());
        data
    }

    #[test]
    fn parses_xsettings_integer() {
        let data = xsettings_buffer("DTK/WindowRadius", 18);
        assert_eq!(parse_xsettings_int(&data, "DTK/WindowRadius"), Some(18));
        assert_eq!(parse_xsettings_int(&data, "Other/Key"), None);
        // 0 是合法值（Control Center 滑到最左 / 性能模式）。
        let data = xsettings_buffer("DTK/WindowRadius", 0);
        assert_eq!(parse_xsettings_int(&data, "DTK/WindowRadius"), Some(0));
    }

    #[test]
    fn handles_string_before_target_integer() {
        let mut data = Vec::new();
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&2u32.to_le_bytes()); // count = 2
        // 第一项：String "abc"（3 字节 + 1 补位）
        data.push(1);
        data.push(0);
        data.extend_from_slice(&3u16.to_le_bytes());
        data.extend_from_slice(b"abc");
        data.push(0);
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&3u32.to_le_bytes());
        data.extend_from_slice(b"abc");
        data.push(0);
        // 第二项：Integer DTK/WindowRadius = 6
        data.push(0);
        data.push(0);
        data.extend_from_slice(&16u16.to_le_bytes());
        data.extend_from_slice(b"DTK/WindowRadius");
        data.extend_from_slice(&2u32.to_le_bytes());
        data.extend_from_slice(&6i32.to_le_bytes());
        assert_eq!(parse_xsettings_int(&data, "DTK/WindowRadius"), Some(6));
    }

    #[test]
    fn rejects_truncated_buffers() {
        let data = xsettings_buffer("DTK/WindowRadius", 18);
        for len in 0..data.len() {
            let _ = parse_xsettings_int(&data[..len], "DTK/WindowRadius");
        }
    }
}
