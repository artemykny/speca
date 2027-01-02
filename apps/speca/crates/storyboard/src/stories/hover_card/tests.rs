use super::STORY;
use crate::Gallery;
use gpui::px;

#[gpui::test]
fn brief_hovers_cancel_and_the_card_stays_open_across_the_gap(cx: &mut gpui::TestAppContext) {
    use std::time::Duration;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        gallery
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("reviewer").unwrap();
    let outside = gpui::Point::default();
    let mods = gpui::Modifiers::none();
    let wait = |cx: &mut gpui::VisualTestContext, ms| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    };
    cx.simulate_mouse_move(trigger.center(), None, mods);
    wait(cx, 500);
    assert!(cx.debug_bounds("popover").is_none());
    cx.simulate_mouse_move(outside, None, mods);
    wait(cx, 300);
    assert!(cx.debug_bounds("popover").is_none());
    cx.simulate_mouse_move(trigger.center(), None, mods);
    wait(cx, 600);
    let popup = cx.debug_bounds("popover").unwrap();
    cx.simulate_mouse_move(
        gpui::point(trigger.center().x, trigger.bottom() + px(2.)),
        None,
        mods,
    );
    wait(cx, 200);
    cx.simulate_mouse_move(popup.center(), None, mods);
    wait(cx, 300);
    assert!(cx.debug_bounds("popover").is_some());
    cx.simulate_mouse_move(outside, None, mods);
    wait(cx, 300);
    assert!(cx.debug_bounds("popover").is_none());
}

#[gpui::test]
fn keyboard_focus_shows_the_card_and_escape_dismisses_it(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    gallery.update(cx, |g, cx| {
        g.story.set("Pin open", 0);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-tab");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("popover").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("popover").is_none());
}

#[gpui::test]
fn keyboard_preview_closes_after_moving_and_clicking_outside(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    gallery.update(cx, |g, cx| {
        g.story.set("Pin open", 0);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-tab");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("popover").is_some());
    let outside = gpui::point(px(34.), px(10.));
    cx.simulate_mouse_move(outside, None, gpui::Modifiers::none());
    cx.simulate_click(outside, gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("popover").is_none());
}
