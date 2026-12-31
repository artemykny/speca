use crate::{Icon, Theme};
use gpui::{Hsla, TimedTransformation, Transformation, div, prelude::*, radians};
use std::time::Duration;

pub struct Spinner {
    size: f32,
    color: Option<Hsla>,
    period: Duration,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: 16.,
            color: None,
            period: Duration::from_secs(1),
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    pub fn render(self, theme: Theme) -> impl IntoElement {
        div().flex().flex_none().items_center().child(
            Icon::Spinner
                .render(self.size, self.color.unwrap_or(theme.foreground))
                .with_timed_transformation(
                    TimedTransformation::new(self.period)
                        .to(Transformation::rotate(radians(std::f32::consts::TAU))),
                ),
        )
    }
}
