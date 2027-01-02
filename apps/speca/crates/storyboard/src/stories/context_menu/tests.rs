use super::STORY;
use crate::Gallery;
use gpui::px;

#[gpui::test]
fn context_menu_anchors_at_pointer_and_skips_disabled_delete(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        cx.notify();
    });
    cx.run_until_parked();
    let target = cx.debug_bounds("context-target").unwrap().center();
    cx.simulate_mouse_down(target, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(target, MouseButton::Right, Modifiers::none());
    let menu = cx.debug_bounds("menu-0").unwrap();
    assert_eq!(menu.size, gpui::size(px(144.), px(101.)));
    assert!((menu.left() - target.x).abs() <= px(0.5));
    assert!((menu.top() - target.y - px(4.)).abs() <= px(0.5));
    cx.simulate_keystrokes("end enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Action")), 2);
    assert!(cx.debug_bounds("menu-0").is_none());
    cx.simulate_keystrokes("shift-f10 enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Action")), 1);
}
