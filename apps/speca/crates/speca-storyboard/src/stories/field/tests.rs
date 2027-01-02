use super::STORY;
use crate::{Gallery, StoryState};

#[gpui::test]
fn error_is_visible_without_submitting_and_survives_input(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 1);
        gallery.expanded = true;
        gallery
    });
    let outline = cx.debug_bounds("field-ring").unwrap();
    gallery.read_with(cx, |g, _| {
        assert!(g.story.enabled("Invalid"));
        assert!(!g.story.enabled("Disabled"));
        assert!(g.story.actions.is_empty());
    });
    cx.simulate_keystrokes("shift-tab");
    cx.simulate_input("Draft");
    assert_eq!(cx.debug_bounds("field-ring"), Some(outline));
    gallery.read_with(cx, |g, _| assert_eq!(g.story.case, 1));
}
