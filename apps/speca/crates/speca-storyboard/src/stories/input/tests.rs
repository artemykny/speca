#[cfg(debug_assertions)]
use gpui::px;

#[cfg(debug_assertions)]
#[gpui::test]
fn inspector_and_preview_edit_the_same_value(cx: &mut gpui::TestAppContext) {
    use crate::tests::click;

    let (gallery, cx) = cx.add_window_view(crate::Gallery::new);
    gallery.update(cx, |g, cx| g.set_story(&super::STORY, 0, cx));
    cx.simulate_resize(gpui::size(px(1160.), px(900.)));
    cx.run_until_parked();
    click(cx, "control-Value");
    cx.simulate_input("Review");
    click(cx, "description-input");
    cx.simulate_keystrokes("end");
    cx.simulate_input(" changes");
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Value"), "Review changes"));
    click(cx, "reset-preview");
    gallery.read_with(cx, |g, _| assert!(g.text("Value").is_empty()));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn small_input_keeps_the_current_value(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input");
    let initial = cx.debug_bounds("description-input").unwrap();
    assert_eq!(initial.size.height, px(components::Theme::CONTROL_HEIGHT));
    cx.simulate_input("Review");
    gallery.update(cx, |g, cx| {
        g.story.set("Size", 1);
        cx.notify();
    });
    cx.run_until_parked();
    let small = cx.debug_bounds("description-input").unwrap();
    assert_eq!(
        small.size.height,
        px(components::Theme::SMALL_CONTROL_HEIGHT)
    );
    assert_eq!(small.size.width, initial.size.width);
    cx.simulate_input(" changes");
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Value"), "Review changes"));
}

#[gpui::test]
fn keyboard_refocus_selects_the_existing_input(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input");
    cx.simulate_input("Previous");
    cx.simulate_keystrokes("tab shift-tab");
    cx.simulate_input("Replacement");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Submitted “Replacement”");
    });
}

#[gpui::test]
fn word_shortcuts_preserve_neighboring_text(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input");
    cx.simulate_input("Keep café");
    cx.simulate_keystrokes("ctrl-shift-left");
    cx.simulate_input("this");
    cx.simulate_keystrokes("home alt-shift-right");
    cx.simulate_input("Save");
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Value"), "Save this"));
}
