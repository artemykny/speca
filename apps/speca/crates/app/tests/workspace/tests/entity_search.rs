use super::{click, open, reset};
use crate::setup::Fixture;
use app::{WorkspaceScreen, models::inspector::Group};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};

const POPUP: &str = if cfg!(target_os = "macos") {
    "cmd-p"
} else {
    "ctrl-p"
};
const SIDEBAR: &str = if cfg!(target_os = "macos") {
    "cmd-shift-f"
} else {
    "ctrl-shift-f"
};
const OPTIONS: &str = "search-result-Product/Checkout/Delivery options";
const AREA: &str = "search-result-Product/Checkout/Delivery area";

fn workspace(cx: &mut TestAppContext) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (screen, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    (screen, cx)
}

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

#[gpui::test]
fn popup_previews_then_opens_and_reveals_a_collapsed_child(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    cx.simulate_input("DeLivERy");
    assert!(
        cx.debug_bounds("search-preview-Product/Checkout/Delivery options")
            .is_some()
    );
    let list = cx.debug_bounds("entity-results").unwrap();
    let first = cx.debug_bounds(OPTIONS).unwrap();
    assert_eq!(list.size.width, first.size.width);
    let popup = cx.debug_bounds("entity-search-popup").unwrap();
    assert!(popup.bottom() - list.bottom() < px(10.));
    assert_eq!(
        cx.debug_bounds("search-in-sidebar").unwrap().size,
        size(px(26.), px(26.))
    );
    cx.simulate_keystrokes("down");
    assert!(
        cx.debug_bounds("search-preview-Product/Checkout/Delivery area")
            .is_some()
    );
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(
        cx.debug_bounds("tree-item-Product/Checkout/Delivery area")
            .is_none()
    );
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("entity-search-popup").is_none());
    assert!(
        cx.debug_bounds("entity-Product/Checkout/Delivery area")
            .is_some()
    );
    assert!(
        cx.debug_bounds("tree-item-Product/Checkout/Delivery area")
            .is_some()
    );
    click(cx, "Back");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
}

#[gpui::test]
fn keyboard_scrolls_to_the_selected_row_and_new_queries_start_at_the_top(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    cx.simulate_input("delivery");
    let list = cx.debug_bounds("entity-results").unwrap();
    cx.simulate_keystrokes("up");
    assert!(cx.debug_bounds(OPTIONS).is_none());
    cx.simulate_keystrokes("down");
    assert!(list.contains(&cx.debug_bounds(OPTIONS).unwrap().center()));
    cx.simulate_keystrokes("up ctrl-a");
    cx.simulate_input("Checkout");
    assert!(
        list.contains(
            &cx.debug_bounds("search-result-Product/Checkout")
                .unwrap()
                .center()
        )
    );
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
}

#[gpui::test]
fn popup_preserves_navigation_on_empty_results_and_dismissal(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    cx.simulate_input("missing [entry].*");
    cx.simulate_keystrokes("down enter");
    assert!(cx.debug_bounds("no-matching-entities").is_some());
    click(cx, "clear-entity-search");
    assert!(cx.debug_bounds("entity-results").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("entity-search-popup").is_none());
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    cx.simulate_click(point(px(55.), px(80.)), Modifiers::none());
    assert!(cx.debug_bounds("entity-search-popup").is_none());
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(cx.debug_bounds("Back").is_none());
}

#[gpui::test]
fn moving_search_to_the_sidebar_keeps_the_query_and_selection(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx);
    click(cx, "toggle-Left sidebar");
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    cx.simulate_input("delivery");
    cx.simulate_keystrokes("down");
    click(cx, "search-in-sidebar");
    assert!(cx.debug_bounds("entity-search-popup").is_none());
    assert!(cx.debug_bounds("sidebar-Search").is_some());
    assert!(cx.debug_bounds(AREA).is_some());
    cx.simulate_keystrokes("enter");
    assert!(
        cx.debug_bounds("entity-Product/Checkout/Delivery area")
            .is_some()
    );
    click(cx, OPTIONS);
    assert!(
        cx.debug_bounds("entity-Product/Checkout/Delivery options")
            .is_some()
    );
    click(cx, "activity-Workspace");
    assert!(
        cx.debug_bounds("tree-item-Product/Checkout/Delivery options")
            .is_some()
    );
    click(cx, "activity-Search");
    assert!(cx.debug_bounds(AREA).is_some());
    assert!(cx.debug_bounds("search-result-Product/Cart").is_none());
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("refund");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds(OPTIONS).is_some());
    screen.update(cx, |g, cx| reset(g, Fixture::Workspace, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("sidebar-Search").is_none());
}

#[gpui::test]
fn search_uses_live_fields_and_reveals_hidden_briefs(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx);
    click(cx, "activity-Search");
    cx.simulate_input("sign-in");
    click(cx, "search-result-Product/Checkout/Guest checkout");
    assert!(cx.debug_bounds("highlight-field-Body").is_some());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Crème [guest].*");
    assert!(cx.debug_bounds("no-matching-entities").is_some());
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            model.change("Checkout", Group::Brief, "Intent", "CRÈME [guest].*".into());
        });
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds("highlight-field-Intent").is_some());
    assert!(cx.debug_bounds("sidebar-Search").is_some());
    click(cx, "activity-Workspace");
    click(cx, "tree-item-branch-saved-carts");
    cx.simulate_keystrokes(SIDEBAR);
    assert!(cx.debug_bounds("search-result-Product/Cart").is_some());
    cx.simulate_input("Crème [guest].*");
    assert!(cx.debug_bounds("no-matching-entities").is_some());
}

#[gpui::test]
fn narrow_search_opens_external_entities_and_type_definitions(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_resize(size(px(532.), px(510.)));
    cx.run_until_parked();
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    let dialog = cx.debug_bounds("entity-search-popup").unwrap();
    assert!(dialog.left() >= px(0.) && dialog.right() <= px(532.));
    cx.simulate_input("context.go/Context");
    click(cx, "search-result-Go/context/context.go/Context");
    assert!(cx.debug_bounds("external-source").is_some());
    cx.simulate_keystrokes(SIDEBAR);
    cx.simulate_input("Entity types/Screen");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("entity-Entity types/Screen").is_some());
    assert!(cx.debug_bounds("pane-Right sidebar").is_none());
}

#[gpui::test]
fn filter_applies_to_the_popup_and_sidebar(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_keystrokes(POPUP);
    frame(cx);
    cx.simulate_input("delivery");
    click(cx, "search-type-filter");
    cx.simulate_keystrokes("end enter");
    assert!(cx.debug_bounds(AREA).is_some());
    assert!(cx.debug_bounds("search-result-Product/Checkout").is_none());
    click(cx, "search-in-sidebar");
    assert!(cx.debug_bounds(OPTIONS).is_some());
    assert!(cx.debug_bounds("search-result-Product/Checkout").is_none());
    click(cx, "search-type-filter");
    cx.simulate_keystrokes("home enter");
    assert!(cx.debug_bounds("search-result-Product/Checkout").is_some());
    assert!(cx.debug_bounds("search-result-Product/Cart").is_none());
}
