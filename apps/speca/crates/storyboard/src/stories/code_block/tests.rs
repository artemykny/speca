use super::{STORY, code_block};
use crate::Gallery;
use crate::catalog::StoryState;
use gpui::{KeyUpEvent, Keystroke, TestAppContext};

#[gpui::test]
fn copying_omits_rendered_line_numbers_and_marks(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 1);
        gallery.expanded = true;
        gallery
    });
    cx.simulate_keystrokes("shift-tab shift-tab enter");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    gallery.read_with(cx, |gallery, cx| {
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(code_block::CHANGES)
        );
        assert_eq!(gallery.story.actions.front().unwrap(), "Copied change.ts");
    });
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    cx.run_until_parked();
}
