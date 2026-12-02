//! AnimatedNumber：数值变化的平滑过渡（进度百分比、计数器、阈值标签）。
//!
//! 显示值由一个 spring 追踪目标值：新目标直接改 spring target，从当前值继续，
//! 可中途反复改值；收敛后停帧。`reduce_motion` 下直接显示目标值。
//!
//! 默认渲染 `format_number(value, decimals)` 文本；需要把插值值画进自定义
//! 图形（如进度条填充宽度）时用 [`AnimatedNumber::render_with`]。

use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt as _, AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString,
    SpringAnimation, Window, div,
};

use super::spring_standard;

/// 默认数值格式化：保留 `decimals` 位小数，并抑制 `-0`。
pub fn format_number(value: f32, decimals: u8) -> String {
    let decimals = (decimals.min(6)) as usize;
    let factor = 10f32.powi(decimals as i32);
    let rounded = (value * factor).round() / factor;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    format!("{rounded:.decimals$}")
}

/// 百分比格式化（`value` 语义为 0..=100）。
pub fn format_percent(value: f32, decimals: u8) -> String {
    format!("{}%", format_number(value, decimals))
}

/// 平滑数值标签。
#[derive(gpui_kit::IntoElement)]
pub struct AnimatedNumber {
    id: ElementId,
    value: f32,
    decimals: u8,
    initial: Option<f32>,
    content: Option<Box<dyn FnOnce(f32) -> AnyElement>>,
}

impl AnimatedNumber {
    /// `id` 在当前视图内必须唯一（spring 状态按它缓存）。
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            decimals: 0,
            initial: None,
            content: None,
        }
    }

    /// 文本显示的小数位数（默认 0）。
    pub fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = decimals;
        self
    }

    /// 首次挂载时的起始值（默认从目标值开始，不做开场滚动）。
    pub fn initial(mut self, value: f32) -> Self {
        self.initial = Some(value);
        self
    }

    /// 自定义渲染：每帧拿到当前插值值，返回要显示的元素。
    pub fn render_with(mut self, render: impl FnOnce(f32) -> AnyElement + 'static) -> Self {
        self.content = Some(Box::new(render));
        self
    }
}

impl RenderOnce for AnimatedNumber {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let content = self.content.take();
        let decimals = self.decimals;
        let mut spring = SpringAnimation::new(spring_standard()).to(self.value);
        if let Some(initial) = self.initial {
            spring = spring.from(initial);
        }

        div().with_spring(
            ElementId::from((self.id.clone(), SharedString::from("value"))),
            spring,
            move |el, value| {
                let child = match content {
                    Some(render) => render(value),
                    None => div()
                        .child(format_number(value, decimals))
                        .into_any_element(),
                };
                el.child(child)
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_number_rounds_and_hides_negative_zero() {
        assert_eq!(format_number(3.14159, 2), "3.14");
        assert_eq!(format_number(3.145, 2), "3.15");
        assert_eq!(format_number(42.0, 0), "42");
        assert_eq!(format_number(-0.001, 2), "0.00");
        assert_eq!(format_number(-1.234, 1), "-1.2");
        // 小数位数钳制到 6
        assert_eq!(format_number(1.0, 99), "1.000000");
    }

    #[test]
    fn format_percent_appends_sign() {
        assert_eq!(format_percent(42.5, 1), "42.5%");
        assert_eq!(format_percent(0.0, 0), "0%");
        assert_eq!(format_percent(100.0, 0), "100%");
    }
}
