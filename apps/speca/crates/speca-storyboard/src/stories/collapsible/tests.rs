use super::STORY;

#[gpui::test]
fn keyboard_toggles_the_file_list(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    assert!(cx.debug_bounds("changed-files").is_none());
    for (key, visible) in [("enter", true), ("space", false)] {
        cx.simulate_keystrokes(key);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        });
        assert_eq!(cx.debug_bounds("changed-files").is_some(), visible);
    }
}
