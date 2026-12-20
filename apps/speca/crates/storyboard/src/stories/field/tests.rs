#[gpui::test]
fn deleting_nothing_preserves_a_validation_error(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Field");
    cx.simulate_keystrokes("shift-tab enter backspace delete");
    gallery.read_with(cx, |g, _| {
        assert!(g.story.enabled("Submitted"));
        assert_eq!(g.story.actions.len(), 1);
        assert_eq!(g.story.actions[0], "Missing change name");
    });
    cx.simulate_input("Draft");
    gallery.read_with(cx, |g, _| assert!(!g.story.enabled("Submitted")));
}
