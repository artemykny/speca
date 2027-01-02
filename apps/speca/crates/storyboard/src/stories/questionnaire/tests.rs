use super::STORY;
use crate::Gallery;
use crate::catalog::StoryState;
use components::QuestionnaireState;
use gpui::{KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

fn activate(cx: &mut VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent { keystroke });
}

#[gpui::test]
fn validates_and_submits_with_the_keyboard(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 0);
        gallery.expanded = true;
        gallery
    });
    let answers = gallery.update(cx, |gallery, cx| {
        gallery.story.state::<QuestionnaireState>(cx)
    });
    cx.simulate_keystrokes("shift-tab down");
    answers.read_with(cx, |state, _| assert!(state.value("status").is_empty()));
    activate(cx, "enter");
    answers.read_with(cx, |state, _| assert!(state.invalid()));
    cx.simulate_keystrokes("down");
    answers.read_with(cx, |state, _| {
        assert!(!state.invalid());
        assert_eq!(state.value("status"), "review");
    });
    cx.simulate_keystrokes("right");
    answers.read_with(cx, |state, _| assert_eq!(state.value("status"), "draft"));
    cx.simulate_keystrokes("up");
    cx.simulate_keystrokes("tab");
    activate(cx, "enter");
    answers.read_with(cx, |state, _| {
        assert_eq!(state.value("status"), "review");
        assert_eq!(state.current(), 1);
    });
    cx.simulate_keystrokes("down");
    activate(cx, "enter");
    answers.read_with(cx, |state, _| assert!(!state.invalid()));
    cx.simulate_keystrokes("tab tab");
    activate(cx, "enter");
    answers.read_with(cx, |state, _| assert!(state.invalid()));
    cx.simulate_input("Navigation");
    cx.simulate_keystrokes("enter");
    answers.read_with(cx, |state, _| {
        assert_eq!(state.value("name"), "Navigation");
        assert!(state.submitted());
    });
    cx.simulate_keystrokes("tab");
    activate(cx, "enter");
    cx.simulate_keystrokes("down");
    answers.read_with(cx, |state, _| {
        assert_eq!(state.current(), 0);
        assert_eq!(state.value("status"), "review");
    });
}

#[gpui::test]
fn multiple_choice_navigation_skips_disabled_answers(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 1);
        gallery.story.set("Shortcuts", 2);
        gallery.expanded = true;
        gallery
    });
    let answers = gallery.update(cx, |gallery, cx| {
        gallery.story.state::<QuestionnaireState>(cx)
    });
    cx.simulate_keystrokes("shift-tab 1");
    let keystroke =
        cx.update(|_, cx| Keystroke::parse_with_os("1", cx.platform_info().os).unwrap());
    cx.simulate_event(KeyDownEvent {
        keystroke,
        is_held: true,
        prefer_character_input: false,
    });
    cx.simulate_keystrokes("up");
    activate(cx, "space");
    answers.read_with(cx, |state, _| {
        assert_eq!(state.values("checks"), &["focus", "mobile"]);
    });
    cx.simulate_keystrokes("3 down");
    activate(cx, "space");
    answers.read_with(cx, |state, _| {
        assert_eq!(state.values("checks"), &["mobile"])
    });
    cx.simulate_keystrokes("ctrl-enter");
    answers.read_with(cx, |state, _| assert!(state.submitted()));
}

#[gpui::test]
fn text_and_error_states_are_available_directly(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    for (case, current, invalid) in [(2, 1, false), (3, 0, true)] {
        gallery.update(cx, |g, cx| {
            g.story = StoryState::new(&STORY, case);
            cx.notify();
        });
        cx.run_until_parked();
        gallery.update(cx, |g, cx| {
            let state = g.story.state::<QuestionnaireState>(cx);
            assert_eq!(state.read(cx).current(), current);
            assert_eq!(state.read(cx).invalid(), invalid);
            assert!(g.story.actions.is_empty());
        });
    }
}
