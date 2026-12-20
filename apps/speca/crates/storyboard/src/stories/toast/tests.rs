use super::STORY;
use crate::Gallery;

#[gpui::test]
fn notifications_expand_on_hover_and_expire(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("show-toast").unwrap();
    for _ in 0..2 {
        cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    }
    let top = cx.debug_bounds("toast-0").unwrap();
    assert_eq!(top.size, gpui::size(gpui::px(384.), gpui::px(63.)));
    assert!(cx.debug_bounds("toast-1").unwrap().bottom() > top.top());
    cx.simulate_mouse_move(top.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("toast-1").unwrap().bottom() < top.top());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-1").is_some());
    cx.simulate_mouse_move(trigger.center(), None, gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-0").is_none());
}

#[gpui::test]
fn loading_notification_waits_for_dismissal(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Type", 4);
        gallery
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("show-toast").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    cx.run_until_parked();
    let card = cx.debug_bounds("toast-0").unwrap();
    let close = gpui::point(card.right() - gpui::px(30.), card.center().y);
    cx.simulate_click(close, gpui::Modifiers::none());
    assert!(cx.debug_bounds("toast-0").is_none());
}

#[gpui::test]
fn keyboard_focus_pauses_the_timeout(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    let trigger = cx.debug_bounds("show-toast").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    cx.simulate_keystrokes("tab");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-0").is_some());
    cx.simulate_keystrokes("shift-tab");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(2));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-0").is_none());
}
