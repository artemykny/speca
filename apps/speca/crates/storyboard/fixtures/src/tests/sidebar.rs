mod version_control;
mod workspace;

use crate::{
    examples::View,
    tests::{click, open},
};
use app::views::Activity;
use gpui::px;

#[gpui::test]
fn changes_show_current_and_waiting_files_in_one_line(cx: &mut gpui::TestAppContext) {
    let (_, cx) = open(cx, View::Sidebar(Activity::Changes));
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
    click(cx, "group-Iteration 1");
    assert_eq!(
        cx.debug_bounds("select-Checkout").unwrap().size.height,
        px(22.)
    );
    click(cx, "group-Iteration 2");
    assert!(cx.debug_bounds("select-Payment form").is_none());
    assert!(cx.debug_bounds("select-Receipt").is_some());
}

#[gpui::test]
fn entries_select_without_expanding_or_showing_a_branch_picker(cx: &mut gpui::TestAppContext) {
    for (activity, first, second, name) in [
        (
            Activity::Plan,
            "select-Save a cart",
            "select-Guest checkout",
            "Save a cart",
        ),
        (
            Activity::Changes,
            "select-Payment form",
            "select-Cart drawer",
            "Payment form",
        ),
    ] {
        let (root, cx) = open(cx, View::Sidebar(activity));
        let before = cx.debug_bounds(second).unwrap();
        click(cx, first);
        assert_eq!(cx.debug_bounds(second), Some(before));
        assert!(cx.debug_bounds("branch-picker").is_none());
        root.read_with(cx, |g, _| {
            assert_eq!(g.session().sidebar.selection(activity), Some(name));
        });
    }
}
