use super::{CONVERSATION, MINIMIZED, PROMPT, STORY};
use crate::{Gallery, StoryState};
use gpui::{Modifiers, MouseButton, TestAppContext, point, px, size};

#[gpui::test]
fn panel_keeps_its_header_and_resized_bounds_across_modes(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let popup = cx.debug_bounds("agent-popup").unwrap();
    let corner = cx.debug_bounds("agent-resize-left").unwrap().center();
    let larger = corner - point(px(48.), px(48.));
    cx.simulate_mouse_down(corner, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(larger, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(larger, MouseButton::Left, Modifiers::none());
    let resized = cx.debug_bounds("agent-popup").unwrap();
    assert!(resized.size.width > popup.size.width);
    for structure in [true, false] {
        gallery.update(cx, |gallery, cx| gallery.set_structure(structure, cx));
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("agent-popup"), Some(resized));
        assert!(cx.debug_bounds("agent-branch-guest-checkout").is_some());
        for selector in ["slot-Conversation", "slot-Agent prompt"] {
            assert_eq!(cx.debug_bounds(selector).is_some(), structure, "{selector}");
        }
        for selector in ["agent-question-0", "prompt-editor"] {
            assert_eq!(
                cx.debug_bounds(selector).is_some(),
                !structure,
                "{selector}"
            );
        }
    }
    let tab = cx.debug_bounds("agent-open-tab").unwrap();
    cx.simulate_click(tab.center(), Modifiers::none());
    assert_eq!(cx.debug_bounds("agent-popup"), Some(resized));

    gallery.update(cx, |gallery, cx| {
        gallery.preview_size = size(Some(px(360.)), Some(px(270.)));
        gallery.set_structure(true, cx);
    });
    cx.run_until_parked();
    let panel = cx.debug_bounds("agent-popup").unwrap();
    let prompt = cx.debug_bounds("slot-Agent prompt").unwrap();
    let messages = cx.debug_bounds("slot-Conversation").unwrap();
    assert!(messages.size.height > px(0.) && messages.bottom() < prompt.top());
    assert!(prompt.bottom() <= panel.bottom());
}

#[gpui::test]
fn states_appear_immediately_and_keep_application_actions_disconnected(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for (story, case, selector) in [
        (&CONVERSATION, 1, "agent-thinking"),
        (&CONVERSATION, 2, "agent-resume"),
        (&CONVERSATION, 3, "agent-suggest"),
        (&PROMPT, 1, "prompt-stop"),
        (&PROMPT, 2, "remove-queued-0"),
        (&PROMPT, 3, "agent-files"),
        (&PROMPT, 4, "slash-summarize"),
        (&MINIMIZED, 1, "agent-restore"),
        (&MINIMIZED, 2, "agent-unread"),
        (&MINIMIZED, 3, "agent-progress"),
    ] {
        gallery.update(cx, |gallery, cx| {
            gallery.story = StoryState::new(story, case);
            cx.notify();
        });
        cx.run_until_parked();
        let bounds = cx.debug_bounds(selector).expect(selector);
        assert!(
            cx.debug_bounds("story-stage")
                .unwrap()
                .contains(&bounds.center())
        );
        if selector == "slash-summarize" {
            let menu = cx.debug_bounds("slash-commands").unwrap();
            assert!(menu.contains(&bounds.center()));
            assert!(menu.contains(&cx.debug_bounds("slash-tab").unwrap().center()));
            assert!(menu.bottom() <= cx.debug_bounds("prompt-editor").unwrap().top());
        }
        cx.simulate_click(bounds.center(), Modifiers::none());
        assert_eq!(cx.debug_bounds(selector), Some(bounds), "{selector}");
    }
}
