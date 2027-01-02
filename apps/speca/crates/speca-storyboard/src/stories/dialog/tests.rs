use super::STORY;
use crate::{
    Gallery, StoryState,
    stories::{alert_dialog, drawer, sheet},
};
use gpui::{Modifiers, TestAppContext, px, size};

#[gpui::test]
fn panels_open_inside_the_preview_without_capturing_focus(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(1160.), px(780.)));
    for story in [&STORY, &alert_dialog::STORY, &drawer::STORY, &sheet::STORY] {
        gallery.update(cx, |gallery, cx| {
            gallery.story = StoryState::new(story, 0);
            cx.notify();
        });
        cx.run_until_parked();
        let bounds = cx.debug_bounds("story-stage").unwrap();
        let panel = cx.debug_bounds("dialog-panel").expect(story.name);
        assert!(panel.size.height > px(100.), "{} {panel:?}", story.name);
        assert!(
            bounds.contains(&panel.origin)
                && panel.right() <= bounds.right()
                && panel.bottom() <= bounds.bottom(),
            "{} {panel:?} {bounds:?}",
            story.name
        );
        if matches!(story.name, "Dialog" | "Alert dialog") {
            assert_eq!(panel.size.width, px(448.));
            assert!((panel.center().x - bounds.center().x).abs() <= px(0.5));
            assert!((panel.center().y - bounds.center().y).abs() <= px(0.5));
        }
        cx.update(|window, cx| {
            assert!(gpui::Focusable::focus_handle(gallery.read(cx), cx).is_focused(window))
        });
    }
}

#[gpui::test]
fn confirm_preserves_the_visible_design(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    let bounds = cx.debug_bounds("dialog-confirm").unwrap();
    cx.simulate_click(bounds.center(), Modifiers::none());
    assert_eq!(cx.debug_bounds("dialog-confirm"), Some(bounds));
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
}
