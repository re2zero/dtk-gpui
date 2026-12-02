# 图标资产审计

> 源头 [MANIFEST.json](../icons/assets/MANIFEST.json)。
> 许可证：**Apache-2.0**（Google Material Symbols，
> [LICENSE.material-symbols.txt](../icons/assets/LICENSE.material-symbols.txt)）。
> 2026-12-03 之前内嵌的是 bloom（GPL-2+）；为满足发布许可证门禁，
> 已整体替换为 Material Symbols，见 [NOTICE.md](../icons/assets/NOTICE.md)。

## 引用清单（28 个）

图标名沿用 freedesktop / DTK 命名；SVG 几何取自 Material Symbols
Outlined 400（`@material-symbols/svg-400@0.28.0`），仅把根 `<svg>` 的
填充色设为 `#536076`，并重命名为 Vela 侧图标名。

| 图标名 | Material symbol | 大小 | sha256 前 8 位 |
|---|---|---|---|
| application-json | `data_object` | 787B | `98a69610` |
| application-pdf | `picture_as_pdf` | 597B | `2a9719a8` |
| application-x-archive | `folder_zip` | 389B | `cbad57f6` |
| audio-x-generic | `audio_file` | 417B | `8e0dc53f` |
| computer | `computer` | 277B | `a94ccd1a` |
| deepin-music | `library_music` | 462B | `074c33e0` |
| deepin-terminal | `terminal` | 315B | `ea7b0e26` |
| dialog-warning | `warning` | 368B | `36fadddb` |
| folder | `folder` | 293B | `abdf62bb` |
| folder-desktop | `desktop_windows` | 288B | `69886693` |
| folder-documents | `description` | 314B | `c03eaaab` |
| folder-downloads | `download` | 264B | `0614a359` |
| folder-music | `music_note` | 244B | `074e0ef0` |
| folder-open | `folder_open` | 345B | `216890cd` |
| folder-pictures | `photo_library` | 351B | `2be18ce4` |
| folder-recent | `history` | 430B | `e2c7fa01` |
| folder-videos | `video_library` | 337B | `f67d5832` |
| image-x-generic | `image` | 301B | `c65328a5` |
| media-eject-symbolic | `eject` | 208B | `9c8ed4ec` |
| network-workgroup | `lan` | 332B | `9db97a47` |
| preferences-system | `settings` | 801B | `c7fbdda5` |
| search | `search` | 447B | `c458c718` |
| text-plain | `text_snippet` | 389B | `4a435c06` |
| user-trash | `delete` | 326B | `fefaf7c8` |
| video-x-generic | `movie` | 318B | `eb7e2d3b` |
| view-hidden | `visibility_off` | 667B | `fe7f470b` |
| view-list-icons | `grid_view` | 351B | `58652df6` |
| visibility | `visibility` | 698B | `70d68611` |

## 体积预算

- SVG 合计：**11,316 B ≈ 11 KiB**（28 个；替换前 bloom DCI 为 2,966,788 B）。
- 预算门禁：内嵌合计 ≤ 4 MiB（`scripts/gate-icons.sh` 复核）。

## 解析链与开关

运行时注册 > 内嵌 builtin > 系统图标（仅 Linux 显式开启，
`set_system_icons(true)`，默认关）。

## 维护说明

- `scripts/inventory-icons.sh` 是 bloom 时代的审计脚本（扫描系统 bloom
  并重建 manifest）。当前 manifest 由 Material Symbols 替换流程生成；
  为避免误用 bloom 覆盖，脚本在 manifest 为 Apache-2.0 时默认拒绝运行，
  确需恢复 bloom 审计时加 `--bloom`。
- 替换/新增图标后：更新 MANIFEST.json 的真值（sha256/bytes），跑
  `bash scripts/gate-icons.sh`，并同步 Vela 侧的许可证/SBOM 门禁。
