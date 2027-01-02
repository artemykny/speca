use super::STORY;
use crate::{Gallery, StoryState};

#[gpui::test]
fn the_selected_stack_is_visible_immediately_and_does_not_expire(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for case in 0..STORY.cases.len() {
        gallery.update(cx, |gallery, cx| {
            gallery.story = StoryState::new(&STORY, case);
            cx.notify();
        });
        cx.run_until_parked();
        let top = cx.debug_bounds("toast-0").unwrap();
        let back = cx.debug_bounds("toast-1");
        assert_eq!(back.is_some(), case != 0);
        if let Some(back) = back {
            assert_eq!(back.bottom() < top.top(), case == 2);
        }
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(6));
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("toast-0"), Some(top));
    }
}
