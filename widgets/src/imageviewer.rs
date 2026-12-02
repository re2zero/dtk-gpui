//! DImageViewer（T18/T47）——QGraphicsView 图片浏览控件的 GPUI 移植。
//!
//! 真值来源：`dtkwidget/src/widgets/dimageviewer.cpp` +
//! `private/dimagevieweritems.cpp` + 本机 DTK 6.7 oracle 实测（探针
//! `tools/probe/t47_imageviewer.cpp`：collections 页同构布局，550×350 视口、
//! Base 色视口底；golden 视口区域与探针 grab 逐像素 0 差）。
//!
//! 渲染（T47 校准）：**Qt 的采样是最近邻**——`DGraphicsPixmapItem::paint`
//! 在 `transform.m11() < 1` 时用 `QPixmap::transformed(ts, FastTransformation)`
//! 把整图预缩放到设备像素尺寸（`transformationMode()` 默认 Fast），再
//! 1:1 绘制；scale ≥ 1 与旋转态由 painter 变换直接最近邻采样。实测拟合
//! （`view-fit` 550×318 @(0,15)）：最近邻 mean|Δ|0.14、双线性 2.8–5.5，
//! GPU 双线性/无 mipmap 的原实现 5.5（10.9% 超阈）→ 本实现改为
//! **CPU 最近邻预缩放**（采样相位 `floor((dst+0.5)*src/dst)`，与 Qt
//! `QPixmap::transformed` 逐像素一致），按目标设备像素尺寸缓存。
//!
//! 几何（T47）：QGraphicsView 的居中/滚动平移落在整数设备像素上
//! （`centerOn` → 整数 scrollbar → `updateScroll` 里 `qint64(-indent)` 截断），
//! 故显示原点按设备像素**截断**（550×350 fit：理想 y=15.79 → Qt 实测 15）。
//!
//! 行为规格：
//! - **autoFitImage**：图片（原始 contentImage，按旋转后尺寸；裁剪后仍用
//!   原始尺寸——C++ 怪癖）`width >= viewport_w || height > viewport_h`
//!   时 fitToWidget，否则 1:1（宽度用 `>=`、高度用 `>` 是 C++ 原样怪癖，
//!   `auto_fit_is_widget` 保留）；fit 缩放按**当前内容**（裁剪后）尺寸算。
//! - **fitToWidget**：scale = min(vw/iw, vh/ih)，复位平移——但目标缩放与
//!   当前相等时（qFuzzyCompare）只改 fitFlag、**不复位平移**（C++ 早退怪癖）。
//! - **fitNormalSize**：scale = 1（同样的早退怪癖）。
//! - **scale 限幅** [0.02, 20]（MIN_SCALE_FACTOR / MAX_SCALE_FACTOR）。
//! - **滚轮缩放**：factor = 1.2^(angleDelta/240)（QWheelEvent angleDelta，
//!   一格 120 → 1.2^0.5≈1.095），锚点 = 鼠标下的图像点保持不动
//!   （scaleAtPoint：mapToScene→scaleImage→反算 centerOn）。gpui 无
//!   ScrollDelta 角度：X11 一格 = Lines(3)（gpui-fast-linux SCROLL_LINES=3），
//!   1 行 = 120/3 角度；Pixels 按 1px=1 角度换算。
//! - **拖动平移**：ScrollHandDrag，图片大于视口时可拖，平移量按视口边界
//!   clamp（QGraphicsView 场景滚动等价）。
//! - **旋转**：±90°（rotateClockwise/rotateCounterclockwise，mod 360），旋转后
//!   重新 autoFit（判定用原始尺寸、缩放用旋转后尺寸）；90/270 交换宽高。
//! - **裁剪**：beginCropImage 进入裁剪态（拖出裁剪框），endCropImage 应用
//!   裁剪并复位旋转；**endCrop 后保持当前缩放**（C++ 不调 autoFitImage），
//!   resetCropImage 恢复原图（保留旋转；示例的「复位」= resetRotateAngle +
//!   resetCropImage）。C++ 的裁剪矩形保存在 proxyItem 未旋转坐标系，本基础
//!   版按当前显示方向裁剪（视觉结果一致，提交后旋转角归 0；DTK 裁剪手柄/
//!   比例锁定不复刻）。
//! - **视口背景**：Base（QAbstractScrollArea viewport 角色），图片缺省居中。
//!
//! 动图（T8）：GIF 由 `set_gif_bytes` 解码为整帧序列（image crate 已处理
//! disposal 合成），`start_gif_animation` / `sync_gif_playing` 按帧延迟推进；
//! 页面不可见时停表，裁剪时暂停（裁剪只作用于当前帧）。
//!
//! 未实现：触摸捏合手势、双指旋转动画、SVG 内容项（上游 DGraphicsSVGItem）；
//! `set_image` 只接静态位图。

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    div, img, px, App, CursorStyle, ElementId, Entity, IntoElement, MouseButton, RenderImage,
    RenderOnce, Window,
};

use image::{AnimationDecoder as _, RgbaImage};
use theme::ActiveDtkTheme;

// ---------------------------------------------------------------------------
// 规格常量（dimageviewer.cpp）
// ---------------------------------------------------------------------------

/// 最小缩放（MIN_SCALE_FACTOR）。
pub const MIN_SCALE_FACTOR: f64 = 0.02;
/// 最大缩放（MAX_SCALE_FACTOR）。
pub const MAX_SCALE_FACTOR: f64 = 20.0;
/// 滚轮缩放底数（scaleAtPoint：qPow(1.2, angleDelta/240)）。
pub const WHEEL_ZOOM_BASE: f64 = 1.2;
/// 滚轮缩放分母（angleDelta 240 为 2 格，240/120 = 2）。
pub const WHEEL_ANGLE_DIVISOR: f64 = 240.0;
/// QWheelEvent 一格的角度增量。
pub const WHEEL_ANGLE_PER_NOTCH: f64 = 120.0;
/// gpui X11 后端一格滚轮 = `ScrollDelta::Lines(3)`（gpui-fast-linux
/// `SCROLL_LINES = 3.0`）→ 1 行对应的角度 = 120/3（T47 实测：按 120/行
/// 会把滚轮缩放放大 3 倍，两格 1.2^3 而非 1.2^1）。
pub const WHEEL_ANGLE_PER_LINE: f64 = WHEEL_ANGLE_PER_NOTCH / 3.0;
/// collections 示例中的 DImageViewer 视口尺寸。
pub const VIEWER_DEFAULT_WIDTH: f64 = 550.0;
/// collections 示例中的 DImageViewer 视口尺寸。
pub const VIEWER_DEFAULT_HEIGHT: f64 = 350.0;
/// 裁剪遮罩透明度（自定；DTK crop item 未定义像素值，取常用 30%）。
pub const CROP_MASK_ALPHA: f32 = 0.3;

// ---------------------------------------------------------------------------
// 真值纯函数（单测锚点）
// ---------------------------------------------------------------------------

/// 适配模式（dimageviewer_p.h `FitFlag` + public API）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitMode {
    /// autoFitImage：按图片/视口尺寸自动在 1:1 与 fitToWidget 间选择。
    Auto,
    /// fitNormalSize：1:1。
    NormalSize,
    /// fitToWidget：缩放至完整可见。
    FitWidget,
    /// 滚轮缩放后：使用显式 scale。
    Unfit,
}

/// 矩形（图像/视口坐标，单位 px）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ImageRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl ImageRect {
    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// 缩放限幅（validScaleFactor）。
pub fn clamp_scale(scale: f64) -> f64 {
    scale.clamp(MIN_SCALE_FACTOR, MAX_SCALE_FACTOR)
}

/// fitToWidget 缩放（widgetRelativeScale：按宽/高比例取小）。
pub fn fit_scale(image_w: f64, image_h: f64, view_w: f64, view_h: f64) -> f64 {
    if image_w <= 0.0 || image_h <= 0.0 || view_w <= 0.0 || view_h <= 0.0 {
        return 1.0;
    }
    clamp_scale((view_w / image_w).min(view_h / image_h))
}

/// autoFitImage 的判定（C++：`width >= vw || height > vh`）。
pub fn auto_fit_is_widget(image_w: f64, image_h: f64, view_w: f64, view_h: f64) -> bool {
    view_w > 0.0 && view_h > 0.0 && (image_w >= view_w || image_h > view_h)
}

/// 当前生效缩放（Auto 时按尺寸判定后取 fit 或 1）。
pub fn effective_scale(
    fit: FitMode,
    scale: f64,
    image_w: f64,
    image_h: f64,
    view_w: f64,
    view_h: f64,
) -> f64 {
    match fit {
        FitMode::Auto => {
            if auto_fit_is_widget(image_w, image_h, view_w, view_h) {
                fit_scale(image_w, image_h, view_w, view_h)
            } else {
                1.0
            }
        }
        FitMode::NormalSize => 1.0,
        FitMode::FitWidget => fit_scale(image_w, image_h, view_w, view_h),
        FitMode::Unfit => clamp_scale(scale),
    }
}

/// 旋转后尺寸（90/270 交换宽高）。
pub fn rotated_dims(w: f64, h: f64, rotation: i32) -> (f64, f64) {
    let r = rotation.rem_euclid(360);
    if r == 90 || r == 270 {
        (h, w)
    } else {
        (w, h)
    }
}

/// 下一个旋转角（rotateClockwise/rotateCounterclockwise）。
pub fn next_rotation(rotation: i32, clockwise: bool) -> i32 {
    if clockwise {
        (rotation + 90).rem_euclid(360)
    } else {
        (rotation - 90).rem_euclid(360)
    }
}

/// 平移限幅：图片小于视口时居中（pan=0），否则限制在 ±(显示尺寸-视口)/2。
pub fn clamp_pan(
    pan: (f64, f64),
    image_w: f64,
    image_h: f64,
    view_w: f64,
    view_h: f64,
    scale: f64,
) -> (f64, f64) {
    let (dw, dh) = (image_w * scale, image_h * scale);
    let mx = ((dw - view_w) / 2.0).max(0.0);
    let my = ((dh - view_h) / 2.0).max(0.0);
    (pan.0.clamp(-mx, mx), pan.1.clamp(-my, my))
}

/// 图像显示矩形（视口坐标）：居中 + 平移。
pub fn display_rect(
    image_w: f64,
    image_h: f64,
    view_w: f64,
    view_h: f64,
    scale: f64,
    pan: (f64, f64),
) -> ImageRect {
    let (dw, dh) = (image_w * scale, image_h * scale);
    ImageRect {
        x: (view_w - dw) / 2.0 + pan.0,
        y: (view_h - dh) / 2.0 + pan.1,
        w: dw,
        h: dh,
    }
}

/// 滚轮缩放倍数（qPow(1.2, angleDelta/240)）。
pub fn wheel_zoom_factor(angle_delta: f64) -> f64 {
    WHEEL_ZOOM_BASE.powf(angle_delta / WHEEL_ANGLE_DIVISOR)
}

/// gpui ScrollDelta::Lines → QWheelEvent angleDelta（1 行 = 40°）。
pub fn lines_to_angle(lines: f64) -> f64 {
    lines * WHEEL_ANGLE_PER_LINE
}

/// 显示原点吸附到**整数逻辑像素**（QGraphicsView 的 scrollbar 平移是 int）。
/// 两条路径（t47 探针实测）：
/// - 图片在该轴大于视口（滚动路径）：`centerOn` → `qRound`（fit→0.5789 时
///   理想 -79.8 → Qt dx=-80）；
/// - 图片放得下（居中路径）：`leftIndent = view/2(整数除) - (0+img)/2`，
///   再 `qint64(-indent)` 截断 = `floor(indent)`（fit 550×350：15.79→15；
///   551×351 的 15.5→15）。尺寸不吸附。
pub fn snap_origin(rect: ImageRect, view_w: f64, view_h: f64) -> ImageRect {
    let snap = |v: f64, view: f64, img: f64| {
        if img > view {
            v.round()
        } else {
            ((view as i64 / 2) as f64 - img / 2.0).floor()
        }
    };
    ImageRect {
        x: snap(rect.x, view_w, rect.w),
        y: snap(rect.y, view_h, rect.h),
        w: rect.w,
        h: rect.h,
    }
}

/// 最近邻预缩放（T47）：Qt `DGraphicsPixmapItem` 的下采样走
/// `QPixmap::transformed(ts, FastTransformation)`（最近邻，缓存按 m11），
/// 上采样/旋转走 painter 变换的最近邻采样——两者等价于「按目标设备像素
/// 尺寸做一次最近邻重采样」。
///
/// 采样下标按 Qt raster `fetchTransformed_fetcher` 的定点公式（探针对
/// `QPixmap::transformed` 逐像素反解，12870 个唯一样本全部命中）：
/// `fdx = (int)(inv * 65536)`、`fx0 = (int)(inv * 0.5 * 65536)`、
/// `sx = (fx0 + x*fdx) >> 16`（inv = src/dst）。定点截断会让个别列比
/// 「floor((x+0.5)*inv)」左偏 1（fit 550/1140：0.3% 像素），必须照抄。
pub fn resize_nearest(img: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let (sw, sh) = img.dimensions();
    let (w, h) = (w.max(1), h.max(1));
    if sw == w && sh == h {
        return img.clone();
    }
    let inv_x = sw as f64 / w as f64;
    let inv_y = sh as f64 / h as f64;
    // Qt 的 (int) 转换 = 朝零截断。
    let fdx = (inv_x * 65536.0) as i64;
    let fdy = (inv_y * 65536.0) as i64;
    let fx0 = (inv_x * 0.5 * 65536.0) as i64;
    let fy0 = (inv_y * 0.5 * 65536.0) as i64;
    let max_x = i64::from(sw.saturating_sub(1));
    let max_y = i64::from(sh.saturating_sub(1));
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        let sy = ((fy0 + i64::from(y) * fdy) >> 16).clamp(0, max_y) as u32;
        for x in 0..w {
            let sx = ((fx0 + i64::from(x) * fdx) >> 16).clamp(0, max_x) as u32;
            out.put_pixel(x, y, *img.get_pixel(sx, sy));
        }
    }
    out
}

/// 以视口内锚点缩放后的平移量：保持锚点下的图像点不动（scaleAtPoint）。
/// `rect` 是缩放前的显示矩形——Qt 的 mapToScene 走整数平移的 viewport
/// 变换，调用方应传 `image_rect()`（已按设备像素截断）而不是未吸附值。
#[allow(clippy::too_many_arguments)]
pub fn zoom_pan_from_rect(
    anchor: (f64, f64),
    rect: ImageRect,
    image_w: f64,
    image_h: f64,
    view_w: f64,
    view_h: f64,
    scale_old: f64,
    scale_new: f64,
) -> (f64, f64) {
    if scale_old <= 0.0 || scale_new <= 0.0 {
        return (0.0, 0.0);
    }
    // 锚点下的图像坐标（未限幅，允许在图片外）。
    let p = (
        (anchor.0 - rect.x) / scale_old,
        (anchor.1 - rect.y) / scale_old,
    );
    let (dw, dh) = (image_w * scale_new, image_h * scale_new);
    let new_pan = (
        anchor.0 - p.0 * scale_new - (view_w - dw) / 2.0,
        anchor.1 - p.1 * scale_new - (view_h - dh) / 2.0,
    );
    clamp_pan(new_pan, image_w, image_h, view_w, view_h, scale_new)
}

/// 便利入口：传居中平移（内部换算未吸附显示矩形，保留给单测/外部调用）。
#[allow(clippy::too_many_arguments)]
pub fn zoom_pan(
    anchor: (f64, f64),
    pan: (f64, f64),
    image_w: f64,
    image_h: f64,
    view_w: f64,
    view_h: f64,
    scale_old: f64,
    scale_new: f64,
) -> (f64, f64) {
    if scale_old <= 0.0 || scale_new <= 0.0 {
        return pan;
    }
    let rect = display_rect(image_w, image_h, view_w, view_h, scale_old, pan);
    zoom_pan_from_rect(
        anchor, rect, image_w, image_h, view_w, view_h, scale_old, scale_new,
    )
}

/// 拖拽两点得到规范化裁剪矩形。
pub fn normalize_crop_rect(a: (f64, f64), b: (f64, f64)) -> ImageRect {
    let x = a.0.min(b.0);
    let y = a.1.min(b.1);
    ImageRect {
        x,
        y,
        w: (a.0 - b.0).abs(),
        h: (a.1 - b.1).abs(),
    }
}

/// 裁剪矩形 → 图像像素（floor 左/上、ceil 右/下，clamp 到图像内）。
/// 返回 (x, y, w, h)；无效/过小返回 None。
pub fn crop_pixels(rect: ImageRect, image_w: u32, image_h: u32) -> Option<(u32, u32, u32, u32)> {
    if image_w == 0 || image_h == 0 || rect.w < 1.0 || rect.h < 1.0 {
        return None;
    }
    let x0 = rect.x.floor().max(0.0) as u32;
    let y0 = rect.y.floor().max(0.0) as u32;
    let x1 = (rect.right().ceil().max(0.0) as u32).min(image_w);
    let y1 = (rect.bottom().ceil().max(0.0) as u32).min(image_h);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some((x0, y0, x1 - x0, y1 - y0))
}

// ---------------------------------------------------------------------------
// GIF 动图（T8）
// ---------------------------------------------------------------------------

/// GIF 帧延迟下限：过小延迟会让逐帧重绘占满 CPU。
pub const GIF_MIN_DELAY_MS: u64 = 20;
/// 0 / 非法延迟按 100ms 处理（浏览器对 `delay<=10ms` 的惯例）。
pub const GIF_ZERO_DELAY_MS: u64 = 100;
/// 单帧延迟上限：避免异常 GIF 长时间不刷新。
pub const GIF_MAX_DELAY_MS: u64 = 1000;

/// 解码后的 GIF 动画。
///
/// image 0.25 的 `GifDecoder` 已按 disposal 规则把每帧合成为整幅 canvas
/// （`Frame::buffer()` 与逻辑屏幕同尺寸、left/top 归零），这里不再二次合成。
#[derive(Clone, Debug)]
pub struct GifAnimation {
    frames: Vec<GifFrame>,
    /// 循环次数；0 = 无限（Netscape 扩展语义）。
    loop_count: u32,
}

#[derive(Clone, Debug)]
struct GifFrame {
    image: RgbaImage,
    delay_ms: u64,
}

/// 解码 GIF 字节流 → `(整帧 RGBA, 帧延迟 ms)` 列表 + 循环次数（0 = 无限）。
pub fn decode_gif(bytes: &[u8]) -> Result<(Vec<(RgbaImage, u64)>, u32), String> {
    use std::io::Cursor;

    let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(bytes))
        .map_err(|e| format!("GIF 解码失败：{e}"))?;
    let loop_count = match decoder.loop_count() {
        image::metadata::LoopCount::Infinite => 0,
        image::metadata::LoopCount::Finite(n) => n.get(),
    };
    let frames = decoder
        .into_frames()
        .collect_frames()
        .map_err(|e| format!("GIF 帧解码失败：{e}"))?;
    let frames = frames
        .into_iter()
        .map(|frame| {
            let delay = gif_delay_ms(frame.delay());
            (frame.into_buffer(), delay)
        })
        .collect();
    Ok((frames, loop_count))
}

/// GIF 延迟增量 → 毫秒：0/非法按 100ms，其余钳在 20..=1000ms。
fn gif_delay_ms(delay: image::Delay) -> u64 {
    let (numer, denom) = delay.numer_denom_ms();
    if denom == 0 || numer == 0 {
        return GIF_ZERO_DELAY_MS;
    }
    let ms = f64::from(numer) / f64::from(denom);
    if ms <= 0.0 {
        GIF_ZERO_DELAY_MS
    } else {
        normalize_gif_delay_ms(ms.round() as u64)
    }
}

/// 调用方直接给毫秒时的归一化：0 按 100ms，其余钳在 20..=1000ms。
///
/// `decode_gif` 已经归一化；`set_gif_frames` 的公开入口也必须走同一规则，
/// 否则 0ms 会让定时器空转（边界：调用方自有解码器）。
fn normalize_gif_delay_ms(delay_ms: u64) -> u64 {
    if delay_ms == 0 {
        GIF_ZERO_DELAY_MS
    } else {
        delay_ms.clamp(GIF_MIN_DELAY_MS, GIF_MAX_DELAY_MS)
    }
}

// ---------------------------------------------------------------------------
// 状态
// ---------------------------------------------------------------------------

/// DImageViewer 状态（调用方以 `cx.new` 持有）。
///
/// 图片内容与显示参数都在这里；组件 [`ImageViewer`] 只负责绘制和事件转发。
pub struct ImageViewerState {
    /// 未经裁剪的原始位图（resetCropImage 用）。
    original: Option<RgbaImage>,
    /// 当前内容（可能已裁剪；旋转在渲染时应用）。
    content: Option<RgbaImage>,
    rotation: i32,
    fit: FitMode,
    /// Unfit 时的显式缩放。
    scale: f64,
    /// 相对居中的平移（视口 px）。
    pan: (f64, f64),
    /// 裁剪态（beginCropImage 后）。
    crop_mode: bool,
    /// 已确定的裁剪框（当前显示方向、图像像素坐标）。
    crop: Option<ImageRect>,
    crop_start: Option<(f64, f64)>,
    pan_drag: Option<(f64, f64)>,
    /// 视口尺寸/窗口原点/设备缩放（prepaint 写入；事件坐标换算与绘制用）。
    viewport: (f64, f64),
    origin: (f64, f64),
    dpr: f64,
    /// 旋转后的原始分辨率缓存（rotation, image）。
    rotated: Option<(i32, RgbaImage)>,
    /// 最近邻预缩放缓存（按设备像素尺寸 + 旋转）。
    scaled: Option<ScaledFrame>,
    /// GIF 动图（None = 静态图）。
    gif: Option<GifAnimation>,
    /// 当前 GIF 帧下标。
    gif_frame: usize,
    /// 已完成的循环次数（有限循环 GIF 用）。
    gif_loops: u32,
    /// GIF 播放开关（页面可见时由 sync 驱动；截图模式关闭）。
    gif_playing: bool,
    /// 播放代次：启停/换图自增，旧定时器据此退出。
    gif_epoch: u64,
}

/// 预缩放帧缓存（T47）。
struct ScaledFrame {
    w: u32,
    h: u32,
    rotation: i32,
    image: Arc<RenderImage>,
}

impl Default for ImageViewerState {
    fn default() -> Self {
        Self {
            original: None,
            content: None,
            rotation: 0,
            fit: FitMode::Auto,
            scale: 1.0,
            pan: (0.0, 0.0),
            crop_mode: false,
            crop: None,
            crop_start: None,
            pan_drag: None,
            viewport: (0.0, 0.0),
            origin: (0.0, 0.0),
            dpr: 1.0,
            rotated: None,
            scaled: None,
            gif: None,
            gif_frame: 0,
            gif_loops: 0,
            gif_playing: false,
            gif_epoch: 0,
        }
    }
}

impl ImageViewerState {
    pub fn new() -> Self {
        Self::default()
    }

    /// setImage / setFileName 的位图入口（gallery 负责解码）。
    pub fn set_image(&mut self, image: RgbaImage) {
        self.original = Some(image.clone());
        self.content = Some(image);
        self.rotation = 0;
        self.fit = FitMode::Auto;
        self.scale = 1.0;
        self.pan = (0.0, 0.0);
        self.crop_mode = false;
        self.crop = None;
        self.crop_start = None;
        self.pan_drag = None;
        // 静态图替换掉动图：停旧定时器并清空帧序列。
        self.gif = None;
        self.gif_frame = 0;
        self.gif_loops = 0;
        self.gif_playing = false;
        self.gif_epoch = self.gif_epoch.wrapping_add(1);
        self.rebuild();
    }

    /// 载入 GIF 动图（`setFileName` 的动图分支）：解码后从第 0 帧开始，
    /// 播放由 [`start_gif_animation`] / [`sync_gif_playing`] 驱动。
    /// 返回帧数。
    pub fn set_gif_bytes(&mut self, bytes: &[u8]) -> Result<usize, String> {
        let (frames, loop_count) = decode_gif(bytes)?;
        if frames.is_empty() {
            return Err("GIF 不含任何帧".into());
        }
        let count = frames.len();
        self.install_gif(frames, loop_count);
        Ok(count)
    }

    /// 直接安装已解码帧（测试/调用方自有解码器）。
    pub fn set_gif_frames(&mut self, frames: Vec<(RgbaImage, u64)>, loop_count: u32) {
        if !frames.is_empty() {
            self.install_gif(frames, loop_count);
        }
    }

    fn install_gif(&mut self, frames: Vec<(RgbaImage, u64)>, loop_count: u32) {
        let first = frames[0].0.clone();
        self.original = Some(first.clone());
        self.content = Some(first);
        self.rotation = 0;
        self.fit = FitMode::Auto;
        self.scale = 1.0;
        self.pan = (0.0, 0.0);
        self.crop_mode = false;
        self.crop = None;
        self.crop_start = None;
        self.pan_drag = None;
        self.gif = Some(GifAnimation {
            frames: frames
                .into_iter()
                .map(|(image, delay_ms)| GifFrame {
                    image,
                    delay_ms: normalize_gif_delay_ms(delay_ms),
                })
                .collect(),
            loop_count,
        });
        self.gif_frame = 0;
        self.gif_loops = 0;
        self.gif_playing = false;
        self.gif_epoch = self.gif_epoch.wrapping_add(1);
        self.rebuild();
    }

    /// 当前图是否为 GIF 动图。
    pub fn is_gif(&self) -> bool {
        self.gif.is_some()
    }

    /// GIF 总帧数（静态图为 0）。
    pub fn gif_frame_count(&self) -> usize {
        self.gif.as_ref().map(|g| g.frames.len()).unwrap_or(0)
    }

    /// 当前 GIF 帧下标（静态图为 0）。
    pub fn gif_frame_index(&self) -> usize {
        self.gif_frame
    }

    /// 当前 GIF 帧应停留的毫秒数（静态图返回 None）。
    pub fn gif_frame_delay_ms(&self) -> Option<u64> {
        let gif = self.gif.as_ref()?;
        gif.frames.get(self.gif_frame).map(|f| f.delay_ms)
    }

    /// 循环次数设置（0 = 无限）。
    pub fn gif_loop_count(&self) -> u32 {
        self.gif.as_ref().map(|g| g.loop_count).unwrap_or(0)
    }

    /// GIF 是否正在播放。
    pub fn gif_playing(&self) -> bool {
        self.gif_playing
    }

    /// 设置播放开关；返回是否发生变化（静态图/单帧 GIF 返回 false）。
    pub fn set_gif_playing(&mut self, playing: bool) -> bool {
        if self.gif.as_ref().map_or(true, |g| g.frames.len() < 2) || self.gif_playing == playing {
            return false;
        }
        self.gif_playing = playing;
        self.gif_epoch = self.gif_epoch.wrapping_add(1);
        true
    }

    /// 推进一步到下一帧（循环/有限循环在此处理）。
    ///
    /// 返回是否发生了换帧；有限循环播完后 `gif_playing` 置 false。
    /// 单帧 GIF 视为静态图：停表并返回 false，避免定时器空转。
    pub fn advance_gif_frame(&mut self) -> bool {
        let Some(gif) = self.gif.as_ref() else {
            return false;
        };
        let len = gif.frames.len();
        if len <= 1 {
            if self.gif_playing {
                self.gif_playing = false;
                self.gif_epoch = self.gif_epoch.wrapping_add(1);
            }
            return false;
        }
        let loop_count = gif.loop_count;

        if self.gif_frame + 1 >= len {
            self.gif_loops = self.gif_loops.saturating_add(1);
            if loop_count != 0 && self.gif_loops >= loop_count {
                // 有限循环播完：停在最后一帧并停表（epoch 自增让旧定时器退出）。
                self.gif_playing = false;
                self.gif_epoch = self.gif_epoch.wrapping_add(1);
                return false;
            }
            self.gif_frame = 0;
        } else {
            self.gif_frame += 1;
        }

        let Some(frame) = self
            .gif
            .as_ref()
            .and_then(|g| g.frames.get(self.gif_frame))
            .map(|f| f.image.clone())
        else {
            return false;
        };
        // 动图每帧都是完整 canvas：替换内容并让旋转/预缩放缓存失效。
        self.original = Some(frame.clone());
        self.content = Some(frame);
        self.rebuild();
        true
    }


    /// clear()：清空图片并复位。
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn has_image(&self) -> bool {
        self.content.is_some()
    }

    pub fn rotation(&self) -> i32 {
        self.rotation
    }

    pub fn fit_mode(&self) -> FitMode {
        self.fit
    }

    pub fn crop_mode(&self) -> bool {
        self.crop_mode
    }

    pub fn crop_rect(&self) -> Option<ImageRect> {
        self.crop
    }

    pub fn render_image(&self) -> Option<Arc<RenderImage>> {
        self.scaled.as_ref().map(|s| s.image.clone())
    }

    /// 原始（未裁剪）图片按当前旋转后的尺寸——C++ `autoFitImage` 用
    /// `contentImage`（setImage 时的原图）判定 fit，裁剪不清它。
    fn original_dims_rotated(&self) -> Option<(f64, f64)> {
        self.original.as_ref().map(|o| {
            let (w, h) = o.dimensions();
            rotated_dims(f64::from(w), f64::from(h), self.rotation)
        })
    }

    /// 当前内容（旋转后）尺寸。
    pub fn content_size(&self) -> (f64, f64) {
        self.content
            .as_ref()
            .map(|c| {
                let (w, h) = c.dimensions();
                rotated_dims(f64::from(w), f64::from(h), self.rotation)
            })
            .unwrap_or((0.0, 0.0))
    }

    /// 视口尺寸（prepaint 写入后可用）。
    pub fn viewport(&self) -> (f64, f64) {
        self.viewport
    }

    /// 设备像素比（prepaint 写入；默认 1.0）。
    pub fn dpr(&self) -> f64 {
        self.dpr
    }

    /// 组件 prepaint 调用的几何记录入口。
    pub fn set_bounds(&mut self, origin: (f64, f64), viewport: (f64, f64), dpr: f64) {
        self.origin = origin;
        self.viewport = viewport;
        self.dpr = if dpr > 0.0 { dpr } else { 1.0 };
    }

    /// 显式视口尺寸（测试/无 prepaint 场景）。
    pub fn set_viewport(&mut self, w: f64, h: f64) {
        self.viewport = (w, h);
    }

    /// 视口尺寸 + 设备像素比（render 每帧同步；prepaint 的 set_bounds 更精确）。
    pub fn set_viewport_dpr(&mut self, viewport: (f64, f64), dpr: f64) {
        self.viewport = viewport;
        self.dpr = if dpr > 0.0 { dpr } else { 1.0 };
    }

    /// 当前生效缩放。Auto 的 fit 判定用**原始**尺寸（C++ contentImage），
    /// fit 值用当前内容尺寸（裁剪后 sceneRect）。
    pub fn scale_factor(&self) -> f64 {
        let (vw, vh) = self.viewport;
        match self.fit {
            FitMode::Auto => {
                let (ow, oh) = self.original_dims_rotated().unwrap_or((0.0, 0.0));
                if auto_fit_is_widget(ow, oh, vw, vh) {
                    let (iw, ih) = self.content_size();
                    fit_scale(iw, ih, vw, vh)
                } else {
                    1.0
                }
            }
            other => {
                let (iw, ih) = self.content_size();
                effective_scale(other, self.scale, iw, ih, vw, vh)
            }
        }
    }

    /// 当前显示矩形（视口坐标，原点吸附到整数逻辑像素——Qt 整数平移）。
    pub fn image_rect(&self) -> ImageRect {
        let (iw, ih) = self.content_size();
        let s = self.scale_factor();
        let pan = clamp_pan(self.pan, iw, ih, self.viewport.0, self.viewport.1, s);
        snap_origin(
            display_rect(iw, ih, self.viewport.0, self.viewport.1, s, pan),
            self.viewport.0,
            self.viewport.1,
        )
    }

    /// 绘制用设备像素尺寸（round(显示尺寸 × dpr)；Qt 预缩放 pixmap 尺寸）。
    pub fn device_size(&self) -> (u32, u32) {
        let r = self.image_rect();
        (
            (r.w * self.dpr).round().max(1.0) as u32,
            (r.h * self.dpr).round().max(1.0) as u32,
        )
    }

    /// 确保预缩放帧缓存就绪（按设备像素尺寸 + 旋转），返回可绘制的图。
    pub fn ensure_scaled_image(&mut self, dev_w: u32, dev_h: u32) -> Option<Arc<RenderImage>> {
        let rotation = self.rotation;
        let need_rotate = self
            .rotated
            .as_ref()
            .map(|(r, _)| *r != rotation)
            .unwrap_or(true);
        if need_rotate {
            let content = self.content.as_ref()?;
            self.rotated = Some((rotation, rotate_image(content, rotation)));
            self.scaled = None;
        }
        if let Some(scaled) = self.scaled.as_ref()
            && scaled.w == dev_w.max(1)
            && scaled.h == dev_h.max(1)
            && scaled.rotation == rotation
        {
            return Some(scaled.image.clone());
        }
        let resized = {
            let src = &self.rotated.as_ref()?.1;
            resize_nearest(src, dev_w.max(1), dev_h.max(1))
        };
        let frame = icons::render::to_gpui_frame(image::Frame::new(resized));
        let image = Arc::new(RenderImage::new(vec![frame]));
        self.scaled = Some(ScaledFrame {
            w: dev_w.max(1),
            h: dev_h.max(1),
            rotation,
            image: image.clone(),
        });
        Some(image)
    }

    /// qFuzzyCompare 的近似判等（Qt 用相对 epsilon；这里取 1e-12 足够）。
    fn fuzzy_eq(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0)
    }

    /// fitToWidget：目标缩放与当前相等时只改 fitFlag、不复位平移（C++ 早退）。
    pub fn fit_to_widget(&mut self) {
        let (iw, ih) = self.content_size();
        let target = fit_scale(iw, ih, self.viewport.0, self.viewport.1);
        let current = self.scale_factor();
        self.fit = FitMode::FitWidget;
        if !Self::fuzzy_eq(target, current) {
            self.pan = (0.0, 0.0);
        }
    }

    /// fitNormalSize（同样的早退怪癖）。
    pub fn fit_normal_size(&mut self) {
        let current = self.scale_factor();
        self.fit = FitMode::NormalSize;
        if !Self::fuzzy_eq(1.0, current) {
            self.pan = (0.0, 0.0);
        }
    }

    /// autoFitImage：判定用原始尺寸（旋转后），fit 缩放用当前内容尺寸；
    /// 两个分支都按 fitToWidget/fitNormalSize 的早退语义复位平移。
    pub fn auto_fit_image(&mut self) {
        let (ow, oh) = match self.original_dims_rotated() {
            Some(d) => d,
            None => return,
        };
        if auto_fit_is_widget(ow, oh, self.viewport.0, self.viewport.1) {
            self.fit_to_widget();
        } else {
            self.fit_normal_size();
        }
    }

    /// rotateClockwise。
    pub fn rotate_clockwise(&mut self) {
        self.rotate(true);
    }

    /// rotateCounterclockwise。
    pub fn rotate_counterclockwise(&mut self) {
        self.rotate(false);
    }

    fn rotate(&mut self, clockwise: bool) {
        if self.content.is_none() {
            return;
        }
        self.rotation = next_rotation(self.rotation, clockwise);
        self.crop = None;
        self.crop_start = None;
        // C++ rotateClockwise：updateItemAndSceneRect → autoFitImage（判定用
        // 原始尺寸、缩放用旋转后尺寸；目标缩放与当前相等时不复位平移）。
        self.auto_fit_image();
        self.rebuild();
    }

    /// resetRotateAngle。
    pub fn reset_rotate(&mut self) {
        if self.rotation != 0 {
            self.rotation = 0;
            self.crop = None;
            self.auto_fit_image();
            self.rebuild();
        }
    }

    /// scaleImage(factor)：滚轮/程序缩放（锚点为视口坐标）。
    pub fn zoom_by(&mut self, factor: f64, anchor: (f64, f64)) {
        if self.content.is_none() {
            return;
        }
        let (iw, ih) = self.content_size();
        let (vw, vh) = self.viewport;
        let old = self.scale_factor();
        let next = clamp_scale(old * factor);
        if (next - old).abs() < f64::EPSILON {
            return;
        }
        // 用**已吸附**的显示矩形（Qt mapToScene 的整数平移）；否则居中态的
        // 亚像素 y（fit 15.79 vs Qt 15）会让逐次滚轮的锚点漂移累积。
        let rect = self.image_rect();
        self.pan = zoom_pan_from_rect(anchor, rect, iw, ih, vw, vh, old, next);
        self.scale = next;
        self.fit = FitMode::Unfit;
    }

    /// beginCropImage：进入裁剪态。
    pub fn begin_crop(&mut self) {
        if self.content.is_some() {
            // 裁剪框作用于当前帧：先暂停动图，避免框选期间画面跳动。
            self.pause_gif();
            self.crop_mode = true;
            self.crop = None;
            self.crop_start = None;
        }
    }

    /// endCropImage：把裁剪框应用到当前显示方向的内容并复位旋转。
    /// **保持当前缩放**（C++ endCropImage 不调 autoFitImage，只改 proxy rect）。
    pub fn end_crop(&mut self) {
        if !self.crop_mode {
            return;
        }
        let Some(rect) = self.crop else {
            self.crop_mode = false;
            return;
        };
        let Some(content) = self.content.as_ref() else {
            self.crop_mode = false;
            return;
        };
        let keep_scale = self.scale_factor();
        let rotated = rotate_image(content, self.rotation);
        let (w, h) = rotated.dimensions();
        if let Some((x, y, cw, ch)) = crop_pixels(rect, w, h) {
            let cropped = image::imageops::crop_imm(&rotated, x, y, cw, ch).to_image();
            self.content = Some(cropped);
        }
        self.rotation = 0;
        self.crop = None;
        self.crop_start = None;
        self.crop_mode = false;
        self.fit = FitMode::Unfit;
        self.scale = keep_scale;
        self.pan = (0.0, 0.0);
        // 裁剪只作用于当前帧：提交后停表，避免下一帧覆盖裁剪结果。
        self.pause_gif();
        self.rebuild();
    }

    /// resetCropImage：恢复原图（**保留旋转**；示例的「复位」再调
    /// resetRotateAngle 把旋转归零）。
    pub fn reset_crop(&mut self) {
        let Some(original) = self.original.clone() else {
            return;
        };
        self.content = Some(original);
        self.crop = None;
        self.crop_start = None;
        self.crop_mode = false;
        self.auto_fit_image();
        self.rebuild();
    }

    /// 复位按钮（resetRotateAngle + resetCropImage，与 collections 示例同序）。
    pub fn reset_all(&mut self) {
        self.reset_rotate();
        self.reset_crop();
    }

    /// 鼠标按下（视口坐标）：裁剪态画框，否则开始拖动平移。
    pub fn mouse_down(&mut self, local: (f64, f64), scrolling: bool) {
        if self.content.is_none() {
            return;
        }
        if self.crop_mode {
            let rect = self.image_rect();
            self.crop_start = Some(image_point(local, rect, self.scale_factor()));
            self.crop = Some(ImageRect::default());
        } else if scrolling {
            self.pan_drag = Some(local);
        }
    }

    /// 鼠标移动（视口坐标）。
    pub fn mouse_move(&mut self, local: (f64, f64)) {
        if let Some(start) = self.crop_start {
            let rect = self.image_rect();
            let scale = self.scale_factor();
            let current = image_point(local, rect, scale);
            let (iw, ih) = self.content_size();
            let a = (start.0.clamp(0.0, iw), start.1.clamp(0.0, ih));
            let b = (current.0.clamp(0.0, iw), current.1.clamp(0.0, ih));
            self.crop = Some(normalize_crop_rect(a, b));
            return;
        }
        if let Some(last) = self.pan_drag {
            let (iw, ih) = self.content_size();
            let (vw, vh) = self.viewport;
            let s = self.scale_factor();
            let next = (self.pan.0 + local.0 - last.0, self.pan.1 + local.1 - last.1);
            self.pan = clamp_pan(next, iw, ih, vw, vh, s);
            self.pan_drag = Some(local);
        }
    }

    /// 鼠标释放。
    pub fn mouse_up(&mut self) {
        self.crop_start = None;
        self.pan_drag = None;
    }

    /// 是否可拖动平移（图片显示尺寸超过视口）。
    pub fn can_pan(&self) -> bool {
        let (iw, ih) = self.content_size();
        let s = self.scale_factor();
        iw * s > self.viewport.0 + 0.5 || ih * s > self.viewport.1 + 0.5
    }

    fn rebuild(&mut self) {
        self.rotated = None;
        self.scaled = None;
    }

    /// 暂停 GIF（裁剪等破坏帧序列的操作用）。
    fn pause_gif(&mut self) {
        if self.gif_playing {
            self.gif_playing = false;
            self.gif_epoch = self.gif_epoch.wrapping_add(1);
        }
    }
}

/// 启动 GIF 播放循环（幂等：静态图/单帧 GIF/已在播放时 no-op）。
///
/// 非逐帧常驻：每次只等当前帧的延迟，播完/暂停/换图（epoch 变化）即退出。
pub fn start_gif_animation(state: &Entity<ImageViewerState>, cx: &mut App) {
    let epoch = state.update(cx, |s, cx| {
        let playable = s.gif.as_ref().is_some_and(|g| g.frames.len() >= 2);
        if !playable || s.gif_playing {
            return None;
        }
        s.gif_playing = true;
        s.gif_epoch = s.gif_epoch.wrapping_add(1);
        cx.notify();
        Some(s.gif_epoch)
    });
    let Some(epoch) = epoch else {
        return;
    };

    let state = state.clone();
    cx.spawn(async move |cx| {
        loop {
            let delay = state.update(cx, |s, _| {
                if !s.gif_playing || s.gif_epoch != epoch {
                    None
                } else {
                    s.gif_frame_delay_ms()
                }
            });
            let Some(delay) = delay else {
                break;
            };
            cx.background_executor()
                .timer(Duration::from_millis(delay))
                .await;
            let keep = state.update(cx, |s, cx| {
                if !s.gif_playing || s.gif_epoch != epoch {
                    return false;
                }
                s.advance_gif_frame();
                cx.notify();
                s.gif_playing && s.gif_epoch == epoch
            });
            if !keep {
                break;
            }
        }
    })
    .detach();
}

/// 停止 GIF 播放（幂等；帧停在当前位置）。
pub fn stop_gif_animation(state: &Entity<ImageViewerState>, cx: &mut App) {
    state.update(cx, |s, cx| {
        if s.gif_playing {
            s.gif_playing = false;
            s.gif_epoch = s.gif_epoch.wrapping_add(1);
            cx.notify();
        }
    });
}

/// 页面可见性门控：只有 ImageViewer 可见时才让 GIF 播放。
///
/// 与 `sync_water_playing` 同一手法：把动画启停绑到页面可见性，避免切页后
/// 仍在后台按帧重绘；截图模式由调用方跳过（冻结）。
pub fn sync_gif_playing(state: &Entity<ImageViewerState>, visible: bool, cx: &mut App) {
    let playing = state.read(cx).gif_playing();
    if visible && !playing {
        start_gif_animation(state, cx);
    } else if !visible && playing {
        stop_gif_animation(state, cx);
    }
}

/// 把图片按 rotation 旋转（90 顺时针）。
fn rotate_image(content: &RgbaImage, rotation: i32) -> RgbaImage {
    match rotation.rem_euclid(360) {
        90 => image::imageops::rotate90(content),
        180 => image::imageops::rotate180(content),
        270 => image::imageops::rotate270(content),
        _ => content.clone(),
    }
}

/// 视口坐标 → 图像像素坐标。
fn image_point(local: (f64, f64), rect: ImageRect, scale: f64) -> (f64, f64) {
    if scale <= 0.0 {
        return (0.0, 0.0);
    }
    ((local.0 - rect.x) / scale, (local.1 - rect.y) / scale)
}

// ---------------------------------------------------------------------------
// ImageViewer 组件
// ---------------------------------------------------------------------------

/// `DImageViewer`：图片显示/滚轮缩放/拖动平移/±90° 旋转/裁剪。
#[derive(Clone, gpui_kit::IntoElement)]
pub struct ImageViewer {
    id: ElementId,
    state: Entity<ImageViewerState>,
    width: f64,
    height: f64,
}

impl ImageViewer {
    pub fn new(id: impl Into<ElementId>, state: &Entity<ImageViewerState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            width: VIEWER_DEFAULT_WIDTH,
            height: VIEWER_DEFAULT_HEIGHT,
        }
    }

    /// 视口尺寸（默认 550×350，collections 示例值）。
    pub fn size(mut self, width: f64, height: f64) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl RenderOnce for ImageViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let id = self.id.clone();
        let state = self.state.clone();
        let (vw, vh) = (self.width, self.height);
        let dpr = f64::from(window.scale_factor()).max(1.0);

        // 视口/DPR 每帧同步（绘制与事件换算共用；prepaint 另有精确 bounds 写入）。
        state.update(cx, |s, _| s.set_viewport_dpr((vw, vh), dpr));

        let snapshot = state.read(cx);
        let scale = snapshot.scale_factor();
        let rect = snapshot.image_rect();
        let (dev_w, dev_h) = snapshot.device_size();
        let crop = snapshot.crop;
        let crop_mode = snapshot.crop_mode;
        let has_image = snapshot.has_image();
        let can_pan = snapshot.can_pan();
        let rotation = snapshot.rotation;
        drop(snapshot);
        // 最近邻预缩放（按设备像素尺寸 + 旋转缓存）——Qt 同款采样。
        let render = state.update(cx, |s, _| s.ensure_scaled_image(dev_w, dev_h));
        let draw_w = f64::from(dev_w) / dpr;
        let draw_h = f64::from(dev_h) / dpr;

        // 裁剪框（屏幕坐标）
        let crop_screen = crop.and_then(|c| {
            if c.w < 1.0 || c.h < 1.0 {
                None
            } else {
                Some(ImageRect {
                    x: rect.x + c.x * scale,
                    y: rect.y + c.y * scale,
                    w: c.w * scale,
                    h: c.h * scale,
                })
            }
        });

        let cursor = if crop_mode {
            CursorStyle::Crosshair
        } else if can_pan {
            CursorStyle::OpenHand
        } else {
            CursorStyle::Arrow
        };

        let state_down = state.clone();
        let state_move = state.clone();
        let state_up = state.clone();
        let state_canvas = state.clone();
        let state_canvas_paint = state.clone();
        let state_canvas_geo = state.clone();

        let mut viewer = div()
            .id(id.clone())
            .relative()
            .w(px(vw as f32))
            .h(px(vh as f32))
            .overflow_hidden()
            .bg(p.base().to_hsla())
            .cursor(cursor)
            .on_scroll_wheel(move |event, _window, cx| {
                let angle = match event.delta {
                    gpui_kit::ScrollDelta::Pixels(pt) => f64::from(pt.y),
                    gpui_kit::ScrollDelta::Lines(lines) => {
                        lines_to_angle(f64::from(lines.y))
                    }
                };
                if angle == 0.0 {
                    return;
                }
                let factor = wheel_zoom_factor(angle);
                state_down.update(cx, |s, cx| {
                    // Qt `scaleAtPoint(event->position().toPoint())`：锚点取整。
                    let local = (
                        (f64::from(event.position.x) - s.origin.0).round(),
                        (f64::from(event.position.y) - s.origin.1).round(),
                    );
                    s.zoom_by(factor, local);
                    cx.notify();
                });
            })
            .on_mouse_down(MouseButton::Left, move |event, _window, cx| {
                state_move.update(cx, |s, cx| {
                    let local = (
                        f64::from(event.position.x) - s.origin.0,
                        f64::from(event.position.y) - s.origin.1,
                    );
                    let scrolling = s.can_pan() && !s.crop_mode;
                    s.mouse_down(local, scrolling);
                    cx.notify();
                });
            })
            .on_mouse_move(move |event, _window, cx| {
                state_up.update(cx, |s, cx| {
                    if s.crop_start.is_some() || s.pan_drag.is_some() {
                        let local = (
                            f64::from(event.position.x) - s.origin.0,
                            f64::from(event.position.y) - s.origin.1,
                        );
                        s.mouse_move(local);
                        cx.notify();
                    }
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _window, cx| {
                state_canvas_paint.update(cx, |s, cx| {
                    s.mouse_up();
                    cx.notify();
                });
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _window, cx| {
                // 拖出视口也算结束（QGraphicsView 拖拽释放）。
                state_canvas.update(cx, |s, cx| {
                    s.mouse_up();
                    cx.notify();
                });
            });

        if let Some(render) = render {
            viewer = viewer.child(
                img(render)
                    .absolute()
                    .left(px(rect.x as f32))
                    .top(px(rect.y as f32))
                    .w(px(draw_w as f32))
                    .h(px(draw_h as f32)),
            );
        }

        // 裁剪态：四周压暗 + 裁剪框描边（DTK crop item 的基础替代）
        if let Some(c) = crop_screen {
            let mask = gpui_kit::rgba(0x0000004D).into();
            viewer = viewer
                .child(rect_div(0.0, 0.0, vw, c.y, mask, "crop-top"))
                .child(rect_div(
                    0.0,
                    c.bottom(),
                    vw,
                    (vh - c.bottom()).max(0.0),
                    mask,
                    "crop-bottom",
                ))
                .child(rect_div(0.0, c.y, c.x, c.h, mask, "crop-left"))
                .child(rect_div(
                    c.right(),
                    c.y,
                    (vw - c.right()).max(0.0),
                    c.h,
                    mask,
                    "crop-right",
                ))
                .child(
                    rect_div(c.x, c.y, c.w, c.h, gpui_kit::transparent_black(), "crop-frame")
                        .border_1()
                        .border_color(p.highlight().to_hsla()),
                );
        }

        // 视口几何（供滚轮/鼠标坐标换算）：prepaint 写入状态。
        viewer = viewer.child(
            gpui_kit::canvas(
                move |bounds, window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let viewport = (
                        f64::from(bounds.size.width),
                        f64::from(bounds.size.height),
                    );
                    let dpr = f64::from(window.scale_factor());
                    state_canvas_geo.update(cx, |s, _| s.set_bounds(origin, viewport, dpr));
                },
                |_, _, _, _| (),
            )
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w_full()
            .h_full(),
        );

        let empty_text = if has_image {
            None
        } else {
            Some(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .w_full()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(14.))
                    .text_color(p.text_tips().to_hsla())
                    .child("（无图片）"),
            )
        };

        let _ = (rotation, crop_mode);
        if let Some(empty) = empty_text {
            viewer = viewer.child(empty);
        }
        viewer
    }
}

fn rect_div(x: f64, y: f64, w: f64, h: f64, bg: gpui_kit::Hsla, _tag: &'static str) -> gpui_kit::Div {
    div()
        .absolute()
        .left(px(x as f32))
        .top(px(y as f32))
        .w(px(w.max(0.0) as f32))
        .h(px(h.max(0.0) as f32))
        .bg(bg)
}

// ---------------------------------------------------------------------------
// 单测（真值锚点）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imageviewer_auto_fit_decision() {
        // 宽 >= 视口 → fit（C++ 的 >= 怪癖）；高 > 视口 → fit。
        assert!(auto_fit_is_widget(550.0, 300.0, 550.0, 350.0));
        assert!(auto_fit_is_widget(100.0, 351.0, 550.0, 350.0));
        // 都小于视口 → 1:1。
        assert!(!auto_fit_is_widget(549.0, 350.0, 550.0, 350.0));
        // 视口无效 → 不 fit。
        assert!(!auto_fit_is_widget(1000.0, 1000.0, 0.0, 0.0));
    }

    #[test]
    fn imageviewer_fit_scale_and_clamp() {
        assert!((fit_scale(1100.0, 700.0, 550.0, 350.0) - 0.5).abs() < 1e-9);
        assert!((fit_scale(4000.0, 2000.0, 550.0, 350.0) - 0.1375).abs() < 1e-9);
        assert_eq!(clamp_scale(0.0), MIN_SCALE_FACTOR);
        assert_eq!(clamp_scale(100.0), MAX_SCALE_FACTOR);
        assert_eq!(clamp_scale(1.5), 1.5);
        assert_eq!(fit_scale(0.0, 0.0, 550.0, 350.0), 1.0);
    }

    #[test]
    fn imageviewer_effective_scale_modes() {
        // Auto：大图 fit、小图 1:1。
        assert!((effective_scale(FitMode::Auto, 9.0, 1100.0, 700.0, 550.0, 350.0) - 0.5).abs() < 1e-9);
        assert_eq!(effective_scale(FitMode::Auto, 9.0, 100.0, 100.0, 550.0, 350.0), 1.0);
        assert_eq!(effective_scale(FitMode::NormalSize, 0.3, 1100.0, 700.0, 550.0, 350.0), 1.0);
        assert!((effective_scale(FitMode::FitWidget, 1.0, 1100.0, 700.0, 550.0, 350.0) - 0.5).abs() < 1e-9);
        assert_eq!(effective_scale(FitMode::Unfit, 0.001, 10.0, 10.0, 550.0, 350.0), MIN_SCALE_FACTOR);
    }

    #[test]
    fn imageviewer_rotation_spec() {
        assert_eq!(rotated_dims(1100.0, 700.0, 0), (1100.0, 700.0));
        assert_eq!(rotated_dims(1100.0, 700.0, 90), (700.0, 1100.0));
        assert_eq!(rotated_dims(1100.0, 700.0, 180), (1100.0, 700.0));
        assert_eq!(rotated_dims(1100.0, 700.0, 270), (700.0, 1100.0));
        assert_eq!(next_rotation(0, true), 90);
        assert_eq!(next_rotation(270, true), 0);
        assert_eq!(next_rotation(0, false), 270);
    }

    #[test]
    fn imageviewer_display_rect_and_pan() {
        // 1:1 小图居中。
        let r = display_rect(100.0, 50.0, 550.0, 350.0, 1.0, (0.0, 0.0));
        assert_eq!((r.x, r.y, r.w, r.h), (225.0, 150.0, 100.0, 50.0));
        // 小图平移被 clamp 回 0。
        assert_eq!(clamp_pan((40.0, -40.0), 100.0, 50.0, 550.0, 350.0, 1.0), (0.0, 0.0));
        // 2:1 后左右可移动 ±(1100-550)/2 = 275；上下 ±(700-350)/2 = 175。
        assert_eq!(clamp_pan((999.0, -999.0), 1100.0, 700.0, 550.0, 350.0, 1.0), (275.0, -175.0));
        let r = display_rect(1100.0, 700.0, 550.0, 350.0, 1.0, (100.0, 0.0));
        assert_eq!((r.x, r.y), (-175.0, -175.0));
    }

    #[test]
    fn imageviewer_wheel_zoom() {
        assert!((wheel_zoom_factor(120.0) - WHEEL_ZOOM_BASE.sqrt()).abs() < 1e-9);
        assert!((wheel_zoom_factor(-120.0) - 1.0 / WHEEL_ZOOM_BASE.sqrt()).abs() < 1e-9);
        assert!((wheel_zoom_factor(0.0) - 1.0).abs() < 1e-9);
        assert!((wheel_zoom_factor(240.0) - 1.2).abs() < 1e-9);
        // T47：X11 一格滚轮 = Lines(3) = 120 角度（两格 1.2^1，不是 1.2^3）。
        assert!((lines_to_angle(3.0) - 120.0).abs() < 1e-9);
        assert!((wheel_zoom_factor(lines_to_angle(3.0)) - 1.0954451150103321).abs() < 1e-12);
        assert!((wheel_zoom_factor(lines_to_angle(6.0)) - 1.2).abs() < 1e-12);
    }

    #[test]
    fn imageviewer_zoom_anchor_keeps_point() {
        // 1100×700 图，视口 550×350，1:1 居中 + 平移。
        let (iw, ih, vw, vh) = (1100.0, 700.0, 550.0, 350.0);
        let old = 1.0;
        let pan = (100.0, -50.0);
        let old_rect = display_rect(iw, ih, vw, vh, old, pan);
        let anchor = (300.0, 200.0);
        // 锚点下的图像坐标
        let p = ((anchor.0 - old_rect.x) / old, (anchor.1 - old_rect.y) / old);
        let new = 2.0;
        let new_pan = zoom_pan(anchor, pan, iw, ih, vw, vh, old, new);
        let new_rect = display_rect(iw, ih, vw, vh, new, new_pan);
        let q = (
            (anchor.0 - new_rect.x) / new,
            (anchor.1 - new_rect.y) / new,
        );
        assert!((p.0 - q.0).abs() < 1e-6);
        assert!((p.1 - q.1).abs() < 1e-6);
    }

    #[test]
    fn imageviewer_crop_rect_math() {
        // 反向拖拽规范化。
        let r = normalize_crop_rect((300.0, 200.0), (100.0, 50.0));
        assert_eq!((r.x, r.y, r.w, r.h), (100.0, 50.0, 200.0, 150.0));
        // 像素映射：floor/ceil 并 clamp。
        assert_eq!(crop_pixels(r, 1100, 700), Some((100, 50, 200, 150)));
        let r = ImageRect { x: -5.0, y: -5.0, w: 20.0, h: 20.0 };
        assert_eq!(crop_pixels(r, 10, 10), Some((0, 0, 10, 10)));
        // 越界/过小。
        assert_eq!(
            crop_pixels(ImageRect { x: 2000.0, y: 2000.0, w: 10.0, h: 10.0 }, 100, 100),
            None
        );
        assert_eq!(
            crop_pixels(ImageRect { x: 0.0, y: 0.0, w: 0.5, h: 10.0 }, 100, 100),
            None
        );
    }

    #[test]
    fn imageviewer_state_flow() {
        let mut s = ImageViewerState::new();
        s.set_viewport(550.0, 350.0);
        assert!(!s.has_image());
        let img = RgbaImage::from_pixel(1100, 700, image::Rgba([255, 0, 0, 255]));
        s.set_image(img);
        assert!(s.has_image());
        assert_eq!(s.fit_mode(), FitMode::Auto);
        assert!((s.scale_factor() - 0.5).abs() < 1e-9);
        // T47：绘制前必须显式预缩放（设备像素尺寸）。
        let (dw, dh) = s.device_size();
        assert_eq!((dw, dh), (550, 350));
        assert!(s.ensure_scaled_image(dw, dh).is_some());
        assert!(s.render_image().is_some());
        // 滚轮放大 → Unfit。
        s.zoom_by(1.2, (275.0, 175.0));
        assert_eq!(s.fit_mode(), FitMode::Unfit);
        // 旋转 → autoFitImage（尺寸 1100×700 旋转后 700×1100 仍超视口 → FitWidget）。
        s.rotate_clockwise();
        assert_eq!(s.rotation(), 90);
        assert_eq!(s.content_size(), (700.0, 1100.0));
        assert_eq!(s.fit_mode(), FitMode::FitWidget);
        // 裁剪：拖框 → end_crop 应用并**保持当前缩放** → reset_crop 恢复。
        let scale_before = s.scale_factor();
        s.begin_crop();
        s.mouse_down((100.0, 100.0), false);
        s.mouse_move((300.0, 250.0));
        s.mouse_up();
        s.end_crop();
        assert!(!s.crop_mode());
        assert_eq!(s.rotation(), 0);
        assert!(s.crop_rect().is_none());
        assert_eq!(s.fit_mode(), FitMode::Unfit);
        assert!((s.scale_factor() - scale_before).abs() < 1e-9);
        s.reset_crop();
        assert_eq!(s.content_size(), (1100.0, 700.0));
    }

    #[test]
    fn imageviewer_nearest_resize_phase() {
        // 2×2 → 3×3 最近邻：Qt 定点公式 inv=2/3、fdx=(int)(inv*65536)=43690、
        // fx0=(int)(inv*0.5*65536)=21845 → 采样索引 [0,0,1]（x=1 时
        // 65535>>16=0，定点截断让第二列左偏——照抄 Qt）。
        let mut src = RgbaImage::new(2, 2);
        src.put_pixel(0, 0, image::Rgba([0, 0, 0, 255]));
        src.put_pixel(1, 0, image::Rgba([255, 0, 0, 255]));
        src.put_pixel(0, 1, image::Rgba([0, 255, 0, 255]));
        src.put_pixel(1, 1, image::Rgba([0, 0, 255, 255]));
        let out = resize_nearest(&src, 3, 3);
        assert_eq!(out.dimensions(), (3, 3));
        let px = |x, y| out.get_pixel(x, y).0;
        assert_eq!(px(0, 0), [0, 0, 0, 255]);
        assert_eq!(px(1, 0), [0, 0, 0, 255]);
        assert_eq!(px(2, 0), [255, 0, 0, 255]);
        assert_eq!(px(0, 2), [0, 255, 0, 255]);
        assert_eq!(px(2, 2), [0, 0, 255, 255]);
        // 同尺寸恒等（克隆）。
        assert_eq!(resize_nearest(&src, 2, 2).dimensions(), (2, 2));
    }

    #[test]
    fn imageviewer_snap_origin_matches_qt_integer_translation() {
        // fit 550×350（1140×660 图）：理想 y=15.79 → Qt 实测 transform dy=15。
        let r = ImageRect { x: 0.0, y: 15.79, w: 550.0, h: 318.42 };
        let s = snap_origin(r, 550.0, 350.0);
        assert_eq!((s.x, s.y), (0.0, 15.0));
        // 600×340：理想 x=6.36 → 6；尺寸不吸附。
        let s = snap_origin(ImageRect { x: 6.36, y: 0.0, w: 587.3, h: 340.0 }, 600.0, 340.0);
        assert_eq!((s.x, s.y), (6.0, 0.0));
        assert_eq!((s.w, s.h), (587.3, 340.0));
        // 奇数视口 551×351：Qt 的 leftIndent = 351/2(整数除)=175 − 319/2=15.5 → 15。
        let s = snap_origin(ImageRect { x: 0.0, y: 16.0, w: 551.0, h: 319.0 }, 551.0, 351.0);
        assert_eq!(s.y, 15.0);
        // 滚动分支（图片大于视口）：qRound（理想 −79.8 → −80、−11.45 → −11）。
        let s = snap_origin(ImageRect { x: -79.8, y: -11.45, w: 660.0, h: 382.1 }, 550.0, 350.0);
        assert_eq!((s.x, s.y), (-80.0, -11.0));
    }

    #[test]
    fn imageviewer_fit_early_return_keeps_pan() {
        let mut s = ImageViewerState::new();
        s.set_viewport(550.0, 350.0);
        s.set_image(RgbaImage::from_pixel(1100, 700, image::Rgba([1, 2, 3, 255])));
        // 1:1 状态下可平移（图片大于视口）。
        s.fit_normal_size();
        assert_eq!(s.fit_mode(), FitMode::NormalSize);
        s.mouse_down((300.0, 200.0), true);
        s.mouse_move((350.0, 220.0));
        s.mouse_up();
        let pan = s.image_rect();
        assert_ne!(pan.x, -275.0); // 已平移
        // 再次 fitNormalSize：目标缩放 == 当前 → 早退，平移保留（C++ 怪癖）。
        let before = s.image_rect();
        s.fit_normal_size();
        assert_eq!(s.image_rect().x, before.x);
        // fitToWidget：目标不同 → 复位平移并居中（1100×700 → 550×350 恰好填满）。
        s.fit_to_widget();
        let r = s.image_rect();
        assert_eq!((r.x, r.y), (0.0, 0.0));
    }

    #[test]
    fn imageviewer_autofit_decision_uses_original_dims() {
        let mut s = ImageViewerState::new();
        s.set_viewport(550.0, 350.0);
        s.set_image(RgbaImage::from_pixel(1100, 700, image::Rgba([1, 2, 3, 255])));
        // 裁到很小的区域（内容 100×100），但原图 1100×700 —— autoFitImage 的
        // 判定仍按原图（C++ 用 contentImage）→ FitWidget（放大到 5.5）。
        s.begin_crop();
        s.mouse_down((0.0, 15.0), false);
        s.mouse_move((50.0, 65.0));
        s.mouse_up();
        s.end_crop();
        let (cw, ch) = s.content_size();
        assert!(cw < 550.0 && ch < 350.0);
        s.auto_fit_image();
        assert_eq!(s.fit_mode(), FitMode::FitWidget);
        let expect = (550.0f64 / cw).min(350.0 / ch);
        assert!((s.scale_factor() - expect).abs() < 1e-9);
    }

    // ---- GIF 帧动画（T8） -------------------------------------------------

    fn encode_demo_gif(delays_ms: &[u32]) -> Vec<u8> {
        use image::codecs::gif::{GifEncoder, Repeat};
        use image::{Delay, Frame, Rgba, RgbaImage};

        let mut bytes = Vec::new();
        {
            let mut encoder = GifEncoder::new_with_speed(&mut bytes, 10);
            encoder.set_repeat(Repeat::Infinite).unwrap();
            for (i, delay) in delays_ms.iter().enumerate() {
                let color = Rgba([(i as u8) * 60, 40, 200, 255]);
                let img = RgbaImage::from_pixel(32, 32, color);
                let frame =
                    Frame::from_parts(img, 0, 0, Delay::from_numer_denom_ms(*delay, 1));
                encoder.encode_frame(frame).unwrap();
            }
        }
        bytes
    }

    #[test]
    fn imageviewer_gif_decode_delays_and_frames() {
        let bytes = encode_demo_gif(&[120, 250, 40]);
        let (frames, loop_count) = decode_gif(&bytes).expect("GIF 解码");
        assert_eq!(frames.len(), 3);
        assert_eq!(loop_count, 0, "Repeat::Infinite 应为无限循环");
        assert_eq!(
            frames.iter().map(|(_, d)| *d).collect::<Vec<_>>(),
            vec![120, 250, 40]
        );
        assert_eq!(frames[0].0.dimensions(), (32, 32));
        // 三帧内容不同（逐帧换色）。
        assert_ne!(frames[0].0.get_pixel(0, 0), frames[1].0.get_pixel(0, 0));
        assert_ne!(frames[1].0.get_pixel(0, 0), frames[2].0.get_pixel(0, 0));
    }

    #[test]
    fn imageviewer_gif_delay_clamps() {
        assert_eq!(
            gif_delay_ms(image::Delay::from_numer_denom_ms(0, 1)),
            GIF_ZERO_DELAY_MS
        );
        assert_eq!(
            gif_delay_ms(image::Delay::from_numer_denom_ms(5, 1)),
            GIF_MIN_DELAY_MS
        );
        assert_eq!(
            gif_delay_ms(image::Delay::from_numer_denom_ms(5000, 1)),
            GIF_MAX_DELAY_MS
        );
    }

    #[test]
    fn imageviewer_gif_single_frame_is_static() {
        let img = RgbaImage::from_pixel(8, 8, image::Rgba([1, 2, 3, 255]));
        let mut s = ImageViewerState::new();
        s.set_gif_frames(vec![(img, 100)], 0);
        assert_eq!(s.gif_frame_count(), 1);
        assert_eq!(s.gif_frame_delay_ms(), Some(100));
        // 单帧 GIF 不启动定时器：set_gif_playing/advance 都 no-op。
        assert!(!s.set_gif_playing(true));
        assert!(!s.gif_playing());
        assert!(!s.advance_gif_frame());
        assert!(!s.gif_playing());
        assert_eq!(s.gif_frame_index(), 0);
    }

    #[test]
    fn imageviewer_gif_invalid_bytes_returns_error() {
        assert!(decode_gif(b"").is_err(), "空字节必须报错而不是 panic");
        assert!(decode_gif(b"not a gif").is_err());
        // 失败不破坏既有状态：初始为空时保持无图。
        let mut s = ImageViewerState::new();
        assert!(s.set_gif_bytes(b"not a gif").is_err());
        assert!(!s.is_gif());
        assert!(!s.has_image());
    }

    #[test]
    fn imageviewer_gif_manual_frames_normalize_delays() {
        let img = RgbaImage::from_pixel(8, 8, image::Rgba([1, 2, 3, 255]));
        let mut s = ImageViewerState::new();
        // 调用方自有解码器可能给出 0/超范围延迟：与 decode_gif 同一归一化。
        s.set_gif_frames(vec![(img.clone(), 0), (img.clone(), 5), (img, 5000)], 0);
        assert_eq!(s.gif_frame_delay_ms(), Some(GIF_ZERO_DELAY_MS));
        assert!(s.advance_gif_frame());
        assert_eq!(s.gif_frame_delay_ms(), Some(GIF_MIN_DELAY_MS));
        assert!(s.advance_gif_frame());
        assert_eq!(s.gif_frame_delay_ms(), Some(GIF_MAX_DELAY_MS));
    }

    #[test]
    fn imageviewer_gif_crop_pauses_playback() {
        let a = RgbaImage::from_pixel(8, 8, image::Rgba([10, 0, 0, 255]));
        let b = RgbaImage::from_pixel(8, 8, image::Rgba([20, 0, 0, 255]));
        let mut s = ImageViewerState::new();
        s.set_gif_frames(vec![(a, 100), (b, 100)], 0);
        assert!(s.set_gif_playing(true));
        let frame_before = s.gif_frame_index();

        s.begin_crop();
        assert!(!s.gif_playing(), "进入裁剪必须暂停动图");
        assert_eq!(s.gif_frame_index(), frame_before);
        // 结束裁剪（未画框）后仍保持暂停，不自动恢复。
        s.end_crop();
        assert!(!s.crop_mode());
        assert!(!s.gif_playing());
    }

    #[test]
    fn imageviewer_gif_empty_frames_ignored() {
        let mut s = ImageViewerState::new();
        s.set_gif_frames(Vec::new(), 0);
        assert!(!s.is_gif(), "空帧列表不安装 GIF");
        let a = RgbaImage::from_pixel(8, 8, image::Rgba([1, 2, 3, 255]));
        let b = RgbaImage::from_pixel(8, 8, image::Rgba([4, 5, 6, 255]));
        s.set_gif_frames(vec![(a, 50), (b, 50)], 0);
        assert_eq!(s.gif_frame_count(), 2);
        // 已有 GIF 时再传空列表：保持原 GIF，不误清空。
        s.set_gif_frames(Vec::new(), 0);
        assert_eq!(s.gif_frame_count(), 2);
    }

    #[test]
    fn imageviewer_gif_state_advances_and_loops() {
        let red = RgbaImage::from_pixel(8, 8, image::Rgba([255, 0, 0, 255]));
        let green = RgbaImage::from_pixel(8, 8, image::Rgba([0, 255, 0, 255]));
        let blue = RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 255, 255]));
        let mut s = ImageViewerState::new();
        s.set_gif_frames(vec![(red, 100), (green, 100), (blue, 100)], 0);

        assert!(s.is_gif());
        assert_eq!(s.gif_frame_count(), 3);
        assert_eq!(s.gif_frame_index(), 0);
        assert_eq!(s.gif_frame_delay_ms(), Some(100));
        assert!(!s.gif_playing());

        assert!(s.set_gif_playing(true));
        assert!(s.advance_gif_frame());
        assert_eq!(s.gif_frame_index(), 1);
        assert_eq!(
            s.content.as_ref().unwrap().get_pixel(0, 0),
            &image::Rgba([0, 255, 0, 255])
        );
        assert!(s.advance_gif_frame());
        assert_eq!(s.gif_frame_index(), 2);
        // 无限循环：最后一帧之后回到第 0 帧。
        assert!(s.advance_gif_frame());
        assert_eq!(s.gif_frame_index(), 0);
        assert!(s.gif_playing());
    }

    #[test]
    fn imageviewer_gif_finite_loop_stops_at_last_frame() {
        let a = RgbaImage::from_pixel(8, 8, image::Rgba([10, 0, 0, 255]));
        let b = RgbaImage::from_pixel(8, 8, image::Rgba([20, 0, 0, 255]));
        let mut s = ImageViewerState::new();
        s.set_gif_frames(vec![(a, 50), (b, 50)], 1);
        assert_eq!(s.gif_loop_count(), 1);
        assert!(s.set_gif_playing(true));

        assert!(s.advance_gif_frame());
        assert_eq!(s.gif_frame_index(), 1);
        // 有限循环播完：不再回卷，停表并停在最后一帧。
        assert!(!s.advance_gif_frame());
        assert_eq!(s.gif_frame_index(), 1);
        assert!(!s.gif_playing());
    }

    #[test]
    fn imageviewer_static_image_replaces_gif() {
        let a = RgbaImage::from_pixel(8, 8, image::Rgba([10, 0, 0, 255]));
        let b = RgbaImage::from_pixel(8, 8, image::Rgba([20, 0, 0, 255]));
        let mut s = ImageViewerState::new();
        s.set_gif_frames(vec![(a, 50), (b, 50)], 0);
        assert!(s.set_gif_playing(true));

        s.set_image(RgbaImage::from_pixel(4, 4, image::Rgba([1, 2, 3, 255])));
        assert!(!s.is_gif());
        assert_eq!(s.gif_frame_count(), 0);
        assert!(!s.gif_playing());
        assert_eq!(s.gif_frame_delay_ms(), None);
        // 静态图的后续 advance 是 no-op。
        assert!(!s.advance_gif_frame());
    }
}
