use super::STORY;
use crate::Gallery;

#[gpui::test]
fn edit_then_escape_preserves_the_field_and_hides_the_popover(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("popover-trigger").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    let popup = cx.debug_bounds("popover").unwrap();
    assert_eq!(popup.top(), trigger.bottom() + gpui::px(4.));
    assert_eq!(popup.size, gpui::size(gpui::px(288.), gpui::px(161.)));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Review");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("popover").is_none());
    gallery.update(cx, |gallery, cx| {
        let value = gallery.story.state::<Option<String>>(cx);
        assert_eq!(value.read(cx).as_deref(), Some("Review"));
    });
}
