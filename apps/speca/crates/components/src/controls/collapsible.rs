use super::Listener;
use crate::{Button, ButtonVariant, Theme};
use gpui::{AnyElement, App, ClickEvent, Div, ElementId, Stateful, Window, div, prelude::*};

pub struct Collapsible {
    trigger: Button,
    expanded: bool,
    content: Option<AnyElement>,
    on_change: Option<Box<Listener<bool>>>,
}

impl Collapsible {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<gpui::SharedString>,
        expanded: bool,
    ) -> Self {
        Self::with_trigger(
            Button::new(id, label).variant(ButtonVariant::Outline),
            expanded,
        )
    }

    pub fn with_trigger(trigger: Button, expanded: bool) -> Self {
        Self {
            trigger,
            expanded,
            content: None,
            on_change: None,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    pub fn render(self, t: Theme) -> Div {
        let expanded = self.expanded;
        let mut trigger = self.trigger;
        if let Some(handler) = self.on_change {
            trigger =
                trigger.on_click(move |_: &ClickEvent, window, cx| handler(&!expanded, window, cx));
        }
        let button: Stateful<Div> = trigger.expanded(expanded).render(t);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(button)
            .when(expanded, |s| s.children(self.content))
    }
}
