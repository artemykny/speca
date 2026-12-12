use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

use super::{Listener, interactive};
use crate::{Icon, Theme};

pub struct Checkbox {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    on_click: Option<Box<Listener<ClickEvent>>>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked,
            disabled: false,
            on_click: None,
        }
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
        let square = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(16.))
            .rounded(px(5.))
            .bg(theme.background)
            .border_1()
            .border_color(theme.input)
            .when(self.checked, |s| {
                s.bg(theme.primary)
                    .border_color(theme.primary)
                    .child(Icon::Check.render(14., theme.primary_foreground))
            });

        interactive(self.id, Role::CheckBox, theme, self.disabled)
            .aria_label(self.label.clone())
            .aria_toggled(self.checked.into())
            .gap(px(8.))
            .rounded(px(5.))
            .text_size(px(14.))
            .line_height(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .when(!self.disabled, |s| {
                s.when_some(self.on_click, |s, listener| s.on_click(listener))
            })
            .child(square)
            .when(!self.label.is_empty(), |s| s.child(self.label))
    }
}
