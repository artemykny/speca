#[gpui::test]
fn command_arrows_only_select_the_current_line(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Textarea");
    cx.simulate_input("First\nSecond");
    cx.simulate_keystrokes("cmd-shift-left");
    cx.simulate_input("Last");
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Value"), "First\nLast"));
    cx.simulate_keystrokes("cmd-up cmd-shift-right");
    cx.simulate_input("Start");
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Value"), "Start\nLast"));

    cx.simulate_keystrokes("cmd-a");
    let paragraph = "Draft text ".repeat(8);
    cx.simulate_input(&paragraph);
    cx.simulate_keystrokes("cmd-shift-left backspace");
    gallery.read_with(cx, |g, _| {
        let remaining = g.text("Value");
        assert!(paragraph.starts_with(&remaining));
        assert!(!remaining.is_empty() && remaining.len() < paragraph.len());
    });
}
