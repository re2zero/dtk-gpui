//! Collapse：展开/收起的尺寸过渡（抽屉、详情区、折叠面板）。
//!
//! 高度由一个 spring 追踪 `0 ↔ content_height`：展开中改主意会直接反向，
//! 保留当前高度与速度；收敛后停帧。内容始终在树里（外层 `overflow_hidden`
//! 裁剪），如需“收起后卸载”再配合 [`super::Presence`]。
//!
//! 注意：gpui 拿不到内容的自然高度，`content_height` 必须由调用方给出
//! （固定行数/行高时是常量；动态内容先测量再传入）。

use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt as _, AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString,
    SpringAnimation, Window, div, px,
};

use super::spring_standard;

/// 纯函数：完全展开高度 × 进度（0..=1），负高度按 0 处理。
pub fn collapse_height(content_height: f32, progress: f32) -> f32 {
    content_height.max(0.0) * progress.clamp(0.0, 1.0)
}

/// 高度过渡容器。
#[derive(gpui_kit::IntoElement)]
pub struct Collapse {
    id: ElementId,
    expanded: bool,
    content_height: f32,
    content: Option<AnyElement>,
}

impl Collapse {
    /// `id` 在当前视图内必须唯一（spring 状态按它缓存）。
    ///
    /// `content_height` 是内容的完整展开高度；首次挂载时从当前展开状态开始，
    /// 不做开场动画。
    pub fn new(
        id: impl Into<ElementId>,
        expanded: bool,
        content_height: f32,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            expanded,
            content_height: content_height.max(0.0),
            content: Some(content.into_any_element()),
        }
    }

    /// 更新完整展开高度（内容变化后重新测量时调用；target 会随之重定向）。
    pub fn content_height(mut self, height: f32) -> Self {
        self.content_height = height.max(0.0);
        self
    }
}

impl RenderOnce for Collapse {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let target = if self.expanded { self.content_height } else { 0.0 };
        let content = self
            .content
            .take()
            .expect("Collapse 内容只应在渲染时取一次");

        div()
            .w_full()
            .overflow_hidden()
            .with_spring(
                ElementId::from((self.id, SharedString::from("height"))),
                SpringAnimation::new(spring_standard())
                    .to(px(target))
                    .from(px(target)),
                |el, height| el.h(height),
            )
            .child(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapse_height_interpolates_and_clamps() {
        assert_eq!(collapse_height(120.0, 0.0), 0.0);
        assert_eq!(collapse_height(120.0, 1.0), 120.0);
        assert_eq!(collapse_height(120.0, 0.5), 60.0);
        assert_eq!(collapse_height(120.0, -1.0), 0.0);
        assert_eq!(collapse_height(120.0, 2.0), 120.0);
        assert_eq!(collapse_height(-10.0, 1.0), 0.0);
    }
}
