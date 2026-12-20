use super::STORY;
use crate::{Gallery, catalog::StoryState};
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn select_rows_by_click_and_keyboard(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    let row = cx.debug_bounds("table-row-1").unwrap();
    cx.simulate_click(row.center(), gpui::Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected row"), 0));
    cx.simulate_keystrokes("tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected row"), 1));
    assert_eq!(cx.debug_bounds("table-row-1"), Some(row));
}

#[gpui::test]
fn column_sizes_follow_content_across_rows(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(1400.), px(900.)));
    gallery.update(cx, |gallery, cx| {
        gallery.story = StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();

    let table = cx.debug_bounds("entities-table").unwrap();
    assert_eq!(table.size.width, px(672.));

    let entity = cx.debug_bounds("table-header-entities-Entity").unwrap();
    let kind = cx.debug_bounds("table-header-entities-Type").unwrap();
    let status = cx.debug_bounds("table-header-entities-Status").unwrap();
    let first = cx.debug_bounds("table-cell-1-Status").unwrap();
    let second = cx.debug_bounds("table-cell-2-Status").unwrap();
    assert!(entity.size.width > kind.size.width);
    assert_eq!(status.right(), table.right());
    assert_eq!(first.left(), status.left());
    assert_eq!(second.left(), status.left());
    assert_eq!(entity.size.height, px(29.));
    assert_eq!(second.top() - first.top(), px(32.));

    cx.simulate_resize(size(px(520.), px(900.)));
    cx.run_until_parked();
    let narrow = cx.debug_bounds("entities-table").unwrap();
    let last = cx.debug_bounds("table-cell-1-Status").unwrap();
    assert!(last.right() > narrow.right());
    assert_eq!(narrow.size.height, table.size.height);
}
