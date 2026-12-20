use super::{STORY, prompt};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let bounds = cx
        .debug_bounds(name)
        .unwrap_or_else(|| panic!("missing {name}"));
    cx.simulate_click(bounds.center(), Modifiers::none());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

#[gpui::test]
fn model_and_effort_are_independent(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
    let trigger = cx.debug_bounds("prompt-model").unwrap();
    click(cx, "prompt-model");
    let popup = cx.debug_bounds("popover").unwrap();
    assert_eq!(popup.left(), trigger.left());
    assert_eq!(popup.bottom() + px(4.), trigger.top());
    assert_eq!(popup.size, size(px(254.), px(94.)));
    let track = cx.debug_bounds("prompt-effort").unwrap();
    assert_eq!(track.size, size(px(230.), px(24.)));
    let thumb = cx.debug_bounds("effort-thumb").unwrap();
    assert_eq!(thumb.size, size(px(28.), px(28.)));
    let end = point(track.right(), track.center().y);
    cx.simulate_mouse_down(thumb.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.value("Model"), 0);
        assert_eq!(g.story.value("Reasoning effort"), 3);
    });
    click(cx, "choose-model");
    assert_eq!(
        cx.debug_bounds("popover").unwrap().size,
        size(px(254.), px(120.))
    );
    click(cx, "prompt-model-1");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.value("Model"), 1);
        assert_eq!(g.story.value("Reasoning effort"), 3);
    });
    click(cx, "effort-low");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Reasoning effort"), 0));
    click(cx, "effort-reset");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.value("Model"), 0);
        assert_eq!(g.story.value("Reasoning effort"), 1);
    });
    click(cx, "choose-model");
    click(cx, "prompt-editor");
    assert!(cx.debug_bounds("popover").is_none());
    click(cx, "prompt-model");
    assert!(cx.debug_bounds("prompt-effort").is_some());
}

#[gpui::test]
fn keyboard_changes_effort_selects_a_model_and_returns_to_the_trigger(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
    let enter = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    };
    enter(cx);
    cx.simulate_keystrokes("end left");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Reasoning effort"), 2));
    cx.simulate_keystrokes("shift-tab shift-tab");
    enter(cx);
    assert!(cx.debug_bounds("model-back").is_some());
    cx.simulate_keystrokes("down");
    enter(cx);
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Model"), 1));
    enter(cx);
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("choose-model").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("popover").is_none());
    enter(cx);
    assert!(cx.debug_bounds("prompt-effort").is_some());
}

#[gpui::test]
fn submit_stop_disable_and_reset(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
    click(cx, "prompt-editor");
    cx.simulate_input("   ");
    cx.simulate_keystrokes("enter");
    click(cx, "prompt-send");
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    click(cx, "prompt-editor");
    cx.simulate_input("Check");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("navigation");
    click(cx, "prompt-model");
    cx.simulate_keystrokes("right escape");
    click(cx, "prompt-send");
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story.actions[0],
            "Sent · GPT-6.3 Astra · High · Check\nnavigation"
        );
        assert!(g.story.state::<prompt::Draft>(cx).read(cx).text.is_empty());
        g.story.set("Running", 1);
        cx.notify();
    });
    click(cx, "prompt-editor");
    cx.simulate_input("More");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions[0], "Queued · GPT-6.3 Astra · High · More")
    });
    click(cx, "prompt-stop");
    gallery.update(cx, |g, cx| {
        assert!(!g.story.enabled("Running"));
        g.story.set("Disabled", 1);
        cx.notify();
    });
    for name in ["prompt-model", "prompt-attach", "prompt-send"] {
        click(cx, name);
    }
    assert!(!cx.did_prompt_for_paths());
    assert!(cx.debug_bounds("popover").is_none());
    gallery.update(cx, |g, cx| {
        assert_eq!(g.story.value("Reasoning effort"), 2);
        assert_eq!(g.story.actions.len(), 4);
        g.story = crate::catalog::StoryState::new(&STORY, 0);
        cx.notify();
    });
    click(cx, "prompt-model");
    assert!(cx.debug_bounds("popover").is_some());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Reasoning effort"), 1));
}

#[gpui::test]
fn editor_grows_to_six_lines_before_scrolling(cx: &mut TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, "Prompt");
    click(cx, "prompt-editor");
    let initial = cx.debug_bounds("prompt-editor").unwrap();
    assert_eq!(initial.size.height, px(80.));
    cx.simulate_input("one\ntwo\nthree\nfour\nfive\nsix\nseven");
    assert_eq!(
        cx.debug_bounds("prompt-editor").unwrap().size.height,
        px(144.)
    );
    cx.simulate_keystrokes("enter");
    assert_eq!(cx.debug_bounds("prompt-editor").unwrap(), initial);
}

#[gpui::test]
fn attachments_can_be_cancelled_added_and_removed(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
    click(cx, "prompt-attach");
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    click(cx, "prompt-attach");
    cx.simulate_path_prompt_response(|options| {
        assert!(options.multiple && options.files && !options.directories);
        Some(vec![
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
        ])
    });
    cx.run_until_parked();
    let draft = gallery.update(cx, |g, cx| g.story.state::<prompt::Draft>(cx));
    draft.read_with(cx, |d, _| assert_eq!(d.files[0].name, "Cargo.toml"));
    click(cx, "prompt-editor");
    cx.simulate_keystrokes("shift-tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    draft.read_with(cx, |d, _| assert!(d.files.is_empty()));
}
