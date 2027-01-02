use super::{Listener, Name, meta, refresh, row, stack};
use components::{Button, ButtonGroup, ButtonSize, ButtonVariant, Icon, Theme, UiText};
use gpui::{AnyElement, Div, FontWeight, Role, ScrollHandle, div, prelude::*, px};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Expansion {
    Collapsed,
    Mixed,
    Expanded,
}

#[derive(Clone, Copy)]
pub struct Approval {
    pub unchanged: bool,
    pub disabled: bool,
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Expand(bool),
    Approve,
    Compare(refresh::ReviewMode),
}

pub struct Iteration {
    pub heading: String,
    pub status: Option<Name>,
    pub mode: Option<refresh::ReviewMode>,
    pub expansion: Option<Expansion>,
    pub approval: Option<Approval>,
    pub approval_error: Option<String>,
}

impl Iteration {
    pub fn render(self, rows: impl IntoIterator<Item = AnyElement>, t: Theme) -> AnyElement {
        self.render_with(rows, None, 0., || "propagation-status".into(), t, None)
    }

    pub(super) fn render_with(
        self,
        rows: impl IntoIterator<Item = AnyElement>,
        scroll: Option<&ScrollHandle>,
        inset: f32,
        selector: impl FnOnce() -> String,
        t: Theme,
        listener: Option<Listener<Action>>,
    ) -> AnyElement {
        let title = row()
            .id("propagation-status")
            .role(Role::Status)
            .aria_label(self.heading.clone())
            .debug_selector(selector)
            .flex_wrap()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.heading),
            )
            .when_some(self.status, |title, status| {
                title.aria_description(status).child(meta(status, t))
            });
        let actions = controls(self.expansion, self.approval, t, listener.clone());
        let header = row()
            .debug_selector(|| "propagation-header".into())
            .flex_none()
            .flex_wrap()
            .justify_between()
            .gap_x(px(14.))
            .gap_y(px(6.))
            .min_h(px(49.))
            .px(px(18.))
            .py(px(10.))
            .border_b_1()
            .border_color(t.border)
            .child(title)
            .when_some(self.mode, |header, active| {
                let modes = refresh::mode_controls(active, t, |toggle, mode| {
                    let Some(listener) = listener.clone() else {
                        return toggle;
                    };
                    toggle.on_click(move |_, window, cx| {
                        listener(&Action::Compare(mode), window, cx);
                    })
                });
                header.child(row().flex_1().min_w(px(210.)).child(modes))
            })
            .child(actions);
        div()
            .id("propagation-page")
            .role(Role::Document)
            .aria_label("Change propagation")
            .debug_selector(|| "propagation-page".into())
            .size_full()
            .flex()
            .flex_col()
            .ui_text()
            .child(header)
            .when_some(self.approval_error, |page, reason| {
                page.child(
                    refresh::note(
                        "iteration-approval-error",
                        Icon::Warning,
                        t.destructive,
                        &format!("No changes applied. {reason}"),
                    )
                    .role(Role::Alert)
                    .debug_selector(|| "iteration-approval-error".into())
                    .flex_none()
                    .px(px(18.))
                    .py(px(10.))
                    .bg(t.destructive.opacity(0.08)),
                )
            })
            .child(
                div()
                    .id("propagation-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .when_some(scroll, |s, scroll| s.track_scroll(scroll))
                    .child(stack().pb(px(32. + inset)).children(rows)),
            )
            .into_any_element()
    }
}

fn controls(
    expansion: Option<Expansion>,
    approval: Option<Approval>,
    t: Theme,
    listener: Option<Listener<Action>>,
) -> Div {
    let bind = |button: Button, action| {
        let Some(listener) = listener.clone() else {
            return button;
        };
        button.on_click(move |_, window, cx| listener(&action, window, cx))
    };
    row()
        .flex_wrap()
        .ml_auto()
        .when_some(expansion, |s, expansion| {
            let disclosure = |id: Name, label: Name, icon, open| {
                let disabled = expansion
                    == if open {
                        Expansion::Expanded
                    } else {
                        Expansion::Collapsed
                    };
                let button = Button::new(id, label)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::ExtraSmall)
                    .icon(icon)
                    .disabled(disabled);
                bind(button, Action::Expand(open))
            };
            s.child(
                ButtonGroup::new("iteration-disclosures")
                    .button_with(
                        disclosure("expand-all", "Expand all", Icon::ChevronDown, true),
                        |button| button.debug_selector(|| "expand-all".into()),
                    )
                    .button_with(
                        disclosure("collapse-all", "Collapse all", Icon::ChevronUp, false),
                        |button| button.debug_selector(|| "collapse-all".into()),
                    )
                    .render(t)
                    .aria_label("Iteration details"),
            )
        })
        .when_some(approval, |s, approval| {
            let (id, label) = if approval.unchanged {
                ("approve-iteration", "Approve iteration")
            } else {
                ("approve-all-changes", "Approve all changes")
            };
            let button = Button::new(id, label)
                .icon(Icon::CheckRegular)
                .size(ButtonSize::Small)
                .disabled(approval.disabled);
            s.child(
                bind(button, Action::Approve)
                    .render(t)
                    .debug_selector(move || id.into()),
            )
        })
}
