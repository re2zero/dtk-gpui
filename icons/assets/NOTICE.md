# NOTICE — 内嵌图标资产来源与许可证

本目录（`icons/assets/`）的内嵌图标来自 **Google Material Symbols**
（Outlined, 400 weight）：

- 上游：<https://fonts.google.com/icons> ·
  <https://github.com/google/material-design-icons>
- 许可证：**Apache-2.0**（完整文本见
  [LICENSE.material-symbols.txt](LICENSE.material-symbols.txt)）
- 来源包：`@material-symbols/svg-400@0.28.0`
  （<https://www.npmjs.com/package/@material-symbols/svg-400>），
  逐文件原始 URL 见 [MANIFEST.json](MANIFEST.json) 的 `source` 字段。
- 映射与字节真值：图标名沿用 freedesktop / DTK 命名（如
  `folder-downloads`），对应 Material symbol 见 `MANIFEST.json` 的
  `symbol` 字段与 [docs/icon-assets.md](../../docs/icon-assets.md)。
- 修改说明：仅把根 `<svg>` 的填充色设为 `#536076`（与仓库既有 DTK SVG
  图标的默认前景色一致），几何数据未改动；文件名按 Vela 侧图标名重命名。
- 范围：仅内嵌 widgets/gallery 实际引用的子集（28 个），不是完整图标主题。

历史：2026-12-03 之前这里内嵌的是 bloom（deepin-desktop-theme，GPL-2+）
图标；为满足发布许可证门禁，已整体替换为 Apache-2.0 的 Material Symbols。
