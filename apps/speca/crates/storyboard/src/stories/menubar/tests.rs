use super::STORY;
use crate::Gallery;

#[gpui::test]
fn pressing_a_trigger_opens_the_menu_before_release(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        gallery
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("menu-trigger-0").unwrap().center();
    cx.simulate_mouse_down(first, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert!(cx.debug_bounds("menu-0").is_some());
    cx.simulate_mouse_up(first, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert!(cx.debug_bounds("menu-0").is_some());
    cx.simulate_click(first, gpui::Modifiers::none());
    assert!(cx.debug_bounds("menu-0").is_none());
}
