use super::STORY;
use gpui::{Modifiers, ScrollHandle, TestAppContext, px};

#[gpui::test]
fn jump_buttons_move_between_the_ends_of_the_sample(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    let handle = gallery.update(cx, |gallery, cx| {
        gallery.story.state::<ScrollHandle>(cx).read(cx).clone()
    });
    let bottom = -handle.max_offset().y;
    assert!(bottom < px(0.));
    assert_eq!(handle.offset().y, bottom);
    for (id, offset) in [("jump-start", px(0.)), ("jump-end", bottom)] {
        let button = cx.debug_bounds(id).unwrap();
        cx.simulate_click(button.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(handle.offset().y, offset);
    }
}
