use super::{Listener, interactive};
use crate::{Icon, Theme};
use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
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
            trigger_padding_y: 16.,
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
        let count = self.items.len();
        let inner_radius = px(Theme::RADIUS_2XL - 1.);
        div()
            .id(self.id)
            .role(Role::Group)
            .flex()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .rounded(px(Theme::RADIUS_2XL))
            .border_1()
            .border_color(t.border)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(t.foreground)
            .children(self.items.into_iter().enumerate().map(|(i, item)| {
                let caret = if item.open {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                };
                let trigger = interactive(i.into(), Role::Button, t, item.disabled)
                    .w_full()
                    .items_start()
                    .justify_between()
                    .gap_6()
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .when(i == 0, |s| s.rounded_t(inner_radius))
                    .when(i + 1 == count && !item.open, |s| s.rounded_b(inner_radius))
                    .px_4()
                    .py(px(self.trigger_padding_y))
                    .aria_label(item.title.clone())
                    .aria_expanded(item.open)
                    .font_weight(FontWeight::MEDIUM)
                    .when(!item.disabled, |s| {
                        s.hover(|s| s.underline())
                            .focus_visible(|s| s.border_color(t.ring))
                            .when_some(self.on_toggle.clone(), |s, h| {
                                s.on_click(move |_, w, cx| h(&i, w, cx))
                            })
                    })
                    .child(item.title)
                    .child(caret.render(16., t.muted_foreground));
                div()
                    .flex()
                    .flex_col()
                    .when(i > 0, |s| s.border_t_1().border_color(t.border))
                    .child(trigger)
                    .when(item.open, |s| {
                        s.bg(t.muted.opacity(0.5))
                            .when(i == 0, |s| s.rounded_t(inner_radius))
                            .when(i + 1 == count, |s| s.rounded_b(inner_radius))
                            .child(div().px_4().pb_4().child(item.content))
                    })
            }))
    }
}
