use super::dialog::Layout;
use crate::{Dialog, Icon, Theme};
use gpui::{AnyElement, App, Window};

/// A decision that requires an explicit action. Clicking the backdrop does nothing.
pub struct AlertDialog {
    dialog: Dialog,
    small: bool,
    media: Option<Icon>,
}

impl AlertDialog {
    pub fn new(dialog: Dialog) -> Self {
        Self {
            dialog,
            small: false,
            media: None,
        }
    }

    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    pub fn media(mut self, media: Icon) -> Self {
        self.media = Some(media);
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        self.dialog.render_panel(
            Layout::Alert {
                small: self.small,
                media: self.media,
            },
            theme,
            window,
            cx,
        )
    }
}
