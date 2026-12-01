# NOTICE — 内嵌图标资产来源与许可证

本目录（`icons/assets/`）的内嵌图标提取自 **bloom**（deepin-desktop-theme，
Deepin 官方默认图标主题）：

- 上游：<https://github.com/linuxdeepin/deepin-desktop-theme>
- 许可证：**GPL-2+**（`/usr/share/doc/deepin-theme-bloom/copyright`）
  - `dci/*.dci`：`/usr/share/dsg/icons/bloom/<name>.dci`
  - `xdg/*.svg`：`/usr/share/icons/bloom/**/<name>.svg`
- 再分发：GPL-2+ 允许再分发；本库按原样携带（未修改像素数据），
  归属与哈希真值见 [MANIFEST.json](MANIFEST.json)，由 `icons/build.rs`
  构建期校验（sha256 不符即构建失败）。
- 范围：仅内嵌 widgets/gallery 实际引用的子集（28 个，见
  `docs/icon-assets.md` 审计）；不是完整 bloom 主题。
