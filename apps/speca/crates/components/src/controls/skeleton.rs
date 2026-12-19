use crate::Theme;
use gpui::{Animation, AnimationExt, ElementId, Length, div, prelude::*, px, relative};
use std::time::Duration;

pub struct Skeleton {
    id: ElementId,
    width: Length,
    height: f32,
    radius: f32,
}

impl Skeleton {
    pub fn new(id: impl Into<ElementId>, width: f32, height: f32) -> Self {
        Self {
            id: id.into(),
            width: px(width).into(),
            height,
            radius: Theme::RADIUS_SM,
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn relative(id: impl Into<ElementId>, fraction: f32, height: f32) -> Self {
        Self {
            id: id.into(),
            width: relative(fraction).into(),
            height,
            radius: Theme::RADIUS_SM,
        }
    }

    pub fn render(self, theme: Theme) -> impl IntoElement {
        div()
            .flex_none()
            .w(self.width)
            .h(px(self.height))
            .rounded(px(self.radius))
            .bg(theme.secondary)
            .with_animation(
                self.id,
                Animation::new(Duration::from_secs(2))
                    .repeat_synced()
                    .with_max_fps(30.),
                |s, phase| s.opacity(0.75 + 0.25 * (phase * std::f32::consts::TAU).cos()),
            )
    }
}
