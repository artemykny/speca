use crate::{
    examples::View,
    tests::{click, open},
};
use app::{WorkspaceScreen, models::inspector::Details};
use gpui::{Modifiers, MouseButton, TestAppContext, px, size};

fn payment(g: &WorkspaceScreen, outdated: bool, cx: &gpui::App) -> Details {
    g.session()
        .inspector
        .read(cx)
        .details("Payment form", outdated)
}

#[gpui::test]
fn standalone_sidebar_marks_the_extension_point(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::RightSidebar { outdated: false });
    assert!(cx.debug_bounds("sidebar-extension").is_some());
    assert!(cx.debug_bounds("extension-placeholder").is_some());
    assert!(cx.debug_bounds("go-sidebar").is_none());
}

#[gpui::test]
fn sidebar_follows_references_and_groups_collapse_independently(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::RightSidebar { outdated: true });
    let receipt = cx.debug_bounds("relation-Receipt").unwrap();
    let checkout = cx.debug_bounds("relation-Checkout").unwrap();
    assert_eq!(checkout.size.height, px(22.));
    assert!(cx.debug_bounds("status-Outdated").is_some());
    cx.simulate_mouse_move(checkout.center(), None, Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
    click(cx, "relation-Checkout");
    assert!(cx.debug_bounds("relation-Cart").is_some());
    click(cx, "relation-Payment form");
    assert_eq!(cx.debug_bounds("relation-Receipt"), Some(receipt));
    click(cx, "group-Depends on");
    assert!(cx.debug_bounds("relation-Checkout").is_none());
    assert!(cx.debug_bounds("relation-Receipt").is_some());
    click(cx, "group-Depends on");
    assert!(cx.debug_bounds("relation-Checkout").is_some());
}

#[gpui::test]
fn used_by_and_depends_on_open_entities_in_workspace_history(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    let card = "entity-Design/Payment form/Card selector";
    click(cx, "relation-Card selector");
    assert!(cx.debug_bounds("tab-Card selector").is_some());
    assert!(cx.debug_bounds(card).is_some());
    click(cx, "relation-Payment form");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    click(cx, "Back");
    assert!(cx.debug_bounds(card).is_some());
    click(cx, "Forward");
    click(cx, "relation-Screen");
    assert!(cx.debug_bounds("entity-Entity types/Screen").is_some());
    click(cx, "relation-Entity type");
    assert!(cx.debug_bounds("entity-Entity type").is_some());
}

fn right_click(cx: &mut gpui::VisualTestContext, selector: &'static str) {
    let target = cx.debug_bounds(selector).unwrap().center();
    cx.simulate_mouse_down(target, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(target, MouseButton::Right, Modifiers::none());
}

#[gpui::test]
fn dependency_has_one_tab_stop_and_a_keyboard_context_menu(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::RightSidebar { outdated: true });
    click(cx, "group-Used by");
    cx.simulate_keystrokes("shift-tab");
    assert!(cx.debug_bounds("tooltip").is_some());
    cx.simulate_keystrokes("shift-f10");
    assert!(cx.debug_bounds("menu-0-row-0").is_some());
    assert!(cx.debug_bounds("tooltip").is_none());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("relation-Checkout").is_some());
    cx.simulate_keystrokes("shift-f10 enter");
    assert!(cx.debug_bounds("relation-Checkout").is_none());
}

#[gpui::test]
fn remove_only_the_targeted_dependency_and_re_add_its_current_version(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::RightSidebar { outdated: true });
    right_click(cx, "relation-Receipt");
    assert!(cx.debug_bounds("menu-0").is_none());
    let checkout = cx.debug_bounds("relation-Checkout").unwrap();
    assert_eq!(
        checkout.size,
        cx.debug_bounds("relation-Design").unwrap().size
    );
    right_click(cx, "relation-Checkout");
    assert!(cx.debug_bounds("menu-0-row-0").is_some());
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("relation-Checkout").is_none());
    click(cx, "group-Depends on");
    click(cx, "add-dependency");
    click(cx, "menu-0-row-1");
    assert!(cx.debug_bounds("relation-Checkout").is_some());
    app.read_with(cx, |g, cx| {
        let data = payment(g, true, cx);
        let (checkout, version) = data
            .depends_on
            .iter()
            .find(|(doc, _)| doc.name == "Checkout")
            .unwrap();
        assert_eq!(*version, checkout.version);
        assert!(data.outdated_reason.is_some());
    });
}

#[gpui::test]
fn every_fresh_dependency_can_be_removed_and_restored(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::RightSidebar { outdated: false });
    for selector in ["relation-Design", "relation-Screen", "relation-Checkout"] {
        right_click(cx, selector);
        click(cx, "menu-0-row-0");
        assert!(cx.debug_bounds(selector).is_none());
        assert!(cx.debug_bounds("status-Outdated").is_some());
    }
    assert!(cx.debug_bounds("relation-Receipt").is_some());
    app.read_with(cx, |g, cx| {
        assert!(payment(g, false, cx).depends_on.is_empty())
    });
    for (selector, item) in [
        ("relation-Design", "menu-0-row-0"),
        ("relation-Screen", "menu-0-row-0"),
        ("relation-Checkout", "menu-0-row-1"),
    ] {
        click(cx, "add-dependency");
        click(cx, item);
        assert!(cx.debug_bounds(selector).is_some());
    }
    assert!(cx.debug_bounds("status-Fresh").is_some());
}

#[gpui::test]
fn add_lists_only_available_dependencies_and_disables_when_full(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::RightSidebar { outdated: false });
    assert!(cx.debug_bounds("status-Fresh").is_some());
    click(cx, "add-dependency");
    assert!(cx.debug_bounds("menu-0-row-2").is_none());
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("relation-Cart").is_some());
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "add-dependency");
    assert!(cx.debug_bounds("menu-0-row-1").is_none());
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("relation-Orders").is_some());
    click(cx, "add-dependency");
    assert!(cx.debug_bounds("menu-0").is_none());
    for selector in ["relation-Cart", "relation-Orders"] {
        right_click(cx, selector);
        cx.simulate_keystrokes("end enter");
        assert!(cx.debug_bounds(selector).is_none());
    }
    assert!(cx.debug_bounds("status-Fresh").is_some());
}

#[gpui::test]
fn autonomy_menu_anchors_to_the_value_and_fits_a_narrow_sidebar(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::RightSidebar { outdated: true });
    let panel = cx.debug_bounds("sidebar-navigation").unwrap();
    let trigger = cx.debug_bounds("agent-autonomy").unwrap();
    click(cx, "agent-autonomy");
    let menu = cx.debug_bounds("menu-0").unwrap();
    assert!(menu.size.width < panel.size.width);
    assert!((menu.right() - trigger.right()).abs() <= px(0.5));
    assert!(menu.top() >= trigger.bottom());
    cx.simulate_keystrokes("escape");
    cx.simulate_resize(size(px(220.), px(360.)));
    cx.run_until_parked();
    let panel = cx.debug_bounds("sidebar-navigation").unwrap();
    let trigger = cx.debug_bounds("agent-autonomy").unwrap();
    assert!(
        trigger.left() >= panel.left() && trigger.right() <= panel.right(),
        "{trigger:?} in {panel:?}"
    );
    click(cx, "agent-autonomy");
    cx.simulate_keystrokes("end enter");
    assert!(cx.debug_bounds("menu-0").is_none());
    assert_eq!(app.read_with(cx, |g, cx| payment(g, true, cx).autonomy), 2);
    assert_eq!(
        cx.debug_bounds("agent-autonomy").unwrap().right(),
        trigger.right()
    );
    click(cx, "agent-autonomy");
    click(cx, "menu-0-row-0");
    assert_eq!(app.read_with(cx, |g, cx| payment(g, true, cx).autonomy), 0);
}
