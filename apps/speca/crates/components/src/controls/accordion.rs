use super::{
    Listener,
    collapsible::{disclosure, disclosure_body},
};
use crate::Theme;
use gpui::{
    AnyElement, App, Div, ElementId, Role, SharedString, Stateful, Window, div, prelude::*, px,
};
use std::rc::Rc;

pub struct AccordionItem {
    title: SharedString,
    content: AnyElement,
    disabled: bool,
    open: bool,
}

impl AccordionItem {
    pub fn new(title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self {
            title: title.into(),
            content: content.into_any_element(),
            disabled: false,
            open: false,
        }
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }
}

pub struct Accordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    trigger_padding_y: f32,
    on_toggle: Option<Rc<Listener<usize>>>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: vec![],
            trigger_padding_y: 3.,
            on_toggle: None,
        }
    }

    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn trigger_padding_y(mut self, padding: f32) -> Self {
        self.trigger_padding_y = padding;
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        div()
            .id(self.id)
            .role(Role::Group)
            .flex()
            .flex_col()
            .w_full()
            .gap(px(2.))
            .children(self.items.into_iter().enumerate().map(|(i, item)| {
                let trigger = disclosure(i.into(), item.title, item.open, item.disabled, t)
                    .py(px(self.trigger_padding_y))
                    .when(!item.disabled, |s| {
                        s.when_some(self.on_toggle.clone(), |s, h| {
                            s.on_click(move |_, w, cx| h(&i, w, cx))
                        })
                    });
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(trigger)
                    .when(item.open, |s| s.child(disclosure_body(item.content, t)))
            }))
    }
}
