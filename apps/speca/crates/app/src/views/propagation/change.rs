use super::{Listener, NO_CHANGES, Name, Phase, meta, row, section, spinner};
use crate::views::entity_view::refresh::ReviewControls;
use components::{
    Button, ButtonSize, ButtonVariant, Icon, Item, ItemMedia, ItemSize, Theme, Tooltip, selection,
};
use gpui::{AnyElement, App, Div, Hsla, Role, SharedString, Stateful, Window, div, prelude::*, px};

pub(super) enum Action {
    Toggle,
    Open,
}

pub struct ReadyRow {
    pub name: Name,
    pub label: SharedString,
    pub icon: (Icon, Hsla),
    pub reason: String,
    pub sources: Vec<ChangedInput>,
}

pub struct ChangedInput {
    pub name: Name,
    pub label: SharedString,
    pub from: u32,
    pub to: u32,
    pub external: bool,
}

impl ReadyRow {
    pub fn render(self, t: Theme) -> Div {
        self.render_with(t, |item| item, |_, button| button)
    }

    pub(super) fn render_with(
        self,
        t: Theme,
        bind_entity: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
        bind_source: impl Fn(Name, Button) -> Button,
    ) -> Div {
        let name = self.name;
        let entity = Item::compact(self.label, self.icon.0, self.icon.1)
            .render_selectable(name, false, t)
            .flex_1()
            .min_w_0()
            .aria_description(self.reason)
            .debug_selector(move || format!("propagation-ready-{name}"));
        let sources = self.sources.into_iter().map(|input| {
            let source = input.name;
            let label = format!("{} @{:04x} → @{:04x}", input.label, input.from, input.to);
            let mut button = Button::new((name.into(), source), label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::ExtraSmall);
            if input.external {
                button = button.icon(Icon::Lock);
            }
            bind_source(source, button)
                .render(t)
                .text_color(t.muted_foreground)
                .debug_selector(move || format!("propagation-source-{name}-{source}"))
        });
        section(t).child(
            row()
                .min_h(px(28.))
                .child(bind_entity(entity))
                .children(sources),
        )
    }
}

pub struct ChangeRow {
    pub name: Name,
    pub label: SharedString,
    pub icon: (Icon, Hsla),
    pub phase: Phase,
    pub completion: Option<Name>,
    pub finished: bool,
    pub unchanged: bool,
    pub controls: ReviewControls,
}

impl ChangeRow {
    pub fn render(
        self,
        details: Option<Div>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.render_with(details, t, window, cx, None)
    }

    pub(super) fn render_with(
        self,
        details: Option<Div>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
        listener: Option<Listener<Action>>,
    ) -> AnyElement {
        let name = self.name;
        let running = self.phase == Phase::Running;
        let (status, _, tint) = self.phase.indicator(t);
        let mut line = row().min_h(px(28.)).flex_wrap();
        if running {
            line = line
                .child(
                    Item::compact(self.label.clone(), self.icon.0, self.icon.1)
                        .render(t)
                        .flex_1(),
                )
                .child(if self.finished {
                    Icon::CheckCircle.render(15., t.chart[2]).into_any_element()
                } else {
                    spinner(t).into_any_element()
                });
        } else {
            let toggle = disclosure(name, self.label.clone(), self.icon, details.is_some(), t)
                .debug_selector(move || format!("propagation-toggle-{name}"))
                .when_some(listener.clone(), |s, on_action| {
                    s.on_click(move |_, window, cx| on_action(&Action::Toggle, window, cx))
                });
            line = line.child(toggle);
            if self.unchanged {
                line = line.child(
                    row()
                        .id("unchanged")
                        .role(Role::Status)
                        .aria_label(NO_CHANGES)
                        .debug_selector(move || format!("propagation-unchanged-{name}"))
                        .gap(px(4.))
                        .child(Icon::CheckCircle.render(15., t.chart[2]))
                        .child(meta(NO_CHANGES, t)),
                );
            } else if let Some(label) = self.completion {
                line = line.child(
                    meta(label, t)
                        .id("approval")
                        .role(Role::Status)
                        .aria_label(label)
                        .text_color(tint),
                );
            } else if self.phase != Phase::Review {
                line = line.child(meta(status, t).text_color(tint));
            }
            line = line.children(self.controls.primary);
        }
        let action = if running || self.unchanged {
            "Open refresh in new tab"
        } else {
            "Open diff in new tab"
        };
        let open = Button::icon_action(
            "open-review",
            format!("{action} · {}", self.label),
            Icon::ArrowSquareOut.render(15., t.muted_foreground),
        )
        .render(t)
        .debug_selector(move || format!("propagation-open-{name}"))
        .when_some(listener, |s, on_action| {
            s.on_click(move |_, window, cx| on_action(&Action::Open, window, cx))
        });
        section(t)
            .id(("item".into(), name))
            .role(Role::Group)
            .aria_label(self.label)
            .debug_selector(move || format!("propagation-result-{name}"))
            .child(
                line.children(self.controls.comments)
                    .child(Tooltip::new("open-tab", open, action).render(t, window, cx)),
            )
            .when_some(details, |s, details| {
                s.child(
                    div()
                        .id("inline-diff")
                        .debug_selector(move || format!("propagation-inline-{name}"))
                        .ml(px(28.))
                        .mr(px(8.))
                        .pb(px(6.))
                        .child(details),
                )
            })
            .into_any_element()
    }
}

pub fn summary(text: String, t: Theme) -> Div {
    div()
        .text_color(t.muted_foreground)
        .child(selection::field("Summary", || selection::text(text)))
}

pub(super) fn disclosure(
    name: Name,
    label: SharedString,
    (icon, color): (Icon, Hsla),
    expanded: bool,
    t: Theme,
) -> Stateful<Div> {
    let chevron = if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let media = row()
        .child(chevron.render(14., t.muted_foreground))
        .child(icon.render(16., color));
    Item::new(label)
        .size(ItemSize::Compact)
        .media(ItemMedia::Custom(media.into_any_element()))
        .render_selectable(("expand".into(), name), false, t)
        .aria_expanded(expanded)
        .flex_1()
        .min_w_0()
        .h(px(28.))
}
