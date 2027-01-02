use crate::{
    setup::Fixture,
    tests::{click, open},
};
use app::views::Activity;
use gpui::{TestAppContext, px, size};

fn open_dialog(cx: &mut gpui::VisualTestContext) {
    click(cx, "new-branch");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("dialog-panel").is_some());
}

#[gpui::test]
fn keyboard_activation_follows_the_selected_branch_in_a_narrow_sidebar(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    screen.update(cx, |g, cx| {
        g.left_width = Some(184.);
        cx.notify();
    });
    cx.simulate_resize(size(px(960.), px(598.)));
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("sidebar-Branches").unwrap().size.width,
        px(148.)
    );
    click(cx, "tree-item-local-delivery-estimates");
    cx.simulate_keystrokes("shift-f10");
    assert!(cx.debug_bounds("menu-0-row-0").is_some());
    assert!(cx.debug_bounds("tooltip").is_none());
    cx.simulate_keystrokes("enter");
    screen.read_with(cx, |g, cx| {
        let selected = &g.sidebar.branches.read(cx).local[&g.branch];
        assert_eq!(selected.name.as_ref(), "delivery-estimates");
        assert!(selected.active);
    });
    assert!(cx.debug_bounds("menu-0").is_none());
}

#[gpui::test]
fn inspect_an_inactive_branch_then_create_from_its_history(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    click(cx, "activity-Commit");
    click(cx, "commit-message");
    cx.simulate_input("Original draft");
    click(cx, "activity-Branches");
    click(cx, "tree-item-local-delivery-estimates");
    assert!(cx.debug_bounds("history-Estimate delivery").is_some());
    assert!(cx.debug_bounds("history-Allow guest orders").is_none());
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    open_dialog(cx);
    cx.simulate_input("shipping-fees");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("branch-name").is_none());
    assert!(cx.debug_bounds("tree-item-local-shipping-fees").is_some());
    assert!(cx.debug_bounds("history-Estimate delivery").is_some());
    root.update(cx, |g, cx| {
        let branch = &g.sidebar.branches.read(cx).local[&g.branch];
        assert!(branch.active);
        assert_eq!(branch.name.as_ref(), "shipping-fees");
        assert!(g.session().sidebar.repository.read(cx).changes.is_empty());
    });
    click(cx, "activity-Workspace");
    assert!(
        cx.debug_bounds("tree-item-branch-delivery-estimates")
            .is_none()
    );
    assert!(cx.debug_bounds("tree-item-branch-shipping-fees").is_some());
    click(cx, "tree-item-branch-guest-checkout");
    click(cx, "activity-Commit");
    assert!(cx.debug_bounds("unstage-Checkout").is_some());
    click(cx, "commit");
    click(cx, "activity-Branches");
    assert!(cx.debug_bounds("history-Original draft").is_some());
    click(cx, "tree-item-local-shipping-fees");
    assert!(cx.debug_bounds("history-Original draft").is_none());
}

#[gpui::test]
fn create_validates_names_and_cancel_preserves_selection(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    open_dialog(cx);
    cx.simulate_input("main");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("branch-error").is_some());
    click(cx, "branch-name");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("branch-name").is_none());
    root.read_with(cx, |g, _| assert_eq!(g.branch, 0));
    open_dialog(cx);
    cx.simulate_input("checkout/taxes");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("tree-item-local-checkout/taxes").is_some());
    assert!(cx.debug_bounds("history-Allow guest orders").is_some());
    root.update(cx, |g, cx| {
        let state = &g.session().sidebar.repository;
        assert!(state.read(cx).changes.is_empty());
        assert_eq!(
            g.sidebar.branches.read(cx).local[&g.branch].name.as_ref(),
            "checkout/taxes"
        );
    });
}

#[gpui::test]
fn new_branch_dialog_can_change_the_starting_branch(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(820.), px(600.)));
    cx.run_until_parked();
    click(cx, "activity-Branches");
    let row = cx.debug_bounds("tree-item-local-main").unwrap();
    open_dialog(cx);
    assert_eq!(cx.debug_bounds("tree-item-local-main"), Some(row));
    let panel = cx.debug_bounds("dialog-panel").unwrap();
    let name = cx.debug_bounds("branch-name").unwrap();
    let source = cx.debug_bounds("branch-source").unwrap();
    assert_eq!(panel.center().x, px(410.));
    assert_eq!(name.left(), source.left());
    assert_eq!(name.right(), source.right());
    cx.simulate_input("shipping-fees");
    click(cx, "branch-source");
    click(cx, "picker-option-4");
    click(cx, "branch-name");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("history-Estimate delivery").is_some());
    assert!(cx.debug_bounds("tree-item-local-shipping-fees").is_some());
}

#[gpui::test]
fn local_branch_selection_tracks_the_active_workspace(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Workspace);
    click(cx, "activity-Branches");
    click(cx, "tree-item-local-saved-carts");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    assert!(cx.debug_bounds("history-Save cart items").is_some());
    click(cx, "activity-Workspace");
    click(cx, "tree-item-branch-guest-checkout");
    click(cx, "activity-Branches");
    assert!(cx.debug_bounds("history-Allow guest orders").is_some());
    assert!(cx.debug_bounds("history-Save cart items").is_none());
}
