use super::{Chat, Phase, ReplyState, replies};
use crate::{
    Gallery,
    stories::{left_sidebar::click, workspace_screen::STORY},
    tests::focus_story,
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use std::time::Duration;

fn unread(g: &Gallery, branch: usize, cx: &gpui::App) -> Option<String> {
    replies(g, branch, cx)
        .into_iter()
        .find(|reply| reply.unread)
        .map(|reply| reply.title)
}

fn workspace(cx: &mut TestAppContext) -> (Entity<Gallery>, Entity<Chat>, &mut VisualTestContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(1400.), px(820.)));
    cx.run_until_parked();
    let chat = gallery.update(cx, |g, cx| g.story.state::<Chat>(cx));
    (gallery, chat, cx)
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
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review the payment form");
    assert!(cx.debug_bounds("agent-working").is_some());
    assert!(cx.debug_bounds("prompt-editor").is_none());
    click(cx, "prompt-stop");
    advance(cx);
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.conversation().runs[0].phase, Phase::Stopped);
        assert_ne!(chat.conversation().reply, ReplyState::Unread);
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
        assert_eq!(chat.conversation().reply, ReplyState::Unread);
        assert!(!runs[0].elapsed.is_zero());
    });
    click(cx, "agent-restore");
    chat.read_with(cx, |chat, _| {
        assert_ne!(chat.conversation().reply, ReplyState::Unread)
    });
    assert!(cx.debug_bounds("agent-messages").is_some());
    assert!(cx.debug_bounds("prompt-editor").is_some());
    assert!(cx.debug_bounds("agent-working").is_none());
}

#[gpui::test]
fn background_tab_finishes_with_the_entity_at_send_time(cx: &mut TestAppContext) {
    let (gallery, chat, cx) = workspace(cx);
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
    gallery.read_with(cx, |g, cx| {
        assert_eq!(unread(g, 0, cx).as_deref(), Some(prompt))
    });
    click(cx, "tree-item-reply-guest-checkout-0");
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_some()
    );
    assert!(cx.debug_bounds("agent-tab").is_some());
    assert!(cx.debug_bounds("agent-messages").is_some());
    gallery.read_with(cx, |g, cx| assert!(unread(g, 0, cx).is_none()));
}

#[gpui::test]
fn background_reply_stays_on_its_branch_after_viewing(cx: &mut TestAppContext) {
    let (gallery, chat, cx) = workspace(cx);
    let prompt = "Review this payment form";
    send(cx, prompt);
    click(cx, "tree-item-branch-saved-carts");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    let other_reply = gallery.read_with(cx, |g, cx| unread(g, 1, cx));
    advance(cx);
    gallery.read_with(cx, |g, cx| {
        assert_eq!(unread(g, 0, cx).as_deref(), Some(prompt));
        assert_eq!(unread(g, 1, cx), other_reply);
    });
    chat.read_with(cx, |chat, _| {
        assert!(
            chat.conversation().runs[0]
                .output()
                .contains("Payment form")
        );
    });
    click(cx, "tree-item-reply-guest-checkout-0");
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_some());
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_some()
    );
    assert!(cx.debug_bounds("agent-messages").is_some());
    gallery.read_with(cx, |g, cx| assert!(unread(g, 0, cx).is_none()));
    send(cx, "What should I change?");
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_some()
    );
    assert!(
        cx.debug_bounds("tree-close-reply-guest-checkout-0")
            .is_none()
    );
    advance(cx);
    assert!(
        cx.debug_bounds("tree-close-reply-guest-checkout-0")
            .is_some()
    );
    gallery.read_with(cx, |g, cx| assert!(unread(g, 0, cx).is_none()));
}

#[gpui::test]
fn escape_collapses_only_the_focused_agent_and_keeps_the_draft(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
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

#[gpui::test]
fn closing_a_reply_keeps_the_chat_and_allows_future_notifications(cx: &mut TestAppContext) {
    let (gallery, chat, cx) = workspace(cx);
    let row = "tree-item-reply-guest-checkout-0";
    let close = "tree-close-reply-guest-checkout-0";
    send(cx, "Explain the payment form");
    click(cx, "agent-minimize");
    advance(cx);
    click(cx, row);
    assert!(cx.debug_bounds(row).is_some());
    click(cx, close);
    assert!(cx.debug_bounds(row).is_none());
    assert!(cx.debug_bounds("agent-messages").is_some());
    chat.read_with(cx, |chat, _| assert_eq!(chat.conversation().runs.len(), 1));

    send(cx, "What is required?");
    click(cx, "agent-minimize");
    advance(cx);
    assert!(cx.debug_bounds(close).is_some());
    assert!(gallery.read_with(cx, |g, cx| unread(g, 0, cx).is_some()));
    click(cx, close);
    assert!(cx.debug_bounds(row).is_none());
    assert!(cx.debug_bounds("agent-restore").is_some());
    chat.read_with(cx, |chat, _| assert_eq!(chat.conversation().runs.len(), 2));
}

#[gpui::test]
fn closing_one_reply_keeps_other_conversations_on_the_same_branch(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "First");
    advance(cx);
    click(cx, "agent-conversations");
    click(cx, "menu-0-row-0");
    send(cx, "Second");
    advance(cx);
    click(cx, "tree-item-reply-guest-checkout-0");
    chat.read_with(cx, |chat, _| assert_eq!(chat.conversation().name, "First"));
    click(cx, "tree-close-reply-guest-checkout-1");
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_some()
    );
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-1")
            .is_none()
    );
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.history.len(), 2);
        assert_eq!(chat.conversation().name, "First");
    });
}
