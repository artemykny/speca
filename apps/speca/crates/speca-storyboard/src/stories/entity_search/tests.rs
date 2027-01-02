use crate::tests::{click, focus_story};
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn sidebar_results_and_empty_state_need_no_search(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::STORY.name);
    let match_row = "search-result-Design/Payment form";
    let first = cx.debug_bounds(match_row).unwrap();
    for target in ["clear-entity-search", "search-result-Design/Receipt"] {
        click(cx, target);
        assert_eq!(cx.debug_bounds(match_row), Some(first));
        assert!(cx.debug_bounds("layout-tabs").is_none());
    }
    click(cx, "case-Empty");
    assert!(cx.debug_bounds("no-matching-entities").is_some());
    assert!(cx.debug_bounds("entity-results").is_none());
}

#[gpui::test]
fn search_dialog_has_an_adaptive_preview_slot(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::DIALOG.name);
    cx.simulate_resize(size(px(1000.), px(680.)));
    cx.run_until_parked();
    let input = cx.debug_bounds("entity-search-input").unwrap();
    let preview = cx
        .debug_bounds("search-preview-Design/Payment form")
        .unwrap();
    click(cx, "search-in-sidebar");
    assert!(cx.debug_bounds("sidebar-navigation").is_none());
    click(cx, "search-result-Design/Receipt");
    assert_eq!(
        cx.debug_bounds("search-preview-Design/Payment form"),
        Some(preview)
    );
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("entity-search-input"), Some(input));
    assert_eq!(cx.debug_bounds("slot-Entity preview"), Some(preview));
    assert!(cx.debug_bounds("slot-Search results").is_some());
    assert!(cx.debug_bounds("entity-results").is_none());
    cx.simulate_resize(size(px(550.), px(600.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("slot-Entity preview").is_none());
    assert!(cx.debug_bounds("slot-Search results").is_some());
}
