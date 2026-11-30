# 看板：dtk-gpui

- 状态：active · 阶段：execute
- 当前里程碑：M2
- 任务进度：21/29 done（72%）
- 门禁：proposal approved · plan approved
- 心跳：22m 前 · 渲染：2026-11-29 02:23:26

## 任务

| ID | 任务 | 状态 | 里程碑 | 认领 | 尝试 | 审计 |
|----|------|------|--------|------|------|------|
| T1 | git init 并搭建 cargo workspace 骨架：根 Cargo.toml members theme/icons/widgets/gallery + 根 facade crate（dtk-gpui，src/lib.rs re-export 三库）；gpui-kit 0.11.0 依赖到位 | done | M0 | - | 1 | none |
| T2 | theme：实现 DTK 颜色系统——四张色表（dguiapplicationhelper.cpp L793-867 全值）、Disabled/Inactive 派生规则、toColorType(阈值191)、adjustColor/blendColor、DtkPalette Global(11 扩展角色)、gpui-kit Theme JSON 映射、set_palette_type 浅深切换 | done | M0 | - | 2 | none |
| T3 | tools/oracle.sh：Qt collections 截图管线——启动/定位窗口(wmctrl+xdotool)/scrot 截图存 golden/<page>.png，支持 --check 与 --all | done | M0 | - | 1 | none |
| T4 | gallery 壳：主窗口+侧边导航+DTitlebar 雏形+浅/深 DButtonBox 切换+16 页占位路由+--page/--screenshot 离屏截图参数 | done | M0 | - | 2 | none |
| T5 | icons：DCI 容器解析器（magic DCI/version/fileCount 3B LE/72B 节点树/symlink/list/dataRef）+ 对照 dtkcore ddcifile.cpp 的单测（用系统 bloom .dci 验证） | done | M1 | - | 1 | none |
| T6 | icons：DCI 包内布局与匹配——/<size>/<mode.theme>/<scale>/ 树、层名属性链(prior/alpha8/Np/palette 8段)、matchIcon 权重 mode+2 theme+1、theme 不跨亮暗回退、HiDPI ceil(dpr) 层选择 | done | M1 | - | 1 | none |
| T7 | icons：渲染管线——webp 解码(含动图逐帧)、alpha8 灰度、DDciIconPalette 4 角色着色、adjustColor 层微调、系统 .dci 渲染像素冒烟测试 | done | M1 | - | 1 | none |
| T8 | icons：三级查找链+Icon::from_theme——dsg 用户级→系统级→built-in 兜底→XDG bloom SVG 兜底、XDG SVG ColorScheme 注入、结果全局缓存、亮暗主题联动 | done | M1 | - | 1 | none |
| T9 | gallery：图标矩阵页（系统图标陈列+亮暗对比+DCI palette 着色演示） | done | M1 | - | 1 | none |
| T10 | widgets：按钮族——DPushButton/DSuggestButton/DWarningButton/DIconButton(hover 放大动画)/DToolButton/DButtonBox(滑块动画)/DFloatingButton/DCommandLinkButton；generatedBrush 等价 hover/press 特征色 | done | M2 | - | 2 | none |
| T11 | widgets：输入族——DLineEdit/DPasswordEdit(显隐眼)/DSearchEdit(编辑态)/DFileChooserEdit/DSpinBox/DTextEdit | done | M2 | - | 2 | none |
| T12 | widgets：选择器族——DSwitchButton(轨道24x20/30x24)/DCheckBox/DRadioButton/DSlider(横竖+刻度) | done | M2 | - | 1 | none |
| T13 | widgets：进度与加载——DProgressBar/DColoredProgressBar/DIndeterminateProgressBar/DSpinner(三尺寸) | done | M2 | - | 2 | none |
| T14 | widgets：容器与基础对话框——DFrame/DHorizontalLine/DVerticalLine/DDialog(宽380/圆角4/按钮 Normal-Warning-Recommend)/DInputDialog | done | M2 | - | 1 | none |
| T15 | widgets：DStyledItemDelegate 等价（三背景型 ClipCorner/Rounded/NoBackground+margins）+DListView+DBounceAnimation 回弹动画 | done | M3 | - | 1 | none |
| T16 | widgets：DBackgroundGroup/DGroupBox/DTreeView/DHeaderView | done | M3 | - | 1 | none |
| T17 | widgets：DScrollBar/DScrollArea DTK 定制样式 | done | M3 | - | 1 | none |
| T18 | widgets：DTabBar 基础（closable/movable/拖入反馈；跨窗拖拽 P2）+DImageViewer | done | M3 | - | 1 | none |
| T19 | widgets：DAlertControl——告警描边(DPalette TextWarning)+DTipLabel 浮层+定时消失动画，接入 DLineEdit/DSpinBox | done | M4 | - | 1 | none |
| T20 | widgets：DArrowRectangle(四向箭头/圆角/阴影)+DToolTip | done | M4 | - | 1 | none |
| T21 | widgets：DFloatingWidget/DFloatingMessage/DMessageManager(窗口顶部滑入) | done | M4 | - | 1 | none |
| T22 | widgets：DDrawer/DDrawerGroup/DHeaderLine/DSwitchLineExpand | todo | M4 | - | 0 | none |
| T23 | widgets：DWaterProgress(水波)/DCircleProgress(可点击圆环)/DTickEffect(擦除特效) | todo | M4 | - | 0 | none |
| T24 | widgets：DCrumbEdit/DKeySequenceEdit(快捷键录制)/DIpv4LineEdit(四段) | todo | M4 | - | 0 | none |
| T25 | widgets：DMainWindow/DTitlebar 完整（菜单/内嵌控件/窗口三键绘制/全屏自动隐藏）+窗口壳(18px 圆角+客户端阴影边距, X11) | todo | M5 | - | 0 | none |
| T26 | widgets：DAboutDialog/DLicenseDialog | todo | M5 | - | 0 | none |
| T27 | widgets：DFileDialog | todo | M5 | - | 0 | none |
| T28 | widgets：SizeMode 紧凑模式贯穿（DSizeModeHelper element 等价宏：圆角6/8 等全量取值切换）+HiDPI | todo | M5 | - | 0 | none |
| T29 | 回归：16 页全量 oracle 对照生成 regression-report.md + README/使用文档（含图标使用说明） | todo | M5 | - | 0 | none |

## 最近轮次

| 轮 | 时间 | 任务 | 退出 | 耗时(s) |
|----|------|------|------|---------|
| 1 | 2026-11-29T00:16:32+08:00 | T14 | -9 | 1800.1 |
| 1 | 2026-11-29T01:13:01+08:00 | T14 | 0 | 2666.3 |
| 2 | 2026-11-29T01:51:51+08:00 | T20 | 0 | 2330.6 |

## 审计结论

（尚无审计轮）

## 会话

- #9 `sess_82d7bfa6-dce8-49b3-9145-53aefc8c1b09` done 交接 .relay/journal/HANDOFF-008.md
- #10 `sess_04c98d79-bbbf-4e17-be12-92785348abaa` done 交接 .relay/journal/HANDOFF-010.md
- #11 `sess_ea204da0-0e26-4be1-af65-31fa1542697d` done 交接 .relay/journal/HANDOFF-011.md
