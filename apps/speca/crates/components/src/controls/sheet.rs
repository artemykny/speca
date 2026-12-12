use super::dialog::Layout;
use crate::{Dialog, OverlaySide, Theme};
use gpui::{AnyElement, App, Window};

pub struct Sheet {
    dialog: Dialog,
    side: OverlaySide,
    width: Option<f32>,
    show_header: bool,
}

impl Sheet {
    pub fn new(dialog: Dialog) -> Self {
        Self {
            dialog,
            side: OverlaySide::Right,
            width: None,
            show_header: true,
        }
    }

    pub fn side(mut self, side: OverlaySide) -> Self {
        self.side = side;
        self
    }

    /// Width in pixels for a left or right sheet, capped at the viewport width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Hiding the header keeps the dialog's accessible title and description.
    pub fn show_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        self.dialog.render_panel(
            Layout::Sheet {
                side: self.side,
                width: self.width,
                show_header: self.show_header,
            },
            theme,
            window,
            cx,
        )
    }
}
