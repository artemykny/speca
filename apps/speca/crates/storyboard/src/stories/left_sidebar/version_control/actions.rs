use super::{
    Commit, Gallery, Repository,
    branches::{self, Branch, MAIN},
    repository,
};
use crate::stories::agentic_chat::workspace;
use components::{
    AlertDialog, ContextMenu, Dialog, DialogAction, DropdownMenuSize, Field, Label, MenuItem,
    Select, SelectOption,
};
use gpui::{AnyElement, App, Context, Div, FocusHandle, Stateful, Window, prelude::*};

#[derive(Clone, Copy)]
enum Action {
    Deactivate,
    Merge { target: usize },
    Delete,
}

#[derive(Clone, Copy)]
struct Pending {
    source: usize,
    action: Action,
}

fn prompt(g: &Gallery, value: Option<Pending>, cx: &mut Context<Gallery>) {
    g.story
        .state_in::<Option<Pending>>(0, cx)
        .update(cx, |pending, _| *pending = value);
    cx.notify();
}

fn blocked(g: &Gallery, id: usize, branch: &Branch, cx: &App) -> Option<&'static str> {
    if !branch.review.is_empty() {
        Some("Awaiting approval")
    } else if workspace::busy(g, id, cx) {
        Some("Agent running")
    } else {
        None
    }
}

pub(super) fn menu(
    g: &Gallery,
    source: usize,
    row: Stateful<Div>,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let list = branches::list(g, cx);
    let local = &list.read(cx).local;
    let branch = &local[&source];
    let active = branch.active;
    let busy = blocked(g, source, branch, cx);
    let protected = source == MAIN;
    let target = std::iter::once(MAIN)
        .chain(local.keys().copied())
        .find(|&id| id != source && blocked(g, id, &local[&id], cx).is_none());
    let dirty = active && !repository(g, source, cx).read(cx).changes.is_empty();
    let mut items = Vec::new();
    if let Some(reason) = busy.or(protected.then_some("Default branch")) {
        items.push(MenuItem::label(reason));
    }
    let toggle = match (active, dirty) {
        (false, _) => "Activate",
        (true, false) => "Deactivate",
        (true, true) => "Deactivate…",
    };
    items.extend([
        MenuItem::new(0, toggle).disabled(protected || (active && busy.is_some())),
        MenuItem::new(1, "Merge into…").disabled(busy.is_some() || target.is_none()),
        MenuItem::separator(),
        MenuItem::new(2, "Delete…")
            .destructive(true)
            .disabled(protected || busy.is_some()),
    ]);
    // Switching the workspace rebuilds the preview. Keep keyboard focus on the row.
    let focus = g
        .story
        .state_in::<Option<FocusHandle>>(source, cx)
        .update(cx, |focus, cx| {
            focus
                .get_or_insert_with(|| cx.focus_handle().tab_index(0).tab_stop(true))
                .clone()
        });
    ContextMenu::new(("branch-menu", source), row, items)
        .focus_handle(&focus)
        .size(DropdownMenuSize::Small)
        .on_select(cx.listener(move |g, choice, _, cx| {
            let action = match *choice {
                0 if !active => {
                    branches::list(g, cx).update(cx, |list, _| {
                        list.local.get_mut(&source).unwrap().active = true;
                    });
                    branches::switch(g, source, cx);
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

impl Repository {
    fn incoming<'a>(&'a self, source: &'a Self) -> impl Iterator<Item = &'a Commit> {
        source
            .history
            .iter()
            .filter(|commit| !self.history.contains(commit))
    }

    fn merge(&mut self, source: &Self, subject: String) -> bool {
        let mut commits = self.incoming(source).cloned().collect::<Vec<_>>();
        if commits.is_empty() {
            return false;
        }
        if !source.history.starts_with(&self.history) {
            let mut files = commits
                .iter()
                .flat_map(|commit| commit.files.iter().copied())
                .collect::<Vec<_>>();
            files.sort_unstable();
            files.dedup();
            commits.push(Commit {
                subject,
                byline: "You · Just now",
                short_id: None,
                files,
            });
        }
        self.history.extend(commits);
        true
    }
}

fn apply(g: &mut Gallery, pending: Pending, cx: &mut Context<Gallery>) {
    let Pending { source, action } = pending;
    let list = branches::list(g, cx);
    let local = &list.read(cx).local;
    let branch = &local[&source];
    if blocked(g, source, branch, cx).is_some()
        || (source == MAIN && !matches!(action, Action::Merge { .. }))
    {
        return;
    }
    let name = branch.name.clone();
    let active = branch.active;
    let repo = repository(g, source, cx);
    if let Action::Merge { target } = action {
        let destination = &list.read(cx).local[&target];
        if source == target || blocked(g, target, destination, cx).is_some() {
            return;
        }
        let into = destination.name.clone();
        let other = repository(g, target, cx);
        let merged = other.update(cx, |target, cx| {
            target.merge(repo.read(cx), format!("Merge {name} into {into}"))
        });
        if !merged {
            return;
        }
    }
    if active {
        branches::close(g, source, cx);
        repo.update(cx, |repo, _| {
            *repo = Repository {
                history: std::mem::take(&mut repo.history),
                ..Repository::default()
            };
        });
    }
    match action {
        Action::Deactivate => g.story.log(format!("Deactivated {name}")),
        Action::Delete => {
            list.update(cx, |branches, _| {
                branches.local.remove(&source);
                if branches.inspecting == Some(source) {
                    branches.inspecting = None;
                }
            });
            g.story.log(format!("Deleted {name}"));
        }
        Action::Merge { target } => {
            let into = list.read(cx).local[&target].name.clone();
            g.story.set("History", 1);
            branches::switch(g, target, cx);
            g.story.log(format!("Merged {name} into {into}"));
        }
    }
    cx.notify();
}

pub(super) fn dialog(
    g: &Gallery,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let pending = (*g.story.state_in::<Option<Pending>>(0, cx).read(cx))?;
    let Pending { source, action } = pending;
    let list = branches::list(g, cx);
    let branch = list.read(cx).local[&source].clone();
    let name = &branch.name;
    let repo = repository(g, source, cx);
    let dirty = !repo.read(cx).changes.is_empty();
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
            let other = repository(g, target, cx);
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
                    None => option,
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

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{stories::left_sidebar::click, tests::focus_story};
    use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

    fn menu_for(cx: &mut VisualTestContext, selector: &'static str) {
        let position = cx.debug_bounds(selector).expect(selector).center();
        cx.simulate_mouse_down(position, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(position, MouseButton::Right, Modifiers::none());
        assert!(cx.debug_bounds("menu-0").is_some());
    }

    fn focus_dialog(cx: &mut VisualTestContext) {
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("dialog-panel").is_some());
    }

    fn confirm(cx: &mut VisualTestContext) {
        cx.simulate_keystrokes("tab enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert!(cx.debug_bounds("dialog-panel").is_none());
    }

    #[gpui::test]
    fn tab_opens_context_menu_without_selecting_the_branch(cx: &mut TestAppContext) {
        let (_, cx) = focus_story(cx, "Branches");
        click(cx, "tree-item-local-main");
        cx.simulate_keystrokes("tab shift-f10");
        assert!(cx.debug_bounds("menu-0-row-0").is_some());
        assert!(cx.debug_bounds("history-Estimate delivery").is_none());
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("history-Estimate delivery").is_some());
    }

    #[gpui::test]
    fn deactivate_current_and_reactivate_without_reopening_tabs(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Workspace screen");
        click(cx, "activity-Branches");
        click(cx, "tree-item-local-saved-carts");
        assert!(cx.debug_bounds("entity-Product/Cart").is_some());
        cx.simulate_keystrokes("shift-f10");
        assert!(cx.debug_bounds("menu-0-row-0").is_some());
        assert!(cx.debug_bounds("tooltip").is_none());
        cx.simulate_keystrokes("enter");
        gallery.read_with(cx, |g, _| assert_eq!(g.story.scope(), MAIN));
        click(cx, "activity-Workspace");
        assert!(cx.debug_bounds("tree-item-branch-saved-carts").is_none());
        click(cx, "activity-Branches");
        menu_for(cx, "tree-item-local-saved-carts");
        click(cx, "menu-0-row-0");
        assert!(cx.debug_bounds("history-Save cart items").is_some());
        assert!(cx.debug_bounds("entity-Product/Cart").is_none());
        click(cx, "activity-Workspace");
        assert!(cx.debug_bounds("tree-item-branch-saved-carts").is_some());
    }

    #[gpui::test]
    fn deletion_is_confirmed_and_never_renumbers_other_branches(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Branches");
        click(cx, "tree-item-local-order-emails");
        menu_for(cx, "tree-item-local-saved-carts");
        assert!(cx.debug_bounds("history-Send order summaries").is_some());
        click(cx, "menu-0-row-3");
        focus_dialog(cx);
        cx.simulate_keystrokes("escape");
        menu_for(cx, "tree-item-local-saved-carts");
        click(cx, "menu-0-row-3");
        focus_dialog(cx);
        confirm(cx);
        assert!(cx.debug_bounds("tree-item-local-saved-carts").is_none());
        assert!(cx.debug_bounds("history-Send order summaries").is_some());
        click(cx, "new-branch");
        focus_dialog(cx);
        cx.simulate_input("saved-carts");
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("history-Send order summaries").is_some());
        gallery.update(cx, |g, cx| {
            assert_eq!(branches::current(g, cx).name.as_ref(), "saved-carts");
            assert!(branches::tabs(g, cx).is_empty());
        });
    }

    #[gpui::test]
    fn merge_uses_the_chosen_target_and_keeps_shared_history_once(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Branches");
        menu_for(cx, "tree-item-local-saved-carts");
        click(cx, "menu-0-row-1");
        focus_dialog(cx);
        click(cx, "merge-target");
        click(cx, "picker-option-1");
        cx.simulate_keystrokes("tab");
        confirm(cx);
        assert!(
            cx.debug_bounds("history-Merge saved-carts into order-emails")
                .is_some()
        );
        assert!(cx.debug_bounds("history-Save cart items").is_some());
        assert!(cx.debug_bounds("history-Send order summaries").is_some());
        click(cx, "history-Merge saved-carts into order-emails");
        assert!(cx.debug_bounds("history-file-7-Product/Cart").is_some());
        assert!(
            cx.debug_bounds("history-file-7-Product/Emails/Order emails")
                .is_none()
        );
        click(cx, "history-file-7-Product/Cart");
        assert!(cx.debug_bounds("dialog-panel").is_none());
        gallery.update(cx, |g, cx| {
            assert_eq!(branches::current(g, cx).name.as_ref(), "order-emails");
            assert_eq!(repository(g, g.story.scope(), cx).read(cx).history.len(), 8);
            assert!(!branches::list(g, cx).read(cx).local[&1].active);
            assert_eq!(repository(g, 1, cx).read(cx).history.len(), 6);
        });
    }

    #[gpui::test]
    fn cancel_preserves_edits_then_merge_only_committed_changes(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Branches");
        gallery.update(cx, |g, cx| {
            branches::list(g, cx).update(cx, |list, _| {
                list.local.get_mut(&0).unwrap().review = &[];
            });
            cx.notify();
        });
        cx.run_until_parked();
        menu_for(cx, "tree-item-local-guest-checkout");
        click(cx, "menu-0-row-0");
        focus_dialog(cx);
        cx.simulate_keystrokes("escape");
        gallery.update(cx, |g, cx| {
            assert_eq!(g.story.scope(), 0);
            assert_eq!(repository(g, 0, cx).read(cx).changes.len(), 4);
            assert!(!branches::tabs(g, cx).is_empty());
        });
        menu_for(cx, "tree-item-local-guest-checkout");
        click(cx, "menu-0-row-1");
        focus_dialog(cx);
        cx.simulate_keystrokes("tab");
        confirm(cx);
        gallery.update(cx, |g, cx| {
            assert_eq!(g.story.scope(), MAIN);
            assert!(repository(g, 0, cx).read(cx).changes.is_empty());
            let main = repository(g, MAIN, cx);
            let source = repository(g, 0, cx);
            let merged = main.read(cx);
            assert!(merged.changes.is_empty());
            assert!(merged.history == source.read(cx).history);
            assert_eq!(merged.incoming(source.read(cx)).count(), 0);
        });
    }

    #[gpui::test]
    fn deleting_the_inspected_branch_returns_to_current_history(cx: &mut TestAppContext) {
        let (_, cx) = focus_story(cx, "Branches");
        click(cx, "tree-item-local-delivery-estimates");
        menu_for(cx, "tree-item-local-delivery-estimates");
        click(cx, "menu-0-row-3");
        focus_dialog(cx);
        confirm(cx);
        assert!(
            cx.debug_bounds("tree-item-local-delivery-estimates")
                .is_none()
        );
        assert!(cx.debug_bounds("history-Allow guest orders").is_some());
    }

    #[gpui::test]
    fn a_running_agent_blocks_both_sides_of_a_merge(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Workspace screen");
        click(cx, "activity-Branches");
        click(cx, "tree-item-local-order-emails");
        click(cx, "prompt-editor");
        cx.simulate_input("Review the order summary");
        cx.simulate_keystrokes("enter");
        assert!(gallery.read_with(cx, |g, cx| workspace::busy(g, g.story.scope(), cx)));
        menu_for(cx, "tree-item-local-order-emails");
        click(cx, "menu-0-row-2");
        assert!(cx.debug_bounds("dialog-panel").is_none());
        cx.simulate_keystrokes("escape");
        menu_for(cx, "tree-item-local-saved-carts");
        click(cx, "menu-0-row-1");
        focus_dialog(cx);
        click(cx, "merge-target");
        click(cx, "picker-option-1");
        gallery.update(cx, |g, cx| {
            let pending = g.story.state_in::<Option<Pending>>(0, cx);
            assert!(matches!(
                pending.read(cx).unwrap().action,
                Action::Merge { target: MAIN }
            ));
        });
    }

    #[gpui::test]
    fn protect_main_and_ongoing_propagation(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Branches");
        menu_for(cx, "tree-item-local-main");
        click(cx, "menu-0-row-1");
        click(cx, "menu-0-row-4");
        assert!(cx.debug_bounds("dialog-panel").is_none());
        cx.simulate_keystrokes("escape");
        menu_for(cx, "tree-item-local-guest-checkout");
        for item in ["menu-0-row-1", "menu-0-row-2", "menu-0-row-4"] {
            click(cx, item);
            assert!(cx.debug_bounds("dialog-panel").is_none());
        }
        gallery.update(cx, |g, cx| {
            assert_eq!(g.story.scope(), 0);
            assert!(!branches::list(g, cx).read(cx).local[&MAIN].active);
            assert_eq!(repository(g, 0, cx).read(cx).changes.len(), 4);
        });
    }
}
