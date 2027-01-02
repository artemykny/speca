use super::{click, menu_for, open};
use crate::{
    setup::Fixture,
    sidebar::{DELIVERY, MAIN},
};
use app::models::inspector::Group;
use gpui::{Modifiers, TestAppContext, point, px, size};
use std::time::Duration;

#[gpui::test]
fn read_only_status_shares_the_tab_bar_and_leaves_the_editor_in_place(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Inspection { failed: false });
    for width in [1300., 820., 540.] {
        cx.simulate_resize(size(px(width), px(600.)));
        cx.run_until_parked();
        let status = cx.debug_bounds("branch-inspection").unwrap();
        let new_tab = cx.debug_bounds("new-tab").unwrap();
        assert_eq!(status.size, new_tab.size);
        assert_eq!(status.center().y, new_tab.center().y);
        assert!(new_tab.right() <= status.left());
        assert!(status.right() <= px(width));
        cx.simulate_mouse_move(status.center(), None, Modifiers::none());
        assert!(cx.debug_bounds("tooltip").unwrap().size.height <= px(26.));
    }
    let editor = "entity-Design/Payment form";
    let before = cx.debug_bounds(editor).unwrap();
    menu_for(cx, "tree-item-local-delivery-estimates");
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("branch-inspection").is_none());
    assert_eq!(cx.debug_bounds(editor).unwrap().top(), before.top());
}

#[gpui::test]
fn inspection_uses_the_selected_branch_and_activation_keeps_its_tabs(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Place order");
    click(cx, "activity-Branches");
    click(cx, "tree-item-local-delivery-estimates");
    click(cx, "toggle-brief");
    assert!(cx.debug_bounds("history-Estimate delivery").is_some());
    assert!(cx.debug_bounds("tab-Receipt").is_none());
    assert!(cx.debug_bounds("field-Intent").is_some());
    assert!(cx.debug_bounds("field-Primary action").is_some());
    for selector in [
        "editor-Intent",
        "editor-Primary action",
        "mark-empty-Primary action",
        "editor-Status",
        "editor-Requires sign-in",
        "agent-autonomy",
        "add-dependency",
    ] {
        assert!(cx.debug_bounds(selector).is_none(), "{selector}");
    }
    screen.read_with(cx, |g, cx| {
        assert_eq!(g.branch, DELIVERY);
        assert!(!g.sidebar.branches.read(cx).local[&DELIVERY].active);
        let value = |id| {
            g.session_for(id)
                .inspector
                .read(cx)
                .value("Payment form", Group::Content, "Primary action")
                .unwrap()
        };
        assert_eq!(value(DELIVERY), "Pay now");
        assert_eq!(value(0), "Place order");
    });
    click(cx, "relation-Checkout");
    click(cx, "activity-Workspace");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(
        cx.debug_bounds("tree-item-branch-delivery-estimates")
            .is_none()
    );
    click(cx, "tab-Delivery options");
    assert!(cx.debug_bounds("editor-Body").is_none());
    assert!(cx.debug_bounds("branch-inspection").is_some());
    click(cx, "toggle-Left sidebar");
    assert!(cx.debug_bounds("branch-inspection").is_some());
    click(cx, "activity-Branches");
    assert!(cx.debug_bounds("activate-branch").is_none());
    menu_for(cx, "tree-item-local-delivery-estimates");
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("branch-inspection").is_none());
    click(cx, "activity-Workspace");
    assert!(
        cx.debug_bounds("tree-item-branch-delivery-estimates")
            .is_some()
    );
    assert!(
        cx.debug_bounds("entity-Product/Checkout/Delivery options")
            .is_some()
    );
    assert!(cx.debug_bounds("editor-Body").is_some());
    assert!(cx.debug_bounds("add-dependency").is_some());
    click(cx, "tab-Payment form");
    assert!(cx.debug_bounds("editor-Intent").is_some());
    click(cx, "tree-item-branch-guest-checkout");
    assert!(cx.debug_bounds("tab-Delivery options").is_none());
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().as_deref(),
        Some("Place order")
    );
}

#[gpui::test]
fn create_from_default_keeps_the_inspected_file_open(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::Inspection { failed: false });
    click(cx, "tree-item-local-main");
    assert!(cx.debug_bounds("branch-inspection").is_some());
    assert!(cx.debug_bounds("editor-Summary").is_none());
    click(cx, "new-branch");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    cx.simulate_input("checkout-copy");
    cx.simulate_keystrokes("enter");
    click(cx, "activity-Workspace");
    assert!(cx.debug_bounds("tree-item-branch-checkout-copy").is_some());
    assert!(cx.debug_bounds("editor-Summary").is_some());
    screen.read_with(cx, |g, cx| {
        assert!(!g.sidebar.branches.read(cx).local[&MAIN].active);
        assert!(
            g.session().sidebar.repository.read(cx).history
                == g.session_for(MAIN).sidebar.repository.read(cx).history
        );
    });
}

#[gpui::test]
fn failed_activation_stays_read_only_until_retry(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::Inspection { failed: true });
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    let warning = cx.debug_bounds("show-activation-error").unwrap();
    let popup = cx.debug_bounds("popover").unwrap();
    assert!(popup.left() >= warning.right());
    assert!(popup.contains(&cx.debug_bounds("activation-error").unwrap().center()));
    assert!(popup.contains(&cx.debug_bounds("retry-activation").unwrap().center()));
    assert!(cx.debug_bounds("branch-inspection").is_some());
    assert!(cx.debug_bounds("editor-Primary action").is_none());
    let history = cx.debug_bounds("history-Estimate delivery").unwrap();
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("popover").is_none());
    assert_eq!(cx.debug_bounds("history-Estimate delivery"), Some(history));
    assert!(cx.debug_bounds("branch-inspection").is_some());
    click(cx, "show-activation-error");
    click(cx, "retry-activation");
    assert!(cx.debug_bounds("show-activation-error").is_none());
    assert!(cx.debug_bounds("activation-error").is_none());
    assert!(cx.debug_bounds("branch-inspection").is_none());
    assert!(cx.debug_bounds("editor-Primary action").is_some());
    screen.read_with(cx, |g, cx| {
        let branch = &g.sidebar.branches.read(cx).local[&DELIVERY];
        assert!(branch.active && branch.error.is_none());
    });
}

#[gpui::test]
fn hover_keeps_activation_error_open_across_the_gap_to_retry(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Inspection { failed: true });
    click(cx, "tab-Delivery options");
    assert!(cx.debug_bounds("popover").is_none());
    let focus = cx.update(|window, cx| window.focused(cx).unwrap());
    let icon = cx.debug_bounds("show-activation-error").unwrap();
    cx.simulate_mouse_move(icon.center(), None, Modifiers::none());
    let popup = cx.debug_bounds("popover").unwrap();
    let retry = cx.debug_bounds("retry-activation").unwrap().center();
    let corner = point(icon.right() - px(1.), icon.bottom() + px(2.));
    let gap = point((icon.right() + popup.left()) / 2., icon.bottom() + px(10.));
    for location in [corner, gap, retry] {
        cx.simulate_mouse_move(location, None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("popover"), Some(popup));
        assert!(cx.update(|window, _| focus.is_focused(window)));
    }
    cx.simulate_click(retry, Modifiers::none());
    assert!(cx.debug_bounds("popover").is_none());
    assert!(cx.debug_bounds("editor-Body").is_some());
}

#[gpui::test]
fn leaving_the_warning_dismisses_only_a_hover_preview(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Inspection { failed: true });
    let outside = cx.debug_bounds("tab-Delivery options").unwrap().center();
    cx.simulate_click(outside, Modifiers::none());
    let icon = cx.debug_bounds("show-activation-error").unwrap().center();
    let adjacent = point(
        icon.x,
        cx.debug_bounds("tree-item-local-main").unwrap().center().y,
    );
    for clicked in [false, true] {
        cx.simulate_mouse_move(icon, None, Modifiers::none());
        assert!(cx.debug_bounds("activation-error").is_some());
        if clicked {
            cx.simulate_click(icon, Modifiers::none());
        }
        cx.simulate_mouse_move(adjacent, None, Modifiers::none());
        assert_eq!(cx.debug_bounds("popover").is_some(), clicked);
    }
    cx.simulate_click(outside, Modifiers::none());
    assert!(cx.debug_bounds("popover").is_none());
    assert!(cx.debug_bounds("branch-inspection").is_some());
}

#[gpui::test]
fn failed_activation_can_be_retried_from_the_keyboard(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Inspection { failed: true });
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    click(cx, "tab-Delivery options");
    assert!(cx.debug_bounds("popover").is_none());
    assert!(cx.debug_bounds("editor-Body").is_none());
    click(cx, "show-activation-error");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(cx.debug_bounds("popover").is_none());
    assert!(cx.debug_bounds("editor-Body").is_some());
}

#[gpui::test]
fn branches_restore_tabs_edits_and_file_trees(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Workspace);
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
    let (_, cx) = open(cx, Fixture::Workspace);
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
    let (_, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(1300.), px(820.)));
    cx.run_until_parked();
    click(cx, "tree-item-reply-saved-carts-0");
    assert!(cx.debug_bounds("agent-messages").is_some());
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_some());
    let sidebar = cx.debug_bounds("sidebar-Workspace").unwrap();
    let files = cx.debug_bounds("tree-item-Product/").unwrap();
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
    let (_, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(1300.), px(820.)));
    cx.run_until_parked();
    for incomplete in [
        "tree-close-update-guest-checkout-Payment form",
        "tree-close-update-guest-checkout-Cart drawer",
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
    click(cx, "disclosure-Iteration 1");
    assert!(cx.debug_bounds("select-Checkout").is_some());
    click(cx, "activity-Workspace");
    assert!(cx.debug_bounds(done).is_none());
    assert!(cx.debug_bounds(pending).is_some());
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_none());
}
