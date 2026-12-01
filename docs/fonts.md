# 字体：系统字体默认、CJK 回退与平台证据（T8）

> 基线：gpui-pre 0.3.14（font-kit 三栈），2026-12-02。
> 代码入口：`theme::FontConfig`（`theme/src/font.rs`）。

## 1. 默认策略

- 库默认 `FontConfig::system()`：`family = None` → 渲染/度量统一用 gpui 特殊族名
  **`.SystemUIFont`**（gpui `Font::default()` 同款），由平台字体栈解析实际字体。
- 应用可整体覆盖：`DtkTheme::set_font(cx, FontConfig { family: Some(..), .. })`。
  gallery 视觉基准注入 `DTK_FIDELITY_FONT`（默认 `Noto Sans CJK SC`）。
- 字号默认 16.0（Qt 12pt 等值）；行高 `line_height=None` 时用
  `TextSystem` 实测（ascent+descent 四舍五入），无 TextSystem 回退 24
  （Noto Sans CJK SC 16px 基准，`APP_FONT_LINE_HEIGHT` 同锚）。

## 2. 平台字体栈证据

| 平台 | 字体栈 | `.SystemUIFont` 解析 | CJK 自动逐字回退 |
|---|---|---|---|
| Linux | font-kit → fontconfig | fontconfig alias（deepin = Noto Sans CJK SC） | fontconfig 按字符匹配有兜底能力，但 gpui font-kit 走 `Font` 主族解析，缺字表现依赖栈内实现——**不可依赖** |
| macOS | CoreText（gpui-pre-macos + font-kit） | `.AppleSystemUIFont` 语义（gpui `.SystemUIFont` 映射） | CoreText 原生逐字回退（PingFang SC 兜底），实际可靠 |
| Windows | DirectWrite（gpui-pre-windows） | Segoe UI 变量映射 | DirectWrite 原生逐字回退（Microsoft YaHei 兜底），实际可靠 |

结论（对齐设计「已知限制」）：**跨平台不依赖栈内 CJK 回退**，默认给 gpui
`Font.fallbacks` 显式追加 [`CJK_FALLBACK_FAMILIES`]：

```
Noto Sans CJK SC → Source Han Sans SC → Microsoft YaHei → PingFang SC
```

顺序原则：Linux 常见 → 通用开源 → Windows → macOS；主字体已覆盖的字形
不会走到 fallback，列表是无害兜底。关闭：`FontConfig { cjk_fallback: false }`。

## 3. 字重标定（T35 证据）

gpui（swash 渲染）无 Qt 的 hinting+gamma，Noto Regular 笔画比 Qt 细一档；
gallery 全局注入 `FontWeight::MEDIUM`（500）对齐 Qt 观感（`DTK_T35_WEIGHT`
环境变量可覆盖 normal/bold；Bold 过冲）。库默认 `FontConfig.weight = NORMAL`，
应用按需注入。

## 4. 行高/度量

- `DtkTheme::remeasure(cx)`：resolve `to_gpui_font()` → `text_system().ascent/
  descent(font_id, size)` → `TextMetrics::measured`（line_height = 和取整）。
- Noto Sans CJK SC 16px：18.56 + 5.12 ≈ 23.7 → **24**（DTK/Qt 基准）。
- 控件行高注入：`cx.dtk_line_height()` → `sizemode::push_button_height(mode, line)`
  等公式（T6）；`APP_FONT_LINE_HEIGHT = 24` 保留为兼容锚点。

## 5. 已知限制与验证

- 逐像素一致性只在 Linux + `DTK_FIDELITY_FONT=Noto Sans CJK SC` +
  `DTK_T35_WEIGHT` 默认 MEDIUM 下成立；macOS/Windows 视觉以 DTK 风格一致为目标。
- 族名不存在时的表现交系统栈（fontconfig 的 best-match 不会失败；CoreText/
  DirectWrite 回退默认字体），不 panic；必要时应用用 `FontConfig.family` 覆盖。
- 验证：`cargo test -p widgets font_family`、`cargo test -p widgets cjk_fallback`、
  `cargo test -p theme font_config`。
