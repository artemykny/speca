use std::rc::Rc;

use gpui::{
    App, BoxShadow, Div, ElementId, FontWeight, Role, Stateful, Window, black, div, prelude::*, px,
    transparent_black,
};

use super::{Listener, interactive};
use crate::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabsVariant {
    Default,
    Line,
}

pub struct Tabs {
    id: ElementId,
    labels: &'static [&'static str],
    selected: usize,
    variant: TabsVariant,
    on_select: Option<Rc<Listener<usize>>>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>, labels: &'static [&'static str], selected: usize) -> Self {
        Self {
            id: id.into(),
            labels,
            selected,
            variant: TabsVariant::Default,
            on_select: None,
        }
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        let line = self.variant == TabsVariant::Line;
        div()
            .id(self.id)
            .role(Role::TabList)
            .flex()
            .items_center()
            .h(px(36.))
            .p(px(3.))
            .text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .when_else(
                line,
                |s| s.gap(px(4.)),
                |s| s.rounded(px(11.2)).bg(theme.muted),
            )
            .children(self.labels.iter().enumerate().map(|(index, &label)| {
                let selected = self.selected == index;
                interactive(index.into(), Role::Tab, theme, false)
                    .aria_label(label)
                    .aria_selected(selected)
                    .relative()
                    .justify_center()
                    .h(px(29.))
                    .px(px(12.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(transparent_black())
                    .whitespace_nowrap()
                    .text_color(if selected {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    })
                    .hover(|s| s.text_color(theme.foreground))
                    .when(selected && !line, |s| {
                        s.bg(theme.popover).shadow(vec![
                            BoxShadow::new(px(0.), px(1.), black().opacity(0.05))
                                .blur_radius(px(2.)),
                        ])
                    })
                    .when_some(self.on_select.clone(), |s, listener| {
                        s.on_click(move |_, window, cx| listener(&index, window, cx))
                    })
                    .child(label)
                    .when(selected && line, |s| {
                        s.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom(px(-5.))
                                .h(px(2.))
                                .bg(theme.foreground),
                        )
                    })
            }))
    }
}
