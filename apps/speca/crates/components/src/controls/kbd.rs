use crate::{Theme, UiText};
use gpui::{Div, FontWeight, SharedString, div, prelude::*, px};

pub struct Kbd(SharedString);
impl Kbd {
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self(key.into())
    }

    pub fn render(self, theme: Theme) -> Div {
        div()
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(20.))
            .h(px(20.))
            .px_1()
            .rounded(px(Theme::RADIUS_SM))
            .border_1()
            .border_color(theme.border)
            .bg(theme.muted)
            .meta_text()
            .text_color(theme.muted_foreground)
            .font_weight(FontWeight::MEDIUM)
            .child(self.0)
    }

    pub fn group(keys: impl IntoIterator<Item = impl Into<SharedString>>, theme: Theme) -> Div {
        div()
            .flex()
            .items_center()
            .gap_1()
            .children(keys.into_iter().map(|key| Self::new(key).render(theme)))
    }
}
