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
    Button, ButtonGroup, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuSize, Icon, Item,
    ItemMedia, ItemSize, MenuItem, OverlayAlign, OverlaySide, Placement, Spinner, Theme, Tooltip,
    UiText, selection,
};
use gpui::{AnyElement, Context, Div, FontWeight, Role, ScrollHandle, Window, div, prelude::*, px};
use std::time::Duration;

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

fn propagation_menu(
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let more = Button::icon_action(
        "propagation-options",
        "Propagation actions",
        Icon::More.render(17., t.muted_foreground),
    )
    .popup_trigger()
    .render(t)
    .rounded(px(Theme::RADIUS_SM))
    .debug_selector(|| "propagation-options".into());
    DropdownMenu::new(
        "propagation-menu",
        more,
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
    let (label, icon) = if !active {
        (
            "Start propagation",
            Icon::Play.render(15., t.foreground).into_any_element(),
        )
    } else if model.propagating() {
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
        .disabled(!enabled)
        .on_click(cx.listener(move |g, _, _, cx| {
            if !active {
                g.start_propagation(cx);
            }
            window_layout::open_propagation(g, cx);
        }))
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
        .when(active, |s| s.child(propagation_menu(t, window, cx)))
}

fn expansion_controls(
    g: &WorkspaceScreen,
    names: Vec<Name>,
    cx: &Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let expanded = &g.session().inspector.read(cx).propagation.expanded;
    let action = |id: Name, label: Name, icon, open| {
        let disabled = names.iter().all(|name| expanded.contains(name) == open);
        let names = names.clone();
        Button::new(id, label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::ExtraSmall)
            .icon(icon)
            .disabled(disabled)
            .on_click(cx.listener(move |g, _, _, cx| {
                g.session().inspector.update(cx, |model, _| {
                    let expanded = &mut model.propagation.expanded;
                    for &name in &names {
                        if open {
                            expanded.insert(name);
                        } else {
                            expanded.remove(name);
                        }
                    }
                });
                cx.notify();
            }))
    };
    ButtonGroup::new("iteration-disclosures")
        .button_with(
            action("expand-all", "Expand all", Icon::ChevronDown, true),
            |button| button.debug_selector(|| "expand-all".into()),
        )
        .button_with(
            action("collapse-all", "Collapse all", Icon::ChevronUp, false),
            |button| button.debug_selector(|| "collapse-all".into()),
        )
        .render(g.theme)
        .aria_label("Iteration details")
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
    let title = row()
        .id("propagation-status")
        .role(Role::Status)
        .aria_label(heading.clone())
        .debug_selector(move || match selected {
            Some(number) => format!("propagation-iteration-{number}"),
            None => format!("propagation-stage-{run_stage:?}"),
        })
        .flex_wrap()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(heading),
        )
        .when_some(status, |title, status| {
            title.aria_description(status).child(meta(status, t))
        });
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
    let mut actions = row().flex_wrap().ml_auto();
    if !expandable.is_empty() {
        actions = actions.child(expansion_controls(g, expandable, cx));
    }
    if can_approve_all {
        let (id, label) = if no_edits {
            ("approve-iteration", "Approve iteration")
        } else {
            ("approve-all-changes", "Approve all changes")
        };
        actions = actions.child(
            Button::new(id, label)
                .icon(Icon::CheckRegular)
                .size(ButtonSize::Small)
                .disabled(
                    current
                        .iter()
                        .any(|&name| session.review_file(name, cx).1.unsaved()),
                )
                .on_click(cx.listener(|g, _, _, cx| g.approve_iteration(cx)))
                .render(t)
                .debug_selector(move || id.into()),
        );
    }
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
        .when(has_diff, |header| {
            header.child(row().flex_1().min_w(px(210.)).child(refresh::mode_switch(
                session.propagation_mode,
                t,
                cx,
                |g, mode, _| g.session_mut().propagation_mode = mode,
            )))
        })
        .child(actions);
    let mut body = stack().pb(px(32. + inset));
    body = body.children(ready.into_iter().map(|candidate| pending(g, candidate, cx)));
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
        body = body.child(
            section(t)
                .child(row().child(toggle(g, name, expanded, cx)).child(open))
                .when(expanded, |s| {
                    s.child(div().pl(px(28.)).py(px(6.)).child(detail))
                }),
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
            body = body.child(
                window.with_element_namespace(("change".into(), name), |window| {
                    change(g, name, no_edits, window, cx)
                }),
            );
        }
    }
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
        .when_some(approval_error, |page, reason| {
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
                .track_scroll(&scroll)
                .child(body),
        )
        .into_any_element()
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
        .on_click(cx.listener(move |g, _, _, cx| {
            g.session().inspector.update(cx, |m, _| {
                if !m.propagation.expanded.remove(name) {
                    m.propagation.expanded.insert(name);
                }
            });
            cx.notify();
        }))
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
    let chevron = if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let media = row()
        .child(chevron.render(14., t.muted_foreground))
        .child(icon.render(16., color));
    Item::new(g.sidebar.catalog.label(name))
        .size(ItemSize::Compact)
        .media(ItemMedia::Custom(media.into_any_element()))
        .render_selectable(("expand".into(), name), false, t)
        .aria_expanded(expanded)
        .flex_1()
        .min_w_0()
        .h(px(28.))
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
    let (status, _, tint) = r.phase.indicator(t);
    let (icon, color) = model.catalog().icon(model.catalog().kind(name), t);
    let label = g.sidebar.catalog.label(name);
    let mut line = row().min_h(px(28.)).flex_wrap();
    if running {
        line = line
            .child(Item::compact(label.clone(), icon, color).render(t).flex_1())
            .child(if finished {
                Icon::CheckCircle.render(15., t.chart[2]).into_any_element()
            } else {
                spinner(t).into_any_element()
            });
    } else {
        line = line.child(toggle(g, name, expanded, cx));
        if unchanged {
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
        } else if r.phase == Phase::Approved {
            let label = r.completion_label();
            line = line.child(
                meta(label, t)
                    .id("approval")
                    .role(Role::Status)
                    .aria_label(label)
                    .text_color(tint),
            );
        } else if r.phase != Phase::Review {
            line = line.child(meta(status, t).text_color(tint));
        }
        if (expanded || r.can_revise()) && !no_edits && r.phase != Phase::Approved {
            let state = session.review_file(name, cx).1;
            line = line.children(refresh::action_button(
                name,
                r,
                state.unsaved(),
                model.entity_problem(name).is_some(),
                t,
                cx,
            ));
        }
    }
    let summary =
        (expanded && unchanged && !r.report.summary.is_empty()).then(|| r.report.summary.clone());
    line = line.children(comments::button(g, name, window, cx));
    let action = if running || unchanged {
        "Open refresh in new tab"
    } else {
        "Open diff in new tab"
    };
    let open = Button::icon_action(
        "open-review",
        format!("{action} · {label}"),
        Icon::ArrowSquareOut.render(15., t.muted_foreground),
    )
    .on_click(cx.listener(move |g, _, _, cx| refresh::open_diff(g, name, cx)))
    .render(t)
    .debug_selector(move || format!("propagation-open-{name}"));
    let mut body = section(t)
        .id(("item".into(), name))
        .role(Role::Group)
        .aria_label(label)
        .debug_selector(move || format!("propagation-result-{name}"))
        .child(line.child(Tooltip::new("open-tab", open, action).render(t, window, cx)));
    comments::document(g, name, true, window, cx, |window, cx| {
        if expanded && !running {
            let details = if let Some(summary) = summary {
                div()
                    .text_color(t.muted_foreground)
                    .child(selection::field("Summary", || selection::text(summary)))
            } else {
                refresh::inline_diff(g, name, window, cx)
            };
            body = body.child(
                details
                    .id("inline-diff")
                    .debug_selector(move || format!("propagation-inline-{name}"))
                    .ml(px(28.))
                    .mr(px(8.))
                    .pb(px(6.)),
            );
        }
        body.into_any_element()
    })
}
