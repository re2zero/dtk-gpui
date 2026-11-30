# HANDOFF-039（会话 #35 / runner-lane1 round9 → 下一会话）
日期：2026-11-29  基线：git main @ `c45f6ec`（T49 已提交；本交接随后单独提交）
本会话：T49（ToolTip）完成并手动验收；M9 进度 1/9。

## 一句话状态
**T49（ToolTip）done**。下一可用任务：**T50（Dialog，账本 todo 未认领）**，其后
T51 Message → T52 Drawer → T53 Effects → T54 Menu → T55 Window → T56 Widget →
T57 FileDialog（M9 剩余 8 页）。T49 走**手动验收**（`relay.js task verify` 的 600ms
超时插件 bug 仍在，见 HANDOFF-038「重要发现」——完成时用 `task done`）。

## 本会话完成（T49）
- **探针** `tools/probe/t49_tooltip.cpp`：
  - 六个 DArrowRectangle（**FloatWidget** 模式，父窗口 1100×780 Base 底）：
    四向内容 88×28 + 圆角箭头 90×40（"深度音乐"）与 300×300 卡片；亮暗两轮；
  - 关键坑：`DArrowRectangle::move(x,y)` 是重载（把箭头尖对到屏幕坐标），
    放置必须显式 `r->QWidget::move(x,y)`；`show()` 同理要 `QWidget::show()`；
  - 追加 `QToolTip::showText` 抓真实 **QTipLabel**（屏上 tooltip 真身）：
    geometry 86×28 / 150×28、lineSpacing 24、advance 80/144；
  - 输出 `/tmp/probe/out49/{arrows,arrows-dark,arrows-tip,arrows-qtip-80,-144}.png`
    + `probe_{light,dark}.txt`（几何/像素 dump）。
- **实机取证** `tools/probe/t49_live.sh`：collections 起窗 → 切浅色 → 侧栏 ToolTip →
  悬停按钮 3.2s → 截图。**取证真值**：DToolTip 卡片 86×28、位于按钮底下方 9px；
  圆角 8；1px 描边（边界像素 234）；底色 #F8F8F8；文字 16px TextTips 60%；
  平台阴影边缘 α≈7、~7px 衰减。输出 `/tmp/probe/out49/live/`。
  坑：scrot 不覆盖同名文件（要 rm）；hover 坐标用按钮中心 (1004,128)
  （按钮检测别把下方文案包进 bbox）。
- **真值（PLAN「T49 决策」全文）**：
  ① collections 两个样例都是 FloatWidget：body = 内容 + 2×margin + 箭头
     （Bottom 圆角箭头：body = 内容+10+24；箭头视觉凸出只有 ah/4 = 6px，
     贝塞尔中点 = cy − ah/4，实测 music 底边 757、尖端 773.5）。
  ② 1px 描边 = **半覆盖**：Qt 笔居中于路径 → 相邻像素各 50%（边界 235 =
     248−13）；旧实现 α25 整列 → 220（深 15 级）。改有效 α **13**。
  ③ 阴影 = **高斯**：QGraphicsDropShadowEffect blur20 → σ≈5、边缘 α≈11-12
     （合成 244/255）、~8px 衰减；旧 16 层等 α（合计 24）→ 边缘 231、扩散 25px。
     改正态 CDF 标定分层（第 k 层半宽 k·blur/16，α_k = A·[Φ(d_k/σ)−Φ(d_{k−1}/σ)]）。
  ④ DToolTip 屏上是 **QTipLabel**（非 DTipLabel）：应用字体 **16px**（T7=13 只
     适用 DTipLabel 类）、宽 = advance + 6、高 = fm.height(24) + 4 = 28。
  ⑤ hover 卡片顶 = 按钮底 + 9（Qt 放光标下方 23px）。
- **实现**：`widgets/src/tooltip.rs`（`ARROW_BORDER_ALPHA_EFFECTIVE=13`、
  `arrow_shadow_layers` 重写 + `arrow_shadow_layers_with_alpha` + `normal_cdf/erf`、
  `tooltip_size` 改 QTipLabel 度量、`ToolTip` 卡片改 canvas 自绘底/描边/阴影、
  悬停偏移 4→9）；`widgets/src/lib.rs` 再导出；`gallery/src/main.rs` 文案更新；
  `tools/regression-pages.tsv` ToolTip 行重写。
- **验收证据**（遮内部文本，只比描边环+阴影）：
  - 四向箭头 meanΔ 0.63–0.97、maxΔ 12–29、>12 像素 0–109/11.8k（旧 left 4.62/19%）；
  - 圆角音乐泡 0.87（亮）/0.30（暗，maxΔ5/0 超阈）；300×300 卡片边带 0.32–0.40；
  - 实机 gallery 悬停 2s：卡片 86×28 与 Qt 同值；hover 截图
    `/tmp/probe/out49/live/gallery-hover.png`；
  - `cargo test --workspace` **322 绿**（16+19+20+267；3 个单测改写）；
  - `oracle.sh --gallery --pages ToolTip`（亮）+ `--dark` 重截（与直截 0 差）；
  - TSV pass；`click_tour.sh --page ToolTip` ok。

## 探针/环境教训（增量）
- `DArrowRectangle` 的 `move/show` 都是重载（箭头尖定位），探针摆位用
  `QWidget::move`/`QWidget::show`。
- QGraphicsDropShadowEffect 的视觉口径：**不要**按「颜色 α × 层数」估；实测
  边缘只有 α/2、σ = blur/4、衰减 ~1.6σ。用 CDF 反推分层 α 才能同时对上
  「边缘浓度」和「衰减长度」。
- DToolTip 的类 API（sizeHint = 文本+PM_FrameRadius）**不是屏上真值**——屏上是
  QToolTip/QTipLabel；同类陷阱以后遇到 QToolTip/QMenu 等平台窗口先抓 live。
- 应用字体 16px → DFontSizeManager 各档 +2（T7 屏上 15），但 QTipLabel 不绑
  DFontSizeManager，直接 16。
- gallery 页面布局对文本宽度敏感：改文案（tooltip 卡片 caption）会把下方整块
  内容推移 ~18px，diff 前务必重新定位 body（不要复用旧坐标）。

## 下一步精确动作（T50 Dialog，M9 第 2 页）
1. `relay.js task claim T50` → 读 PLAN「当前焦点」「关键规格速查」里 DDialog 条目
   （DEFAULT_WIDTH 380、BORDER_RADIUS 4、BUTTON_HEIGHT 28；Normal/Warning/
   Recommend 色序）+ T26 决策（About/License 0.75/0.8 预览、右列 193 滚动、T5/T8/
   T10 字号、quirk 不透明 BrightText）。
2. 探针 `tools/probe/t50_dialog.cpp`：DDialog 显式 show + processEvents 后 grab
   （T26 已有先例）；测 380 宽、标题 T5、按钮 28 高/圆角 4/三色、DInputDialog。
   **注意**：DDialog 有 DTitlebar（关闭钮），grab 整窗；深色需 X11 真跑。
3. gallery Dialog 页逐控件 diff（注意 About 0.75 / License 0.8 预览缩放）。
4. 验收四件套 + `relay.js task done T50`（verify 会假超时）。

## 风险与阻塞
- relay `task verify` 超时 bug（600s→600ms）未修：手验后 `task done`。
- 并行会话：本轮无（chain.lock 由本 runner 持有，round9）。动
  `gallery/src/main.rs` 前照例 `git log -1` + `git status` 核对。
- `.relay/work/T49/` 已被任务 cleanup 覆盖；证据在 `/tmp/probe/out49/`（未入库，
  重跑 `t49_tooltip` + `t49_live.sh` 可重建）。

## 上下文指针
- T49：`widgets/src/tooltip.rs`（文件头 + 常量注释有完整真值）、
  `tools/probe/{t49_tooltip.cpp,t49_live.sh}`、
  `tools/regression-shots/{,dark/}ToolTip.png`、PLAN「T49 决策」。
- 工具链：`tools/probe/{probe_lib.h,build.sh}`、`tools/widget_diff.py`、
  `tools/click_tour.sh`、`tools/oracle.sh`。
