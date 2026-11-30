//! 元素键控布尔状态（hover / press / 录制中等）——gpui Global 实现。
//!
//! **为什么不用 `Window::use_keyed_state`**：gpui-pre 0.3.14 的
//! `use_keyed_state` 会调用 `Window::current_view()`，后者断言自己只在
//! request_layout / prepaint / paint 期间被调用；在事件回调
//! （`on_hover` / `on_mouse_down` / `on_mouse_up`）里调用会直接 panic：
//! "this method can only be called during request_layout, prepaint, or paint"。
//! 本模块把键控布尔状态放进 `cx` 的全局表：渲染期读取、事件回调写入并
//! `window.refresh()` 触发重绘（T25 实测发现，原 `buttons.rs` 的
//! `set_hover_state` 在 hover 任一 DIconButton 时会把 gallery 打崩）。
//!
//! 键 = (元素 id, 状态名)。元素 id 由调用方保证唯一（`child_id` 派生）。

use std::collections::HashMap;

use gpui_kit::{App, ElementId, Global, Window};

#[derive(Default)]
struct KeyedFlags {
    flags: HashMap<(ElementId, &'static str), bool>,
}

impl Global for KeyedFlags {}

/// 读取键控布尔状态（缺省 false）。可在渲染与事件回调中调用。
pub(crate) fn read_flag(id: &ElementId, name: &'static str, cx: &App) -> bool {
    cx.try_global::<KeyedFlags>()
        .and_then(|m| m.flags.get(&(id.clone(), name)).copied())
        .unwrap_or(false)
}

/// 写入键控布尔状态；值变化时刷新窗口。
pub(crate) fn set_flag(
    id: &ElementId,
    name: &'static str,
    value: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let current = read_flag(id, name, cx);
    if current == value {
        return;
    }
    let mut table = cx
        .try_global::<KeyedFlags>()
        .map(|m| KeyedFlags {
            flags: m.flags.clone(),
        })
        .unwrap_or_default();
    table.flags.insert((id.clone(), name), value);
    cx.set_global(table);
    window.refresh();
}

/// 移除单个键控状态（不触发重绘，调用方自行 notify）。
pub(crate) fn remove_flag(id: &ElementId, name: &'static str, cx: &mut App) {
    let Some(m) = cx.try_global::<KeyedFlags>() else {
        return;
    };
    if !m.flags.contains_key(&(id.clone(), name)) {
        return;
    }
    let mut table = KeyedFlags {
        flags: m.flags.clone(),
    };
    table.flags.remove(&(id.clone(), name));
    cx.set_global(table);
}
