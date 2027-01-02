mod change;
mod iteration;
pub use change::{ChangeRow, summary};
pub use iteration::{Approval, Expansion, Iteration};

use super::{
    agentic_chat::workspace,
    entity_view::{comments, refresh},
    left_sidebar::meta,
    window_layout,
};
use crate::{
    WorkspaceScreen,
    models::inspector::{
        propagation::{Candidate, Stage},
        refresh::{Edit, Phase},
    },
};
use components::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuSize, Icon, Item, MenuItem,
    OverlayAlign, OverlaySide, Placement, Spinner, Theme,
};
use gpui::{AnyElement, App, Context, Div, ScrollHandle, Window, div, prelude::*, px};
use std::{rc::Rc, time::Duration};

type Listener<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

type Name = &'static str;
pub(super) const NO_CHANGES: &str = "No changes";

fn row() -> Div {
    div().flex().min_w_0().items_center().gap(px(6.))
}

fn stack() -> Div {
    div().flex().flex_col().flex_none().min_w_0()
}

fn spinner(t: Theme) -> impl IntoElement {
    Spinner::new()
        .size(15.)
        .period(Duration::from_secs(2))
        .color(t.blue())
        .render(t)
}

fn more_button(t: Theme) -> gpui::Stateful<Div> {
    Button::icon_action(
        "propagation-options",
        "Propagation actions",
        Icon::More.render(17., t.muted_foreground),
    )
    .popup_trigger()
    .render(t)
    .rounded(px(Theme::RADIUS_SM))
    .debug_selector(|| "propagation-options".into())
}

fn propagation_menu(
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    DropdownMenu::new(
        "propagation-menu",
        more_button(t),
        [MenuItem::new(0, "Stop propagation")
            .icon(Icon::Stop)
            .destructive(true)],
    )
    .size(DropdownMenuSize::Small)
    .placement(Placement {
        align: OverlayAlign::End,
        ..Placement::new(OverlaySide::Bottom)
    })
    .on_select(cx.listener(|g, _, _, cx| g.cancel_propagation(cx)))
    .render(t, window, cx)
}

pub(super) fn sidebar_action(
    g: &WorkspaceScreen,
    ready: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let model = g.session().inspector.read(cx);
    let run = &model.propagation;
    let active = run.active();
    let branches = g.sidebar.branches.read(cx);
    let enabled = active
        || ((ready || !run.current.is_empty())
            && branches.local[&g.branch].active
            && g.branch != branches.primary);
    let propagating = model.propagating();
    let menu = active.then(|| propagation_menu(t, window, cx).into_any_element());
    action_row(t, active, propagating, enabled, menu, |button| {
        button.on_click(cx.listener(move |g, _, _, cx| {
            if !active {
                g.start_propagation(cx);
            }
            window_layout::open_propagation(g, cx);
        }))
    })
}

pub fn action(t: Theme, active: bool, propagating: bool, enabled: bool) -> Div {
    let menu = active.then(|| more_button(t).into_any_element());
    action_row(t, active, propagating, enabled, menu, |button| button)
}

fn action_row(
    t: Theme,
    active: bool,
    propagating: bool,
    enabled: bool,
    menu: Option<AnyElement>,
    bind: impl FnOnce(Button) -> Button,
) -> Div {
    let (label, icon) = if !active {
        (
            "Start propagation",
            Icon::Play.render(15., t.foreground).into_any_element(),
        )
    } else if propagating {
        ("Propagating", spinner(t).into_any_element())
    } else {
        (
            "Propagation",
            Icon::Branch.render(15., t.foreground).into_any_element(),
        )
    };
    let open = Button::icon_action("propagation-open", label, icon)
        .size(ButtonSize::Small)
        .hover_bg(t.secondary.opacity(0.75))
        .disabled(!enabled);
    let open = bind(open)
        .render(t)
        .debug_selector(|| "propagation-open".into())
        .flex_1()
        .min_w_0()
        .justify_start()
        .pl(px(7.))
        .rounded(px(Theme::RADIUS_SM));
    row()
        .debug_selector(|| "propagation-action".into())
        .gap_0()
        .child(open)
        .children(menu)
}

pub(crate) fn render(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let inset = workspace::mode(g, cx).inset(g, cx);
    let branches = g.sidebar.branches.read(cx);
    let branch = &branches.local[&g.branch];
    let enabled = branch.active && g.branch != branches.primary;
    let session = g.session();
    let model = session.inspector.read(cx);
    let run = &model.propagation;
    let selected = session.navigation.read(cx).selected_iteration();
    let iteration = selected.unwrap_or(run.iteration);
    let current = if selected.is_some() {
        run.completed
            .iter()
            .filter_map(|&(number, name)| {
                (number == iteration && model.refresh_phase(name) == Some(Phase::Approved))
                    .then_some(name)
            })
            .collect()
    } else {
        run.current.clone()
    };
    let recorded = match selected {
        Some(1) => branch.completed.as_slice(),
        Some(2) => branch.review,
        _ => &[],
    }
    .iter()
    .copied()
    .filter(|(name, _)| model.refresh_phase(name).is_none())
    .collect::<Vec<_>>();
    let preview = selected.is_none() && !run.active() && current.is_empty();
    let ready = if preview {
        session.propagation_plan(cx).ready
    } else {
        Vec::new()
    };
    let run_stage = run.stage;
    let (heading, status) = match run.stage {
        _ if selected.is_some() => (
            format!("Iteration {iteration}"),
            Some(if iteration == 2 && !recorded.is_empty() {
                "Awaiting approval"
            } else {
                "Complete"
            }),
        ),
        _ if !enabled => ("Propagation".into(), Some("Read-only branch")),
        _ if !ready.is_empty() => (format!("Iteration {}", iteration + 1), Some("Ready")),
        Stage::Preview => ("Nothing to refresh".into(), None),
        Stage::Refreshing => (format!("Iteration {iteration}"), Some("Refreshing")),
        Stage::Canceled if current.is_empty() => ("Propagation stopped".into(), None),
        Stage::Review | Stage::Canceled
            if current
                .iter()
                .any(|&name| model.refresh_phase(name) == Some(Phase::Conflict)) =>
        {
            (format!("Iteration {iteration}"), Some("Resolve conflicts"))
        }
        Stage::Review | Stage::Canceled => {
            (format!("Iteration {iteration}"), Some("Awaiting approval"))
        }
        Stage::Waiting => ("Propagation blocked".into(), None),
        Stage::Complete => ("Propagation complete".into(), None),
    };
    let can_approve_all = enabled && selected.is_none() && model.can_approve_iteration();
    let no_edits = can_approve_all
        && current
            .iter()
            .all(|&name| model.refreshes[name].unchanged());
    let approval_error = run.approval_error.clone().filter(|_| can_approve_all);
    let has_diff = current.iter().any(|&name| {
        model.refresh_result(name).is_some_and(|(report, _)| {
            report
                .edits
                .iter()
                .any(|edit| matches!(edit, Edit::Content(..) | Edit::Source(_) | Edit::Package(_)))
        })
    });
    let expandable: Vec<_> = recorded
        .iter()
        .map(|&(name, _)| name)
        .chain(
            current
                .iter()
                .copied()
                .filter(|&name| model.refresh_result(name).is_some()),
        )
        .collect();
    let expansion = (!expandable.is_empty()).then(|| {
        if expandable.iter().all(|name| run.expanded.contains(name)) {
            Expansion::Expanded
        } else if expandable.iter().any(|name| run.expanded.contains(name)) {
            Expansion::Mixed
        } else {
            Expansion::Collapsed
        }
    });
    let approval = can_approve_all.then(|| Approval {
        unchanged: no_edits,
        disabled: current
            .iter()
            .any(|&name| session.review_file(name, cx).1.unsaved()),
    });
    let view = Iteration {
        heading,
        status,
        mode: has_diff.then_some(session.propagation_mode),
        expansion,
        approval,
        approval_error,
    };
    let on_action = cx.listener(move |g, action: &iteration::Action, _, cx| match *action {
        iteration::Action::Expand(open) => {
            g.session().inspector.update(cx, |model, _| {
                let expanded = &mut model.propagation.expanded;
                for &name in &expandable {
                    if open {
                        expanded.insert(name);
                    } else {
                        expanded.remove(name);
                    }
                }
            });
            cx.notify();
        }
        iteration::Action::Compare(mode) => {
            g.session_mut().propagation_mode = mode;
            cx.notify();
        }
        iteration::Action::Approve => g.approve_iteration(cx),
    });
    let mut rows: Vec<_> = ready
        .into_iter()
        .map(|candidate| pending(g, candidate, cx).into_any_element())
        .collect();
    for (name, detail) in recorded {
        let expanded = model.propagation.expanded.contains(name);
        let path = model.catalog().path(name).unwrap_or(name);
        let open = Button::icon_action(
            ("open-file".into(), name),
            format!("Open {}", g.sidebar.catalog.label(name)),
            Icon::ArrowSquareOut.render(15., t.muted_foreground),
        )
        .on_click(cx.listener(move |g, _, _, cx| window_layout::open_file(g, path, cx)))
        .render(t);
        rows.push(
            section(t)
                .child(row().child(toggle(g, name, expanded, cx)).child(open))
                .when(expanded, |s| {
                    s.child(div().pl(px(28.)).py(px(6.)).child(detail))
                })
                .into_any_element(),
        );
    }
    let scroll = window
        .use_keyed_state(("propagation-scroll", iteration), cx, |_, _| {
            ScrollHandle::new()
        })
        .read(cx)
        .clone();
    for name in current {
        if g.session().inspector.read(cx).refresh_phase(name).is_some() {
            rows.push(
                window.with_element_namespace(("change".into(), name), |window| {
                    change(g, name, no_edits, window, cx)
                }),
            );
        }
    }
    view.render_with(
        rows,
        Some(&scroll),
        inset,
        move || match selected {
            Some(number) => format!("propagation-iteration-{number}"),
            None => format!("propagation-stage-{run_stage:?}"),
        },
        t,
        Some(Rc::new(on_action)),
    )
}

fn section(t: Theme) -> Div {
    stack()
        .px(px(12.))
        .py(px(5.))
        .border_b_1()
        .border_color(t.border.opacity(0.7))
}

fn pending(g: &WorkspaceScreen, candidate: Candidate, cx: &Context<WorkspaceScreen>) -> Div {
    let t = g.theme;
    let name = candidate.name;
    let model = g.session().inspector.read(cx);
    let path = model.catalog().path(name).unwrap_or(name);
    let (icon, tint) = model.catalog().icon(model.catalog().kind(name), t);
    let entity = Item::compact(g.sidebar.catalog.label(name), icon, tint)
        .render_selectable(name, false, t)
        .flex_1()
        .min_w_0()
        .aria_description(candidate.reason)
        .debug_selector(move || format!("propagation-ready-{name}"))
        .on_click(cx.listener(move |g, _, _, cx| window_layout::open_file(g, path, cx)));
    let sources = candidate
        .changed_inputs
        .into_iter()
        .filter_map(|(source, from, to)| {
            model.catalog().path(source)?;
            let label = format!(
                "{} @{from:04x} → @{to:04x}",
                g.sidebar.catalog.dependency_label(name, source)
            );
            let button = Button::new((name.into(), source), label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |g, _, _, cx| {
                    window_layout::open_dependency(g, name, source, cx)
                }));
            let button = if model.catalog().document(source).external_source.is_some() {
                button.icon(Icon::Lock)
            } else {
                button
            };
            Some(
                button
                    .render(t)
                    .text_color(t.muted_foreground)
                    .debug_selector(move || format!("propagation-source-{name}-{source}")),
            )
        });
    section(t).child(row().min_h(px(28.)).child(entity).children(sources))
}

fn toggle(
    g: &WorkspaceScreen,
    name: Name,
    expanded: bool,
    cx: &Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    review_toggle(g, name, expanded, cx)
        .debug_selector(move || format!("propagation-toggle-{name}"))
        .on_click(cx.listener(move |g, _, _, cx| toggle_change(g, name, cx)))
}

fn toggle_change(g: &WorkspaceScreen, name: Name, cx: &mut Context<WorkspaceScreen>) {
    g.session().inspector.update(cx, |m, _| {
        if !m.propagation.expanded.remove(name) {
            m.propagation.expanded.insert(name);
        }
    });
    cx.notify();
}

pub(super) fn review_toggle(
    g: &WorkspaceScreen,
    name: Name,
    expanded: bool,
    cx: &Context<WorkspaceScreen>,
) -> gpui::Stateful<Div> {
    let t = g.theme;
    let catalog = g.session().inspector.read(cx).catalog();
    let (icon, color) = catalog.icon(catalog.kind(name), t);
    change::disclosure(
        name,
        g.sidebar.catalog.label(name),
        (icon, color),
        expanded,
        t,
    )
}

fn change(
    g: &WorkspaceScreen,
    name: Name,
    no_edits: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let session = g.session();
    let model = session.inspector.read(cx);
    let r = &model.refreshes[name];
    let t = g.theme;
    let finished = model.propagation.finished(name);
    let running = r.phase == Phase::Running;
    let unchanged = r.unchanged();
    let expanded = model.propagation.expanded.contains(name);
    let primary =
        if !running && (expanded || r.can_revise()) && !no_edits && r.phase != Phase::Approved {
            let state = session.review_file(name, cx).1;
            refresh::action_button(
                name,
                r,
                state.unsaved(),
                model.entity_problem(name).is_some(),
                t,
                cx,
            )
        } else {
            None
        };
    let description =
        (expanded && unchanged && !r.report.summary.is_empty()).then(|| r.report.summary.clone());
    let row = ChangeRow {
        name,
        label: g.sidebar.catalog.label(name),
        icon: model.catalog().icon(model.catalog().kind(name), t),
        phase: r.phase,
        completion: (r.phase == Phase::Approved).then(|| r.completion_label()),
        finished,
        unchanged,
        controls: refresh::ReviewControls {
            primary,
            comments: comments::button(g, name, window, cx),
        },
    };
    let on_action = cx.listener(move |g, action: &change::Action, _, cx| match action {
        change::Action::Toggle => toggle_change(g, name, cx),
        change::Action::Open => refresh::open_diff(g, name, cx),
    });
    comments::document(g, name, true, window, cx, |window, cx| {
        let details = (expanded && !running).then(|| {
            if let Some(text) = description {
                summary(text, t)
            } else {
                refresh::inline_diff(g, name, window, cx)
            }
        });
        row.render_with(details, t, window, cx, Some(Rc::new(on_action)))
    })
}
