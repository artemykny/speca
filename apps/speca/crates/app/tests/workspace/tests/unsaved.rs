use super::{click, open};
use crate::setup::Fixture;
use app::{WorkspaceScreen, models::inspector::Group::Content};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::Value;

fn workspace(
    cx: &mut TestAppContext,
    fixture: Fixture,
) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (screen, cx) = open(cx, fixture);
    cx.simulate_resize(size(px(1400.), px(900.)));
    cx.run_until_parked();
    (screen, cx)
}

fn replace(cx: &mut VisualTestContext, field: &'static str, text: &str) {
    click(cx, field);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input(text);
}

#[gpui::test]
fn tab_dots_track_the_last_save_and_stay_with_the_branch(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Workspace);
    let dot = "unsaved-Payment form";
    let tab = cx.debug_bounds("tab-Payment form").unwrap();
    assert!(cx.debug_bounds(dot).is_none());
    assert!(cx.debug_bounds("unsaved-Checkout").is_none());
    replace(cx, "editor-Primary action", "Place order");
    assert_eq!(cx.debug_bounds("tab-Payment form"), Some(tab));
    assert!(cx.debug_bounds(dot).is_some());
    click(cx, "tree-item-branch-saved-carts");
    click(cx, "tree-item-Design/Payment form");
    assert!(cx.debug_bounds(dot).is_none());
    click(cx, "tree-item-branch-guest-checkout");
    assert!(cx.debug_bounds(dot).is_some());
    replace(cx, "editor-Primary action", "Pay now");
    assert!(cx.debug_bounds(dot).is_none());
    replace(cx, "editor-Primary action", "Confirm payment");
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-s"
    } else {
        "ctrl-s"
    });
    assert!(cx.debug_bounds(dot).is_none());
    replace(cx, "editor-Primary action", "Pay now");
    assert!(cx.debug_bounds(dot).is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model
                .saved_value("Payment form", Content, "Primary action")
                .unwrap(),
            "Confirm payment"
        );
    });
    click(cx, "save-file");
    assert!(cx.debug_bounds(dot).is_none());
    click(cx, "tree-item-update-guest-checkout-Payment form");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(cx.debug_bounds("tab-Review").is_none());
}

#[gpui::test]
fn saving_a_file_leaves_the_changes_list_in_place(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::UnsavedFiles);
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    let waiting = cx.debug_bounds("group-Waiting to refresh").unwrap();
    assert!(cx.debug_bounds("save-affected").is_none());
    click(cx, "select-Cart drawer");
    assert!(cx.debug_bounds("entity-Design/Cart drawer").is_some());
    assert!(cx.debug_bounds("tab-Review").is_none());
    click(cx, "save-file");
    assert!(cx.debug_bounds("save-affected").is_none());
    assert_eq!(cx.debug_bounds("group-Waiting to refresh"), Some(waiting));
    assert!(cx.debug_bounds("unsaved-Payment form").is_some());
    assert!(cx.debug_bounds("unsaved-Cart drawer").is_none());
    assert!(cx.debug_bounds("unsaved-Receipt").is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        let saved = |name| model.saved_value(name, Content, "Primary action").unwrap();
        assert_eq!(saved("Payment form"), "Pay now");
        assert_eq!(saved("Cart drawer"), "Review cart");
        assert_eq!(saved("Receipt"), &Value::Null);
        assert_eq!(
            model.value("Receipt", Content, "Primary action").unwrap(),
            "Track order"
        );
    });
}

#[gpui::test]
fn invalid_input_blocks_save_until_corrected(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Workspace);
    replace(cx, "editor-Step", "oops");
    click(cx, "save-file");
    assert!(cx.debug_bounds("unsaved-Payment form").is_some());
    assert!(cx.debug_bounds("field-error").is_some());
    replace(cx, "editor-Step", "4");
    click(cx, "save-file");
    assert!(cx.debug_bounds("unsaved-Payment form").is_none());
    assert!(cx.debug_bounds("save-file").is_none());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.saved_value("Payment form", Content, "Step").unwrap(),
            4
        );
    });
}
