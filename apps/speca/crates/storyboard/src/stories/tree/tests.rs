use super::STORY;

#[gpui::test]
fn arrows_follow_visible_rows_and_enter_activates_the_focused_page(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    let enter = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
    };
    cx.simulate_keystrokes("left left down");
    gallery.read_with(cx, |g, _| {
        assert!(!g.story.enabled("Expanded"));
        assert_eq!(g.story.value("Selected page"), 0);
    });
    enter(cx);
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected page"), 2));
    cx.simulate_keystrokes("home right end up");
    enter(cx);
    gallery.read_with(cx, |g, _| {
        assert!(g.story.enabled("Expanded"));
        assert_eq!(g.story.value("Selected page"), 1);
    });
}
