use crate::Theme;
use gpui::{Div, div, prelude::*};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Default)]
pub struct Separator {
    orientation: Orientation,
}

impl Separator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        let rule = div().flex_none().bg(theme.border);
        match self.orientation {
            Orientation::Horizontal => rule.h_px().w_full(),
            Orientation::Vertical => rule.w_px().self_stretch(),
        }
    }
}
