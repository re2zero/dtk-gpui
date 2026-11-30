//! gallery assets 模块。

use crate::prelude::*;

/// collections 的 DSlider 两张静态示例图（`setFixedSize(550×426/550×350)` +
/// `ScaledContents`；源图 @2x 由 `load_scaled_picture` 预缩放）。
pub(crate) fn dslider_picture(index: usize) -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGES: OnceLock<[Arc<gpui_kit::RenderImage>; 2]> = OnceLock::new();
    IMAGES
        .get_or_init(|| {
            [
                load_scaled_picture(
                    include_bytes!("../assets/dslider-1.png"),
                    550.0,
                    426.0,
                    "collections DSlider_1 图片",
                ),
                load_scaled_picture(
                    include_bytes!("../assets/dslider-2.png"),
                    550.0,
                    350.0,
                    "collections DSlider_2 图片",
                ),
            ]
        })
        .get(index)
        .cloned()
        .expect("dslider picture index 0..2")
}

pub(crate) fn progress_picture(index: usize) -> Arc<gpui_kit::RenderImage> {
    use std::sync::OnceLock;
    static IMAGES: OnceLock<[Arc<gpui_kit::RenderImage>; 2]> = OnceLock::new();
    IMAGES
        .get_or_init(|| {
            [
                load_scaled_picture(
                    include_bytes!("../assets/progressbar-1.png"),
                    550.0,
                    426.0,
                    "collections DProgressBar_1 图片",
                ),
                load_scaled_picture(
                    include_bytes!("../assets/progressbar-2.png"),
                    550.0,
                    426.0,
                    "collections DProgressBar_2 图片",
                ),
            ]
        })
        .get(index)
        .cloned()
        .expect("progress picture index 0..2")
}

/// 示例图片：dtkwidget collections 自带的 DArrowRectangle.png（golden 实测
/// 即此图：峡谷壁纸截图）；缩到 ≤1200 宽控制内存。
pub(crate) fn load_sample_image() -> Option<image::RgbaImage> {
    const CANDIDATES: [&str; 2] = [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../.reference/dtkwidget/examples/collections/images/example/DArrowRectangle.png"
        ),
        "/usr/share/wallpapers/deepin/zetong-li-TbHYpbi_Gbc-unsplash.jpg",
    ];
    for path in CANDIDATES {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(decoded) = image::load_from_memory(&bytes) else {
            continue;
        };
        let mut rgba = decoded.to_rgba8();
        let (w, h) = (rgba.width(), rgba.height());
        if w > 1200 {
            let nh = (u64::from(h) * 1200 / u64::from(w)) as u32;
            rgba = image::imageops::resize(
                &rgba,
                1200,
                nh.max(1),
                image::imageops::FilterType::Lanczos3,
            );
        }
        return Some(rgba);
    }
    None
}

/// 静态图 CPU 预缩放比例（物理像素 / 逻辑像素）。
static UI_SCALE: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

/// T35：读 gallery --scale 写入的 GPUI_X11_SCALE_FACTOR（gpui-pre X11 后端唯一认的缩放）。
pub(crate) fn ui_scale() -> f64 {
    *UI_SCALE.get_or_init(|| {
        std::env::var("GPUI_X11_SCALE_FACTOR")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(1.0)
    })
}

/// 用窗口真实 dpr 初始化静态图预缩放（仅首次；`--scale` 的环境变量优先）。
///
/// gpui-pre 的 X11 后端只认 `GPUI_X11_SCALE_FACTOR`，但 Wayland 等后端会从
/// 合成器拿到 `window.scale_factor()`；不把它接进来，HiDPI 下静态图/位图控件
/// 会按 1x 预缩放再被 GPU 放大，出现模糊。
pub(crate) fn init_ui_scale(window: &gpui_kit::Window) {
    let from_env = std::env::var("GPUI_X11_SCALE_FACTOR")
        .ok()
        .and_then(|v| v.parse::<f64>().ok());
    let scale = from_env.unwrap_or_else(|| f64::from(window.scale_factor()));
    let _ = UI_SCALE.set(scale.max(0.25));
}

/// T35：静态图按显示尺寸 CPU 平滑预缩放（Lanczos3）。Qt `setScaledContents` 的
/// 重采样在 CPU 光栅化时完成；gpui 把原图交给 GPU 双线性采样且无 mipmap，
/// 2~2.5:1 降采样会产生楼梯锯齿（dmenu 卡片 448→182 = 2.46:1 实测最重）。
pub(crate) fn load_scaled_picture(
    bytes: &[u8],
    disp_w: f64,
    disp_h: f64,
    what: &str,
) -> Arc<gpui_kit::RenderImage> {
    let rgba = image::load_from_memory(bytes)
        .unwrap_or_else(|e| panic!("{what} 解码失败: {e}"))
        .to_rgba8();
    let w = ((disp_w * ui_scale()).round() as u32).max(1);
    let h = ((disp_h * ui_scale()).round() as u32).max(1);
    let scaled = if rgba.width() == w && rgba.height() == h {
        rgba
    } else {
        image::imageops::resize(&rgba, w, h, image::imageops::FilterType::Lanczos3)
    };
    Arc::new(gpui_kit::RenderImage::new(vec![
        icons::render::to_gpui_frame(image::Frame::new(scaled)),
    ]))
}

/// T54：Qt `QPixmap::scaled(..., SmoothTransformation)` 的等价实现。
///
/// 探针标定（`tools/probe/t54_menu.cpp` 的 `card1-scaledcontents-light.png`
/// 与 golden 零差）：Qt 的平滑缩放 = **Hamming 窗 sinc** 重采样（kernel:
/// `sinc(x)·(0.54+0.46cos πx)`，support = 1×缩放比，逐轴归一化权重）。
/// 对 DMenuPicture_1 448×982→182×400 与 Qt 输出 mean|Δ|≈0.35（Lanczos3 1.0、
/// 双线性 1.07、最近邻 3.1）。源图带 alpha：先合成到 `bg`（所在页面底色）
/// 再重采样——Qt 侧 pixmap 的透明区最终也落在同一底色上；直接在 RGBA 上
/// 卷积会把透明黑渗进边缘（旧 Lanczos 实现卡片 diff 3.2 的主因）。
pub(crate) fn resize_hamming(rgba: &image::RgbaImage, w: u32, h: u32, bg: [u8; 3]) -> image::RgbaImage {
    fn hamming(x: f64) -> f64 {
        if x == 0.0 {
            return 1.0;
        }
        let x = x.abs();
        if x >= 1.0 {
            return 0.0;
        }
        let px = std::f64::consts::PI * x;
        px.sin() / px * (0.54 + 0.46 * px.cos())
    }
    fn coeffs(src: usize, dst: u32) -> Vec<Vec<(usize, f64)>> {
        let scale = src as f64 / dst as f64;
        let support = scale;
        (0..dst as usize)
            .map(|i| {
                let center = (i as f64 + 0.5) * scale;
                let lo = ((center - support + 0.5) as isize).max(0) as usize;
                let hi = ((center + support + 0.5) as usize).min(src);
                let mut ws: Vec<(usize, f64)> = (lo..hi)
                    .map(|x| (x, hamming((x as f64 - center + 0.5) / scale)))
                    .collect();
                let total: f64 = ws.iter().map(|(_, w)| w).sum();
                if total != 0.0 {
                    for (_, w) in ws.iter_mut() {
                        *w /= total;
                    }
                }
                ws
            })
            .collect()
    }
    let (sw, sh) = (rgba.width() as usize, rgba.height() as usize);
    let cw = coeffs(sw, w);
    let ch = coeffs(sh, h);
    // 合成到 bg（f64 累加，避免通道分别取整）
    let mut src = vec![[0.0f64; 3]; sw * sh];
    for (i, px) in rgba.pixels().enumerate() {
        let a = f64::from(px[3]) / 255.0;
        for c in 0..3 {
            src[i][c] = f64::from(px[c]) * a + f64::from(bg[c]) * (1.0 - a);
        }
    }
    let mut tmp = vec![[0.0f64; 3]; w as usize * sh];
    for y in 0..sh {
        for (i, ws) in cw.iter().enumerate() {
            let mut acc = [0.0f64; 3];
            for &(x, wt) in ws {
                let p = src[y * sw + x];
                for c in 0..3 {
                    acc[c] += p[c] * wt;
                }
            }
            tmp[y * w as usize + i] = acc;
        }
    }
    let mut out = image::RgbaImage::new(w, h);
    for (j, ws) in ch.iter().enumerate() {
        for x in 0..w as usize {
            let mut acc = [0.0f64; 3];
            for &(y, wt) in ws {
                let p = tmp[y * w as usize + x];
                for c in 0..3 {
                    acc[c] += p[c] * wt;
                }
            }
            let px = image::Rgba([
                acc[0].round().clamp(0.0, 255.0) as u8,
                acc[1].round().clamp(0.0, 255.0) as u8,
                acc[2].round().clamp(0.0, 255.0) as u8,
                255,
            ]);
            out.put_pixel(x as u32, j as u32, px);
        }
    }
    out
}

/// Qt 平滑缩放 + 底色合成版静态图（T54；Menu 页四卡与 DMenu.png）。
pub(crate) fn load_scaled_picture_smooth(
    bytes: &[u8],
    disp_w: f64,
    disp_h: f64,
    bg: [u8; 3],
    what: &str,
) -> Arc<gpui_kit::RenderImage> {
    let rgba = image::load_from_memory(bytes)
        .unwrap_or_else(|e| panic!("{what} 解码失败: {e}"))
        .to_rgba8();
    let w = ((disp_w * ui_scale()).round() as u32).max(1);
    let h = ((disp_h * ui_scale()).round() as u32).max(1);
    let scaled = if rgba.width() == w && rgba.height() == h {
        rgba
    } else {
        resize_hamming(&rgba, w, h, bg)
    };
    Arc::new(gpui_kit::RenderImage::new(vec![
        icons::render::to_gpui_frame(image::Frame::new(scaled)),
    ]))
}
