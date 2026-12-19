use super::{Listener, interactive};
use crate::{Icon, Theme, UiText};
use gpui::{App, Div, ElementId, Role, SharedString, Stateful, Window, div, prelude::*, px};
use std::rc::Rc;

pub struct Breadcrumb {
    id: ElementId,
    path: Vec<SharedString>,
    on_select: Option<Rc<Listener<usize>>>,
    separator: Icon,
}

impl Breadcrumb {
    pub fn new(
        id: impl Into<ElementId>,
        path: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            path: path.into_iter().map(Into::into).collect(),
            on_select: None,
            separator: Icon::ChevronRight,
        }
    }

    pub fn separator(mut self, icon: Icon) -> Self {
        self.separator = icon;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let len = self.path.len();
        let mut list = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label("Breadcrumb")
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(2.))
            .ui_text()
            .text_color(t.muted_foreground);
        for (i, label) in self.path.into_iter().enumerate() {
            if i > 0 {
                list = list.child(self.separator.render(12., t.muted_foreground));
            }
            if i + 1 == len {
                list = list.child(
                    div()
                        .id(i)
                        .role(Role::Link)
                        .aria_label(label.clone())
                        .aria_selected(true)
                        .px(px(5.))
                        .text_color(t.foreground)
                        .child(label),
                );
            } else {
                list = list.child(
                    interactive(i.into(), Role::Link, t, false)
                        .when_some(self.on_select.clone(), |s, h| {
                            s.on_click(move |_, w, cx| h(&i, w, cx))
                        })
                        .min_h(px(24.))
                        .px(px(5.))
                        .hover(|s| s.bg(t.muted).text_color(t.foreground))
                        .rounded(px(Theme::RADIUS_SM))
                        .focus_visible(|s| {
                            s.shadow(vec![t.focus_ring(1.).spread_radius(px(1.)).inset()])
                        })
                        .when_else(
                            label.as_ref() == "…",
                            |s| {
                                s.aria_label("More")
                                    .px_0()
                                    .w(px(24.))
                                    .justify_center()
                                    .child(Icon::More.render(16., t.muted_foreground))
                            },
                            |s| s.aria_label(label.clone()).child(label),
                        ),
                );
            }
        }
        list
    }
}
