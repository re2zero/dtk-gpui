//! 顶窗圆角：X11 XShape 窗口形状 + 系统圆角设置（对齐 DTK DXcb 的 `windowRadius`）。
//!
//! 背景：gpui-pre 0.3.14 的 [`ContentMask`] 只有矩形 `bounds`，没有圆角字段
//! ——`rounded()` + `overflow_hidden()` 只能把子元素裁到矩形。窗口壳的圆角
//! 背景由 `WindowFrame` 自己画成圆角 quad，但标题栏/窗口按钮这些子视图仍会
//! 在四角画出方形底色，结果就是"方形窗口里画了一道圆角线"。
//!
//! DTK 在 X11 上不靠客户端裁子元素：DXcb 把 `windowRadius` 变成
//! `QPainterPath` 再调 `xcb_shape_mask`，由 X 服务端/合成器把**整窗**裁成
//! 圆角（本机 `libdxcb.so` 的导入表里可直接看到 `xcb_shape_mask` /
//! `xcb_shape_rectangles`）。本模块用同一机制：
//!
//! 1. 圆角矩形按行分解成 1px 高矩形（1 bit 形状，等价 QRegion 扫描线）；
//! 2. 同时设置 `ShapeBounding`（可见区域）与 `ShapeInput`（命中区域，
//!    角外点击穿透到下层窗口，与 DXcb 的 `setShapePath(input, bounding)` 一致）；
//! 3. **始终**保留形状：最大化/全屏时用整窗矩形（radius 0），与 DXcb
//!    `addRoundedRect(rect, 0, 0)` 的行为一致，不做"撤销形状"（避免合成器
//!    把无 shape 误判成空区域）。
//!
//! 圆角值来源与 DTK 一致：XSettings `DTK/WindowRadius`（Control Center 可调；
//! `DXCBPlatformInterface::windowRadius(int)` 反汇编确认它读的正是这个键），
//! 上限 18（chameleon `qMin(theme->windowRadius(), 18)`）。没有合成器时
//! （DDE 性能模式/关闭窗口特效）返回 0 = 方角——DXcb 在没有合成器时会回退到
//! 不带圆角的服务端装饰。设置变化由一个低频后台探测（500ms）发现并触发
//! 重绘，与 DTK 的 `windowRadiusChanged` 实时刷新等价。
//!
//! 另外，顶窗几何变化（最大化/还原/resize）后会在过渡结束时补一帧
//! （[`schedule_settle_repaint`]）：在 ARGB + NVIDIA + kwin 上出现过最大化
//! 后窗口只剩透明缓冲、直到下一次输入才重绘的现象；补一帧保证新尺寸的完整
//! 帧一定被呈现，也保证形状/布局按最终 viewport 再同步一次。

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use gpui_kit::{App, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::connection::Connection;
use x11rb::protocol::shape::{self, SK, SO};
use x11rb::protocol::xproto::{AtomEnum, ClipOrdering, Rectangle};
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

/// 一个 X11 顶窗最近一次成功应用的形状参数（设备像素）。
#[derive(Clone, Copy, PartialEq, Eq)]
struct Applied {
    width: u32,
    height: u32,
    radius: u16,
}

#[derive(Default)]
struct ShapeState {
    conn: Option<RustConnection>,
    applied: HashMap<u32, Applied>,
}

thread_local! {
    /// gpui 的 X11 渲染在主线程；X 连接与形状缓存都按线程持有。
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
                // 新圆角重绘，并同步窗口形状。
                cx.refresh();
            }
            cx.background_executor()
                .timer(RADIUS_POLL_INTERVAL)
                .await;
        }
    })
    .detach();
}

/// 把窗口裁剪成圆角矩形（顶窗壳用），返回本次是否更新了窗口形状。
///
/// `radius` 是逻辑像素（0 = 方角）；内部按窗口 scale factor 换成设备像素。
/// 形状由 XShape 设置在**顶层窗口**上，与 DTK DXcb 的 `xcb_shape_mask` 同机制：
/// gpui-pre 的 `ContentMask` 没有圆角，子视图的方形底色只能靠服务端裁掉。
///
/// 幂等且廉价：同一窗口的几何与圆角未变化时直接返回，不发 X 请求。
/// 返回值表示"几何/圆角变化且形状已成功应用"，调用方据此安排过渡后的补帧。
/// 非 X11 平台（Wayland/macOS）是空操作，返回 false。
pub fn sync_window_radius(window: &Window, radius: f64) -> bool {
    let Some(x_window) = x11_window_id(window) else {
        return false;
    };
    // 设备像素尺寸按 gpui 自己的算法（`to_device_pixels`：
    // round(logical × scale)，f32 运算）从 viewport 复算，而不是在另一条 X
    // 连接上 get_geometry——跨连接的请求没有顺序保证，resize 后可能读到旧
    // 尺寸并把错误形状缓存下来。viewport 滞后一帧时也只是晚一帧修正。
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
        if state.applied.get(&x_window) == Some(&wanted) {
            return false;
        }
        let Some(conn) = connection(&mut state) else {
            return false;
        };
        match apply_shape(
            conn,
            x_window,
            device_w as u16,
            device_h as u16,
            wanted.radius,
        ) {
            Ok(()) => {
                state.applied.insert(x_window, wanted);
                true
            }
            Err(err) => {
                log::warn!("x11: 设置窗口圆角形状失败（{err}），保持方角");
                false
            }
        }
    })
}

/// 顶窗几何变化后补一帧（最大化/还原/resize 的收尾重绘）。
///
/// gpui 的 resize 回调会请求一次重绘，但真实桌面（ARGB + NVIDIA + kwin）上
/// 出现过最大化后窗口只剩透明缓冲、直到下一次输入才重绘的情况：服务端已经换
/// 了新尺寸，最后一帧却没有上屏。这里在过渡结束后（150ms）刷新一次所有窗口，
/// 确保新尺寸的完整帧被呈现，同时让 `WindowFrame` 按最终 viewport 再同步一次
/// 窗口形状。连续 resize 只排队一次，避免每帧都补。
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

fn connection(state: &mut ShapeState) -> Option<&RustConnection> {
    if state.conn.is_none() {
        match x11rb::connect(None) {
            Ok((conn, _screen)) => state.conn = Some(conn),
            Err(err) => {
                log::warn!("x11: 无法建立 X 连接设置窗口圆角（{err}）");
                return None;
            }
        }
    }
    state.conn.as_ref()
}

fn apply_shape(
    conn: &RustConnection,
    x_window: u32,
    width: u16,
    height: u16,
    radius_dev: u16,
) -> Result<(), x11rb::errors::ConnectionError> {
    let rects = rounded_rect_rectangles(width, height, radius_dev);
    if rects.is_empty() {
        return Ok(());
    }
    shape::rectangles(
        conn,
        SO::SET,
        SK::BOUNDING,
        ClipOrdering::UNSORTED,
        x_window,
        0,
        0,
        &rects,
    )?;
    shape::rectangles(
        conn,
        SO::SET,
        SK::INPUT,
        ClipOrdering::UNSORTED,
        x_window,
        0,
        0,
        &rects,
    )?;
    conn.flush()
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

// ---------------------------------------------------------------------------
// 圆角矩形 → XShape 区域
// ---------------------------------------------------------------------------

/// 圆角矩形 → 逐行 1px 矩形（XShape 区域）。
///
/// 与 gpui-pre Wayland 后端的 `add_rounded_rect`、Qt `QRegion(QPainterPath)`
/// 的扫描线语义一致：每行取圆弧在该行的内缩，覆盖窗口可见区域一次。
/// `radius = 0` 时退化成单个整窗矩形（最大化/全屏仍保留显式形状）。
pub(crate) fn rounded_rect_rectangles(width: u16, height: u16, radius: u16) -> Vec<Rectangle> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let radius = u32::from(radius)
        .min(u32::from(width) / 2)
        .min(u32::from(height) / 2);
    if radius == 0 {
        return vec![rect(0, 0, u32::from(width), u32::from(height))];
    }

    let mut rects = Vec::with_capacity((radius * 2 + 1) as usize);
    for row in 0..radius {
        if let Some(rect) = row_rect(width, radius, row, row) {
            rects.push(rect);
        }
    }
    // 上下两段圆弧之间是整宽直边。
    let middle_height = u32::from(height) - radius * 2;
    if middle_height > 0 {
        rects.push(rect(0, radius, u32::from(width), middle_height));
    }
    for row in 0..radius {
        // 底行与顶行关于窗口中线镜像。
        let y = u32::from(height) - 1 - row;
        if let Some(rect) = row_rect(width, radius, row, y) {
            rects.push(rect);
        }
    }
    rects
}

/// 圆弧第 `row` 行在高度 `y` 处的 1px 矩形；行的可用宽度为 0 时省略。
fn row_rect(width: u16, radius: u32, row: u32, y: u32) -> Option<Rectangle> {
    let inset = corner_inset(radius, row);
    let row_width = u32::from(width) - inset * 2;
    (row_width > 0).then(|| rect(inset, y, row_width, 1))
}

/// 半径 `radius` 的圆弧在第 `row` 行（自圆角边起算）的内缩像素。
fn corner_inset(radius: u32, row: u32) -> u32 {
    debug_assert!(row < radius);
    let r = f64::from(radius);
    let y = r - (f64::from(row) + 0.5);
    let x = (r * r - y * y).max(0.0).sqrt();
    (r - x - 0.5).ceil().max(0.0) as u32
}

fn rect(x: u32, y: u32, width: u32, height: u32) -> Rectangle {
    Rectangle {
        x: x.min(i16::MAX as u32) as i16,
        y: y.min(i16::MAX as u32) as i16,
        width: width.min(u32::from(u16::MAX)) as u16,
        height: height.min(u32::from(u16::MAX)) as u16,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 把矩形集合画进 w×h 画布，返回每个像素被覆盖的次数。
    fn coverage(rects: &[Rectangle], w: u16, h: u16) -> Vec<u32> {
        let mut cover = vec![0u32; usize::from(w) * usize::from(h)];
        for r in rects {
            for y in r.y..r.y + r.height as i16 {
                for x in r.x..r.x + r.width as i16 {
                    let idx = usize::from(y as u16) * usize::from(w) + usize::from(x as u16);
                    cover[idx] += 1;
                }
            }
        }
        cover
    }

    #[test]
    fn zero_radius_is_single_full_rect() {
        // 最大化/全屏：显式整窗矩形，而不是撤销形状。
        let rects = rounded_rect_rectangles(800, 600, 0);
        assert_eq!(rects.len(), 1);
        let r = &rects[0];
        assert_eq!((r.x, r.y, r.width, r.height), (0, 0, 800, 600));
    }

    #[test]
    fn rounded_rect_covers_every_inside_pixel_exactly_once() {
        let (w, h, r) = (100u16, 60u16, 12u16);
        let rects = rounded_rect_rectangles(w, h, r);
        let cover = coverage(&rects, w, h);
        assert!(cover.iter().all(|&c| c <= 1), "圆角区域不能重叠");
        // 每一行的覆盖区间 = [corner_inset, w - corner_inset)；角外（弧外）
        // 的像素必须保持未覆盖，否则窗口角落会被画上棋盘状残片。
        for row in 0..h {
            let radius = u32::from(r);
            let inset = if row < r {
                corner_inset(radius, u32::from(row))
            } else if u32::from(row) >= u32::from(h) - radius {
                corner_inset(radius, u32::from(h - 1 - row))
            } else {
                0
            };
            for x in 0..w {
                let expected = u32::from(x) >= inset && u32::from(x) < u32::from(w) - inset;
                let got = cover[usize::from(row) * usize::from(w) + usize::from(x)] == 1;
                assert_eq!(got, expected, "row={row} x={x} inset={inset}");
            }
        }
    }

    #[test]
    fn corner_rows_are_inset_and_middle_is_full_width() {
        let (w, h, r) = (100u16, 60u16, 12u16);
        let rects = rounded_rect_rectangles(w, h, r);
        // 首行两端各缩进，中间整宽。
        let top = &rects[0];
        assert!(top.x > 0 && top.width < w);
        assert!(rects.iter().any(|x| x.y == r as i16 && x.x == 0 && x.width == w));
        // 四角对称。
        for row in 0..r {
            let inset = corner_inset(u32::from(r), u32::from(row));
            let top_row = rects.iter().find(|x| x.y == row as i16).unwrap();
            let bottom_row = rects
                .iter()
                .find(|x| x.y == (h - 1 - row as u16) as i16)
                .unwrap();
            assert_eq!(top_row.x, inset as i16);
            assert_eq!(bottom_row.x, inset as i16);
            assert_eq!(top_row.width, bottom_row.width);
        }
    }

    #[test]
    fn radius_clamps_to_half_of_the_smaller_side() {
        // 高 20、半径 12 → 实际半径 10，上下圆弧相接，不能出现负高度。
        let (w, h) = (40u16, 20u16);
        let rects = rounded_rect_rectangles(w, h, 12);
        let cover = coverage(&rects, w, h);
        assert!(cover.iter().all(|&c| c <= 1), "圆弧相接也不能重叠");
        assert!(rects.iter().all(|r| r.height > 0));
        // 中线处两段圆弧的行宽按半径 10 计算（首行内缩 7：ceil(10 − √(10²−9.5²) − 0.5)）。
        assert_eq!(corner_inset(10, 0), 7);
    }

    #[test]
    fn empty_size_yields_no_shape() {
        assert!(rounded_rect_rectangles(0, 100, 12).is_empty());
        assert!(rounded_rect_rectangles(100, 0, 12).is_empty());
    }

    #[test]
    fn corner_inset_shrinks_with_depth() {
        let r = 12;
        let mut prev = u32::MAX;
        for row in 0..r {
            let inset = corner_inset(r, row);
            assert!(inset <= prev, "圆弧内缩应随行号单调不增");
            prev = inset;
        }
    }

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
