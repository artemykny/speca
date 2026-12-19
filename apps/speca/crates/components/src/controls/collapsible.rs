use super::{Listener, interactive, interactive_row};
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

fn chevron(expanded: bool) -> Icon {
    if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    }
}

pub(super) fn disclosure(
    id: ElementId,
    label: SharedString,
    expanded: bool,
    disabled: bool,
    t: Theme,
) -> Stateful<Div> {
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
        .child(chevron(expanded).render(CHEVRON, t.muted_foreground))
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

    /// Render a compact disclosure on its own when a section has its own
    /// layout, such as a heading with a separate action next to it.
    pub fn render_compact_trigger(self, t: Theme) -> Stateful<Div> {
        self.render_trigger(true, t)
    }

    fn render_trigger(self, compact: bool, t: Theme) -> Stateful<Div> {
        let expanded = self.expanded;
        let button = match self.trigger {
            Trigger::Disclosure(id, label) if compact => {
                interactive_row(div().id(id), label.clone(), false, t)
                    .aria_expanded(expanded)
                    .flex()
                    .items_center()
                    .h(px(26.))
                    .px(px(INSET))
                    .gap(px(GAP))
                    .child(chevron(expanded).render(CHEVRON, t.muted_foreground))
                    .child(div().min_w_0().truncate().child(label))
            }
            Trigger::Disclosure(id, label) => disclosure(id, label, expanded, false, t),
            Trigger::Custom(mut trigger) => {
                if let Some(handler) = self.on_change {
                    trigger = trigger.on_click(move |_, w, cx| handler(&!expanded, w, cx));
                }
                return trigger.expanded(expanded).render(t);
            }
        };
        button.when_some(self.on_change, |s, handler| {
            s.on_click(move |_, w, cx| handler(&!expanded, w, cx))
        })
    }

    pub fn render(mut self, t: Theme) -> Div {
        let expanded = self.expanded;
        let content = self.content.take().map(|body| match self.trigger {
            Trigger::Disclosure(..) => disclosure_body(body, t).into_any_element(),
            Trigger::Custom(_) => body,
        });
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(self.render_trigger(false, t))
            .when(expanded, |s| s.children(content))
    }
}
