# 看板：dtk-gpui

- 状态：done · 阶段：done
- 当前里程碑：M10
- 任务进度：27/27 done（100%）
- 门禁：proposal approved · plan approved
- 心跳：20m 前 · 渲染：2026-11-30 04:54:44

## 任务

| ID | 任务 | 状态 | 里程碑 | 认领 | 尝试 | 审计 |
|----|------|------|--------|------|------|------|
| T35 | 全局锯齿诊断与抗锯齿修复：新建 tools/edge_metrics.py 量化边缘平滑度（水平/垂直扫描统计硬跳变 vs 渐变过渡：相邻像素色差大且无中间过渡像素记为硬边；gallery 截图与 tools/golden 同页对比），按 golden 基线标定阈值并固化到脚本默认值；据此定位并修复锯齿源：1px 描边/浮雕像数坐标统一 +0.5px（T31/T33 已验证手法，全仓排查）、div border/quad 圆角、静态图 ScaledContents 非整数缩放采样、BoxShadow 硬边界、canvas Path 填充精度 | done | M6 | - | 2 | none |
| T36 | gallery 交互崩溃清零：新建 tools/click_tour.sh 点击巡检（xdotool 遍历 25 页：每页点击全部可交互控件/双击/滚轮/右键，GUI 独占逐页执行；RUST_BACKTRACE=1 捕获 panic；--all 全量 / --page X 单页，发现崩溃退出非零并打印 panic 摘录），修复巡检发现的全部崩溃（重点排查：事件回调内 use_keyed_state 残留、unwrap/索引越界、动画 Entity 竞态、id 漂移、滚动+弹层坐标换算） | done | M6 | - | 0 | none |
| T37 | Button 页逐控件校准（SOP 见 PLAN.md 方法论）：DPushButton/DSuggestButton/DWarningButton/DIconButton/DToolButton/DButtonBox/DFloatingButton/DCommandLinkButton 八变体逐个 C++ oracle 取各状态真值（normal/hover/press/disabled × 亮暗：generatedBrush 特征色、圆角 6/8、36px 高、IconButton hover 放大动画帧），与当前实现逐像素 diff 修复；顺带修复本页巡检崩溃 | done | M7 | - | 0 | none |
| T38 | Edit 页逐控件校准：DLineEdit/DPasswordEdit(显隐眼)/DSearchEdit/DFileChooserEdit/DSpinBox/DTextEdit/告警描边+DTipLabel 浮层，各状态 oracle 真值 diff 修复（Button 底 #E5E5E5、聚焦 2px Highlight 且内容不位移、36px 高、图标 18/24） | done | M7 | - | 0 | none |
| T39 | Slider 页逐控件校准：DSwitchButton(轨道 50×24/30×24)、DCheckBox/DRadioButton(16px 勾/点几何与线宽)、DSlider(槽高 4；已知差异重点修：柄从 gpui-kit 圆点改为 DTK 带描边圆形 handle 16×20/20×24、刻度)，各状态 oracle diff | done | M7 | - | 0 | none |
| T40 | ProgressBar 页逐控件校准：0/45/62/100 四态 + 格式文本 + DColoredProgressBar 四色，条厚 8、圆角、轨道底色、文本位置 oracle diff | done | M7 | - | 0 | none |
| T41 | Spinner 页逐控件校准：DSpinner 16/32/48（弧线起止角/线宽/转速）+ DIndeterminateProgressBar 300×35 speed 150，动画平滑度与 AA oracle diff | done | M7 | - | 1 | none |
| T42 | Layout 页逐控件校准：DFrame 圆角 8/6 与直角变体、DHorizontalLine/DVerticalLine 1px（10% 前景）、布局间距 10，oracle diff | done | M7 | - | 0 | none |
| T43 | ListView 页逐控件校准：DStyledItemDelegate 三背景型 ClipCorner/Rounded/NoBackground、选中/hover 行背景、行高 40、DBounceAnimation 回弹，oracle diff | done | M8 | - | 1 | none |
| T44 | ScrollBar 页逐控件校准：手柄 2px/hover 4px、圆角 4、浅/深/滚动中三态、轨道透明底，oracle diff | done | M8 | - | 0 | none |
| T45 | Tree 页逐控件校准：DTreeView 三态行背景圆角 8、DHeaderView 排序箭头/分区、DGroupBox 标题/边框、DBackgroundGroup 圆角裁切，oracle diff | done | M8 | - | 0 | none |
| T46 | TabBar 页逐控件校准：条高 40/命中 36、圆角 8/6、closable 关闭钮 22 槽/movable 拖拽/添加钮 36/flash 圈，oracle diff | done | M8 | - | 0 | none |
| T47 | ImageViewer 页逐控件校准：缩放采样质量（1.2^ 步进锚点不动）、旋转/裁剪后画质、工具按钮态，oracle diff | done | M8 | - | 4 | none |
| T48 | RubberBand 页逐控件校准：1px accent 30% 描边半像素对齐复核（单行 0.30α vs oracle 0.28α+余晖）、拖拽 normalized 几何、与 golden 静态图对照 | done | M8 | - | 0 | none |
| T49 | ToolTip 页逐控件校准：DArrowRectangle 四向箭头 12×8/16×16、圆角箭头 40×24 贝塞尔、圆角 8/6、1px 描边、分层阴影平滑度，oracle diff | done | M9 | - | 0 | none |
| T50 | Dialog 页逐控件校准：DDialog 380 宽/圆角 4/按钮 Normal-Warning-Recommend 色序与 28px 高、DInputDialog、About/License 0.75/0.8 预览排版，oracle diff | done | M9 | - | 0 | none |
| T51 | Message 页逐控件校准：DFloatingWidget 圆角 18/阴影 blur 校准、DFloatingMessage 图标 30/关闭圆钮 32、滑入动画 opacity/尺寸曲线，oracle diff | done | M9 | - | 0 | none |
| T52 | Drawer 页逐控件校准：DHeaderLine 30/38、DDrawer 分隔线 3px 10% 前景、DSwitchLineExpand/DArrowLineDrawer、展开动画 InQuad、互斥组，oracle diff | done | M9 | - | 0 | none |
| T53 | Effects 页逐控件校准：DCircleProgress 圆环 QRect 怪癖几何/点击 +10、DWaterProgress 波形/气泡/投影 blur4、DTickEffect 快照位移平滑，oracle diff | done | M9 | - | 0 | none |
| T54 | Menu 页逐控件校准：右键 DMenu 面板（radius 8、1px 8% 边框、项高 32、hover Highlight 白字、分隔线 2px、子菜单箭头 4×9）、悬停描边动画 alpha 曲线、四卡静态图采样，oracle diff | done | M9 | - | 0 | none |
| T55 | Window 页逐控件校准：DTitlebar 50/三键 DCI 字形/hover 10% 叠层、侧边栏、窗口壳 18 圆角 + 阴影边距、QMenu 面板、DShadowLine 渐变，oracle diff | done | M9 | - | 0 | none |
| T56 | Widget 页逐控件校准：DCalendarWidget 391 全要素（导航 58/周标题 40/日期行 40/今日 38 圆点/周末 accent）与 golden 逐像素复核、弹层菜单 | done | M9 | - | 1 | none |
| T57 | FileDialog 页逐控件校准：工具条 58/侧栏 11 项 42 行高/内容卡片 197.5×194/页脚滑杆（0.72 预览对齐 DFileDialog_2），oracle diff | done | M9 | - | 1 | none |
| T58 | Icons 页复核：DCI 渲染 AA（webp 缩放采样）、palette 4 角色着色、亮暗两态、XDG SVG 兜底染色 | done | M10 | - | 0 | none |
| T59 | SizeMode 页复核：紧凑模式贯穿真值表（frame radius 6/8、button 24/36、switch 24×20/30×24 等全表）+ HiDPI 读数 | done | M10 | - | 0 | none |
| T60 | LCDNumber AA 复核：七段斜边 AA（现 mean Δ1.7/255、>40 像素 33/3477 集中斜边）目标 mean Δ≤1.0 且 >40 像素≤10；浮雕线 +0.5px 对齐复核 | done | M10 | - | 0 | none |
| T61 | 全量回归收尾：oracle.sh --all 16/16 通过 0 占位 0 缺失、cargo test --workspace 全绿、深色全套（regression-shots/dark + 各页 --dark 抽查）、README 与 regression-known-issues 更新（关闭本轮已消解条目）、交接 | done | M10 | - | 0 | none |

## 最近轮次

| 轮 | 时间 | 任务 | 退出 | 耗时(s) |
|----|------|------|------|---------|
| 4 | 2026-11-29T20:39:13+08:00 | T52 | 0 | 2717.6 |
| 5 | 2026-11-29T21:37:16+08:00 | T53 | 0 | 3482.9 |
| 1 | 2026-11-30T00:32:29+08:00 | T55 | 0 | 4688.3 |
| 2 | 2026-11-30T01:53:14+08:00 | T56 | 0 | 4844.4 |
| 3 | 2026-11-30T03:02:07+08:00 | T57 | 0 | 4132.8 |
| 4 | 2026-11-30T03:32:24+08:00 | T58 | 0 | 1817.7 |
| 5 | 2026-11-30T04:07:12+08:00 | T59 | 0 | 2087.3 |
| 6 | 2026-11-30T04:34:41+08:00 | T60 | 0 | 1649.6 |

## 审计结论

（尚无审计轮）

## 会话

- #46 `sess_eb0cc9e7-2992-4ed0-9571-85c428ba0f59` done 交接 .relay/journal/HANDOFF-050.md
- #47 `sess_dfbae071-e7bf-4712-8755-f6b064c8dbed` done 交接 .relay/journal/HANDOFF-051.md
- #48 `sess_fd839afb-2c8a-4f7b-8287-28f71527836f` done 交接 .relay/journal/HANDOFF-052.md
