use super::STORY;
use crate::Gallery;

#[gpui::test]
fn edit_then_escape_preserves_the_field_and_hides_the_popover(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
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

#[gpui::test]
fn pinned_panels_follow_the_selected_side_without_hover_or_focus(cx: &mut gpui::TestAppContext) {
    use crate::stories::{hover_card, tooltip};
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for (story, trigger, panel) in [
        (&STORY, "popover-trigger", "popover"),
        (&tooltip::STORY, "tooltip-trigger", "tooltip"),
        (&hover_card::STORY, "reviewer", "popover"),
    ] {
        for side in 0..4 {
            gallery.update(cx, |g, cx| {
                g.story = crate::StoryState::new(story, 0);
                g.story.set("Side", side);
                cx.notify();
            });
            cx.run_until_parked();
            let anchor = cx.debug_bounds(trigger).expect(trigger);
            let surface = cx.debug_bounds(panel).expect(panel);
            let gap = match side {
                0 => anchor.top() - surface.bottom(),
                1 => surface.left() - anchor.right(),
                2 => surface.top() - anchor.bottom(),
                _ => anchor.left() - surface.right(),
            };
            assert_eq!(gap, gpui::px(4.), "{} side {side}", story.name);
        }
    }
}
