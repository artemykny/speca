use gpui::px;

#[gpui::test]
fn extended_switch_target_and_label_preserve_keyboard_control(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Switch");
    let bounds = cx.debug_bounds("completed-switch").unwrap();
    for x in [bounds.left() - px(6.), bounds.right() + px(26.)] {
        cx.simulate_click(gpui::point(x, bounds.center().y), gpui::Modifiers::none());
        gallery.read_with(cx, |g, _| assert!(g.story.enabled("Checked")));
        cx.simulate_keystrokes("space");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        gallery.read_with(cx, |g, _| assert!(!g.story.enabled("Checked")));
    }
    gallery.read_with(cx, |g, _| assert_eq!(g.story.actions.len(), 4));
}
