//! 性能探针：测量单图标 SVG/PNG 栅格化与 DCI 合成的 CPU 成本。
//!
//! 依赖 Linux 系统图标目录（bloom）；找不到图标时自动跳过。
//! 用法：`cargo run --release -p icons --example bench_raster`

use std::hint::black_box;
use std::time::Instant;

use icons::layout::{DciTheme, IconSet, Mode};
use icons::render::DciIconPalette;

fn bench(label: &str, n: usize, mut f: impl FnMut()) {
    // 预热
    for _ in 0..3 {
        f();
    }
    let t = Instant::now();
    for _ in 0..n {
        f();
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
    println!("{label}: {ms:.3} ms/icon");
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(200);

    for name in ["search", "folder", "text-x-generic", "view-list-icons"] {
        let Some(path) = icons::lookup::find_xdg_icon(name, "bloom", 32) else {
            continue;
        };
        let bytes = std::fs::read(&path).unwrap();
        for px in [16u32, 24, 32, 48] {
            bench(&format!("svg {name} {px}px"), n, || {
                black_box(icons::render::rasterize_svg(&bytes, None, px));
            });
        }
    }

    for name in ["folder", "dialog-warning", "App", "network-wireless-6-high-symbolic"] {
        let Some(path) = icons::lookup::find_dci_icon_file(name, "bloom") else {
            continue;
        };
        let Ok(dci) = icons::dci::DciFile::from_file(&path) else {
            continue;
        };
        let set = IconSet::from_dci(&dci);
        for px in [16i32, 24, 32, 48] {
            let Some((node_size, entry)) =
                set.try_match_node(px, DciTheme::Light, Mode::Normal, false, false)
            else {
                continue;
            };
            let Some(layer) = IconSet::find_scalable_layer(entry, 1.0) else {
                continue;
            };
            let box_px = ((node_size + 2 * entry.max_paddings as i32).max(1) as f64)
                .round()
                .max(1.0) as u32;
            let palette = DciIconPalette {
                foreground: Some(theme::DtkColor::rgba(0.0, 0.0, 0.0, 1.0)),
                background: Some(theme::DtkColor::rgba(248.0, 248.0, 248.0, 1.0)),
                highlight_foreground: Some(theme::DtkColor::rgba(255.0, 255.0, 255.0, 1.0)),
                highlight: Some(theme::DtkColor::rgba(0.0, 129.0, 255.0, 1.0)),
            };
            bench(&format!("dci {name} {px}px->{box_px}"), n, || {
                black_box(icons::lookup::composite_layers_scaled(
                    layer,
                    Some(&palette),
                    box_px,
                ));
            });
        }
    }
}
