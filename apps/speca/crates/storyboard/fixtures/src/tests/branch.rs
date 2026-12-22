use super::{click, open};
use crate::examples::View;
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn branches_restore_tabs_edits_and_file_trees(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(1300.), px(820.)));
    cx.run_until_parked();
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Place order");
    click(cx, "tree-item-Product/");
    click(cx, "tab-Receipt");

    click(cx, "tree-item-branch-saved-carts");
    assert!(cx.debug_bounds("tab-Receipt").is_none());
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_some());
    click(cx, "tree-item-Design/Payment form");
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().as_deref(),
        Some("Pay now")
    );

    click(cx, "tree-item-branch-guest-checkout");
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    assert!(cx.debug_bounds("entity-Design/Receipt").is_some());
    click(cx, "tab-Payment form");
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().as_deref(),
        Some("Place order")
    );
}

#[gpui::test]
fn branch_disclosure_and_keyboard_switching_are_independent(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(820.), px(440.)));
    cx.run_until_parked();
    let branch = cx.debug_bounds("active-branches").unwrap();
    let panel = cx.debug_bounds("sidebar-Workspace").unwrap();
    assert!(branch.size.height <= panel.size.height / 2.);
    click(cx, "disclosure-branch-saved-carts");
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_none());
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    click(cx, "tree-item-branch-guest-checkout");
    cx.simulate_keystrokes("left down enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_none());
    click(cx, "disclosure-branch-saved-carts");
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_some());
}

#[gpui::test]
fn attention_rows_keep_the_workspace_sidebar_in_place(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(1300.), px(820.)));
    cx.run_until_parked();
    click(cx, "tree-item-reply-saved-carts-0");
    assert!(cx.debug_bounds("agent-messages").is_some());
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_some());
    let sidebar = cx.debug_bounds("sidebar-Workspace").unwrap();
    let files = cx.debug_bounds("tree-item-Product/").unwrap();
    click(cx, "tree-item-update-saved-carts-Save a cart");
    assert!(cx.debug_bounds("plan-Save a cart").is_some());
    assert!(cx.debug_bounds("plan-question-guest-cart").is_some());
    assert_eq!(cx.debug_bounds("sidebar-Workspace"), Some(sidebar));
    assert_eq!(cx.debug_bounds("tree-item-Product/"), Some(files));
    click(cx, "close-Plan");
    for row in [
        "tree-item-update-guest-checkout-Payment form",
        "tree-item-update-guest-checkout-Checkout",
        "tree-item-update-order-emails-Order emails",
    ] {
        click(cx, row);
        assert_eq!(cx.debug_bounds("sidebar-Workspace"), Some(sidebar));
        assert_eq!(cx.debug_bounds("tree-item-Product/"), Some(files));
        assert!(cx.debug_bounds("entity-Product/Cart").is_some());
        assert!(cx.debug_bounds(row).is_some());
    }
}

#[gpui::test]
fn only_completed_updates_can_be_closed(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(1300.), px(820.)));
    cx.run_until_parked();
    for incomplete in [
        "tree-close-update-guest-checkout-Guest checkout",
        "tree-close-update-guest-checkout-Payment form",
        "tree-close-update-saved-carts-Save a cart",
    ] {
        assert!(cx.debug_bounds(incomplete).is_none());
    }
    let pending = "tree-item-update-guest-checkout-Payment form";
    click(cx, pending);
    cx.simulate_keystrokes("backspace");
    assert!(cx.debug_bounds(pending).is_some());

    let done = "tree-item-update-guest-checkout-Checkout";
    click(cx, done);
    assert!(cx.debug_bounds(done).is_some());
    cx.simulate_keystrokes("backspace");
    assert!(cx.debug_bounds(done).is_none());
    click(cx, "tree-close-reply-saved-carts-0");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_none());
    assert!(
        cx.debug_bounds("tree-item-update-order-emails-Order emails")
            .is_some()
    );
    click(cx, "tree-item-branch-saved-carts");
    click(cx, "tree-item-branch-guest-checkout");
    click(cx, "activity-Changes");
    click(cx, "group-Iteration 1");
    assert!(cx.debug_bounds("select-Checkout").is_some());
    click(cx, "activity-Workspace");
    assert!(cx.debug_bounds(done).is_none());
    assert!(cx.debug_bounds(pending).is_some());
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_none());
}
