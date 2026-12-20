use gpui::px;

#[gpui::test]
fn resizable_panel_labels_fit_at_both_limits(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, "Resizable");
    for (key, label) in [("home", "Files"), ("end", "Change preview")] {
        cx.simulate_keystrokes(key);
        let text = cx.debug_bounds(label).unwrap();
        assert_eq!(text.size.height, px(19.), "{label} should fit on one line");
    }
}
