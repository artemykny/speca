#[gpui::test]
fn arrow_keys_move_group_focus_before_activation(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Toggle group");
    cx.simulate_keystrokes("right");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Alignment"), 0));
    cx.simulate_keystrokes("space");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").unwrap(),
    });
    gallery.update(cx, |g, cx| {
        assert_eq!(g.story.value("Alignment"), 1);
        g.story.set("Vertical", 1);
        cx.notify();
    });
    cx.simulate_keystrokes("down enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Alignment"), 2));
}
