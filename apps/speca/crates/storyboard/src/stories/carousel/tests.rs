#[gpui::test]
fn keyboard_navigation_reverses_at_both_ends(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Carousel");
    for (keys, slide) in [("right right", 2), ("left", 1), ("left", 0), ("right", 1)] {
        cx.simulate_keystrokes(keys);
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Slide"), slide));
    }
}
