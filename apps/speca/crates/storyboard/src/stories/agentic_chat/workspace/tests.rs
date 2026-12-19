use super::{Chat, Phase};
use crate::{
    stories::{left_sidebar::click, workspace_screen::STORY},
    tests::focus_story,
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use std::time::Duration;

fn workspace(cx: &mut TestAppContext) -> (Entity<Chat>, &mut VisualTestContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(1400.), px(820.)));
    cx.run_until_parked();
    let chat = gallery.update(cx, |g, cx| g.story.state::<Chat>(cx));
    (chat, cx)
}

fn send(cx: &mut VisualTestContext, prompt: &str) {
    click(cx, "prompt-editor");
    cx.simulate_input(prompt);
    cx.simulate_keystrokes("enter");
}

fn advance(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(8));
    cx.run_until_parked();
}

#[gpui::test]
fn stopped_run_resumes_and_finishes_while_minimized(cx: &mut TestAppContext) {
    let (chat, cx) = workspace(cx);
    send(cx, "Review the payment form");
    assert!(cx.debug_bounds("agent-working").is_some());
    assert!(cx.debug_bounds("prompt-editor").is_none());
    click(cx, "prompt-stop");
    advance(cx);
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.conversation().runs[0].phase, Phase::Stopped);
        assert!(chat.clock.is_none());
    });
    click(cx, "agent-resume");
    assert!(cx.debug_bounds("agent-working").is_some());
    click(cx, "agent-minimize");
    advance(cx);
    chat.read_with(cx, |chat, _| {
        let runs = &chat.conversation().runs;
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].phase, Phase::Complete);
        assert!(!runs[0].elapsed.is_zero());
    });
    click(cx, "agent-restore");
    assert!(cx.debug_bounds("agent-messages").is_some());
    assert!(cx.debug_bounds("prompt-editor").is_some());
    assert!(cx.debug_bounds("agent-working").is_none());
}

#[gpui::test]
fn background_tab_finishes_with_the_entity_at_send_time(cx: &mut TestAppContext) {
    let (chat, cx) = workspace(cx);
    click(cx, "tab-Receipt");
    click(cx, "field-Body");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Show the **invoice number**.");
    click(cx, "agent-open-tab");
    let prompt = "Summarize this entity";
    send(cx, prompt);
    click(cx, "tab-Payment form");
    assert!(cx.debug_bounds("agent-tab").is_none());
    advance(cx);
    chat.read_with(cx, |chat, _| {
        let conversation = chat.conversation();
        assert_eq!(conversation.name, prompt);
        assert!(chat.draft.prompt.is_empty());
        let run = &conversation.runs[0];
        assert_eq!(run.phase, Phase::Complete);
        assert!(run.output().contains("Receipt"));
        assert!(run.output().contains("Show the invoice number."));
    });
    click(cx, "tab-Agent");
    assert!(cx.debug_bounds("agent-messages").is_some());
}

#[gpui::test]
fn escape_collapses_only_the_focused_agent_and_keeps_the_draft(cx: &mut TestAppContext) {
    let (chat, cx) = workspace(cx);
    click(cx, "agent-expand");
    click(cx, "prompt-editor");
    cx.simulate_input("Unsent question");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("agent-popup").is_some());
    click(cx, "prompt-editor");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("agent-restore").is_some());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.draft.prompt, "Unsent question");
        assert!(chat.conversation().runs.is_empty());
    });
}
