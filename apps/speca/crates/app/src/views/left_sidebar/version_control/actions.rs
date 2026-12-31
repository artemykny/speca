use super::{WorkspaceScreen, branches};
use crate::models::{branches::Branch, inspector::refresh::Phase};
use crate::views::agentic_chat::workspace;
use components::{
    AlertDialog, ContextMenu, Dialog, DialogAction, DropdownMenuSize, Field, Label, MenuItem,
    Select, SelectOption,
};
use gpui::{AnyElement, App, Context, Div, Stateful, Window, prelude::*};

#[derive(Clone, Copy)]
enum Action {
    Deactivate,
    Merge { target: usize },
    Delete,
}

#[derive(Clone, Copy)]
pub(in crate::views::left_sidebar) struct Pending {
    source: usize,
    action: Action,
}

fn prompt(g: &mut WorkspaceScreen, value: Option<Pending>, cx: &mut Context<WorkspaceScreen>) {
    g.sidebar.pending = value;
    cx.notify();
}

fn has_changes(g: &WorkspaceScreen, id: usize, cx: &App) -> bool {
    let session = g.session_for(id);
    !session.sidebar.repository.read(cx).changes.is_empty()
        || session.inspector.read(cx).has_edits()
        || session.editor.read(cx).has_incomplete_input()
}

fn blocked(g: &WorkspaceScreen, id: usize, branch: &Branch, cx: &App) -> Option<&'static str> {
    let model = g.session_for(id).inspector.read(cx);
    if branch
        .review
        .iter()
        .any(|(name, _)| model.refresh_phase(name).is_none())
        || model.refreshes.values().any(|r| r.phase == Phase::Review)
    {
        Some("Awaiting approval")
    } else if model.propagation.active() {
        Some("Propagation in progress")
    } else if !g.session_for(id).refresh_tasks.is_empty() || workspace::busy(g, id, cx) {
        Some("Agent running")
    } else {
        None
    }
}

pub(super) fn menu(
    g: &WorkspaceScreen,
    source: usize,
    row: Stateful<Div>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let list = &g.sidebar.branches;
    let local = &list.read(cx).local;
    let branch = &local[&source];
    let active = branch.active;
    let busy = blocked(g, source, branch, cx);
    let main = list.read(cx).primary;
    let protected = source == main;
    let target = std::iter::once(main)
        .chain(local.keys().copied())
        .find(|&id| {
            id != source
                && blocked(g, id, &local[&id], cx).is_none()
                && g.session_for(id)
                    .sidebar
                    .repository
                    .read(cx)
                    .actions
                    .is_some()
        });
    let sidebar = &g.session_for(source).sidebar;
    let dirty = active && has_changes(g, source, cx);
    let mut items = Vec::new();
    if let Some(reason) = busy.or(protected.then_some("Default branch")) {
        items.push(MenuItem::label(reason));
    }
    let toggle = match (active, dirty) {
        (false, _) if branch.activation_error.is_some() => "Retry activation",
        (false, _) => "Activate",
        (true, false) => "Deactivate",
        (true, true) => "Deactivate…",
    };
    items.extend([
        MenuItem::new(0, toggle).disabled(if active {
            protected || busy.is_some()
        } else {
            !branches::can_activate(g, source, cx)
        }),
        MenuItem::new(1, "Merge into…").disabled(busy.is_some() || target.is_none()),
        MenuItem::separator(),
        MenuItem::new(2, "Delete…")
            .destructive(true)
            .disabled(protected || busy.is_some()),
    ]);
    // Keep focus on the row when switching branches.
    ContextMenu::new(("branch-menu", source), row, items)
        .focus_handle(&sidebar.focus)
        .size(DropdownMenuSize::Small)
        .on_select(cx.listener(move |g, choice, _, cx| {
            let action = match *choice {
                0 if !active => {
                    branches::activate(g, source, cx);
                    return;
                }
                0 => Action::Deactivate,
                1 => {
                    let Some(target) = target else { return };
                    Action::Merge { target }
                }
                2 => Action::Delete,
                _ => return,
            };
            let pending = Pending { source, action };
            if matches!(action, Action::Deactivate) && !dirty {
                apply(g, pending, cx);
            } else {
                prompt(g, Some(pending), cx);
            }
        }))
        .render(g.theme, window, cx)
        .w_full()
}

fn apply(g: &mut WorkspaceScreen, pending: Pending, cx: &mut Context<WorkspaceScreen>) {
    let Pending { source, action } = pending;
    let list = &g.sidebar.branches;
    let local = &list.read(cx).local;
    let branch = &local[&source];
    if blocked(g, source, branch, cx).is_some()
        || (source == list.read(cx).primary && !matches!(action, Action::Merge { .. }))
    {
        return;
    }
    let active = branch.active;
    if let Action::Merge { target } = action {
        let repo = &g.session_for(source).sidebar.repository;
        let destination = &list.read(cx).local[&target];
        if source == target || blocked(g, target, destination, cx).is_some() {
            return;
        }
        let subject = format!("Merge {} into {}", branch.name, destination.name);
        let other = &g.session_for(target).sidebar.repository;
        let merged = other.update(cx, |target, cx| target.merge(repo.read(cx), subject));
        if !merged {
            return;
        }
    }
    if active {
        branches::close(g, source, cx);
        let sidebar = &mut g.session_for_mut(source).sidebar;
        sidebar
            .repository
            .update(cx, |repo, _| repo.changes.clear());
        sidebar.version_control = Default::default();
    }
    match action {
        Action::Deactivate => {}
        Action::Delete => {
            if g.branch == source {
                branches::switch(g, g.sidebar.branches.read(cx).primary, cx);
            }
            g.sidebar.branches.update(cx, |branches, _| {
                branches.local.remove(&source);
            });
            g.remove_branch(source);
        }
        Action::Merge { target } => {
            g.set_expanded("History", true);
            branches::switch(g, target, cx);
        }
    }
    cx.notify();
}

pub(super) fn dialog(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let pending = g.sidebar.pending?;
    let Pending { source, action } = pending;
    let list = &g.sidebar.branches;
    let branch = list.read(cx).local[&source].clone();
    let name = &branch.name;
    let repo = &g.session_for(source).sidebar.repository;
    let dirty = has_changes(g, source, cx);
    let on_action = cx.listener(move |g, event, _, cx| {
        if *event == DialogAction::Confirm {
            apply(g, pending, cx);
        }
        prompt(g, None, cx);
    });
    let t = g.theme;
    let (title, description, confirm) = match action {
        Action::Delete => (
            format!("Delete “{name}”?"),
            if dirty {
                "This removes the local branch and discards its uncommitted changes."
            } else {
                "This removes the local branch. Any commits unique to it may be lost."
            },
            "Delete branch",
        ),
        Action::Deactivate => (
            format!("Deactivate “{name}”?"),
            "This closes its tabs and discards uncommitted changes. Committed changes stay on the branch.",
            "Discard and deactivate",
        ),
        Action::Merge { target } => {
            let other = &g.session_for(target).sidebar.repository;
            let count = other.read(cx).incoming(repo.read(cx)).count();
            let focus = window
                .use_keyed_state("merge-target-focus", cx, |_, cx| {
                    cx.focus_handle().tab_index(0).tab_stop(true)
                })
                .read(cx)
                .clone();
            let local = &list.read(cx).local;
            let ids = local
                .keys()
                .copied()
                .filter(|&id| id != source)
                .collect::<Vec<_>>();
            let options = ids.iter().map(|&id| {
                let b = &local[&id];
                let option = SelectOption::new(b.name.clone());
                match blocked(g, id, b, cx) {
                    Some(reason) => option.disabled(true).shortcut(reason),
                    None => option.disabled(
                        g.session_for(id)
                            .sidebar
                            .repository
                            .read(cx)
                            .actions
                            .is_none(),
                    ),
                }
            });
            let select = Select::new("merge-target", options)
                .selected(ids.iter().position(|&id| id == target))
                .focus_handle(&focus)
                .on_select(cx.listener(move |g, choice: &usize, _, cx| {
                    let action = Action::Merge {
                        target: ids[*choice],
                    };
                    prompt(g, Some(Pending { source, action }), cx);
                }))
                .render(t, window, cx)
                .w_full()
                .aria_label("Merge into")
                .debug_selector(|| "merge-target".into());
            let mut summary = match count {
                0 => "This branch already contains all the commits.".to_owned(),
                1 => "1 new commit.".to_owned(),
                n => format!("{n} new commits."),
            };
            if count > 0 && branch.active {
                summary.push_str(&format!(" Merging will deactivate “{name}”"));
                summary.push_str(if dirty {
                    " and discard its uncommitted changes."
                } else {
                    "."
                });
            }
            let field = Field::new(
                "merge-field",
                Label::new("Merge into").for_control(&focus),
                select,
            )
            .description(summary)
            .render(t);
            return Some(
                Dialog::new("merge-branch", format!("Merge “{name}”"))
                    .body(field)
                    .cancel("Cancel")
                    .confirm(if dirty { "Discard and merge" } else { "Merge" })
                    .confirm_disabled(count == 0)
                    .on_action(on_action)
                    .render(t, window, cx),
            );
        }
    };
    let dialog = Dialog::new("confirm-branch", title)
        .description(description)
        .cancel("Cancel")
        .confirm(confirm)
        .on_action(on_action);
    Some(AlertDialog::new(dialog).render(t, window, cx))
}
