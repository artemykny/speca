use crate::{
    setup::Fixture,
    tests::{click, open},
};
use app::views::agentic_chat::workspace::Mode;
use gpui::{TestAppContext, px, size};
use std::time::Duration;

#[gpui::test]
fn commands_filter_select_and_dismiss_without_submitting_as_text(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AgenticChat(Mode::Popup));
    cx.simulate_resize(size(px(1060.), px(750.)));
    cx.run_until_parked();
    let chat = root.read_with(cx, |g, _| g.session().agent.chat());
    click(cx, "prompt-editor");
    cx.simulate_input("/");
    assert!(cx.debug_bounds("slash-summarize").is_some());
    assert!(cx.debug_bounds("slash-expand").is_none());
    assert!(cx.debug_bounds("slash-popup").is_none());
    assert!(cx.debug_bounds("slash-resume").is_none());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("agent-popup").is_some());
    assert!(cx.debug_bounds("slash-commands").is_none());
    cx.simulate_input("dep");
    assert!(cx.debug_bounds("slash-dependencies").is_some());
    assert!(cx.debug_bounds("slash-summarize").is_none());
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("agent-working").is_some());
    cx.simulate_input("/s");
    click(cx, "slash-stop");
    assert!(cx.debug_bounds("agent-resume").is_some());
    cx.simulate_input("/res");
    cx.simulate_keystrokes("tab");
    cx.executor().advance_clock(Duration::from_secs(8));
    cx.run_until_parked();
    chat.read_with(cx, |chat, _| {
        assert!(chat.draft().prompt.is_empty());
        let runs = &chat.conversation().runs;
        assert_eq!(runs.len(), 2);
        assert!(runs[1].output().contains("Checkout"));
        assert!(runs[1].output().contains("depends on"));
    });
}

#[gpui::test]
fn slash_summary_queues_a_follow_up_in_the_running_chat(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AgenticChat(Mode::Popup));
    cx.simulate_resize(size(px(1060.), px(750.)));
    cx.run_until_parked();
    let chat = root.read_with(cx, |g, _| g.session().agent.chat());
    click(cx, "prompt-editor");
    cx.simulate_input("Review this screen");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("/sum");
    click(cx, "prompt-send");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.history().len(), 1);
        let queued = &chat.conversation().queue[0].request;
        assert_eq!(queued.prompt, "Summarize Payment form");
        assert_eq!(queued.entity, Some("Design/Payment form"));
    });
}

#[gpui::test]
fn slash_keyboard_selection_and_explicit_new_chat(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AgenticChat(Mode::Popup));
    cx.simulate_resize(size(px(1060.), px(750.)));
    cx.run_until_parked();
    let chat = root.read_with(cx, |g, _| g.session().agent.chat());
    click(cx, "prompt-editor");
    cx.simulate_input("/");
    cx.simulate_keystrokes("up enter");
    assert!(cx.debug_bounds("agent-tab").is_some());
    cx.simulate_input("/pop");
    click(cx, "slash-popup");
    assert!(cx.debug_bounds("agent-popup").is_some());
    cx.simulate_input("/new");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("/tmp/example");
    assert!(cx.debug_bounds("slash-commands").is_none());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.history().len(), 2);
        assert!(chat.conversation().runs.is_empty());
        assert_eq!(chat.draft().prompt, "/tmp/example");
    });
}
