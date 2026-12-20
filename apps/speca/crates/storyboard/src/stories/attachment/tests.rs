use super::STORY;
use crate::Gallery;

#[gpui::test]
fn remove_does_not_open_the_attachment(cx: &mut gpui::TestAppContext) {
    use crate::catalog::StoryState;
    use gpui::{Modifiers, px};
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 0);
        gallery.story.set("Open on click", 1);
        gallery.expanded = true;
        gallery
    });
    let card = cx.debug_bounds("attachment-card").unwrap();
    cx.simulate_click(card.center(), Modifiers::none());
    let mut remove = card.center();
    remove.x = card.right() - px(21.);
    cx.simulate_click(remove, Modifiers::none());
    gallery.read_with(cx, |gallery, _| {
        assert!(gallery.story.enabled("Removed"));
        assert_eq!(gallery.story.actions.len(), 2);
        assert_eq!(gallery.story.actions[0], "Removed navigation.md");
        assert_eq!(gallery.story.actions[1], "Opened navigation.md");
    });
}
