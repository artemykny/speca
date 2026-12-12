use gpui::{Div, div, prelude::*};
pub struct AspectRatio(f32);

impl AspectRatio {
    pub fn new(ratio: f32) -> Self {
        Self(if ratio.is_finite() && ratio > 0. {
            ratio
        } else {
            1.
        })
    }

    pub fn render(self) -> Div {
        div().relative().aspect_ratio(self.0)
    }
}
