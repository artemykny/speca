use crate::{
    examples::View,
    tests::{click, open},
};
use app::views::Activity;
use gpui::px;

#[gpui::test]
fn workspace_shows_active_branches_above_the_unfiltered_tree(cx: &mut gpui::TestAppContext) {
    let (_, cx) = open(cx, View::Sidebar(Activity::Workspace));
    assert!(cx.debug_bounds("filter-files").is_none());
    let branches = cx.debug_bounds("active-branches").unwrap();
    assert!(cx.debug_bounds("branch-picker").is_none());
    let first = cx.debug_bounds("tree-item-branch-guest-checkout").unwrap();
    let review = cx
        .debug_bounds("tree-item-update-guest-checkout-Payment form")
        .unwrap();
    let product = cx.debug_bounds("tree-item-Product/").unwrap();
    assert_eq!(first.size.height, product.size.height);
    assert_eq!(review.size.height, product.size.height);
    assert!(cx.debug_bounds("tree-item-branch-main").is_none());
    let cart = cx.debug_bounds("tree-item-Product/Cart").unwrap();
    let panel = cx.debug_bounds("sidebar-navigation").unwrap();
    let branch_heading = cx.debug_bounds("heading-Active branches").unwrap();
    let file_heading = cx.debug_bounds("heading-Files").unwrap();
    assert_eq!(branch_heading.top(), panel.top());
    assert_eq!(branches.top(), branch_heading.bottom());
    assert!(file_heading.top() >= branches.bottom());
    assert_eq!(product.top(), file_heading.bottom() + px(4.));
    assert_eq!(product.size.width, panel.size.width);
    assert_eq!(product.size.height, px(22.));
    assert_eq!(cart.top(), product.bottom());
    let alt = gpui::Modifiers {
        alt: true,
        ..Default::default()
    };
    cx.simulate_click(
        gpui::point(product.left() + px(1.), product.center().y),
        alt,
    );
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    assert!(cx.debug_bounds("tree-item-Design/Payment form").is_none());
    cx.simulate_click(product.center(), alt);
    assert!(
        cx.debug_bounds("tree-item-Product/Emails/Refunds")
            .is_some()
    );
    assert!(
        cx.debug_bounds("tree-item-Product/Checkout/Payment rules")
            .is_some()
    );
}

#[gpui::test]
fn external_groups_follow_files_and_fold_independently(cx: &mut gpui::TestAppContext) {
    let (root, cx) = open(cx, View::Sidebar(Activity::Workspace));
    cx.simulate_resize(gpui::size(px(360.), px(900.)));
    cx.run_until_parked();
    let before = cx.debug_bounds("heading-External entities").unwrap();
    let product = cx.debug_bounds("tree-item-Product/").unwrap();
    cx.simulate_click(
        product.center(),
        gpui::Modifiers {
            alt: true,
            ..Default::default()
        },
    );
    let after = cx.debug_bounds("heading-External entities").unwrap();
    let last = cx.debug_bounds("tree-item-brief.md").unwrap();
    assert!(after.top() < before.top());
    assert!(after.top() >= last.bottom() && after.top() < last.bottom() + px(12.));
    let source = "tree-item-Go 1.22 source code";
    assert!(cx.debug_bounds(source).unwrap().top() >= after.bottom());
    click(cx, source);
    assert!(cx.debug_bounds("tree-item-Go/context").is_none());
    click(cx, source);
    click(cx, "disclosure-Go/context");
    click(cx, "disclosure-Go/context/context.go");
    click(cx, "tree-item-Go/context/context.go/Context");
    root.read_with(cx, |g, _| {
        assert_eq!(
            g.session().sidebar.selection(Activity::Workspace),
            Some(crate::project::go::CONTEXT)
        );
    });
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    assert!(cx.debug_bounds("tree-item-Go/errors").is_some());
    assert!(cx.debug_bounds("tree-item-Go/time").is_some());
}

#[gpui::test]
fn checkout_opens_and_expands_independently(cx: &mut gpui::TestAppContext) {
    let (root, cx) = open(cx, View::Sidebar(Activity::Workspace));
    let child = "tree-item-Product/Checkout/Guest checkout";
    let disclosure = "disclosure-Product/Checkout";
    assert!(cx.debug_bounds(child).is_none());
    click(cx, disclosure);
    assert!(cx.debug_bounds(child).is_some());
    root.read_with(cx, |g, _| {
        assert_eq!(g.session().sidebar.selection(Activity::Workspace), None)
    });
    click(cx, "tree-item-Product/Checkout");
    root.read_with(cx, |g, _| {
        assert_eq!(
            g.session().sidebar.selection(Activity::Workspace),
            Some("Product/Checkout")
        )
    });
    click(cx, child);
    click(cx, disclosure);
    assert!(cx.debug_bounds(child).is_none());
    root.read_with(cx, |g, _| {
        assert_eq!(
            g.session().sidebar.selection(Activity::Workspace),
            Some("Product/Checkout/Guest checkout"),
        );
    });
}

#[gpui::test]
fn arrows_navigate_visible_rows_and_enter_selects_a_file(cx: &mut gpui::TestAppContext) {
    let (root, cx) = open(cx, View::Sidebar(Activity::Workspace));
    let folder = cx.debug_bounds("tree-item-Product/").unwrap();
    cx.simulate_click(folder.center(), gpui::Modifiers::none());
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    cx.simulate_keystrokes("right right down enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    root.read_with(cx, |g, _| {
        assert_eq!(
            g.session().sidebar.selection(Activity::Workspace),
            Some("Product/Checkout")
        );
    });
    cx.simulate_keystrokes("left left");
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    assert!(cx.debug_bounds("tree-item-Design/Payment form").is_some());
}
