use gpui::{Div, div, prelude::*};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

impl Direction {
    pub fn is_rtl(self) -> bool {
        self == Self::Rtl
    }

    pub fn row(self) -> Div {
        div().flex().when(self.is_rtl(), |s| s.flex_row_reverse())
    }

    pub fn column(self) -> Div {
        div().flex().flex_col().when_else(
            self.is_rtl(),
            |s| s.items_end().text_right(),
            |s| s.items_start().text_left(),
        )
    }
}
