mod version_control;
mod workspace;

use crate::{
    setup::Fixture,
    tests::{click, open},
};
use app::views::Activity;
use gpui::px;

#[gpui::test]
fn changes_show_current_and_waiting_files_in_one_line(cx: &mut gpui::TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Changes));
    assert!(cx.debug_bounds("select-Checkout").is_none());
    for selector in [
        "select-Payment form",
        "select-Cart drawer",
        "select-Receipt",
        "select-Order emails",
    ] {
        assert_eq!(cx.debug_bounds(selector).unwrap().size.height, px(22.));
    }
    let receipt = cx.debug_bounds("select-Receipt").unwrap();
    cx.simulate_mouse_move(receipt.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
    click(cx, "select-Receipt");
    assert_eq!(cx.debug_bounds("select-Receipt"), Some(receipt));
    click(cx, "disclosure-Iteration 1");
    assert_eq!(
        cx.debug_bounds("select-Checkout").unwrap().size.height,
        px(22.)
    );
    click(cx, "disclosure-Iteration 2");
    assert!(cx.debug_bounds("select-Payment form").is_none());
    assert!(cx.debug_bounds("select-Receipt").is_some());
}

#[gpui::test]
fn entries_select_without_expanding_or_showing_a_branch_picker(cx: &mut gpui::TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Changes));
    let before = cx.debug_bounds("select-Cart drawer").unwrap();
    click(cx, "select-Cart drawer");
    assert!(cx.debug_bounds("entity-Design/Cart drawer").is_some());
    click(cx, "select-Payment form");
    assert_eq!(cx.debug_bounds("select-Cart drawer"), Some(before));
    assert!(cx.debug_bounds("branch-picker").is_none());
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
}
