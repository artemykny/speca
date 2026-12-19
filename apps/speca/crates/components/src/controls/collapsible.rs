use super::{Listener, interactive};
use crate::{Button, Icon, Theme, UiText};
use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px, transparent_black,
};

enum Trigger {
    Disclosure(ElementId, SharedString),
    Custom(Button),
}

const INSET: f32 = 6.;
const CHEVRON: f32 = 14.;
const GAP: f32 = 6.;

pub(super) fn disclosure(
    id: ElementId,
    label: SharedString,
    expanded: bool,
    disabled: bool,
    t: Theme,
) -> Stateful<Div> {
    let chevron = if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    interactive(id, Role::Button, t, disabled)
        .aria_label(label.clone())
        .aria_expanded(expanded)
        .w_full()
        .min_h(px(Theme::SMALL_CONTROL_HEIGHT))
        .px(px(INSET - 1.))
        .gap(px(GAP))
        .rounded(px(Theme::RADIUS_SM))
        .border_1()
        .border_color(transparent_black())
        .ui_text()
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.foreground)
        .when(!disabled, |s| {
            s.hover(|s| s.bg(t.muted))
                .active(|s| s.bg(t.secondary))
                .focus_visible(|s| s.border_color(t.ring).shadow(vec![]))
        })
        .child(chevron.render(CHEVRON, t.muted_foreground))
        .child(div().min_w_0().flex_1().child(label))
}

pub(super) fn disclosure_body(content: AnyElement, t: Theme) -> Div {
    div()
        .pl(px(INSET + CHEVRON + GAP))
        .pr(px(INSET))
        .pb(px(6.))
        .ui_text()
        .text_color(t.muted_foreground)
        .child(content)
}

pub struct Collapsible {
    trigger: Trigger,
    expanded: bool,
    content: Option<AnyElement>,
    on_change: Option<Box<Listener<bool>>>,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, expanded: bool) -> Self {
        Self {
            trigger: Trigger::Disclosure(id.into(), label.into()),
            expanded,
            content: None,
            on_change: None,
        }
    }

    pub fn with_trigger(trigger: Button, expanded: bool) -> Self {
        Self {
            trigger: Trigger::Custom(trigger),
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
        let (button, content) = match self.trigger {
            Trigger::Disclosure(id, label) => (
                disclosure(id, label, expanded, false, t)
                    .when_some(self.on_change, |s, handler| {
                        s.on_click(move |_, w, cx| handler(&!expanded, w, cx))
                    }),
                self.content
                    .map(|body| disclosure_body(body, t).into_any_element()),
            ),
            Trigger::Custom(mut trigger) => {
                if let Some(handler) = self.on_change {
                    trigger = trigger.on_click(move |_, w, cx| handler(&!expanded, w, cx));
                }
                (trigger.expanded(expanded).render(t), self.content)
            }
        };
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(button)
            .when(expanded, |s| s.children(content))
    }
}
