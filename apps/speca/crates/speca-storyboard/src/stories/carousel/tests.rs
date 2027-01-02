#[gpui::test]
fn keyboard_navigation_reverses_at_both_ends(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Carousel");
    for (keys, slide) in [("right right", 2), ("left", 1), ("left", 0), ("right", 1)] {
        cx.simulate_keystrokes(keys);
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Slide"), slide));
    }
}

#[gpui::test]
fn vertical_preset_uses_the_same_selection_callback(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::open_case(cx, "Carousel", Some("Vertical"));
    cx.simulate_keystrokes("shift-tab down down up");
    gallery.read_with(cx, |g, _| {
        assert!(g.story.enabled("Vertical"));
        assert_eq!(g.text("Slide"), "Search");
        assert_eq!(g.story.actions.len(), 3);
        assert!(g.story.actions[0].starts_with("on_select"));
    });
}
