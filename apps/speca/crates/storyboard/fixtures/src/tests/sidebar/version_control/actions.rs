use super::property;
use crate::sidebar::MAIN;
use crate::{
    examples::View,
    tests::{click, menu_for, open},
};
use app::views::Activity;
use gpui::{TestAppContext, VisualTestContext};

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
    let (_, cx) = open(cx, View::Sidebar(Activity::Branches));
    click(cx, "tree-item-local-main");
    cx.simulate_keystrokes("tab shift-f10");
    assert!(cx.debug_bounds("menu-0-row-0").is_some());
    assert!(cx.debug_bounds("history-Estimate delivery").is_none());
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("history-Estimate delivery").is_some());
}

#[gpui::test]
fn deactivate_current_and_reactivate_without_reopening_tabs(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, View::Workspace);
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
    let (screen, cx) = open(cx, View::Inspection { failed: false });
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
    let (_, cx) = open(cx, View::Inspection { failed: false });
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
    let (root, cx) = open(cx, View::Sidebar(Activity::Branches));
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
    let (root, cx) = open(cx, View::Sidebar(Activity::Branches));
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
    let (root, cx) = open(cx, View::Sidebar(Activity::Branches));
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
    let (root, cx) = open(cx, View::Workspace);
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
    let (_, cx) = open(cx, View::Workspace);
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
    let (root, cx) = open(cx, View::Sidebar(Activity::Branches));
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
