# 图标资产审计（T9）

> 由 `scripts/inventory-icons.sh` 生成；源头 [MANIFEST.json](../icons/assets/MANIFEST.json)。
> 许可证：bloom（deepin-desktop-theme）**GPL-2+**，允许再分发；本库以
> 内嵌子集形式携带并在 NOTICE 中保留归属（决策：只内嵌实际引用子集）。

## 引用清单（28 个可定位 + 0 个缺失）

| 图标名 | 格式 | bloom 来源 | 大小 | sha256 前 8 位 |
|---|---|---|---|---|
| application-json | dci | `/usr/share/dsg/icons/bloom/application-json.dci` | 151,841B | `493a05b2` |
| application-pdf | dci | `/usr/share/dsg/icons/bloom/application-pdf.dci` | 155,199B | `44795fa6` |
| application-x-archive | dci | `/usr/share/dsg/icons/bloom/application-x-archive.dci` | 136,881B | `0804576a` |
| audio-x-generic | dci | `/usr/share/dsg/icons/bloom/audio-x-generic.dci` | 187,127B | `d021b16f` |
| computer | dci | `/usr/share/dsg/icons/bloom/computer.dci` | 113,236B | `2c2dfd1d` |
| deepin-music | dci | `/usr/share/dsg/icons/bloom/deepin-music.dci` | 144,353B | `8bfd636c` |
| deepin-terminal | dci | `/usr/share/dsg/icons/bloom/deepin-terminal.dci` | 104,163B | `286b8719` |
| dialog-warning | dci | `/usr/share/dsg/icons/bloom/dialog-warning.dci` | 7,300B | `09212e53` |
| folder | dci | `/usr/share/dsg/icons/bloom/folder.dci` | 73,184B | `cf4960bd` |
| folder-desktop | dci | `/usr/share/dsg/icons/bloom/folder-desktop.dci` | 100,684B | `2b6811d0` |
| folder-documents | dci | `/usr/share/dsg/icons/bloom/folder-documents.dci` | 104,666B | `fbf08bb3` |
| folder-downloads | dci | `/usr/share/dsg/icons/bloom/folder-downloads.dci` | 115,628B | `108f4f28` |
| folder-music | dci | `/usr/share/dsg/icons/bloom/folder-music.dci` | 176,978B | `63be37e9` |
| folder-open | dci | `/usr/share/dsg/icons/bloom/folder-open.dci` | 76,302B | `535d0cc8` |
| folder-pictures | dci | `/usr/share/dsg/icons/bloom/folder-pictures.dci` | 99,598B | `ade392d0` |
| folder-recent | dci | `/usr/share/dsg/icons/bloom/folder-recent.dci` | 133,585B | `d42ada03` |
| folder-videos | dci | `/usr/share/dsg/icons/bloom/folder-videos.dci` | 103,984B | `4f4abb8b` |
| image-x-generic | dci | `/usr/share/dsg/icons/bloom/image-x-generic.dci` | 163,131B | `ccf6f262` |
| media-eject-symbolic | svg | `/usr/share/icons/bloom/actions/16/media-eject-symbolic.svg` | 936B | `f24e46e1` |
| network-workgroup | dci | `/usr/share/dsg/icons/bloom/network-workgroup.dci` | 133,242B | `602540af` |
| preferences-system | dci | `/usr/share/dsg/icons/bloom/preferences-system.dci` | 266,348B | `c2069047` |
| search | svg | `/usr/share/icons/bloom/actions/16/search.svg` | 944B | `1c98ea11` |
| text-plain | dci | `/usr/share/dsg/icons/bloom/text-plain.dci` | 39,769B | `da791b41` |
| user-trash | dci | `/usr/share/dsg/icons/bloom/user-trash.dci` | 197,250B | `d9e47866` |
| video-x-generic | dci | `/usr/share/dsg/icons/bloom/video-x-generic.dci` | 175,673B | `eb11101a` |
| view-hidden | svg | `/usr/share/icons/bloom/actions/24/view-hidden.svg` | 2,004B | `325f5619` |
| view-list-icons | svg | `/usr/share/icons/bloom/actions/16/view-list-icons.svg` | 778B | `1d488e54` |
| visibility | svg | `/usr/share/icons/bloom/actions/24/visibility.svg` | 2,004B | `325f5619` |

## 体积预算

- DCI/SVG 合计：**2,966,788 B ≈ 2897 KiB**（28 个；DCI 为多尺寸容器，含 bitblt/渲染尺寸）。
- 预算门禁：内嵌合计 ≤ 4 MiB（DCI 为多尺寸 × 亮暗双主题容器，单尺寸栅格可大幅缩小但失真；超限先删未引用项，T13 gate-icons 复核）。

## 解析链与开关（T11 落地）

运行时注册 > 内嵌 builtin > 系统图标（仅 Linux 显式开启，
`set_system_icons(true)`，默认关）。
