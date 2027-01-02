use super::{WorkspaceScreen, branches};
use crate::models::{branches::BranchError, inspector::refresh::Phase};
use crate::views::agentic_chat::workspace;
use components::{
    AlertDialog, Button, ContextMenu, Dialog, DialogAction, DropdownMenuSize, Field, Label,
    MenuItem, Select, SelectOption, Theme, control_focus,
};
use gpui::{AnyElement, App, Context, Div, Stateful, Window, prelude::*};

#[derive(Clone, Copy)]
struct MergeFailure {
    reason: &'static str,
    attempt: usize,
}

#[derive(Clone, Copy)]
enum Action {
    Deactivate,
    Merge {
        target: usize,
        failure: Option<MergeFailure>,
    },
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

fn blocked(g: &WorkspaceScreen, id: usize, cx: &App) -> Option<&'static str> {
    let branch = &g.sidebar.branches.read(cx).local[&id];
    let model = g.session_for(id).inspector.read(cx);
    // Recorded iteration reviews belong to propagation. Standalone reviews can stay pending.
    if branch
        .review
        .iter()
        .any(|(name, _)| model.refresh_phase(name).is_none())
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

fn target_blocked(g: &WorkspaceScreen, id: usize, cx: &App) -> Option<&'static str> {
    let repo = g.session_for(id).sidebar.repository.read(cx);
    blocked(g, id, cx).or(repo.actions.is_none().then_some("Repository unavailable"))
}

fn request(
    g: &mut WorkspaceScreen,
    source: usize,
    action: Action,
    cx: &mut Context<WorkspaceScreen>,
) {
    let pending = Pending { source, action };
    if matches!(action, Action::Deactivate) && !has_changes(g, source, cx) {
        apply(g, pending, cx);
    } else {
        prompt(g, Some(pending), cx);
    }
}

impl WorkspaceScreen {
    pub fn open_merge(
        &mut self,
        source: usize,
        target: usize,
        error: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        let failure = error.map(|reason| MergeFailure { reason, attempt: 1 });
        request(self, source, Action::Merge { target, failure }, cx);
    }
}

pub(super) fn retry_button(
    button: Button,
    g: &WorkspaceScreen,
    source: usize,
    error: &BranchError,
    cx: &Context<WorkspaceScreen>,
) -> Button {
    match error {
        BranchError::Activation(_) => button
            .disabled(!branches::can_activate(g, source, cx))
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                branches::activate(g, source, cx);
            })),
        BranchError::Removal { .. } => {
            button
                .disabled(blocked(g, source, cx).is_some())
                .on_click(cx.listener(move |g, _, _, cx| {
                    cx.stop_propagation();
                    request(g, source, Action::Deactivate, cx);
                }))
        }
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
    let busy = blocked(g, source, cx);
    let main = list.read(cx).primary;
    let protected = source == main;
    let target = std::iter::once(main)
        .chain(local.keys().copied())
        .find(|&id| id != source && target_blocked(g, id, cx).is_none());
    let sidebar = &g.session_for(source).sidebar;
    let dirty = active && has_changes(g, source, cx);
    let mut items = Vec::new();
    if let Some(reason) = busy.or(protected.then_some("Default branch")) {
        items.push(MenuItem::label(reason));
    }
    let toggle = match (&branch.error, active, dirty) {
        (Some(BranchError::Activation(_)), _, _) => "Retry activation",
        (Some(BranchError::Removal { .. }), _, true) => "Retry removal…",
        (Some(BranchError::Removal { .. }), _, false) => "Retry removal",
        (_, false, _) => "Activate",
        (_, true, false) => "Deactivate",
        (_, true, true) => "Deactivate…",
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
        .on_select(
            cx.listener(move |g, choice, _, cx| match (*choice, target) {
                (0, _) if !active => branches::activate(g, source, cx),
                (0, _) => request(g, source, Action::Deactivate, cx),
                (1, Some(target)) => g.open_merge(source, target, None, cx),
                (2, _) => request(g, source, Action::Delete, cx),
                _ => {}
            }),
        )
        .render(g.theme, window, cx)
        .w_full()
}

fn apply(g: &mut WorkspaceScreen, pending: Pending, cx: &mut Context<WorkspaceScreen>) {
    let Pending { source, action } = pending;
    let list = &g.sidebar.branches;
    let local = &list.read(cx).local;
    let branch = &local[&source];
    if blocked(g, source, cx).is_some()
        || (source == list.read(cx).primary && !matches!(action, Action::Merge { .. }))
    {
        return;
    }
    let active = branch.active;
    let merged_into = if let Action::Merge { target, failure } = action {
        let repo = &g.session_for(source).sidebar.repository;
        let destination = local[&target].name.clone();
        if source == target || target_blocked(g, target, cx).is_some() {
            return;
        }
        let subject = format!("Merge {} into {destination}", branch.name);
        let other = &g.session_for(target).sidebar.repository;
        if let Err(reason) = other.update(cx, |target, cx| target.merge(repo.read(cx), subject)) {
            let attempt = failure.map_or(1, |previous| previous.attempt + 1);
            let failure = Some(MergeFailure { reason, attempt });
            request(g, source, Action::Merge { target, failure }, cx);
            return;
        }
        Some(destination)
    } else if let Some(BranchError::Removal { merged_into, .. }) = &branch.error {
        merged_into.clone()
    } else {
        None
    };
    if active && let Err(reason) = branches::close(g, source, cx) {
        g.sidebar.branches.update(cx, |branches, _| {
            branches.local.get_mut(&source).unwrap().error = Some(BranchError::Removal {
                merged_into,
                reason,
            });
        });
        branches::switch(g, source, cx);
        return;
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
        Action::Merge { target, .. } => {
            g.set_expanded("History", true);
            branches::switch(g, target, cx);
        }
    }
    cx.notify();
}

pub struct MergeBranch<'a> {
    pub name: &'a str,
    pub summary: String,
    pub dirty: bool,
    pub disabled: bool,
}

impl MergeBranch<'_> {
    pub fn choose(self, target: Select, t: Theme, window: &mut Window, cx: &mut App) -> Dialog {
        let focus = control_focus("merge-target-focus", window, cx);
        let select = target
            .focus_handle(&focus)
            .render(t, window, cx)
            .w_full()
            .aria_label("Merge into")
            .debug_selector(|| "merge-target".into());
        let field = Field::new(
            "merge-field",
            Label::new("Merge into").for_control(&focus),
            select,
        )
        .description(self.summary)
        .render(t);
        Dialog::new("merge-branch", format!("Merge “{}”", self.name))
            .body(field)
            .cancel("Cancel")
            .confirm(if self.dirty {
                "Discard and merge"
            } else {
                "Merge"
            })
            .confirm_disabled(self.disabled)
    }

    pub fn error(
        self,
        id: impl Into<gpui::ElementId>,
        destination: &str,
        reason: &str,
        t: Theme,
    ) -> Dialog {
        let message = format!("Merge failed. Neither branch changed. {reason}");
        Dialog::new(id, format!("Merge “{}” into “{destination}”", self.name))
            .description(self.summary)
            .body(
                Field::error_message(message.clone(), t)
                    .aria_label(message)
                    .debug_selector(|| "merge-error".into()),
            )
            .cancel("Cancel")
            .confirm(if self.dirty {
                "Discard and retry"
            } else {
                "Retry merge"
            })
            .confirm_disabled(self.disabled)
    }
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
    let dirty = branch.active && has_changes(g, source, cx);
    let on_action = cx.listener(move |g, event, _, cx| {
        prompt(g, None, cx);
        if *event == DialogAction::Confirm {
            apply(g, pending, cx);
        }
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
        Action::Deactivate if matches!(branch.error, Some(BranchError::Removal { .. })) => (
            format!("Remove the worktree for “{name}”?"),
            "This deactivates the branch, closes its tabs, clears pending reviews and discards uncommitted changes. Git history won’t change.",
            "Discard and remove",
        ),
        Action::Deactivate => (
            format!("Deactivate “{name}”?"),
            "This closes its tabs and discards uncommitted changes. Committed changes stay on the branch.",
            "Discard and deactivate",
        ),
        Action::Merge { target, failure } => {
            let other = &g.session_for(target).sidebar.repository;
            let count = other.read(cx).incoming(repo.read(cx)).count();
            let mut summary = match count {
                0 => "This branch already contains all the commits.".to_owned(),
                1 => "1 commit to merge.".to_owned(),
                n => format!("{n} commits to merge."),
            };
            if count > 0 && branch.active {
                let inspector = g.session_for(source).inspector.read(cx);
                let reviews = inspector.refreshes.values().any(|r| {
                    matches!(
                        r.phase,
                        Phase::Review | Phase::Conflict | Phase::Blocked | Phase::Failed
                    )
                });
                summary.push_str(&format!(" Merging will deactivate “{name}”"));
                summary.push_str(if dirty {
                    " and discard its uncommitted changes."
                } else {
                    "."
                });
                if reviews {
                    summary.push_str(" This clears pending reviews and retries.");
                }
            }
            let form = MergeBranch {
                name,
                summary,
                dirty,
                disabled: count == 0
                    || target_blocked(g, target, cx).is_some()
                    || blocked(g, source, cx).is_some(),
            };
            let dialog = if let Some(MergeFailure { reason, attempt }) = failure {
                // Each failed attempt reopens the dialog with focus on Cancel.
                form.error(
                    ("merge-failed", attempt),
                    &list.read(cx).local[&target].name,
                    reason,
                    t,
                )
            } else {
                let local = &list.read(cx).local;
                let ids = local
                    .keys()
                    .copied()
                    .filter(|&id| id != source)
                    .collect::<Vec<_>>();
                let options = ids.iter().map(|&id| {
                    let b = &local[&id];
                    let option = SelectOption::new(b.name.clone());
                    match target_blocked(g, id, cx) {
                        Some(reason) => option.disabled(true).shortcut(reason),
                        None => option,
                    }
                });
                let select = Select::new("merge-target", options)
                    .selected(ids.iter().position(|&id| id == target))
                    .on_select(cx.listener(move |g, choice: &usize, _, cx| {
                        if ids[*choice] != target {
                            g.open_merge(source, ids[*choice], None, cx);
                        }
                    }));
                form.choose(select, t, window, cx)
            };
            return Some(dialog.on_action(on_action).render(t, window, cx));
        }
    };
    let dialog = Dialog::new("confirm-branch", title)
        .description(description)
        .cancel("Cancel")
        .confirm(confirm)
        .on_action(on_action);
    Some(AlertDialog::new(dialog).render(t, window, cx))
}
