use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

use super::{Listener, indicator_outline, interactive};
use crate::{Icon, Theme};
use std::rc::Rc;

pub struct Checkbox {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    invalid: bool,
    on_click: Option<Rc<Listener<ClickEvent>>>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked,
            disabled: false,
            invalid: false,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        let listener = self.on_click.filter(|_| !self.disabled);
        let square = interactive("indicator".into(), Role::CheckBox, theme, self.disabled)
            // The standalone checkbox keeps its contrast when disabled.
            .when(self.disabled, |s| s.opacity(1.))
            .aria_label(self.label.clone())
            .aria_toggled(self.checked.into())
            .justify_center()
            .size(px(16.))
            .rounded(px(5.))
            .bg(theme.background)
            .border_1()
            .border_color(theme.input)
            .map(|s| indicator_outline(s, theme, self.invalid, 5., 1.))
            .when(self.checked, |s| {
                s.bg(theme.primary)
                    .border_color(theme.primary)
                    .child(Icon::Check.render(14., theme.primary_foreground))
            })
            .when_some(listener.clone(), |s, listener| {
                s.on_click(move |event, window, cx| listener(event, window, cx))
            });

        div()
            .id(self.id)
            .flex()
            .items_center()
            .flex_none()
            .text_size(px(14.))
            .line_height(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .child(square)
            .when(!self.label.is_empty(), |s| {
                s.child(div().id("label").pl_2().child(self.label).when_some(
                    listener,
                    |s, listener| {
                        s.cursor_pointer()
                            .on_click(move |event, window, cx| listener(event, window, cx))
                    },
                ))
            })
    }
}
