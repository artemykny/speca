use super::STORY;
use crate::Gallery;

#[gpui::test]
fn clicking_a_hovered_trigger_hides_the_tooltip_and_runs_the_action(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        gallery
    });
    cx.run_until_parked();
    let center = cx.debug_bounds("tooltip-trigger").unwrap().center();
    cx.simulate_mouse_move(center, None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
    cx.simulate_click(center, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_none());
    assert_eq!(gallery.read_with(cx, |g, _| g.story.actions.len()), 1);
    cx.simulate_mouse_move(gpui::Point::default(), None, gpui::Modifiers::none());
    cx.simulate_mouse_move(center, None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
}
