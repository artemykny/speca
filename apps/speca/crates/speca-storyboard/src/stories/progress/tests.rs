use super::STORY;
use crate::{Gallery, tests::click};
use gpui::{TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn number_editor_preserves_input_and_bounds_the_preview(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |g, cx| g.set_story(&STORY, 0, cx));
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();

    click(cx, "control-Progress");
    for (input, expected) in [("37", 37), ("125", 100), ("-", 25), ("-2", 0)] {
        cx.simulate_keystrokes("ctrl-a");
        cx.simulate_input(input);
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.property("Progress"), Some(json!(input)));
            assert_eq!(g.number("Progress"), expected);
        });
    }

    click(cx, "reset-preview");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.property("Progress"), Some(json!("25")))
    });
}
