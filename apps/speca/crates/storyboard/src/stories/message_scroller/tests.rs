use super::STORY;
use crate::Gallery;
use crate::catalog::StoryState;
use gpui::{ScrollHandle, px};
use gpui::{TestAppContext, size};

#[gpui::test]
fn appends_keep_the_scroll_position_unless_following_at_the_end(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 0);
        gallery
    });
    cx.simulate_resize(size(px(1160.), px(780.)));
    let handle = gallery.update(cx, |gallery, cx| {
        gallery.story.state::<ScrollHandle>(cx).read(cx).clone()
    });
    let initial = handle.max_offset().y;
    assert!(initial > px(0.));
    assert_eq!(handle.offset().y, -initial);
    gallery.update(cx, |gallery, cx| {
        gallery.story.set("Added", 1);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(handle.max_offset().y > initial);
    assert_eq!(handle.offset().y, -initial);
    handle.scroll_to_bottom();
    gallery.update(cx, |gallery, cx| {
        gallery.story.set("Follow new messages", 1);
        cx.notify();
    });
    cx.run_until_parked();
    gallery.update(cx, |gallery, cx| {
        gallery.story.set("Added", 2);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(handle.offset().y, -handle.max_offset().y);
    handle.set_offset(Default::default());
    gallery.update(cx, |gallery, cx| {
        gallery.story.set("Added", 3);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(handle.offset().y, px(0.));
}
