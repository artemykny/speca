use super::{click, menu_for, open, reset};
use crate::setup::Fixture;
use app::WorkspaceScreen;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};

const FORM: &str = "Design/Payment form";
const GUEST: &str = "tree-item-Product/Checkout/Guest checkout";
const ACTIONS: &str = "child-actions-Product/Checkout/Guest checkout";

fn workspace(
    cx: &mut TestAppContext,
    fixture: Fixture,
) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (screen, cx) = open(cx, fixture);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    (screen, cx)
}

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn labels(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
}

#[gpui::test]
fn component_name_stays_inside_the_table_and_in_view(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.run_until_parked();
    click(cx, "add-child-Components");
    frame(cx);
    assert!(cx.debug_bounds("dialog-panel").is_none());
    let table = cx.debug_bounds("child-table-Components").unwrap();
    let name = cx.debug_bounds("child-name").unwrap();
    assert!(table.contains(&name.center()));
    assert!(name.size.width > px(140.) && name.bottom() <= px(560.));
    assert!(cx.debug_bounds("cancel-child-name").unwrap().right() <= table.right());
    cx.simulate_input("Card selector");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("child-name").is_some());
    assert!(labels(cx).contains("already has a child"));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Coupon");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("child-name").is_none());
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(labels(cx).contains("Open Coupon"));
    screen.read_with(cx, |g, _| {
        let catalog = &g.sidebar.catalog;
        let mut members = catalog.members(FORM, "Components");
        let component = members.nth(3).unwrap();
        assert_eq!(catalog.kind(catalog.key(component)), "Component");
        assert_eq!(members.next(), None);
    });
}

#[gpui::test]
fn new_component_expands_its_parent_and_edits_only_in_files(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Workspace);
    assert!(
        cx.debug_bounds("tree-item-Design/Payment form/Order total")
            .is_none()
    );
    menu_for(cx, "tree-item-Design/Payment form");
    assert!(!labels(cx).contains("View references"));
    cx.simulate_keystrokes("down right enter");
    frame(cx);
    let name = cx.debug_bounds("child-name").unwrap();
    let tree = cx.debug_bounds("sidebar-files").unwrap();
    assert!(tree.contains(&name.center()));
    assert!(
        cx.debug_bounds("tree-item-Design/Payment form/Order total")
            .is_some()
    );
    assert!(cx.debug_bounds("table-row-new-child").is_none());
    assert!(cx.debug_bounds("dialog-panel").is_none());
    cx.simulate_input("Gift card");
    click(cx, "save-child-name");
    assert!(cx.debug_bounds("tab-Gift card").is_some());
    screen.update(cx, |g, cx| {
        let child = app::views::window_layout::active_path(g, cx).unwrap();
        assert!(
            g.sidebar
                .catalog
                .members(FORM, "Components")
                .any(|p| p == child)
        );
    });
    screen.update(cx, |g, cx| reset(g, Fixture::Workspace, cx));
    cx.run_until_parked();
    assert!(!labels(cx).contains("Gift card"));
}

#[gpui::test]
fn cancel_leaves_empty_and_collapsed_collections_unchanged(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::ChildActions);
    click(cx, "toggle-table-Steps");
    click(cx, "add-child-Steps");
    frame(cx);
    assert!(cx.debug_bounds("child-table-Steps").is_some());
    cx.simulate_input("Pickup");
    cx.simulate_keystrokes("escape");
    assert!(!labels(cx).contains("Pickup"));
    click(cx, "tab-Cart");
    assert!(cx.debug_bounds("child-table-Steps").is_none());
    click(cx, "add-child-Steps");
    frame(cx);
    click(cx, "save-child-name");
    assert!(cx.debug_bounds("child-name").is_some());
    click(cx, "cancel-child-name");
    assert!(cx.debug_bounds("child-table-Steps").is_none());
}

#[gpui::test]
fn folders_offer_types_before_naming_the_child(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::ChildActions);
    click(cx, "tab-Product");
    click(cx, "add-child-Items");
    assert!(labels(cx).contains("Component"));
    click(cx, "menu-0-row-2");
    frame(cx);
    assert!(cx.debug_bounds("table-row-new-child").is_some());
    cx.simulate_input("Gift card");
    cx.simulate_keystrokes("enter");
    screen.read_with(cx, |g, _| {
        let catalog = &g.sidebar.catalog;
        let child = catalog.members("Product/", "Items").last().unwrap();
        assert_eq!(catalog.kind(catalog.key(child)), "Component");
    });
}

#[gpui::test]
fn row_menu_renames_in_place_and_updates_files(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::ChildActions);
    click(cx, ACTIONS);
    assert!(labels(cx).contains("Rename"));
    assert!(!labels(cx).contains("View references"));
    click(cx, "menu-0-row-0");
    frame(cx);
    let input = "rename-child-Product/Checkout/Guest checkout";
    assert!(cx.debug_bounds(input).unwrap().size.width > px(140.));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Visitor");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds(input).is_none());
    click(cx, GUEST);
    assert!(cx.debug_bounds("tab-Visitor").is_some());
    menu_for(cx, GUEST);
    click(cx, "menu-0-row-0");
    frame(cx);
    assert!(
        cx.debug_bounds("sidebar-files")
            .unwrap()
            .contains(&cx.debug_bounds(input).unwrap().center())
    );
    cx.simulate_input("Another");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("tab-Visitor").is_some());
}

#[gpui::test]
fn moving_from_files_blocks_a_cycle_and_accepts_a_valid_destination(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::ChildActions);
    menu_for(cx, GUEST);
    click(cx, "menu-0-row-1");
    frame(cx);
    assert!(cx.debug_bounds("incoming-1").is_some());
    cx.simulate_input("orders");
    cx.simulate_keystrokes("down enter");
    assert!(labels(cx).contains("Dependency cycle"));
    click(cx, "dialog-confirm");
    assert!(cx.debug_bounds("dialog-panel").is_some());
    click(cx, "child-destination");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("cart");
    cx.simulate_keystrokes("down enter");
    click(cx, "dialog-confirm");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    screen.read_with(cx, |g, _| {
        assert_eq!(
            g.sidebar.catalog.parent("Product/Checkout/Guest checkout"),
            Some("Product/Cart")
        );
    });
}

#[gpui::test]
fn deleting_requires_confirmation_and_can_keep_references(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::ChildActions);
    click(cx, ACTIONS);
    click(cx, "menu-0-row-3");
    frame(cx);
    assert!(cx.debug_bounds("incoming-0").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds(GUEST).is_some());
    menu_for(cx, "tree-item-Product/Checkout");
    click(cx, "menu-0-row-4");
    frame(cx);
    click(cx, "keep-references");
    click(cx, "dialog-confirm");
    assert!(cx.debug_bounds(GUEST).is_none());
    assert!(cx.debug_bounds("tab-Checkout").is_none());
    click(cx, "tree-item-Product/Orders");
    assert!(cx.debug_bounds("status-Invalid").is_some());
}
