use crate::{
    setup::Fixture,
    tests::{click, open},
};
use app::views::Activity;
use gpui::px;

#[gpui::test]
fn history_uses_contiguous_rows_and_shows_details_on_hover(cx: &mut gpui::TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    let mut bottom = None;
    for row in [
        "history-Allow guest orders",
        "history-Show cart totals",
        "history-Add receipts",
    ] {
        let bounds = cx.debug_bounds(row).expect(row);
        assert_eq!(bounds.size.height, px(22.));
        if let Some(previous) = bottom {
            assert_eq!(bounds.top(), previous);
        }
        bottom = Some(bounds.bottom());
    }
    let subject = cx.debug_bounds("history-Allow guest orders").unwrap();
    cx.simulate_mouse_move(subject.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
}

#[gpui::test]
fn expanded_commits_keep_their_own_file_trees(cx: &mut gpui::TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    let first = "history-Allow guest orders";
    let second = "history-Show cart totals";
    let folder = "history-file-5-Product";
    let checkout = "history-file-5-Product/Checkout";
    let orders = "history-file-5-Product/Orders";
    let before = cx.debug_bounds(second).unwrap();
    assert!(cx.debug_bounds(folder).is_none());
    click(cx, first);
    let mut label = |id| cx.debug_bounds(id).unwrap().left();
    let subject = label("tree-label-commit-5");
    let product = label("tree-label-history-file-5-Product");
    let file = label("tree-label-history-file-5-Product/Checkout");
    assert_eq!(product - subject, px(8.));
    assert_eq!(file - product, px(8.));
    let mut bottom = cx.debug_bounds(first).unwrap().bottom();
    for row in [folder, checkout, orders, second] {
        let bounds = cx.debug_bounds(row).expect(row);
        assert_eq!(bounds.top(), bottom);
        assert_eq!(bounds.size.height, px(22.));
        bottom = bounds.bottom();
    }
    click(cx, "disclosure-commit-4");
    click(cx, folder);
    assert!(cx.debug_bounds(checkout).is_none());
    assert!(cx.debug_bounds(orders).is_none());
    assert!(cx.debug_bounds("history-file-4-Product/Cart").is_some());
    assert!(
        cx.debug_bounds("history-file-4-Design/Cart drawer")
            .is_some()
    );
    cx.simulate_keystrokes("right");
    assert!(cx.debug_bounds(checkout).is_some());
    click(cx, first);
    assert_eq!(cx.debug_bounds(second), Some(before));
    assert!(cx.debug_bounds("history-file-4-Product/Cart").is_some());
}

#[gpui::test]
fn inactive_branch_history_has_independent_nested_folders(cx: &mut gpui::TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Branches));
    let path = "history-file-5-Product/Checkout/Delivery options";
    click(cx, "tree-item-local-delivery-estimates");
    click(cx, "history-Estimate delivery");
    let file = cx.debug_bounds(path).unwrap();
    cx.simulate_mouse_move(file.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
    click(cx, "disclosure-history-file-5-Product/Checkout");
    assert!(cx.debug_bounds(path).is_none());
    click(cx, "tree-item-local-guest-checkout");
    assert!(cx.debug_bounds("history-file-5-Product").is_none());
    click(cx, "tree-item-local-delivery-estimates");
    assert!(cx.debug_bounds(path).is_none());
    click(cx, "history-file-5-Product/Checkout");
    assert!(cx.debug_bounds(path).is_some());
    assert!(cx.debug_bounds("history-file-5-Product/Orders").is_none());
    click(cx, "history-Estimate delivery");
    cx.simulate_keystrokes("right");
    assert!(cx.debug_bounds(path).is_some());
    cx.simulate_keystrokes("left");
    assert!(cx.debug_bounds(path).is_none());
}
