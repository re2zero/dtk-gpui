//! T58 本地渲染 dump：把 icons crate 的 DCI/SVG 渲染结果写成 PNG，供与 Qt 探针
//! （tools/probe/t58_icons.cpp）逐像素对比。
//!
//! 用法：
//!   cargo run -p icons --example t58_dump -- <out.png> <dci 路径> <逻辑尺寸> <dpr> [--dark] [--palette fg,bg,hf,hl]
//!   cargo run -p icons --example t58_dump -- <out.png> <svg 路径> <像素尺寸> [--color #rrggbb[aa]]
//!
//! DCI 输出尺寸遵循 `DDciIcon::image`：画布 = round((节点尺寸 + 2×maxPaddings)
//! × 请求尺寸/节点尺寸 × dpr)；注意输出是 straight RGBA（不交换 R/B——那是喂给
//! gpui 才需要的）。

use std::path::PathBuf;

use icons::dci::DciFile;
use icons::layout::{DciTheme, IconSet, Mode};
use icons::lookup::composite_layers_scaled;
use icons::render::DciIconPalette;
use theme::DtkColor;

fn parse_hex(s: &str) -> Option<DtkColor> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 && s.len() != 8 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    let (r, g, b, a) = if s.len() == 6 {
        ((v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff, 255)
    } else {
        ((v >> 24) & 0xff, (v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff)
    };
    Some(DtkColor::from_rgba8(r as u8, g as u8, b as u8, a as u8))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("缺少 <out.png>"));
    let input = PathBuf::from(args.next().expect("缺少 <dci/svg 路径>"));
    let size: f64 = args.next().expect("缺少 <尺寸>").parse().expect("尺寸");
    let rest: Vec<String> = args.collect();

    if input.extension().and_then(|e| e.to_str()) == Some("svg") {
        let bytes = std::fs::read(&input).expect("SVG 读取失败");
        let mut color: Option<DtkColor> = None;
        let mut it = rest.iter();
        while let Some(a) = it.next() {
            if a == "--color" {
                color = parse_hex(it.next().expect("--color 需要 #rrggbb[aa]"));
            }
        }
        let highlight = DtkColor::from_hex("#1f6ee7").unwrap();
        let scheme = color.map(|c| (c, highlight));
        let frame = icons::render::rasterize_svg(
            &bytes,
            scheme.as_ref().map(|(c, h)| (c, h)),
            size.max(1.0) as u32,
        )
        .expect("SVG 栅格化失败");
        frame.buffer().save(&out).expect("PNG 保存失败");
        println!(
            "saved {} {}x{}",
            out.display(),
            frame.buffer().width(),
            frame.buffer().height()
        );
        return;
    }

    let dpr: f64 = rest
        .iter()
        .find(|a| a.parse::<f64>().is_ok())
        .expect("缺少 <dpr>")
        .parse()
        .expect("dpr");
    let mut dark = false;
    let mut palette: Option<DciIconPalette> = None;
    let mut skip_next = false;
    for (i, a) in rest.iter().enumerate() {
        if skip_next {
            skip_next = false;
            continue;
        }
        match a.as_str() {
            "--dark" => dark = true,
            "--palette" => {
                let spec = rest.get(i + 1).expect("--palette 需要 fg,bg,hf,hl");
                skip_next = true;
                let cols: Vec<Option<DtkColor>> = spec
                    .split(',')
                    .map(|c| if c.is_empty() { None } else { parse_hex(c) })
                    .collect();
                palette = Some(DciIconPalette {
                    foreground: cols.first().copied().flatten(),
                    background: cols.get(1).copied().flatten(),
                    highlight_foreground: cols.get(2).copied().flatten(),
                    highlight: cols.get(3).copied().flatten(),
                });
            }
            _ => {}
        }
    }

    let dci = DciFile::from_file(&input).expect("DCI 解析失败");
    let set = IconSet::from_dci(&dci);
    let theme = if dark { DciTheme::Dark } else { DciTheme::Light };
    let (node_size, entry) = set
        .try_match_node(size as i32, theme, Mode::Normal, false, false)
        .expect("图标匹配失败");
    let scalable = IconSet::find_scalable_layer(entry, dpr).expect("scalable layer 缺失");
    let pixmap_scale = size / node_size as f64;
    let canvas_logical = (node_size as f64 + 2.0 * f64::from(entry.max_paddings)) * pixmap_scale;
    let box_px = (canvas_logical * dpr).round().max(1.0) as u32;
    let frame = composite_layers_scaled(scalable, palette.as_ref(), box_px).expect("图层合成失败");
    frame.buffer().save(&out).expect("PNG 保存失败");
    println!(
        "saved {} {}x{} (mode={:?} theme={:?} ratio={} layers={} box={})",
        out.display(),
        frame.buffer().width(),
        frame.buffer().height(),
        entry.mode,
        entry.theme,
        scalable.image_pixel_ratio,
        scalable.layers.len(),
        box_px
    );
}
