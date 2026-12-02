# 动效语义（M13）

M13 的动效层：在不改 DTK 像素 oracle 的前提下，提供 presence / selection
indicator / animated number / collapse 四类可组合的动效语义，并接入 ToolTip、
Floating、TabBar、Progress。实现全部建立在 gpui-pre 0.3.14 的
`with_animation` / `with_spring` 之上，不引入逐帧定时器，也不 fork 上游。

## 1. 契约（所有组件共同遵守）

| 契约 | 实现方式 |
|---|---|
| **静止不耗帧** | 动画元素只在未收敛时 `request_animation_frame`；弹簧收敛或一次性动画结束后停帧。组件本身不挂常驻 tick。 |
| **可中断** | 目标变化直接改写 spring 的 target（保留当前位置/速度）或点亮一次性动画的新代次；不排队、不重置到起点。典型：退场中重新显示 → 从当前透明度回弹。 |
| **reduce_motion** | `App::reduce_motion()` 为真时，gpui 动画层对 `with_spring` / `with_animation` 直接渲染终态（一次性动画取末态、循环动画取首帧），且不再排帧；不经过动画层的纯逻辑用 `motion::effective_ms()` 把时长归零。 |
| **截图冻结** | gallery 在 `--screenshot` 启动时调用 `App::set_reduce_motion(true)`，所有页面的有限动效落到终态，回归截图逐像素可复现。 |
| **不破坏 oracle** | 动效只在交互模式生效；TabBar 的滑动选中底在 `reduce_motion` 下自动退回“每个标签自绘选中底”的静态路径（见 §4）。 |

时长与弹簧是 DTK 观感的近似值，不参与逐像素 oracle：

```rust
pub const DURATION_FAST_MS: u64 = 120;   // hover / press 反馈
pub const DURATION_NORMAL_MS: u64 = 180; // 常规进出场
pub const DURATION_SLOW_MS: u64 = 240;   // 较大位移 / 展开收起
pub fn spring_standard() -> SpringConfig; // 临界阻尼 k=400 c=40（无过冲）
pub fn spring_fast() -> SpringConfig;     // 临界阻尼 k=600（短距离移动）
```

## 2. 组件

### Presence（`widgets/src/motion/presence.rs`）

挂载/卸载的“在场”语义：

- **组件本身必须始终渲染**（不要在 `if visible` 里包它，否则状态与退场动画都会丢）；
- `visible = true`：内容挂载，透明度从 `initial_opacity`（默认 0）弹到 1；
- `visible = false`：内容继续渲染，透明度弹回 0；弹簧收敛后一次性卸载超时
  （`presence_exit_ms()` 上界）触发 `finish_exit`，内容才从树里移除；
- 退场中重新显示直接改回目标 1，弹簧保留速度；
- `reduce_motion` 下隐藏立即卸载，不排定时器。

```rust
Presence::new("dialog-presence", visible, card)
    .initial_opacity(0.0) // 可选：只做退场淡出
```

`PresenceState` 同时是可单测的纯状态机：`set_visible` / `take_exit_deadline` /
`finish_exit`。

### SelectionIndicator（`widgets/src/motion/selection_indicator.rs`）

选中项背后的滑动指示条（下划线 / 高亮胶囊）：

- 放在 `relative` 容器里、作为**第一个子元素**（位于内容之下）；
- `IndicatorRect { x, y, width, height }` 是选中项相对该容器的矩形；
- x / y / width / height 各由一条 spring 驱动，选中变化时四维重定向，可中途改选；
- `IndicatorRect` 提供 `right/bottom/center_x/is_empty`，`lerp_rect` /
  `rect_for_selected` 是纯几何辅助。

```rust
SelectionIndicator::new(id, IndicatorRect::new(x, y, w, h), highlight)
    .radius(8.0)
```

### AnimatedNumber（`widgets/src/motion/animated_number.rs`）

数值变化的平滑过渡：

- spring 追踪目标值；默认渲染 `format_number(value, decimals)` 文本；
- `render_with(|v| ...)` 可把插值值画进自定义图形（进度条填充、仪表等）；
- `initial(v)` 指定首次挂载的起始值（默认从目标值开始，不做开场滚动）；
- `format_number` 抑制 `-0`，`format_percent` 追加 `%`。

```rust
AnimatedNumber::new("progress-text", value)
    .decimals(0)
    .render_with(move |v| bar(v / 100.0))
```

### Collapse（`widgets/src/motion/collapse.rs`）

高度过渡：

- 高度 spring 追踪 `0 ↔ content_height`，展开中改主意直接反向；
- 内容始终在树里，由外层 `overflow_hidden` 裁剪；需要“收起后卸载”时再配
  `Presence`；
- **gpui 拿不到内容自然高度**，`content_height` 必须由调用方给出（固定行数/
  行高时是常量；动态内容先测量）。`collapse_height(content_height, progress)`
  是纯函数，Floating 的消息宽高插值也复用它。

## 3. 接入点（M13 首批）

| 控件 | 接入 | 行为 |
|---|---|---|
| ToolTip | `Presence` | 悬停出现淡入；移出后淡出，播完才卸载提示卡片。 |
| Floating | `collapse_height` + 共用 `ease_out_cubic` | 消息宽高 0↔目标的 400ms OutCubic 保持不变（DTK 真值），仅复用 motion 的曲线/插值数学。 |
| TabBar | `SelectionIndicator` | 交互模式下选中底由独立指示条绘制，切换标签时四维滑动；`reduce_motion` 下退回每标签自绘静态底。 |
| ProgressBar | `SpringAnimation`（填充宽度） | 值变化时填充宽度与内置文本切换点一起从当前宽度过渡；`reduce_motion` 下直接落目标，绘制与静态路径一致。 |

gallery 的 Effects 页新增“M13 动效语义（motion）”演示：Presence 显隐、
Collapse 展开、AnimatedNumber 数值弹簧（自定义进度填充）、SelectionIndicator
三项滑动。

## 4. 截图模式与 oracle

`gallery/src/main.rs` 在 `--screenshot` 时：

```rust
if SCREENSHOT_MODE {
    cx.set_reduce_motion(true);
}
```

效果：

- 一次性动画（TabBar 闪烁、Floating 消息）直接渲染末态；
- 循环动画（跑马灯、Spinner、不确定进度条）渲染首帧，不再随截图时刻漂移；
- 弹簧（Presence / Collapse / Progress / Indicator）直接落目标值；
- TabBar 在 `reduce_motion` 下不绘制 `SelectionIndicator`，选中底仍由标签
  自绘——像素基线不因动效层改变。

交互模式（无 `--screenshot`）保留全部动效。`gate-perf` 的空闲 CPU 采样验证
收敛后没有残余帧：本机实测 0.0%（阈值 8%）。

## 5. 测试

```bash
cargo test -p widgets motion   # 15 个单测：状态机 / 曲线 / 弹簧收敛 / 几何 / 格式化
cargo test -p widgets          # 全量回归
bash scripts/gate-perf.sh      # 空闲 CPU + 回归绊线
```

单测覆盖的是纯逻辑（状态机、插值、spring 收敛界、格式化）；gpui 动画元素
本身在 TestPlatform 下不渲染，运行时行为靠 gallery 截图/交互抽查（见 §4）。

## 6. 已知限制

- **Collapse 需要已知内容高度**：动态内容（富文本、异步加载）要先测量再把
  `content_height` 传进来；未测量前不要用 Collapse 猜。
- **Presence 必须常驻渲染**：组件被条件移除时退场动画无法播放，状态也会丢。
- **SelectionIndicator 只覆盖矩形**：标签形状非矩形（圆形 tab、箭头 tab）需要
  扩展为路径/形状插值，本批不做。
- **AnimatedNumber 的自定义内容按帧重建**：`render_with` 闭包在每帧渲染时重建
  元素，复杂子树建议内部用 `Entity` 状态，避免重复测量。
- **弹簧时长不是精确值**：`spring_settle_ms` 是收敛上界（epsilon 1e-3），
  用于超时/卸载判断，不作为视觉时长承诺。
- **上游缺口**：gpui-pre 0.3.14 的 div 没有 transform，Presence 只做透明度
  （缩放/位移需等上游 transform 或 layout 动画）；`with_animation` 无
  on-animation-end 回调，Presence 用“弹簧收敛上界 + 一次性定时器”卸载。
