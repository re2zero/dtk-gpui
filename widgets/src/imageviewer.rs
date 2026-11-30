//! DImageViewer（T18）——QGraphicsView 图片浏览控件的 GPUI 移植。
//!
//! 真值来源：`dtkwidget/src/widgets/dimageviewer.cpp` + 本机 DTK 6.7 oracle
//! 实测（collections ImageViewer 页：550×350 视口、图片 fitToWidget、
//! Base 色视口底）。
//!
//! 行为规格：
//! - **autoFitImage**：图片（按旋转后尺寸）`width >= viewport_w || height >
//!   viewport_h` 时 fitToWidget，否则 1:1（宽度用 `>=`、高度用 `>` 是 C++
//!   原样怪癖，`auto_fit_is_widget` 保留）。
//! - **fitToWidget**：scale = min(vw/iw, vh/ih)，复位平移。
//! - **fitNormalSize**：scale = 1。
//! - **scale 限幅** [0.02, 20]（MIN_SCALE_FACTOR / MAX_SCALE_FACTOR）。
//! - **滚轮缩放**：factor = 1.2^(angleDelta/240)（QWheelEvent angleDelta，
//!   一格 120 → 1.2^0.5≈1.095），锚点 = 鼠标下的图像点保持不动
//!   （scaleAtPoint：mapToScene→scaleImage→反算 centerOn）。gpui 无
//!   ScrollDelta 角度，Pixels 按 1px=1 角度、Lines 按 1 行=120 角度换算。
//! - **拖动平移**：ScrollHandDrag，图片大于视口时可拖，平移量按视口边界
//!   clamp（QGraphicsView 场景滚动等价）。
//! - **旋转**：±90°（rotateClockwise/rotateCounterclockwise，mod 360），旋转后
//!   重新 autoFit；90/270 交换宽高。
//! - **裁剪**：beginCropImage 进入裁剪态（拖出裁剪框），endCropImage 应用
//!   裁剪并复位旋转；resetCropImage 恢复原图。C++ 的裁剪矩形保存在
//!   proxyItem 未旋转坐标系，本基础版直接按当前显示方向裁剪（视觉结果
//!   一致，提交后旋转角归 0；DTK 裁剪手柄/比例锁定不复刻）。
//! - **视口背景**：Base（QAbstractScrollArea viewport 角色），图片缺省居中。
//!
//! 未实现：触摸捏合手势、双指旋转动画、SVG/动图内容项（上游用
//! DGraphicsSVGItem/DGraphicsMovieItem；`set_image` 接静态位图）。

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::{
    div, img, px, App, CursorStyle, ElementId, Entity, IntoElement, MouseButton, RenderImage,
    RenderOnce, Window,
};

use image::RgbaImage;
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

/// 以视口内锚点缩放后的平移量：保持锚点下的图像点不动（scaleAtPoint）。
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
    /// 视口尺寸/窗口原点（prepaint 写入；事件坐标换算用）。
    viewport: (f64, f64),
    origin: (f64, f64),
    /// 旋转后的 GPUI 图像缓存。
    render: Option<Arc<RenderImage>>,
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
            render: None,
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
        self.rebuild();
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
        self.render.clone()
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

    /// 组件 prepaint 调用的几何记录入口。
    pub fn set_bounds(&mut self, origin: (f64, f64), viewport: (f64, f64)) {
        self.origin = origin;
        self.viewport = viewport;
    }

    /// 显式视口尺寸（测试/无 prepaint 场景）。
    pub fn set_viewport(&mut self, w: f64, h: f64) {
        self.viewport = (w, h);
    }

    /// 当前生效缩放。
    pub fn scale_factor(&self) -> f64 {
        let (iw, ih) = self.content_size();
        effective_scale(self.fit, self.scale, iw, ih, self.viewport.0, self.viewport.1)
    }

    /// 当前显示矩形（视口坐标）。
    pub fn image_rect(&self) -> ImageRect {
        let (iw, ih) = self.content_size();
        let s = self.scale_factor();
        let pan = clamp_pan(self.pan, iw, ih, self.viewport.0, self.viewport.1, s);
        display_rect(iw, ih, self.viewport.0, self.viewport.1, s, pan)
    }

    /// fitToWidget。
    pub fn fit_to_widget(&mut self) {
        self.fit = FitMode::FitWidget;
        self.pan = (0.0, 0.0);
    }

    /// fitNormalSize。
    pub fn fit_normal_size(&mut self) {
        self.fit = FitMode::NormalSize;
        self.pan = (0.0, 0.0);
    }

    /// autoFitImage。
    pub fn auto_fit_image(&mut self) {
        self.fit = FitMode::Auto;
        self.pan = (0.0, 0.0);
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
        self.fit = FitMode::Auto;
        self.pan = (0.0, 0.0);
        self.crop = None;
        self.crop_start = None;
        self.rebuild();
    }

    /// resetRotateAngle。
    pub fn reset_rotate(&mut self) {
        if self.rotation != 0 {
            self.rotation = 0;
            self.fit = FitMode::Auto;
            self.pan = (0.0, 0.0);
            self.crop = None;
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
        let pan = clamp_pan(self.pan, iw, ih, vw, vh, old);
        self.pan = zoom_pan(anchor, pan, iw, ih, vw, vh, old, next);
        self.scale = next;
        self.fit = FitMode::Unfit;
    }

    /// beginCropImage：进入裁剪态。
    pub fn begin_crop(&mut self) {
        if self.content.is_some() {
            self.crop_mode = true;
            self.crop = None;
            self.crop_start = None;
        }
    }

    /// endCropImage：把裁剪框应用到当前显示方向的内容并复位旋转。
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
        self.fit = FitMode::Auto;
        self.pan = (0.0, 0.0);
        self.rebuild();
    }

    /// resetCropImage：恢复原图（含裁剪前旋转角归零）。
    pub fn reset_crop(&mut self) {
        let Some(original) = self.original.clone() else {
            return;
        };
        self.content = Some(original);
        self.rotation = 0;
        self.crop = None;
        self.crop_start = None;
        self.crop_mode = false;
        self.fit = FitMode::Auto;
        self.pan = (0.0, 0.0);
        self.rebuild();
    }

    /// 复位按钮（resetRotateAngle + resetCropImage）。
    pub fn reset_all(&mut self) {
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
        let Some(content) = self.content.as_ref() else {
            self.render = None;
            return;
        };
        let rotated = rotate_image(content, self.rotation);
        let frame = icons::render::to_gpui_frame(image::Frame::new(rotated));
        self.render = Some(Arc::new(RenderImage::new(vec![frame])));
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.dtk_palette().clone();
        let id = self.id.clone();
        let state = self.state.clone();
        let (vw, vh) = (self.width, self.height);

        let snapshot = state.read(cx);
        let render = snapshot.render_image();
        let (iw, ih) = snapshot.content_size();
        let scale = effective_scale(snapshot.fit, snapshot.scale, iw, ih, vw, vh);
        let pan = clamp_pan(snapshot.pan, iw, ih, vw, vh, scale);
        let rect = display_rect(iw, ih, vw, vh, scale, pan);
        let crop = snapshot.crop;
        let crop_mode = snapshot.crop_mode;
        let has_image = snapshot.has_image();
        let can_pan = snapshot.can_pan();
        let rotation = snapshot.rotation;
        drop(snapshot);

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
                        f64::from(lines.y) * WHEEL_ANGLE_PER_NOTCH
                    }
                };
                if angle == 0.0 {
                    return;
                }
                let factor = wheel_zoom_factor(angle);
                state_down.update(cx, |s, cx| {
                    let local = (
                        f64::from(event.position.x) - s.origin.0,
                        f64::from(event.position.y) - s.origin.1,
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
                    .w(px(rect.w.max(0.0) as f32))
                    .h(px(rect.h.max(0.0) as f32)),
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
                move |bounds, _window, cx| {
                    let origin = (f64::from(bounds.origin.x), f64::from(bounds.origin.y));
                    let viewport = (
                        f64::from(bounds.size.width),
                        f64::from(bounds.size.height),
                    );
                    state_canvas_geo.update(cx, |s, _| s.set_bounds(origin, viewport));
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
        assert!(s.render_image().is_some());
        // 滚轮放大 → Unfit。
        s.zoom_by(1.2, (275.0, 175.0));
        assert_eq!(s.fit_mode(), FitMode::Unfit);
        // 旋转 → Auto 且宽高交换。
        s.rotate_clockwise();
        assert_eq!(s.rotation(), 90);
        assert_eq!(s.content_size(), (700.0, 1100.0));
        assert_eq!(s.fit_mode(), FitMode::Auto);
        // 裁剪：拖框 → end_crop 应用 → reset_crop 恢复。
        s.begin_crop();
        s.mouse_down((100.0, 100.0), false);
        s.mouse_move((300.0, 250.0));
        s.mouse_up();
        s.end_crop();
        assert!(!s.crop_mode());
        assert_eq!(s.rotation(), 0);
        assert!(s.crop_rect().is_none());
        s.reset_crop();
        assert_eq!(s.content_size(), (1100.0, 700.0));
    }
}
