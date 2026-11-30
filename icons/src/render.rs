//! DCI 图层渲染：webp 解码（含动图逐帧）、alpha8 蒙版、DDciIconPalette 着色。
//!
//! 对照 `ddciicon.cpp` 的 `readImageData` + `DDciIconPrivate::paint`：
//! - 缩放：`scaledSize = round(pixmapScale * max(w,h))`，KeepAspectRatio
//! - alpha8：解码后取 alpha 通道为蒙版（C++ 把位图重解释为 Format_Alpha8）
//! - 着色：role != NoPalette 且调色板提供该角色色 →
//!   `adjustColor(角色色, 层 8 项微调)` → SourceIn 填充
//!   （结果 rgb = 填充色，alpha = 蒙版 alpha × 填充色 alpha）
//! - role == NoPalette 或角色色无效：保留原始像素

use image::codecs::webp::WebPDecoder;
use image::{AnimationDecoder as _, ImageFormat, RgbaImage};

use theme::{adjust_color, DtkColor};

use crate::layout::{Layer, PaletteRole};

/// 图标调色板（`DDciIconPalette`，None 对应 Qt 的 Invalid 色 → 该层不着色）。
#[derive(Clone, Debug, Default)]
pub struct DciIconPalette {
    pub foreground: Option<DtkColor>,
    pub background: Option<DtkColor>,
    pub highlight_foreground: Option<DtkColor>,
    pub highlight: Option<DtkColor>,
}

impl DciIconPalette {
    fn color_for(&self, role: PaletteRole) -> Option<DtkColor> {
        match role {
            PaletteRole::Foreground => self.foreground,
            PaletteRole::Background => self.background,
            PaletteRole::HighlightForeground => self.highlight_foreground,
            PaletteRole::Highlight => self.highlight,
            PaletteRole::NoPalette => None,
        }
    }
}

/// 单帧（动图一帧或静态图）。
#[derive(Clone, Debug)]
pub struct Frame {
    pub image: RgbaImage,
    pub delay_ms: u32,
}

#[derive(Debug)]
pub enum RenderError {
    Decode(String),
    Io(String),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Decode(m) => write!(f, "decode failed: {m}"),
            Self::Io(m) => write!(f, "io failed: {m}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// 转成 gpui `RenderImage` 可用的帧：交换 R/B 通道。
///
/// gpui 的 `RenderImage` 按 **BGRA** 解释字节（gpui-pre `assets.rs`：
/// "A cached and processed image, in BGRA format"），而 image crate 解码与
/// resvg 栅格化都产出 RGBA；直接上传会导致红蓝互换（橙 #F5AB00 显示成
/// 蓝 #00ABF5）。alpha 保持原位。
pub fn to_gpui_frame(mut frame: image::Frame) -> image::Frame {
    for pixel in frame.buffer_mut().chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    frame
}

/// 解码图像数据为帧序列（webp，含动图）。
pub fn decode_frames(
    data: &[u8],
    is_alpha8: bool,
    pixmap_scale: f64,
) -> Result<Vec<Frame>, RenderError> {
    // 动图走 into_frames；静态/失败回退普通解码
    let animated: Option<Vec<(RgbaImage, u32)>> = (|| {
        let decoder = WebPDecoder::new(std::io::Cursor::new(data)).ok()?;
        let frames = decoder
            .into_frames()
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if frames.is_empty() {
            return None;
        }
        Some(
            frames
                .into_iter()
                .map(|f| {
                    let (num, den) = f.delay().numer_denom_ms();
                    let delay_ms = if den == 0 { 0 } else { (num / den) as u32 };
                    (f.into_buffer(), delay_ms)
                })
                .collect(),
        )
    })();

    let frames = match animated {
        Some(fs) => fs,
        None => vec![(
            image::load_from_memory_with_format(data, ImageFormat::WebP)
                .map_err(|e| RenderError::Decode(e.to_string()))?
                .to_rgba8(),
            0,
        )],
    };

    let mut out: Vec<Frame> = frames
        .into_iter()
        .map(|(image, delay_ms)| Frame { image, delay_ms })
        .collect();
    for f in &mut out {
        apply_scale(&mut f.image, is_alpha8, pixmap_scale);
    }
    Ok(out)
}

/// `readImageData` 的缩放语义：scaledSize = round(pixmapScale * max(w,h))，
/// KeepAspectRatio；alpha8 层同样缩放。
fn apply_scale(img: &mut RgbaImage, is_alpha8: bool, pixmap_scale: f64) {
    if (pixmap_scale - 1.0).abs() < f64::EPSILON {
        return;
    }
    let (w, h) = (img.width(), img.height());
    let max_dim = w.max(h) as f64;
    let scaled = (pixmap_scale * max_dim).round();
    if scaled <= 0.0 {
        return;
    }
    let ratio = scaled / max_dim;
    let (nw, nh) = if w >= h {
        (scaled.max(1.0) as u32, ((h as f64) * ratio).round().max(1.0) as u32)
    } else {
        (((w as f64) * ratio).round().max(1.0) as u32, scaled.max(1.0) as u32)
    };
    let _ = is_alpha8;
    *img = image::imageops::resize(img, nw, nh, image::imageops::FilterType::Lanczos3);
}

/// `DDciIconPrivate::paint` 的图层等价物：解码 + 角色着色。
pub fn paint_layer(
    layer: &Layer,
    palette: Option<&DciIconPalette>,
    pixmap_scale: f64,
) -> Result<Vec<Frame>, RenderError> {
    let mut frames = decode_frames(&layer.data, layer.is_alpha8, pixmap_scale)?;

    let fill = palette
        .and_then(|p| p.color_for(layer.role))
        .map(|base| {
            adjust_color(
                base,
                layer.hue,
                layer.saturation,
                layer.lightness,
                layer.red,
                layer.green,
                layer.blue,
                layer.alpha,
            )
        });

    for frame in &mut frames {
        for px in frame.image.pixels_mut() {
            // alpha8：alpha 通道即蒙版
            if layer.is_alpha8 {
                let a = px.0[3];
                px.0 = [255, 255, 255, a];
            }
            if let Some(c) = fill {
                let mask_a = px.0[3] as f64 / 255.0;
                let out_a = mask_a * c.a;
                px.0 = [
                    (c.r * 255.0).round() as u8,
                    (c.g * 255.0).round() as u8,
                    (c.b * 255.0).round() as u8,
                    (out_a * 255.0).round() as u8,
                ];
            }
        }
    }
    Ok(frames)
}

/// XDG SVG 栅格化（usvg + resvg，与 gpui-pre 同版本 0.46）。
///
/// 复刻 `xdgiconproxyengine` 的 ColorScheme 注入：把 `.ColorScheme-*` 类的
/// 颜色替换为 DTK 调色板色（Text→windowText、Highlight→highlight），
/// 之后由 usvg 解析 CSS `fill:currentColor`。
pub fn rasterize_svg(
    bytes: &[u8],
    scheme: Option<(&DtkColor, &DtkColor)>,
    target_px: u32,
) -> Option<image::Frame> {
    let mut opt = usvg::Options::default();
    if let Some((text, highlight)) = scheme {
        opt.style_sheet = Some(format!(
            ".ColorScheme-Text{{color:{}}}.ColorScheme-NeutralText{{color:{}}}.ColorScheme-Highlight{{color:{}}}.ColorScheme-HighlightedText{{color:{}}}",
            hex_css(text),
            hex_css(text),
            hex_css(highlight),
            hex_css(highlight),
        ));
    }
    let tree = usvg::Tree::from_data(bytes, &opt).ok()?;
    let size = tree.size();
    let max_dim = size.width().max(size.height()).max(1.0);
    let s = target_px as f32 / max_dim;
    let (w, h) = ((size.width() * s).round().max(1.0) as u32, (size.height() * s).round().max(1.0) as u32);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(s, s),
        &mut pixmap.as_mut(),
    );
    // tiny-skia：premultiplied RGBA → straight RGBA
    let mut img = image::RgbaImage::new(w, h);
    for (dst, src) in img.pixels_mut().zip(pixmap.data().chunks_exact(4)) {
        let a = src[3] as u32;
        let un = |v: u8| -> u8 {
            if a == 0 {
                0
            } else {
                (((v as u32) * 255 + a / 2) / a).min(255) as u8
            }
        };
        *dst = image::Rgba([un(src[0]), un(src[1]), un(src[2]), src[3]]);
    }
    Some(image::Frame::new(img))
}

fn hex_css(c: &DtkColor) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dci::{DciFile, FileType};
    use crate::layout::IconSet;

    #[test]
    fn gpui_frame_swaps_red_and_blue() {
        // gpui RenderImage 按 BGRA 解释字节；上传前须把 RGBA 的 R/B 互换。
        let rgba = image::RgbaImage::from_raw(1, 1, vec![245, 171, 0, 255]).unwrap();
        let frame = to_gpui_frame(image::Frame::new(rgba));
        assert_eq!(frame.buffer().as_raw(), &[0, 171, 245, 255]);
    }

    fn first_system_dci() -> DciFile {
        let mut v: Vec<_> = std::fs::read_dir("/usr/share/dsg/icons/bloom")
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.extension().map(|x| x == "dci").unwrap_or(false))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        v.sort();
        assert!(!v.is_empty(), "系统未安装 bloom 图标");
        DciFile::from_file(&v[0]).expect("系统 .dci 必须可解析")
    }

    #[test]
    fn paint_real_webp_layer() {
        let dci = first_system_dci();
        let set = IconSet::from_dci(&dci);
        let node = &set.nodes[0];
        let entry = node
            .entries
            .iter()
            .find(|e| e.mode == crate::layout::Mode::Normal)
            .unwrap();
        let scale = &entry.scalable_layers[0];
        let layer = scale.layers.values().next().unwrap();
        assert_eq!(layer.format.to_lowercase(), "webp", "bloom 图层应为 webp");

        let frames = paint_layer(layer, None, 1.0).expect("webp 解码");
        assert!(!frames.is_empty());
        let img = &frames[0].image;
        assert!(img.width() > 0 && img.height() > 0);
        // 存在非透明像素（图标本体）
        assert!(
            img.pixels().any(|p| p.0[3] > 0),
            "图层应有可见像素"
        );
    }

    #[test]
    fn role_fill_colors_mask() {
        let dci = first_system_dci();
        let set = IconSet::from_dci(&dci);
        let node = &set.nodes[0];
        let entry = node
            .entries
            .iter()
            .find(|e| e.mode == crate::layout::Mode::Normal)
            .unwrap();
        let layer = entry.scalable_layers[0].layers.values().next().unwrap();

        let red = DtkColor::rgb(1.0, 0.0, 0.0);
        let palette = DciIconPalette {
            foreground: Some(red),
            ..Default::default()
        };
        let mut l = layer.clone();
        l.role = PaletteRole::Foreground;
        // 层微调清零，确保填充色 = 角色色原值
        l.hue = 0;
        l.saturation = 0;
        l.lightness = 0;
        l.red = 0;
        l.green = 0;
        l.blue = 0;
        l.alpha = 0;

        let frames = paint_layer(&l, Some(&palette), 1.0).unwrap();
        let img = &frames[0].image;
        // 所有非透明像素应为红色
        let colored = img
            .pixels()
            .filter(|p| p.0[3] > 0)
            .map(|p| (p.0[0], p.0[1], p.0[2], p.0[3]))
            .collect::<Vec<_>>();
        assert!(!colored.is_empty());
        for (r, g, b, _) in &colored {
            assert_eq!(*r, 255);
            assert_eq!(*g, 0);
            assert_eq!(*b, 0);
        }
    }

    #[test]
    fn rasterize_real_xdg_svg() {
        let bytes = std::fs::read("/usr/share/icons/bloom/actions/16/search.svg")
            .expect("bloom XDG search.svg 应存在");
        let black = DtkColor::rgb(0.0, 0.0, 0.0);
        let blue = DtkColor::rgb(0.0, 0.51, 1.0);
        match rasterize_svg(&bytes, Some((&black, &blue)), 32) {
            Some(frame) => {
                let (w, h) = frame.buffer().dimensions();
                assert!(w > 0 && h > 0);
                let visible = frame.buffer().pixels().filter(|p| p.0[3] > 0).count();
                assert!(visible > 50, "search 放大镜应有大量可见像素，实际 {visible}");
                println!("rasterized {w}x{h}, visible={visible}");
            }
            None => panic!("rasterize_svg 失败（usvg 解析错误？）"),
        }
    }

    #[test]
    fn layer_tweaks_apply_to_fill() {
        // 层微调：lightness -100 → 黑色填充
        let dci = first_system_dci();
        let set = IconSet::from_dci(&dci);
        let entry = set.nodes[0]
            .entries
            .iter()
            .find(|e| e.mode == crate::layout::Mode::Normal)
            .unwrap();
        let layer = entry.scalable_layers[0].layers.values().next().unwrap();

        let mut l = layer.clone();
        l.role = PaletteRole::Highlight;
        l.lightness = -100;
        let palette = DciIconPalette {
            highlight: Some(DtkColor::rgb(0.0, 0.51, 1.0)),
            ..Default::default()
        };
        let frames = paint_layer(&l, Some(&palette), 1.0).unwrap();
        let img = &frames[0].image;
        let black = img
            .pixels()
            .filter(|p| p.0[3] > 0)
            .all(|p| p.0[0] == 0 && p.0[1] == 0 && p.0[2] == 0);
        assert!(black, "L-100 微调后填充应为黑色");
    }
}
