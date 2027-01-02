mod commands;
mod workspace;

use crate::{
    chat::{EFFORTS, MODELS},
    setup::Fixture,
    tests::{click, open},
};
use app::views::agentic_chat::workspace::Mode;
use gpui::{Modifiers, TestAppContext, px, size};
use std::time::Duration;

#[gpui::test]
fn narrow_chat_keeps_the_full_branch_name_available(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AgenticChat(Mode::Minimized));
    cx.simulate_resize(size(px(320.), px(518.)));
    root.update(cx, |g, cx| {
        g.sidebar.branches.update(cx, |branches, _| {
            branches.local.get_mut(&g.branch).unwrap().name =
                "checkout/guest-payment-confirmation".into();
        });
        cx.notify();
    });
    cx.run_until_parked();
    let branch = cx
        .debug_bounds("agent-branch-checkout/guest-payment-confirmation")
        .unwrap();
    let actions = cx.debug_bounds("agent-conversation-actions").unwrap();
    assert!(branch.size.width > px(12.) && branch.right() <= actions.left());
    cx.simulate_mouse_move(branch.center(), None, Modifiers::none());
    assert!(cx.debug_bounds("tooltip").unwrap().size.width > branch.size.width);
    click(cx, "agent-restore-title");
    assert!(cx.debug_bounds("agent-popup").is_some());
}

#[gpui::test]
fn composer_keeps_model_effort_and_queued_follow_ups(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AgenticChat(Mode::Popup));
    cx.simulate_resize(size(px(1080.), px(780.)));
    cx.run_until_parked();
    let chat = root.read_with(cx, |g, _| g.session().agent.chat());
    click(cx, "prompt-model");
    click(cx, "choose-model");
    click(cx, "prompt-model-1");
    click(cx, "effort-low");
    cx.simulate_keystrokes("escape");
    click(cx, "prompt-editor");
    cx.simulate_input("Review");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("billing");
    cx.simulate_keystrokes("enter");
    click(cx, "prompt-editor");
    cx.simulate_input("What happens on failure?");
    cx.simulate_keystrokes("enter");
    chat.read_with(cx, |chat, _| {
        let conversation = chat.conversation();
        let request = &conversation.runs[1].request;
        assert_eq!(request.prompt, "Review\nbilling");
        assert_eq!(MODELS[request.model], "GPT-5.4 mini");
        assert_eq!(EFFORTS[request.effort], "Low");
        assert_eq!(
            conversation.queue[0].request.prompt,
            "What happens on failure?"
        );
        assert!(chat.draft().prompt.is_empty());
    });
    cx.executor().advance_clock(Duration::from_secs(8));
    cx.run_until_parked();
    click(cx, "send-queued");
    chat.read_with(cx, |chat, _| {
        let conversation = chat.conversation();
        assert_eq!(
            conversation.runs[2].request.prompt,
            "What happens on failure?"
        );
        assert!(conversation.queue.is_empty());
        assert!(conversation.busy());
    });
}
