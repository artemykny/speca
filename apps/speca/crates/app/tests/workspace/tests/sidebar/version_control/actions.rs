use super::property;
use crate::sidebar::MAIN;
use crate::{
    setup::Fixture,
    tests::{click, menu_for, open},
};
use app::{WorkspaceScreen, views::Activity};
use gpui::{App, TestAppContext, VisualTestContext};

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

fn show_warning(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("popover").is_some());
}

fn check_checkout(g: &WorkspaceScreen, cx: &App, active: bool) {
    let branches = g.sidebar.branches.read(cx);
    let branch = &branches.local[&0];
    let session = g.session_for(0);
    assert!(!branches.local[&MAIN].active);
    assert_eq!(branch.active, active);
    if !active {
        assert!(branch.error.is_none());
    }
    assert_eq!(!branch.tabs.is_empty(), active);
    assert_eq!(
        session.sidebar.repository.read(cx).changes.len(),
        if active { 4 } else { 0 }
    );
    for name in ["Payment form", "Receipt"] {
        assert_eq!(
            session.inspector.read(cx).refresh_result(name).is_some(),
            active
        );
    }
}

#[gpui::test]
fn retry_merge_confirms_discard_and_keeps_standalone_reviews_until_success(
    cx: &mut TestAppContext,
) {
    let (root, cx) = open(cx, Fixture::MergeFailed);
    cx.simulate_accessibility_activation();
    focus_dialog(cx);
    assert!(cx.debug_bounds("merge-error").is_some());
    assert!(cx.debug_bounds("merge-target").is_none());
    assert!(cx.debug_bounds("popover").is_none());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    root.read_with(cx, |g, cx| {
        check_checkout(g, cx, true);
        assert!(g.sidebar.branches.read(cx).local[&0].error.is_none());
        let target = g.session_for(MAIN).sidebar.repository.read(cx);
        assert_eq!(
            target
                .incoming(g.session().sidebar.repository.read(cx))
                .count(),
            1
        );
    });
    assert!(cx.debug_bounds("review-Design/Payment form").is_some());
    menu_for(cx, "tree-item-local-guest-checkout");
    click(cx, "menu-0-row-1");
    focus_dialog(cx);
    assert!(cx.debug_bounds("merge-error").is_none());
    assert_eq!(property(cx, "Merge into", "value"), "main");
    click(cx, "dialog-confirm");
    assert!(cx.debug_bounds("history-Allow guest orders").is_some());
    root.read_with(cx, |g, cx| {
        check_checkout(g, cx, false);
        assert_eq!(g.branch, MAIN);
        assert!(
            g.session().sidebar.repository.read(cx).history
                == g.session_for(0).sidebar.repository.read(cx).history
        );
    });
}

#[gpui::test]
fn retry_uses_the_original_target_without_asking_again(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::MergeFailed);
    focus_dialog(cx);
    assert!(cx.debug_bounds("merge-target").is_none());
    click(cx, "dialog-confirm");
    assert!(cx.debug_bounds("history-Allow guest orders").is_some());
    root.read_with(cx, |g, cx| {
        assert_eq!(g.branch, MAIN);
        check_checkout(g, cx, false);
    });
}

#[gpui::test]
fn retry_removal_rechecks_edits_and_never_merges_again(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::RemovalFailed);
    show_warning(cx);
    assert!(cx.debug_bounds("dialog-panel").is_none());
    let history = root.update(cx, |g, cx| {
        let source = g.session().sidebar.repository.read(cx);
        let target = &g.session_for(MAIN).sidebar.repository;
        assert!(source.history == target.read(cx).history);
        target.update(cx, |repo, _| {
            repo.actions.as_mut().unwrap().merge = |_, _, _| panic!("merged twice");
            repo.history.clone()
        })
    });
    click(cx, "retry-removal");
    focus_dialog(cx);
    assert!(cx.debug_bounds("merge-target").is_none());
    cx.simulate_keystrokes("escape");
    let actions = root.update(cx, |g, cx| {
        check_checkout(g, cx, true);
        g.session()
            .sidebar
            .repository
            .update(cx, |repo, _| repo.actions.take())
    });
    click(cx, "tree-item-local-main");
    assert!(cx.debug_bounds("history-Allow guest orders").is_some());
    menu_for(cx, "tree-item-local-guest-checkout");
    click(cx, "menu-0-row-0");
    focus_dialog(cx);
    confirm(cx);
    show_warning(cx);
    root.update(cx, |g, cx| {
        check_checkout(g, cx, true);
        g.session_for(0)
            .sidebar
            .repository
            .update(cx, |repo, _| repo.actions = actions);
    });
    click(cx, "retry-removal");
    focus_dialog(cx);
    confirm(cx);
    assert!(cx.debug_bounds("show-removal-error").is_none());
    root.read_with(cx, |g, cx| {
        check_checkout(g, cx, false);
        assert!(g.session_for(MAIN).sidebar.repository.read(cx).history == history);
    });
}

#[gpui::test]
fn retry_waits_for_the_source_agent(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::RemovalFailed);
    click(cx, "agent-restore");
    click(cx, "prompt-editor");
    cx.simulate_input("Review guest checkout");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("agent-working").is_some());
    click(cx, "show-removal-error");
    show_warning(cx);
    click(cx, "retry-removal");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    root.read_with(cx, |g, cx| check_checkout(g, cx, true));
}

#[gpui::test]
fn failed_merge_remembers_the_target_then_offers_only_removal_on_partial_success(
    cx: &mut TestAppContext,
) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    cx.simulate_accessibility_activation();
    root.update(cx, |g, cx| {
        g.session_for(2).sidebar.repository.update(cx, |repo, _| {
            let actions = repo.actions.as_mut().unwrap();
            actions.merge = |_, _, _| Err("Repository locked.");
        });
        g.session_for(1).sidebar.repository.update(cx, |repo, _| {
            repo.actions.as_mut().unwrap().remove_worktree = |_| Err("Worktree in use.");
        });
    });
    menu_for(cx, "tree-item-local-saved-carts");
    click(cx, "menu-0-row-1");
    focus_dialog(cx);
    click(cx, "merge-target");
    click(cx, "picker-option-1");
    assert_eq!(property(cx, "Merge into", "value"), "order-emails");
    click(cx, "dialog-confirm");
    focus_dialog(cx);
    assert!(cx.debug_bounds("merge-error").is_some());
    assert!(cx.debug_bounds("popover").is_none());
    assert!(cx.debug_bounds("merge-target").is_none());
    assert_eq!(
        property(cx, "Merge “saved-carts” into “order-emails”", "description"),
        "1 commit to merge. Merging will deactivate “saved-carts”."
    );
    click(cx, "dialog-confirm");
    focus_dialog(cx);
    assert!(cx.debug_bounds("merge-target").is_none());
    root.update(cx, |g, cx| {
        assert_eq!(g.branch, 0);
        assert!(g.sidebar.branches.read(cx).local[&1].active);
        let actions = g.session_for(MAIN).sidebar.repository.read(cx).actions;
        g.session_for(2).sidebar.repository.update(cx, |repo, _| {
            assert_eq!(repo.history.len(), 6);
            repo.actions = actions;
        });
    });
    confirm(cx);
    show_warning(cx);
    assert!(cx.debug_bounds("merge-error").is_none());
    click(cx, "retry-removal");
    root.update(cx, |g, cx| {
        assert!(g.sidebar.branches.read(cx).local[&1].active);
        assert_eq!(
            g.session_for(2).sidebar.repository.read(cx).history.len(),
            8
        );
        g.session_for(1).sidebar.repository.update(cx, |repo, _| {
            repo.actions.as_mut().unwrap().remove_worktree = |_| Ok(());
        });
    });
    click(cx, "retry-removal");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    root.read_with(cx, |g, cx| {
        assert!(!g.sidebar.branches.read(cx).local[&1].active);
        assert_eq!(
            g.session_for(2).sidebar.repository.read(cx).history.len(),
            8
        );
    });
}

#[gpui::test]
fn tab_opens_context_menu_without_selecting_the_branch(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    click(cx, "tree-item-local-main");
    cx.simulate_keystrokes("tab shift-f10");
    assert!(cx.debug_bounds("menu-0-row-0").is_some());
    assert!(cx.debug_bounds("history-Estimate delivery").is_none());
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("history-Estimate delivery").is_some());
}

#[gpui::test]
fn deactivate_current_and_reactivate_without_reopening_tabs(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Workspace);
    click(cx, "activity-Branches");
    click(cx, "tree-item-local-saved-carts");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    cx.simulate_keystrokes("shift-f10");
    assert!(cx.debug_bounds("menu-0-row-0").is_some());
    assert!(cx.debug_bounds("tooltip").is_none());
    cx.simulate_keystrokes("enter");
    root.read_with(cx, |g, _| assert_eq!(g.branch, MAIN));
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
fn activation_is_disabled_before_the_first_commit(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::Inspection { failed: false });
    screen.update(cx, |g, cx| {
        g.session()
            .sidebar
            .repository
            .update(cx, |repo, _| repo.history.clear());
        cx.notify();
    });
    cx.run_until_parked();
    menu_for(cx, "tree-item-local-delivery-estimates");
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("menu-0").is_some());
    assert!(cx.debug_bounds("branch-inspection").is_some());
    assert!(cx.debug_bounds("editor-Primary action").is_none());
}

#[gpui::test]
fn closing_after_activation_requires_confirmation_to_discard_edits(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Inspection { failed: false });
    let row = "tree-item-local-delivery-estimates";
    menu_for(cx, row);
    click(cx, "menu-0-row-0");
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Place order");
    menu_for(cx, row);
    click(cx, "menu-0-row-0");
    focus_dialog(cx);
    cx.simulate_keystrokes("escape");
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().as_deref(),
        Some("Place order")
    );
    menu_for(cx, row);
    click(cx, "menu-0-row-0");
    focus_dialog(cx);
    confirm(cx);
    click(cx, row);
    click(cx, "activity-Workspace");
    click(cx, "tree-item-Design/Payment form");
    assert!(cx.debug_bounds("editor-Primary action").is_none());
    click(cx, "activity-Branches");
    menu_for(cx, row);
    click(cx, "menu-0-row-0");
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().as_deref(),
        Some("Pay now")
    );
}

#[gpui::test]
fn deletion_is_confirmed_and_never_renumbers_other_branches(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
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
    root.update(cx, |g, cx| {
        assert_eq!(
            g.sidebar.branches.read(cx).local[&g.branch].name.as_ref(),
            "saved-carts"
        );
        assert!(g.sidebar.branches.read(cx).local[&g.branch].tabs.is_empty());
    });
}

#[gpui::test]
fn merge_uses_the_chosen_target_and_keeps_shared_history_once(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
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
    root.update(cx, |g, cx| {
        assert_eq!(
            g.sidebar.branches.read(cx).local[&g.branch].name.as_ref(),
            "order-emails"
        );
        assert_eq!(g.session().sidebar.repository.read(cx).history.len(), 8);
        assert!(!g.sidebar.branches.read(cx).local[&1].active);
        assert_eq!(
            g.session_for(1).sidebar.repository.read(cx).history.len(),
            6
        );
    });
}

#[gpui::test]
fn cancel_preserves_edits_then_merge_only_committed_changes(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    root.update(cx, |g, cx| {
        g.sidebar.branches.update(cx, |list, _| {
            list.local.get_mut(&0).unwrap().review = &[];
        });
        cx.notify();
    });
    cx.run_until_parked();
    menu_for(cx, "tree-item-local-guest-checkout");
    click(cx, "menu-0-row-0");
    focus_dialog(cx);
    cx.simulate_keystrokes("escape");
    root.update(cx, |g, cx| {
        assert_eq!(g.branch, 0);
        assert_eq!(
            g.session_for(0).sidebar.repository.read(cx).changes.len(),
            4
        );
        assert!(!g.sidebar.branches.read(cx).local[&g.branch].tabs.is_empty());
    });
    menu_for(cx, "tree-item-local-guest-checkout");
    click(cx, "menu-0-row-1");
    focus_dialog(cx);
    cx.simulate_keystrokes("tab");
    confirm(cx);
    root.read_with(cx, |g, cx| {
        assert_eq!(g.branch, MAIN);
        let source = g.session_for(0).sidebar.repository.read(cx);
        let merged = g.session_for(MAIN).sidebar.repository.read(cx);
        assert!(source.changes.is_empty());
        assert!(merged.changes.is_empty());
        assert!(merged.history == source.history);
        assert_eq!(merged.incoming(source).count(), 0);
    });
}

#[gpui::test]
fn deleting_the_selected_inactive_branch_returns_to_default(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Workspace);
    click(cx, "activity-Branches");
    click(cx, "tree-item-local-delivery-estimates");
    menu_for(cx, "tree-item-local-delivery-estimates");
    click(cx, "menu-0-row-3");
    focus_dialog(cx);
    confirm(cx);
    assert!(
        cx.debug_bounds("tree-item-local-delivery-estimates")
            .is_none()
    );
    root.read_with(cx, |g, _| assert_eq!(g.branch, MAIN));
    assert!(cx.debug_bounds("history-Show cart totals").is_some());
    assert!(cx.debug_bounds("branch-inspection").is_some());
}

#[gpui::test]
fn a_running_agent_blocks_both_sides_of_a_merge(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Workspace);
    cx.simulate_accessibility_activation();
    click(cx, "activity-Branches");
    click(cx, "tree-item-local-order-emails");
    click(cx, "agent-restore");
    click(cx, "prompt-editor");
    cx.simulate_input("Review the order summary");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("agent-working").is_some());
    menu_for(cx, "tree-item-local-order-emails");
    click(cx, "menu-0-row-2");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    cx.simulate_keystrokes("escape");
    menu_for(cx, "tree-item-local-saved-carts");
    click(cx, "menu-0-row-1");
    focus_dialog(cx);
    click(cx, "merge-target");
    click(cx, "picker-option-1");
    assert_eq!(property(cx, "Merge into", "value"), "main");
}

#[gpui::test]
fn protect_main_and_ongoing_propagation(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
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
    root.update(cx, |g, cx| {
        assert_eq!(g.branch, 0);
        assert!(!g.sidebar.branches.read(cx).local[&MAIN].active);
        assert_eq!(
            g.session_for(0).sidebar.repository.read(cx).changes.len(),
            4
        );
    });
}
