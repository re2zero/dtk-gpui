//! LCDNumber 的 CPU 光栅器（T60）。
//!
//! 为什么不用 gpui 的矢量路径：QPainter 对 **cosmetic 1px 笔**（`QPen` 默认 width 0）
//! 走 `QCosmeticStroker::drawLineAA`——DDA 每列/行把恰好 1.0 的覆盖率分摊到相邻两像素
//! （45° 斜边 = 0.5/0.5）。gpui 的 `paint_path`（Slug）按真实几何面积算覆盖率，45° 斜边
//! 会得到 0.35/0.7/0.35 的三像素带，于是斜边上出现 33 个 >40 的差值像素（T60）。
//!
//! 本模块按 Qt 的实际绘制序列在 CPU 上渲染 82×64 位图：
//! 1. 填充多边形：每像素把多边形与像素方块求交（Sutherland–Hodgman）取面积覆盖率
//!    （等价 QRasterizer 的 256 级面积覆盖）；
//! 2. 浮雕折线：逐边 `drawLine`——`QCosmeticStroker::drawLineAA` 的逐行移植
//!    （16.16 定点 DDA、SquareCap、1/256 覆盖率、SourceOver）；
//! 3. 结果以 `image::RgbaImage` 交给 gpui 的 `img()` 1:1 贴图。
//!
//! 真值来源：`tools/probe/t60_lcdnumber.cpp`（Filled/Flat/Outline 三形态）与
//! `tools/probe/t60_lines.cpp`（单线标定，逐像素 0 差）。

/// 数字局部坐标（已加数字原点，未加 +0.5 半像素）。
pub type Point = (f64, f64);

/// 一个段的绘制单元：填充多边形 + 浮雕折线（`true` = Light / `false` = Dark）。
pub type Shape = (Vec<Point>, Vec<(bool, Vec<Point>)>);

/// 渲染配色（straight alpha，0..1）。
#[derive(Clone, Copy, Debug)]
pub struct LcdStyle {
    /// 数字所在面板底色（亮 #FFFFFF / 暗 #282828），直接烘进位图。
    pub bg: [f64; 3],
    /// 段前景（QLCDNumber foregroundRole = WindowText，带 0.7 alpha）。
    pub fg: [f64; 3],
    pub fg_alpha: f64,
    /// QPalette::Light / Dark（浮雕线， opaque）。
    pub light: [f64; 3],
    pub dark: [f64; 3],
}

/// 渲染结果（不透明 RGBA8，尺寸 = 逻辑尺寸 × scale）。
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// 按 Qt 的绘制顺序渲染：逐段「填充 → 逐条浮雕边」。
pub fn render(shapes: &[Shape], logical_w: i32, logical_h: i32, scale: f64, style: &LcdStyle) -> Raster {
    let w = ((logical_w as f64) * scale).round().max(1.0) as usize;
    let h = ((logical_h as f64) * scale).round().max(1.0) as usize;
    let mut buf = vec![[style.bg[0], style.bg[1], style.bg[2]]; w * h];

    for (poly, bevels) in shapes {
        fill_polygon(&mut buf, w, h, poly, scale, style);
        for (is_light, pts) in bevels {
            let color = if *is_light { style.light } else { style.dark };
            // Qt 的 shadow 分支对每条 LINETO 单独 drawLine（各自方帽），不是折线一笔。
            for pair in pts.windows(2) {
                draw_line_aa(&mut buf, w, pair[0], pair[1], scale, &color);
            }
        }
    }

    let mut rgba = Vec::with_capacity(w * h * 4);
    for px in buf {
        rgba.extend_from_slice(&[
            round_u8(px[0]),
            round_u8(px[1]),
            round_u8(px[2]),
            255,
        ]);
    }
    Raster {
        width: w as u32,
        height: h as u32,
        rgba,
    }
}

fn round_u8(v: f64) -> u8 {
    v.clamp(0.0, 255.0).round() as u8
}

/// 逻辑坐标 → 设备像素：Qt 在 Filled/Outline 样式下 `painter.translate(0.5, 0.5)`，
/// 设备缩放由 QPainter 的 dpr 变换承担，故 (x + 0.5) × scale。
#[inline]
fn dev(p: Point, scale: f64) -> Point {
    ((p.0 + 0.5) * scale, (p.1 + 0.5) * scale)
}

#[inline]
fn blend(buf: &mut [[f64; 3]], w: usize, x: i64, y: i64, color: &[f64; 3], cov: f64) {
    if x < 0 || y < 0 || x >= w as i64 || cov <= 0.0 {
        return;
    }
    let idx = y as usize * w + x as usize;
    if idx >= buf.len() {
        return;
    }
    let a = cov.clamp(0.0, 1.0);
    let px = &mut buf[idx];
    px[0] = color[0] * a + px[0] * (1.0 - a);
    px[1] = color[1] * a + px[1] * (1.0 - a);
    px[2] = color[2] * a + px[2] * (1.0 - a);
}

// ---------------------------------------------------------------------------
// 填充多边形（面积覆盖率）
// ---------------------------------------------------------------------------

fn fill_polygon(
    buf: &mut [[f64; 3]],
    w: usize,
    h: usize,
    poly: &[Point],
    scale: f64,
    style: &LcdStyle,
) {
    if poly.len() < 3 {
        return;
    }
    let pts: Vec<Point> = poly.iter().map(|&p| dev(p, scale)).collect();
    let (mut min_x, mut min_y) = (f64::MAX, f64::MAX);
    let (mut max_x, mut max_y) = (f64::MIN, f64::MIN);
    for &(x, y) in &pts {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let px0 = (min_x.floor() as i64).max(0);
    let py0 = (min_y.floor() as i64).max(0);
    let px1 = (max_x.ceil() as i64).min(w as i64 - 1);
    let py1 = (max_y.ceil() as i64).min(h as i64 - 1);
    for py in py0..=py1 {
        for px in px0..=px1 {
            let cov = pixel_coverage(&pts, px as f64, py as f64);
            if cov > 0.0 {
                blend(
                    buf,
                    w,
                    px,
                    py,
                    &style.fg,
                    style.fg_alpha * cov,
                );
            }
        }
    }
}

/// 多边形在像素 [px,px+1]×[py,py+1] 内的面积（0..1）。
fn pixel_coverage(poly: &[Point], px: f64, py: f64) -> f64 {
    let mut clipped: Vec<Point> = poly.to_vec();
    // x >= px, x <= px+1, y >= py, y <= py+1
    for (axis, bound, keep_greater) in [
        (0usize, px, true),
        (0usize, px + 1.0, false),
        (1usize, py, true),
        (1usize, py + 1.0, false),
    ] {
        clipped = clip_half_plane(&clipped, axis, bound, keep_greater);
        if clipped.is_empty() {
            return 0.0;
        }
    }
    polygon_area(&clipped).min(1.0)
}

fn clip_half_plane(poly: &[Point], axis: usize, bound: f64, keep_greater: bool) -> Vec<Point> {
    let coord = |p: Point| if axis == 0 { p.0 } else { p.1 };
    let inside = |p: Point| if keep_greater { coord(p) >= bound } else { coord(p) <= bound };
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let ia = inside(a);
        let ib = inside(b);
        if ia {
            out.push(a);
        }
        if ia != ib {
            let ca = coord(a);
            let cb = coord(b);
            let t = (bound - ca) / (cb - ca);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

fn polygon_area(poly: &[Point]) -> f64 {
    let mut area = 0.0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        area += a.0 * b.1 - b.0 * a.1;
    }
    (area * 0.5).abs()
}

// ---------------------------------------------------------------------------
// QCosmeticStroker::drawLineAA 的逐行移植（cosmetic 1px、SquareCap、AA）
// ---------------------------------------------------------------------------

#[inline]
fn fdot16_div(x: i64, y: i64) -> i64 {
    // FDot16FixedDiv: (x << 16) / y，C 整数除法向零截断（Rust `/` 同语义）。
    (x << 16) / y
}

fn draw_line_aa(
    buf: &mut [[f64; 3]],
    w: usize,
    p1: Point,
    p2: Point,
    scale: f64,
    color: &[f64; 3],
) {
    let a = dev(p1, scale);
    let b = dev(p2, scale);
    let mut x1 = (a.0 * 64.0) as i64;
    let mut y1 = (a.1 * 64.0) as i64;
    let mut x2 = (b.0 * 64.0) as i64;
    let mut y2 = (b.1 * 64.0) as i64;
    let dx = x2 - x1;
    let dy = y2 - y1;

    // QCosmeticStroker::drawLine 恒以 CapBegin|CapEnd 调 drawLineAA。
    if dx.abs() < dy.abs() {
        // 竖直：按行步进，覆盖率分摊到左右两列。
        let xinc = fdot16_div(dx, dy);
        if y1 > y2 {
            std::mem::swap(&mut y1, &mut y2);
            std::mem::swap(&mut x1, &mut x2);
        }
        let mut x = (x1 - 32) << 10;
        x -= (((y1 & 63) - 32) * xinc) >> 6;
        // CapBegin
        y1 -= 32;
        x -= xinc >> 1;
        // CapEnd
        y2 += 32;

        let mut y = y1 >> 6;
        let ys = y2 >> 6;
        let (alpha_start, alpha_end) = if y == ys {
            (y2 - y1, 0)
        } else {
            (64 - (y1 & 63), y2 & 63)
        };
        let draw = |buf: &mut [[f64; 3]], xx: i64, yy: i64, cov: i64| {
            if cov > 0 {
                blend(buf, w, xx, yy, color, cov as f64 / 255.0);
            }
        };
        let alpha = ((x >> 8) & 0xFF) as i64;
        draw(buf, x >> 16, y, (255 - alpha) * alpha_start >> 6);
        draw(buf, (x >> 16) + 1, y, alpha * alpha_start >> 6);
        if y != ys {
            x += xinc;
            y += 1;
            while y < ys {
                let alpha = ((x >> 8) & 0xFF) as i64;
                draw(buf, x >> 16, y, 255 - alpha);
                draw(buf, (x >> 16) + 1, y, alpha);
                x += xinc;
                y += 1;
            }
            if alpha_end != 0 {
                let alpha = ((x >> 8) & 0xFF) as i64;
                draw(buf, x >> 16, y, (255 - alpha) * alpha_end >> 6);
                draw(buf, (x >> 16) + 1, y, alpha * alpha_end >> 6);
            }
        }
    } else {
        // 水平：按列步进，覆盖率分摊到上下两行。
        if dx == 0 {
            return;
        }
        let yinc = fdot16_div(dy, dx);
        if x1 > x2 {
            std::mem::swap(&mut x1, &mut x2);
            std::mem::swap(&mut y1, &mut y2);
        }
        let mut y = (y1 - 32) << 10;
        y -= (((x1 & 63) - 32) * yinc) >> 6;
        // CapBegin
        x1 -= 32;
        y -= yinc >> 1;
        // CapEnd
        x2 += 32;

        let mut x = x1 >> 6;
        let xs = x2 >> 6;
        let (alpha_start, alpha_end) = if x == xs {
            (x2 - x1, 0)
        } else {
            (64 - (x1 & 63), x2 & 63)
        };
        let draw = |buf: &mut [[f64; 3]], xx: i64, yy: i64, cov: i64| {
            if cov > 0 {
                blend(buf, w, xx, yy, color, cov as f64 / 255.0);
            }
        };
        let alpha = ((y >> 8) & 0xFF) as i64;
        draw(buf, x, y >> 16, (255 - alpha) * alpha_start >> 6);
        draw(buf, x, (y >> 16) + 1, alpha * alpha_start >> 6);
        if x != xs {
            y += yinc;
            x += 1;
            while x < xs {
                let alpha = ((y >> 8) & 0xFF) as i64;
                draw(buf, x, y >> 16, 255 - alpha);
                draw(buf, x, (y >> 16) + 1, alpha);
                y += yinc;
                x += 1;
            }
            if alpha_end != 0 {
                let alpha = ((y >> 8) & 0xFF) as i64;
                draw(buf, x, y >> 16, (255 - alpha) * alpha_end >> 6);
                draw(buf, x, (y >> 16) + 1, alpha * alpha_end >> 6);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 单测：几何覆盖率 + Qt 真值采样（tools/probe/t60_lcdnumber.cpp）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn light_style() -> LcdStyle {
        LcdStyle {
            bg: [255.0, 255.0, 255.0],
            fg: [0.0, 0.0, 0.0],
            fg_alpha: 178.0 / 255.0,
            light: [230.0, 230.0, 230.0],
            dark: [227.0, 227.0, 227.0],
        }
    }

    #[test]
    fn polygon_area_halves_and_full() {
        // 45° 三角形：顶点在像素角上 → 面积 0.5。
        let tri = [(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert!((polygon_area(&tri) - 0.5).abs() < 1e-9);
        // 单位方块面积 1。
        let sq = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert!((polygon_area(&sq) - 1.0).abs() < 1e-9);
        // 像素裁剪：方块偏移半像素 → 四分之一。
        assert!((pixel_coverage(&sq, 0.5, 0.5) - 0.25).abs() < 1e-9);
        assert!((pixel_coverage(&sq, 0.0, 0.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn line_aa_splits_coverage_for_diagonal() {
        // 45° 线 (12.5,7.5)-(17.5,12.5)（已含 +0.5 的设备坐标语义）：
        // Qt 探针 lines-l0.png 在 row7 给出 x12=242 / x13=243（0.52 / 0.48）。
        let mut buf = vec![[255.0, 255.0, 255.0]; 82 * 64];
        // 逻辑坐标 = 设备 − 0.5。
        draw_line_aa(
            &mut buf,
            82,
            (12.0, 7.0),
            (17.0, 12.0),
            1.0,
            &[230.0, 230.0, 230.0],
        );
        let get = |x: usize, y: usize| buf[y * 82 + x][0];
        assert!((get(12, 7) - 242.0).abs() <= 1.0, "got {}", get(12, 7));
        assert!((get(13, 7) - 243.0).abs() <= 1.0, "got {}", get(13, 7));
        assert!((get(13, 8) - 242.0).abs() <= 1.0, "got {}", get(13, 8));
        assert!((get(14, 8) - 243.0).abs() <= 1.0, "got {}", get(14, 8));
        // 线外保持白。
        assert_eq!(get(11, 7), 255.0);
        assert_eq!(get(15, 8), 255.0);
    }
}
