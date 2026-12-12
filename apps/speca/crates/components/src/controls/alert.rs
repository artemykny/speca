use crate::{Icon, Theme};
use gpui::{
    AnyElement, Div, ElementId, FontWeight, Role, SharedString, Stateful, div, prelude::*, px,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlertVariant {
    Default,
    Destructive,
}

pub struct Alert {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    description_action: Option<AnyElement>,
    icon: Option<Icon>,
    action: Option<AnyElement>,
    variant: AlertVariant,
}

impl Alert {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            description_action: None,
            icon: None,
            action: None,
            variant: AlertVariant::Default,
        }
    }

    pub fn description(mut self, value: impl Into<SharedString>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn variant(mut self, value: AlertVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn description_action(mut self, action: impl IntoElement) -> Self {
        self.description_action = Some(action.into_any_element());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn action(mut self, value: impl IntoElement) -> Self {
        self.action = Some(value.into_any_element());
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let (bg, fg, muted) = match self.variant {
            AlertVariant::Default => (t.muted, t.foreground, t.muted_foreground),
            AlertVariant::Destructive => (
                t.destructive.opacity(0.06),
                t.destructive,
                t.destructive.opacity(0.9),
            ),
        };
        div()
            .id(self.id)
            .role(Role::Alert)
            .aria_label(self.title.clone())
            .when_some(self.description.clone(), |s, d| s.aria_description(d))
            .flex()
            .items_start()
            .w_full()
            .gap(px(10.))
            .rounded(px(Theme::RADIUS_XL))
            .px_4()
            .when(self.action.is_some(), |s| s.pr_3())
            .py_3()
            .text_size(px(14.))
            .line_height(px(20.))
            .bg(bg)
            .text_color(fg)
            .when_some(self.icon, |s, icon| {
                s.child(icon.render(16., fg).mt(px(2.)))
            })
            .child(
                div()
                    .debug_selector(|| "alert-body".into())
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(self.title))
                    .when_some(self.description, |s, d| {
                        s.child(div().text_color(muted).child(d))
                    })
                    .when_some(self.description_action, |s, action| {
                        s.child(div().flex().mt(px(14.)).child(action))
                    }),
            )
            .when_some(self.action, |s, action| {
                s.child(div().flex_none().mt(px(-2.)).child(action))
            })
    }
}
