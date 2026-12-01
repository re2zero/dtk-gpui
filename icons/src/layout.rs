//! DCI 包内布局解析与匹配（对照 `.reference/dtkgui/src/util/ddciicon.cpp`）。
//!
//! 包内层级：`/<size>/<mode>.<theme>/<scale>/<layer 属性名>.<format>`。
//! 图层文件名属性链（EntryPropertyParser 四步，顺序固定）：
//! 1. **prior**：第一个属性 = 层级序号（从 1 开始，int）
//! 2. **format+alpha8**：最后一个属性 = 格式；若为 `alpha8`（忽略大小写）则
//!    is_alpha8=true 且格式取倒数第二个
//! 3. **padding**：任意属性以 `p` 结尾（如 `4p`）→ padding
//! 4. **palette**：剩余第一个属性 = `role` 或 `role_h_s_l_r_g_b_a`（8 段 i8）；
//!    role 越界（< -1 或 > 4）→ NoPalette(-1)
//!
//! 匹配（tryMatchIcon）：尺寸 lower_bound（RegardPaddingsAsSize 时按
//! iconSize+maxPaddings 比较），mode 相同 +2、mode 不符可回退 normal
//! （DontFallbackMode 禁止）、**theme 不跨亮暗回退**，最终权重必须 > 0。

use std::collections::BTreeMap;

use crate::dci::DciFile;

/// 图标状态（`DDciIcon::Mode`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    Normal,
    Disabled,
    Hover,
    Pressed,
}

impl Mode {
    fn from_name(s: &str) -> Option<Self> {
        match s {
            "normal" => Some(Self::Normal),
            "disabled" => Some(Self::Disabled),
            "hover" => Some(Self::Hover),
            "pressed" => Some(Self::Pressed),
            _ => None,
        }
    }
}

/// 图标主题（`DDciIcon::Theme`）。**不跨亮暗回退**。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DciTheme {
    Light,
    Dark,
}

impl DciTheme {
    fn from_name(s: &str) -> Option<Self> {
        match s {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

/// 图层绑定的调色板角色（`DDciIconPalette::PaletteRole`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteRole {
    NoPalette = -1,
    Foreground = 0,
    Background = 1,
    HighlightForeground = 2,
    Highlight = 3,
}

impl PaletteRole {
    fn from_i32(v: i32) -> Self {
        // C++：role < NoPalette || role > PaletteCount → NoPalette
        match v {
            -1 => Self::NoPalette,
            0 => Self::Foreground,
            1 => Self::Background,
            2 => Self::HighlightForeground,
            3 => Self::Highlight,
            _ => Self::NoPalette,
        }
    }
}

/// 单个图层（`DDciIconEntry::ScalableLayer::Layer`）。
#[derive(Clone, Debug)]
pub struct Layer {
    pub prior: i32,
    pub format: String,
    pub is_alpha8: bool,
    pub padding: i16,
    pub role: PaletteRole,
    pub hue: i8,
    pub saturation: i8,
    pub lightness: i8,
    pub red: i8,
    pub green: i8,
    pub blue: i8,
    pub alpha: i8,
    /// dataRef 解析后的图像数据（通常 webp）
    pub data: Vec<u8>,
}

/// 同一 devicePixelRatio 的一组图层，按 prior 索引（prior-1）。
#[derive(Clone, Debug, Default)]
pub struct ScalableLayer {
    pub image_pixel_ratio: u32,
    /// key = prior - 1（C++：`layers.insert(layer.prior - 1, layer)`）
    pub layers: BTreeMap<usize, Layer>,
}

/// 一个 `<mode>.<theme>` 状态目录（`DDciIconEntry`）。
#[derive(Clone, Debug)]
pub struct IconEntry {
    pub mode: Mode,
    pub theme: DciTheme,
    pub scalable_layers: Vec<ScalableLayer>,
    pub max_paddings: i16,
}

/// 同一逻辑尺寸的全部状态（`EntryNode`）。
#[derive(Clone, Debug)]
pub struct EntryNode {
    pub icon_size: i32,
    pub max_paddings: i16,
    pub entries: Vec<IconEntry>,
}

/// 整个 .dci 的图标集（`DDciIconPrivate::icons`）。
#[derive(Clone, Debug, Default)]
pub struct IconSet {
    pub nodes: Vec<EntryNode>,
}

impl IconSet {
    /// `loadIconList` + `loadIcon`：从已解析的 DCI 构建图标集。
    pub fn from_dci(dci: &DciFile) -> Self {
        let mut nodes = Vec::new();
        for dir in dci.list_names("/") {
            let size: i32 = match dir.parse() {
                Ok(v) => v,
                Err(_) => continue, // 非数字目录跳过（C++ toInt 失败 continue）
            };
            let dir_path = format!("/{dir}");
            let mut entries = Vec::new();
            let mut node_max_padding: i16 = 0;
            for image_dir in dci.list_names(&dir_path) {
                if let Some(entry) = load_icon(dci, &dir_path, &image_dir) {
                    node_max_padding = node_max_padding.max(entry.max_paddings);
                    entries.push(entry);
                }
            }
            if entries.is_empty() {
                continue;
            }
            nodes.push(EntryNode {
                icon_size: size,
                max_paddings: node_max_padding,
                entries,
            });
        }
        Self { nodes }
    }

    /// `tryMatchIcon`：按尺寸/主题/状态匹配。
    ///
    /// `regard_paddings_as_size` = `DDciIcon::RegardPaddingsAsSize`；
    /// `dont_fallback_mode` = `DDciIcon::DontFallbackMode`。
    pub fn try_match(
        &self,
        icon_size: i32,
        theme: DciTheme,
        mode: Mode,
        regard_paddings_as_size: bool,
        dont_fallback_mode: bool,
    ) -> Option<&IconEntry> {
        self.try_match_node(icon_size, theme, mode, regard_paddings_as_size, dont_fallback_mode)
            .map(|(_, entry)| entry)
    }

    /// 同 [`Self::try_match`]，额外返回匹配节点的 `iconSize`。
    ///
    /// `DDciIcon::image` 用节点尺寸算 `pixmapScale = iconSize / node.iconSize`，
    /// 再得到画布 `(iconSize + 2×maxPaddings) × pixmapScale`；只看 [`IconEntry`]
    /// 会丢掉 `iconSize`（T58）。
    pub fn try_match_node(
        &self,
        icon_size: i32,
        theme: DciTheme,
        mode: Mode,
        regard_paddings_as_size: bool,
        dont_fallback_mode: bool,
    ) -> Option<(i32, &IconEntry)> {
        if self.nodes.is_empty() {
            return None;
        }
        let idx = self.lower_bound_index(icon_size, regard_paddings_as_size)
            .unwrap_or(self.nodes.len() - 1);
        let node = &self.nodes[idx];

        let mut best: Option<(i8, usize)> = None;
        for (i, icon) in node.entries.iter().enumerate() {
            let mut weight: i8 = 0;
            if icon.mode == mode {
                weight += 2;
            } else if dont_fallback_mode || icon.mode != Mode::Normal {
                continue; // weight = -1
            }
            if icon.theme == theme {
                weight += 1;
            } else {
                continue; // theme 不跨亮暗回退
            }
            if best.map_or(true, |(w, _)| weight > w) {
                best = Some((weight, i));
            }
        }
        // C++：max_element 权重必须 > 0
        best.filter(|(w, _)| *w > 0)
            .map(|(_, i)| (node.icon_size, &node.entries[i]))
    }

    /// `findIconsByLowerBoundSize`：首个 iconSize(+maxPaddings) >= size 的节点。
    fn lower_bound_index(&self, size: i32, regard_paddings: bool) -> Option<usize> {
        let key = |n: &EntryNode| {
            if regard_paddings {
                n.icon_size + n.max_paddings as i32
            } else {
                n.icon_size
            }
        };
        self.nodes.iter().position(|n| key(n) >= size)
    }

    /// `findScalableLayer`：首个 ratio > ceil(dpr) 的层，否则最大 ratio 层。
    pub fn find_scalable_layer<'a>(
        entry: &'a IconEntry,
        device_pixel_ratio: f64,
    ) -> Option<&'a ScalableLayer> {
        let ceil = device_pixel_ratio.ceil() as u32;
        let mut max: Option<&ScalableLayer> = None;
        for layer in &entry.scalable_layers {
            if max.is_none_or(|m| layer.image_pixel_ratio > m.image_pixel_ratio) {
                max = Some(layer);
            }
            if layer.image_pixel_ratio > ceil {
                return Some(layer);
            }
        }
        max
    }
}

/// `DDciIconPrivate::loadIcon`：解析 `<mode>.<theme>` 状态目录。
fn load_icon(dci: &DciFile, parent_dir: &str, image_dir: &str) -> Option<IconEntry> {
    let props: Vec<&str> = image_dir.split('.').collect();
    if props.len() != 2 {
        return None; // 状态目录名必须是 mode.theme
    }
    let mode = Mode::from_name(props[0])?;
    let theme = DciTheme::from_name(props[1])?;

    let state_dir = format!("{parent_dir}/{image_dir}");
    let mut scalable_layers = Vec::new();
    let mut max_paddings: i16 = 0;
    for scale_name in dci.list_names(&state_dir) {
        let scale: u32 = match scale_name.parse() {
            Ok(v) => v,
            Err(_) => continue, // scale 目录名必须是数字
        };
        let scale_path = format!("{state_dir}/{scale_name}");
        let mut layers = BTreeMap::new();
        for layer_name in dci.list_names(&scale_path) {
            let data = dci
                .data_ref(&format!("{scale_path}/{layer_name}"))
                .map(|d| d.to_vec())
                .unwrap_or_default();
            if let Some(layer) = parse_layer(&layer_name, data) {
                max_paddings = max_paddings.max(layer.padding);
                // C++：layers.insert(layer.prior - 1, layer)
                let idx = (layer.prior - 1).max(0) as usize;
                layers.insert(idx, layer);
            }
        }
        scalable_layers.push(ScalableLayer {
            image_pixel_ratio: scale,
            layers,
        });
    }

    if scalable_layers.is_empty() {
        return None; // icon->isNull()
    }
    Some(IconEntry {
        mode,
        theme,
        scalable_layers,
        max_paddings,
    })
}

/// `EntryPropertyParser::doParse`：图层文件名属性链。
fn parse_layer(filename: &str, data: Vec<u8>) -> Option<Layer> {
    let mut props: Vec<&str> = filename.split('.').collect();
    if props.is_empty() {
        return None;
    }

    // 1. prior：第一个属性（takeFirst——读取并移除）
    let prior: i32 = props.first()?.parse().ok()?;
    props.remove(0);

    // 2. format + alpha8：最后一个属性
    let mut is_alpha8 = false;
    let mut format = props.pop()?; // 最后一个
    if format.eq_ignore_ascii_case("alpha8") {
        is_alpha8 = true;
        format = props.pop()?; // 倒数第二个才是格式
    }

    // 3. padding：任意属性以 'p' 结尾（数字 + 'p'）
    let mut padding: i16 = 0;
    if let Some(pos) = props.iter().position(|p| p.ends_with('p') && p.len() > 1) {
        if let Ok(v) = props[pos][..props[pos].len() - 1].parse::<i16>() {
            padding = v;
            props.remove(pos);
        }
    }

    // 4. palette：剩余第一个属性
    let mut role = PaletteRole::NoPalette;
    let (mut h, mut s, mut l) = (0i8, 0i8, 0i8);
    let (mut r, mut g, mut b, mut a) = (0i8, 0i8, 0i8, 0i8);
    if let Some(palettes) = props.first() {
        if palettes.contains('_') {
            let segs: Vec<&str> = palettes.split('_').collect();
            if segs.len() == 8 {
                role = PaletteRole::from_i32(segs[0].parse().unwrap_or(-1));
                h = segs[1].parse().unwrap_or(0);
                s = segs[2].parse().unwrap_or(0);
                l = segs[3].parse().unwrap_or(0);
                r = segs[4].parse().unwrap_or(0);
                g = segs[5].parse().unwrap_or(0);
                b = segs[6].parse().unwrap_or(0);
                a = segs[7].parse().unwrap_or(0);
            }
            // 段数 != 8：C++ 返回剩余 ps 继续下一步（palette 保持默认）
        } else {
            role = PaletteRole::from_i32(palettes.parse().unwrap_or(-1));
        }
    }

    Some(Layer {
        prior,
        format: format.to_string(),
        is_alpha8,
        padding,
        role,
        hue: h,
        saturation: s,
        lightness: l,
        red: r,
        green: g,
        blue: b,
        alpha: a,
        data,
    })
}

/// 布局解析冒烟：真实系统图标能加载出 mode/theme/图层。
#[cfg(test)]
mod tests {
    use super::*;

    /// 无 bloom 的机器跳过（同 lookup::skip_without_system_bloom）。
    fn skip_without_system_bloom() -> bool {
        fn has_dci(p: &std::path::Path) -> bool {
            // 目录存在且含 .dci（空目录/半安装状态同样按未安装处理）
            std::fs::read_dir(p)
                .map(|mut rd| rd.any(|e| e.ok().is_some_and(|e| e.path().extension().map(|x| x == "dci").unwrap_or(false))))
                .unwrap_or(false)
        }
        let ok = has_dci(std::path::Path::new("/usr/share/dsg/icons/bloom"))
            || std::fs::read_dir("/usr/share/icons/bloom")
                .map(|mut rd| rd.count() > 0)
                .unwrap_or(false);
        if !ok {
            eprintln!("skip: 系统未安装 bloom（真实图标链测试跳过）");
        }
        !ok
    }

    fn first_system_dci() -> Option<DciFile> {
        let mut v: Vec<_> = std::fs::read_dir("/usr/share/dsg/icons/bloom")
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.extension().map(|x| x == "dci").unwrap_or(false))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        v.first()
            .map(|p| DciFile::from_file(p).expect("系统 .dci 必须可解析"))
    }

    #[test]
    fn load_real_system_icon_set() {
        if skip_without_system_bloom() {
            return;
        }
        let Some(dci) = first_system_dci() else {
            return;
        };
        let set = IconSet::from_dci(&dci);
        assert!(!set.nodes.is_empty());
        let node = &set.nodes[0];
        assert!(node.icon_size > 0);
        assert!(
            node.entries
                .iter()
                .any(|e| e.mode == Mode::Normal && e.theme == DciTheme::Light),
            "应有 normal.light 条目"
        );
        // 图层：prior ≥ 1，格式非空，数据非空
        let entry = node
            .entries
            .iter()
            .find(|e| e.mode == Mode::Normal && e.theme == DciTheme::Light)
            .unwrap();
        let layer = &entry.scalable_layers[0].layers.values().next().unwrap();
        assert!(layer.prior >= 1);
        assert!(!layer.format.is_empty());
        assert!(!layer.data.is_empty());
    }

    #[test]
    fn match_weights_and_fallback() {
        // 权重逻辑用直接构造的 IconSet 验证（合成 DCI 记账已在 dci.rs 覆盖）
        let entry_nl = IconEntry {
            mode: Mode::Normal,
            theme: DciTheme::Light,
            scalable_layers: vec![ScalableLayer::default()],
            max_paddings: 0,
        };
        let entry_nd = IconEntry {
            mode: Mode::Normal,
            theme: DciTheme::Dark,
            ..entry_nl.clone()
        };
        let entry_hl = IconEntry {
            mode: Mode::Hover,
            theme: DciTheme::Light,
            ..entry_nl.clone()
        };
        let set = IconSet {
            nodes: vec![EntryNode {
                icon_size: 64,
                max_paddings: 0,
                entries: vec![entry_nl, entry_nd, entry_hl],
            }],
        };

        // 精确命中
        let m = set
            .try_match(64, DciTheme::Light, Mode::Normal, false, false)
            .unwrap();
        assert_eq!((m.mode, m.theme), (Mode::Normal, DciTheme::Light));
        // theme 不跨亮暗回退：dark normal 有精确
        let m = set
            .try_match(64, DciTheme::Dark, Mode::Normal, false, false)
            .unwrap();
        assert_eq!(m.theme, DciTheme::Dark);
        // hover.light 精确
        let m = set
            .try_match(64, DciTheme::Light, Mode::Hover, false, false)
            .unwrap();
        assert_eq!((m.mode, m.theme), (Mode::Hover, DciTheme::Light));
        // hover.dark 无 → 回退 normal.dark（mode 回退 +2 基础分 + theme 1 = 权重 3）
        let m = set
            .try_match(64, DciTheme::Dark, Mode::Hover, false, false)
            .unwrap();
        assert_eq!((m.mode, m.theme), (Mode::Normal, DciTheme::Dark));
        // DontFallbackMode：hover.dark 无精确 → None
        assert!(
            set.try_match(64, DciTheme::Dark, Mode::Hover, false, true)
                .is_none()
        );
        // 更大尺寸：lower_bound 无 → 取最后一个节点（仍是 64）
        let m = set.try_match(96, DciTheme::Light, Mode::Normal, false, false);
        assert!(m.is_some());
    }

    #[test]
    fn try_match_node_returns_matched_node_size() {
        // DDciIcon::image 需要节点 iconSize 算 pixmapScale；请求尺寸按**逻辑**尺寸
        // lower_bound（不是物理像素）。
        let mk = |size: i32| EntryNode {
            icon_size: size,
            max_paddings: 0,
            entries: vec![IconEntry {
                mode: Mode::Normal,
                theme: DciTheme::Light,
                scalable_layers: vec![ScalableLayer::default()],
                max_paddings: 0,
            }],
        };
        let set = IconSet { nodes: vec![mk(16), mk(32), mk(96)] };
        assert_eq!(set.try_match_node(12, DciTheme::Light, Mode::Normal, false, false).unwrap().0, 16);
        assert_eq!(set.try_match_node(24, DciTheme::Light, Mode::Normal, false, false).unwrap().0, 32);
        // 请求 32 → 精确节点 32（不是 96）
        assert_eq!(set.try_match_node(32, DciTheme::Light, Mode::Normal, false, false).unwrap().0, 32);
        // 超过最大节点 → 回退到最后一个
        assert_eq!(set.try_match_node(128, DciTheme::Light, Mode::Normal, false, false).unwrap().0, 96);
    }

    #[test]
    fn find_scalable_layer_dpr() {
        let mk = |ratio: u32| ScalableLayer {
            image_pixel_ratio: ratio,
            layers: BTreeMap::new(),
        };
        let entry = IconEntry {
            mode: Mode::Normal,
            theme: DciTheme::Light,
            scalable_layers: vec![mk(1), mk(2)],
            max_paddings: 0,
        };
        // C++ 语义：优先取 ratio > ceil(dpr) 的更大资源（渲染时缩放）
        assert_eq!(
            IconSet::find_scalable_layer(&entry, 1.0).unwrap().image_pixel_ratio,
            2
        );
        assert_eq!(
            IconSet::find_scalable_layer(&entry, 2.0).unwrap().image_pixel_ratio,
            2
        );
        // dpr 3.0：无更大层 → 取最大层
        assert_eq!(
            IconSet::find_scalable_layer(&entry, 3.0).unwrap().image_pixel_ratio,
            2
        );
        // 只有一层
        let one = IconEntry {
            mode: Mode::Normal,
            theme: DciTheme::Light,
            scalable_layers: vec![mk(1)],
            max_paddings: 0,
        };
        assert_eq!(
            IconSet::find_scalable_layer(&one, 4.0).unwrap().image_pixel_ratio,
            1
        );
    }

    #[test]
    fn parse_layer_properties() {
        // 1.webp
        let l = parse_layer("1.webp", vec![]).unwrap();
        assert_eq!(l.prior, 1);
        assert_eq!(l.format, "webp");
        assert!(!l.is_alpha8);
        assert_eq!(l.role, PaletteRole::NoPalette);
        // 1.webp.alpha8
        let l = parse_layer("1.webp.alpha8", vec![]).unwrap();
        assert!(l.is_alpha8);
        assert_eq!(l.format, "webp");
        // 1.4p.webp（padding 属性位于 prior 与 format 之间）
        let l = parse_layer("1.4p.webp", vec![]).unwrap();
        assert_eq!(l.padding, 4);
        assert_eq!(l.format, "webp");
        // 1.0.webp（palette role 位于中间）
        let l = parse_layer("1.0.webp", vec![]).unwrap();
        assert_eq!(l.role, PaletteRole::Foreground);
        assert_eq!(l.format, "webp");
        // 1.0_10_-20_0_5_-5_0_30.webp（8 段）
        let l = parse_layer("1.0_10_-20_0_5_-5_0_30.webp", vec![]).unwrap();
        assert_eq!(l.role, PaletteRole::Foreground);
        assert_eq!(l.hue, 10);
        assert_eq!(l.saturation, -20);
        assert_eq!(l.lightness, 0);
        assert_eq!(l.red, 5);
        assert_eq!(l.green, -5);
        assert_eq!(l.blue, 0);
        assert_eq!(l.alpha, 30);
        // 越界 role → NoPalette
        let l = parse_layer("1.webp.99", vec![]).unwrap();
        assert_eq!(l.role, PaletteRole::NoPalette);
        // prior 非数字 → None（C++ PriorStep 失败中断）
        assert!(parse_layer("abc.webp", vec![]).is_none());
    }
}
