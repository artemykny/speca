#[gpui::test]
fn rejected_otp_characters_do_not_emit_edits(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input OTP");
    cx.simulate_input("abc");
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    cx.simulate_input("123456");
    let edits = gallery.read_with(cx, |g, _| g.story.actions.len());
    cx.simulate_keystrokes("home");
    cx.simulate_input("x");
    cx.simulate_input("1");
    cx.simulate_input("9");
    gallery.update(cx, |g, cx| {
        assert_eq!(fixtures::previews::input::value(g, cx), "193456");
        assert_eq!(g.story.actions.len(), edits + 1);
    });
}
