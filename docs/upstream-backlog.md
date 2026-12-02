# 上游 / 替代能力记录（M15）

> 定位：**只记录、不实施**。本文件收录当前 gpui-pre / gpui-kit 上游缺失、而 DTK
> 视觉或桌面集成需要的能力，写清「缺什么上游 API、现在怎么绕、什么条件下才值得
> 立项」。任何一项在触发条件出现前，不修改产品代码、不 fork 上游、不改动 DTK
> 像素 oracle 基线。
>
> 记录日期：2026-12-02。上游基线：gpui-pre 0.3.14 / gpui-kit 0.11.0。
> 参照源：gpui-fusion（仅阅读借鉴；GPUI 核心 Apache-2.0、cradiy 包 MIT，
> 复制代码须保留原始声明）。

## 判定原则

1. **不 fork**：上游没有的能力，优先在 `dtk-gpui` 内用现有 `canvas` / 多层
   `paint_quad` / 主题色近似，其次才考虑上游 PR。
2. **像素 oracle 优先**：替代方案必须能通过现有 golden 截图对照；做不到就保持
   「已知差异」并记录在案，不擅自改基线。
3. **触发才立项**：每项都给出可观察的触发条件（验收项、稳定像素差异、应用壳
   明确需求）。未触发时只维护本表。
4. **记录可复现证据**：新增结论时附上实测命令/截图路径与日期。

## 能力清单

| 能力 | 上游缺口（所需 API） | 当前替代方案 | 触发条件 |
|---|---|---|---|
| backdrop blur / LiquidGlass | `Style.backdrop_blur` 字段、`paint_backdrop_blur` 绘制路径、`BackdropShader`（离屏采样 + 模糊 + 合成） | 半透明复合色近似：`WindowFrame` 用不透明度叠加主题色；浮层用实色 + 阴影 | DTK 窗口/浮层模糊被列为验收项，或 golden 对照出现稳定可见的模糊差异 |
| 四边独立边框色 | `Quad` 边框需 `Edges<Hsla>`；`border_color` 只能整圈单色 | `canvas` 里 4 条 `paint_quad`（或 1px 线）分别上色；圆角处用两段近似 | 边框像素对照出现稳定差异（如深色主题上亮下暗），且影响多个控件 |
| 边框/动画渐变 | 边框渐变无独立 API；`linear_gradient` 仅 2 个停靠点 | 无边框渐变：用背景渐变 + 1px 内描边模拟；多停靠点用 canvas 逐列铺色 + `with_animation` 插值 | 设计稿要求 >2 停靠点或边框随时间过渡，且无法用静态近似通过对照 |
| color SVG（渲染器级换色） | 渲染器无「按符号/路径替换颜色」接口与缓存 | `icons` crate 已有 DCI/SVG 调色板替换（`DtkIcon` 按主题重着色）；不支持的 SVG 走预生成变体 | 需要任意第三方 SVG 语义换色（非预置图标集），或运行时动态配色 |
| 系统托盘 | 平台核心无 StatusNotifierItem / AppIndicator 集成 | 无。应用壳可自行通过 zbus 实现 SNI，再让本库提供图标/菜单组件 | 应用壳提出系统托盘需求，且目标桌面为 DDE（SNI） |
| Wayland 内部 DnD / 拖拽图标 | 平台核心无 Wayland 内部拖拽会话与拖拽图标表面（layer-shell 级别） | X11 走 XDND（gpui 已支持外部拖拽）；Wayland 仅记录，不实现 | 目标会话切到 Wayland 且应用需要窗口内/跨窗拖拽 |
| 3D / media / 粒子 / fluid / SDF | 上游无渲染管线扩展点（自定义 shader 仅限既有图元） | 不替代；明确不纳入本库范围 | 不立项（与 DTK 桌面控件目标无关） |
| 多窗口共享 GPU 上下文 / 跨窗合成 | `Application` 级 surface 共享未暴露 | 单窗口各自渲染；跨窗动画用状态同步近似 | 出现跨窗连续动画/共享纹理的验收需求 |

## 逐项说明

### 1. backdrop blur / LiquidGlass

- **缺什么**：gpui-fusion 的做法是 `Style.backdrop_blur` + `paint_backdrop_blur` +
  `BackdropShader`，在绘制前对背景做离屏采样与高斯模糊，再与前景色合成。
  gpui-pre 0.3.14 的 `Style` 没有该字段，`Window` 也没有暴露背景纹理采样。
- **现状**：`widgets/src/window.rs` 的窗口壳与 `floating.rs` 的浮层用「半透明底 +
  阴影 + 边框」近似；`docs/platform-matrix.md` 记录该差异。
- **替代路径（若触发）**：优先上游 PR（字段 + 绘制钩子）；退路是在 `canvas`
  里读取窗口截图纹理自行模糊（成本高，且 X11 合成器差异大），仅作为实验分支。
- **触发条件**：DTK 窗口/浮层模糊进入验收项，或 golden 对照中模糊差异稳定可见
  （例如 `DTK/WindowRadius` + 模糊背景组合）。
- **验证口径**：同机 DDE 会话截图对照圆角/模糊边缘；Xvfb 下需真合成器
  （`kwin_x11 --replace`）才有 ARGB 混合，参考 `docs/a11y.md` 的环境说明。

### 2. 四边独立边框色

- **缺什么**：`Styled::border_color` 对四边同色；`Quad` 的边框是单色描边，
  没有 `Edges<Hsla>`。DTK 的 `DStyle` 在深色主题下常出现「上亮下暗」的 1px 边框。
- **现状**：需要时在 `canvas` 内用 4 条 `paint_quad` 分别绘制，圆角处用两段
  1px 线近似（现有 `Frame`/`HeaderLine` 有局部用法）。
- **触发条件**：边框像素对照出现稳定差异且影响多个控件；单控件可继续用 canvas。
- **验证口径**：`scripts/gate-all.sh` 的截图对照 + 深/浅主题各一张。

### 3. 边框/动画渐变

- **缺什么**：`linear_gradient` 只接受 2 个停靠点；边框没有独立渐变 API；
  没有「渐变值随动画插值」的一等支持。
- **现状**：多停靠点用 canvas 逐列铺色；渐变过渡用 `with_animation` 手动插值
  两个端点色（`motion` 模块的 `ease_out_cubic` 可复用）。
- **触发条件**：设计稿要求 >2 停靠点或边框颜色随时间过渡，且静态近似无法通过
  像素对照。
- **验证口径**：动画中间帧截图（`SCREENSHOT_MODE` 冻结终态，中间帧用录屏抽帧）。

### 4. color SVG

- **缺什么**：渲染器没有按 SVG 符号/路径替换颜色的接口，也没有对应缓存。
- **现状**：`icons` crate 已实现 DCI/SVG 调色板替换（`DtkIcon` 按 Light/Dark
  重着色），覆盖 DTK 自带图标集；第三方任意 SVG 只能预生成颜色变体。
- **触发条件**：需要任意第三方 SVG 的语义换色（而非预置图标），或运行时动态
  配色（如用户自定义强调色）。
- **验证口径**：主题切换截图 + `scripts/gate-icons.sh` 的图标清单校验。

### 5. 系统托盘

- **缺什么**：平台核心没有 StatusNotifierItem/AppIndicator 集成（无 tray 图标、
  无 DBusMenu）。
- **现状**：不实现。应用壳可自行用 zbus 注册 SNI，本库只提供图标与菜单组件。
- **触发条件**：应用壳提出系统托盘需求，且目标桌面为 DDE（SNI 协议）。
- **验证口径**：真实 DDE 会话挂载/卸载托盘图标；Wayland 会话另计。

### 6. Wayland 内部 DnD / 拖拽图标

- **缺什么**：平台核心无 Wayland 内部拖拽会话与拖拽图标表面；X11 的 XDND
  外部拖拽已有支持。
- **现状**：X11 走 XDND；Wayland 下不提供窗口内/跨窗拖拽，只记录。
- **触发条件**：目标会话切到 Wayland 且应用需要窗口内/跨窗拖拽。
- **验证口径**：Wayland 会话（`WAYLAND_DISPLAY`）下拖拽用例；当前 CI 不覆盖。

### 7. 3D / media / 粒子 / fluid / SDF

- **结论**：明确不纳入本库范围。gpui-fusion 的这部分能力与 DTK 桌面控件目标
  无关，且需要上游渲染管线扩展；即使上游支持也不跟进。
- **触发条件**：无（不立项）。

### 8. 多窗口共享 GPU 上下文 / 跨窗合成

- **缺什么**：`Application` 级 surface 共享未暴露；跨窗动画需要各自重绘。
- **现状**：单窗口各自渲染；跨窗动画用共享状态近似（同一 `Entity` 驱动多窗）。
- **触发条件**：出现跨窗连续动画/共享纹理的验收需求。

## 维护规则

- 新增条目按上表列补齐「上游缺口 / 替代方案 / 触发条件」，并在「逐项说明」
  里给出验证口径。
- 触发条件满足时才在 `.relay` 计划里立项（新任务需走 `relay_new` 变更包），
  本文件不改产品代码。
- 上游升级（gpui-pre / gpui-kit）后逐项复核：已补齐的能力标记「已可用」并
  给出最小版本，不删除历史记录。
