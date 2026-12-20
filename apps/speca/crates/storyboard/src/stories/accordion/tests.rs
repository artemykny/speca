#[gpui::test]
fn keyboard_focus_highlights_the_active_accordion_trigger(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Accordion");
    let ring = gallery.read_with(cx, |g, _| g.theme.ring);
    let focused = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, _| {
            window
                .painted_quads()
                .into_iter()
                .find(|quad| quad.border_color == ring)
                .expect("focused trigger border")
                .bounds
        })
    };
    let second = focused(cx);
    cx.simulate_keystrokes("shift-tab");
    assert!(focused(cx).top() < second.top());
}
