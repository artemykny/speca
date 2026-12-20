use super::STORY;
use crate::Gallery;
use crate::{
    catalog::StoryState,
    stories::{alert_dialog, drawer, sheet},
};
use gpui::{Modifiers, TestAppContext, point, px, size};

#[gpui::test]
fn panel_bounds_match_the_design_system(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(820.), px(602.)));
    for (story, x, y, width, height) in [
        (&alert_dialog::STORY, 186., 237.5, 448., 127.),
        (&drawer::STORY, 8., 407., 804., 187.),
        (&sheet::STORY, 436., 0., 384., 602.),
    ] {
        gallery.update(cx, |gallery, cx| {
            gallery.story = StoryState::new(story, 0);
            gallery.story.set("Open", 1);
            cx.notify();
        });
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        let panel = cx.debug_bounds("dialog-panel").unwrap();
        assert_eq!(panel.size, size(px(width), px(height)), "{}", story.name);
        assert!(
            (panel.left() - px(x)).abs() <= px(0.5),
            "{} {panel:?}",
            story.name
        );
        assert!(
            (panel.top() - px(y)).abs() <= px(0.5),
            "{} {panel:?}",
            story.name
        );
    }
}

#[gpui::test]
fn opening_focuses_the_input_and_accepts_a_nonempty_name(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("dialog-trigger").unwrap();
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(
        cx.debug_bounds("dialog-panel").unwrap().size.width,
        px(448.)
    );
    cx.simulate_keystrokes("enter");
    assert!(gallery.read_with(cx, |gallery, _| gallery.story.enabled("Open")));
    cx.simulate_input("Review");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |gallery, _| {
        assert!(!gallery.story.enabled("Open"));
        assert_eq!(gallery.story.actions.front().unwrap(), "Created “Review”");
    });
}

#[gpui::test]
fn alert_ignores_the_backdrop_and_returns_focus_on_escape(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = StoryState::new(&alert_dialog::STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("dialog-trigger").unwrap();
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_click(point(px(80.), px(90.)), Modifiers::none());
    assert!(gallery.read_with(cx, |g, _| g.story.enabled("Open")));
    cx.simulate_keystrokes("escape");
    assert!(!gallery.read_with(cx, |g, _| g.story.enabled("Open")));
    let enter = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
    };
    enter(cx);
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_keystrokes("tab");
    enter(cx);
    assert!(gallery.read_with(cx, |g, _| g.story.enabled("Discarded")));
}
