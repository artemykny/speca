use super::STORY;
use gpui::px;

#[gpui::test]
fn compact_rows_keep_their_height_when_selected(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    gallery.update(cx, |g, cx| {
        g.story = crate::catalog::StoryState::new(&STORY, 1);
        cx.notify();
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("refresh-0").unwrap();
    let second = cx.debug_bounds("refresh-1").unwrap();
    assert_eq!(first.size.height, px(40.));
    assert_eq!(second.size.height, px(22.));
    cx.simulate_click(second.center(), gpui::Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected"), 1));
    assert_eq!(cx.debug_bounds("refresh-0"), Some(first));
    assert_eq!(cx.debug_bounds("refresh-1"), Some(second));
}
