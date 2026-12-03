# NOTICE — 内嵌图标资产来源与许可证

本目录（`icons/assets/`）的内嵌图标来自 **Lucide**（1.86.0）：

- 上游：<https://lucide.dev> · <https://github.com/lucide-icons/lucide>
- 许可证：**ISC**；其中派生自 Feather 的图标为 **MIT**（Cole Bemis）。
  完整文本见 [LICENSE.lucide.txt](LICENSE.lucide.txt)。
- 来源包：`lucide-static@1.86.0`
  （<https://www.npmjs.com/package/lucide-static>），逐文件原始 URL 见
  [MANIFEST.json](MANIFEST.json) 的 `source` 字段。
- 映射与字节真值：图标名沿用 freedesktop / DTK 命名（如
  `folder-downloads`），对应 Lucide symbol 见 `MANIFEST.json` 的
  `symbol` 字段与 [docs/icon-assets.md](../../docs/icon-assets.md)。
- 修改说明：仅去除文件内注释与 `class` 属性、规范空白；几何未改动。
  所有图标保持 `stroke="currentColor"`，由运行时按 DTK 前景色着色
  （浅色主题深字、深色主题浅字，单套资产两种观感）。
- 自绘缺口（**MIT**，本项目原创，Lucide 风格）：`application-pdf` 与
  `folder-desktop/documents/music/pictures/videos` 六个 Lucide 无对应
  glyph 的语义图标，见 MANIFEST 中 `license: MIT` 的条目。
- 范围：仅内嵌 widgets/gallery 实际引用及常用语义子集（91 个），
  不是完整图标主题；完整 Lucide 目录见上游。

历史：2026-12-03 之前内嵌 bloom（GPL-2+），后替换为 Material Symbols
（Apache-2.0）；现统一为与 gpui 生态（Ely / gpui-component / gpui-fusion）
一致的 Lucide（ISC）。
