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
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.text("Code"), "193456");
        assert_eq!(g.story.actions.len(), edits + 1);
    });
}

#[gpui::test]
fn filled_code_starts_with_an_editable_preset(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::open_case(cx, "Input OTP", Some("Filled"));
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Code"), "193456"));
    cx.simulate_keystrokes("shift-tab cmd-a");
    cx.simulate_input("12");
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Code"), "12"));
}
