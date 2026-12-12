use gpui::{
    App, ClickEvent, Div, ElementId, Role, Stateful, Window, div, prelude::*, px, transparent_black,
};

use super::{Listener, interactive};
use crate::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SwitchSize {
    Default,
    Small,
}

pub struct Switch {
    id: ElementId,
    checked: bool,
    size: SwitchSize,
    disabled: bool,
    on_click: Option<Box<Listener<ClickEvent>>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            size: SwitchSize::Default,
            disabled: false,
            on_click: None,
        }
    }

    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        let (width, height) = match self.size {
            SwitchSize::Default => (32., 20.),
            SwitchSize::Small => (24., 16.),
        };
        let thumb = match (theme.dark, self.checked) {
            (false, _) => theme.background,
            (true, true) => theme.primary_foreground,
            (true, false) => theme.foreground,
        };
        interactive(self.id, Role::Switch, theme, self.disabled)
            .aria_toggled(self.checked.into())
            .w(px(width))
            .h(px(height))
            .rounded_full()
            .border_2()
            .border_color(transparent_black())
            .bg(theme.input.opacity(0.9))
            .when(self.checked, |s| {
                s.justify_end()
                    .border_color(theme.primary)
                    .bg(theme.primary)
            })
            .when(!self.disabled, |s| {
                s.when_some(self.on_click, |s, listener| s.on_click(listener))
            })
            .child(
                div()
                    .size(px(height - 4.))
                    .rounded_full()
                    .bg(thumb)
                    .shadow_sm(),
            )
    }
}
