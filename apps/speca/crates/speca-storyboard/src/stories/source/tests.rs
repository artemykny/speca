use crate::tests::{click, focus_story};
use gpui::TestAppContext;

#[gpui::test]
fn folded_listing_preserves_source_locations_without_running_tools(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::STORY.name);
    assert!(cx.debug_bounds("source-line-18").is_some());
    click(cx, "case-Folded");
    for action in ["go-fold-13", "go-operation-format"] {
        assert!(cx.debug_bounds("source-line-13").is_some());
        assert!(cx.debug_bounds("source-line-14").is_none());
        click(cx, action);
    }
    assert!(cx.debug_bounds("source-line-18").is_none());
    click(cx, "case-Expanded");
    assert!(cx.debug_bounds("source-line-18").is_some());
}

#[gpui::test]
fn package_outline_keeps_file_header_and_actions_around_its_slot(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::OUTLINE.name);
    let header = cx.debug_bounds("go-group-service.go").unwrap();
    let excerpt = cx.debug_bounds("source-line-13").unwrap();
    for action in ["go-operation-build", "go-operation-test", "go-peek-Gateway"] {
        click(cx, action);
        assert_eq!(cx.debug_bounds("source-line-13"), Some(excerpt));
    }
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("go-group-service.go"), Some(header));
    assert!(cx.debug_bounds("go-operation-test").is_some());
    assert!(cx.debug_bounds("slot-Declarations").is_some());
    assert!(cx.debug_bounds("source-line-13").is_none());
    click(cx, "toggle-Composed");
    assert_eq!(cx.debug_bounds("source-line-13"), Some(excerpt));
}
