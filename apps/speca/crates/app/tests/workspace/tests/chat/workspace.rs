use crate::{
    setup::Fixture,
    tests::{click, menu_for, open},
};
use app::{
    WorkspaceScreen,
    models::chat::{Phase, ReplyState},
    views::agentic_chat::{Chat, workspace::replies},
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use std::time::Duration;

fn unread(g: &WorkspaceScreen, branch: usize, cx: &gpui::App) -> Option<String> {
    replies(g, branch, cx)
        .into_iter()
        .find(|reply| reply.unread)
        .map(|reply| reply.title)
}

fn workspace(
    cx: &mut TestAppContext,
) -> (
    Entity<WorkspaceScreen>,
    Entity<Chat>,
    &mut VisualTestContext,
) {
    let (root, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(1400.), px(820.)));
    cx.run_until_parked();
    click(cx, "agent-restore");
    let chat = root.read_with(cx, |g, _| g.session().agent.chat());
    (root, chat, cx)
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
fn restored_agents_resume_independently_on_their_original_branches(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AfterRestart);
    cx.simulate_resize(size(px(820.), px(560.)));
    advance(cx);
    let (refresh, explorer) = root.read_with(cx, |g, cx| {
        for id in [0, 1] {
            assert!(g.sidebar.branches.read(cx).local[&id].active);
            let reply = &replies(g, id, cx)[0];
            assert_eq!(reply.status, "Interrupted");
            assert!(!reply.complete && !reply.unread);
        }
        (g.session_for(0).agent.chat(), g.session_for(1).agent.chat())
    });
    assert!(cx.debug_bounds("agent-branch-guest-checkout").is_some());
    let reason = cx.debug_bounds("agent-stopped-0").unwrap();
    let resume = cx.debug_bounds("agent-resume").unwrap();
    assert!(reason.right() <= resume.left() && reason.size.height <= resume.size.height);
    assert!(cx.debug_bounds("tree-close-reply-saved-carts-1").is_none());
    click(cx, "tab-Checkout");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, "tree-item-branch-saved-carts");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    let bar = cx.debug_bounds("agent-minimized").unwrap();
    for id in ["agent-branch-saved-carts", "agent-resume", "agent-restore"] {
        assert!(bar.contains(&cx.debug_bounds(id).expect(id).center()));
    }
    let partial = explorer.read_with(cx, |chat, _| {
        chat.conversation().runs[0].output().to_owned()
    });
    click(cx, "agent-resume");
    assert!(cx.debug_bounds("agent-working").is_some());
    click(cx, "tree-item-reply-guest-checkout-0");
    assert!(cx.debug_bounds("agent-branch-guest-checkout").is_some());
    advance(cx);
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds("tab-Payment form").is_some());
    assert!(cx.debug_bounds("agent-resume").is_some());
    explorer.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 1);
        assert!(chat.conversation().complete());
        assert_eq!(chat.conversation().reply, ReplyState::Unread);
        assert_eq!(chat.conversation().runs.len(), 1);
        let run = &chat.conversation().runs[0];
        assert!(run.output().starts_with(&partial));
        assert!(run.output().len() > partial.len());
        assert_eq!(run.output().matches(&partial).count(), 1);
    });
    refresh.read_with(cx, |chat, _| {
        assert_eq!(chat.conversation().runs[0].phase, Phase::Interrupted);
    });
    click(cx, "agent-resume");
    assert!(cx.debug_bounds("agent-working").is_some());
    advance(cx);
    refresh.read_with(cx, |chat, _| {
        assert_eq!(chat.conversation().runs.len(), 1);
        let run = &chat.conversation().runs[0];
        assert_eq!(run.request.entity, Some("Design/Payment form"));
        assert_eq!(run.phase, Phase::Complete);
    });
    click(cx, "tree-item-reply-saved-carts-1");
    assert!(cx.debug_bounds("agent-branch-saved-carts").is_some());
    assert!(cx.debug_bounds("agent-copy-0").is_some());
    assert!(cx.debug_bounds("agent-resume").is_none());
}

#[gpui::test]
fn interrupted_chat_keeps_its_place_through_history_and_queued_messages(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AfterRestart);
    let chat = root.read_with(cx, |g, _| g.session().agent.chat());
    send(cx, "/new");
    send(cx, "/history");
    click(cx, "picker-option-0");
    send(cx, "What changed?");
    click(cx, "send-queued");
    advance(cx);
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 0);
        let conversation = chat.conversation();
        assert_eq!(conversation.runs.len(), 1);
        assert_eq!(conversation.runs[0].phase, Phase::Interrupted);
        assert_eq!(conversation.queue[0].request.prompt, "What changed?");
    });
    send(cx, "/resume");
    advance(cx);
    assert!(cx.debug_bounds("agent-resume").is_none());
    click(cx, "send-queued");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.conversation().runs[1].request.prompt, "What changed?");
        assert!(chat.conversation().busy());
    });
}

#[gpui::test]
fn interrupted_refresher_requires_an_active_branch(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::AfterRestart);
    let chat = root.read_with(cx, |g, _| g.session().agent.chat());
    let branch = "tree-item-local-guest-checkout";
    click(cx, "activity-Branches");
    menu_for(cx, branch);
    click(cx, "menu-0-row-0");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_keystrokes("tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    click(cx, branch);
    assert!(cx.debug_bounds("branch-inspection").is_some());
    click(cx, "agent-resume");
    click(cx, "prompt-editor");
    cx.simulate_input("/res");
    assert!(cx.debug_bounds("slash-resume").is_none());
    chat.read_with(cx, |chat, _| assert!(!chat.conversation().busy()));
    menu_for(cx, branch);
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("branch-inspection").is_none());
    click(cx, "agent-resume");
    assert!(cx.debug_bounds("agent-working").is_some());
}

#[gpui::test]
fn copy_and_source_use_the_original_reply_after_switching_entities(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review this screen");
    click(cx, "tab-Receipt");
    click(cx, "agent-minimize");
    click(cx, "agent-progress");
    advance(cx);
    assert!(cx.debug_bounds("agent-wide").is_some());
    click(cx, "agent-copy-0");
    chat.read_with(cx, |chat, cx| {
        let reply = &chat.conversation().runs[0];
        assert_eq!(chat.entity_path(), Some("Design/Receipt"));
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(reply.output())
        );
    });
    click(cx, "agent-source-0");
    assert!(cx.debug_bounds("agent-popup").is_some());
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
}

#[gpui::test]
fn summary_suggestion_is_editable_and_keeps_an_existing_draft(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    click(cx, "agent-open-tab");
    click(cx, "agent-suggest");
    cx.simulate_keystrokes("ctrl-e");
    cx.simulate_input(" briefly");
    click(cx, "agent-dock");
    click(cx, "agent-open-tab");
    assert!(cx.debug_bounds("agent-suggest").is_none());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.draft().prompt, "Summarize Payment form briefly");
        assert!(chat.conversation().runs.is_empty());
    });
}

#[gpui::test]
fn jump_to_latest_returns_to_the_last_reply_in_a_long_conversation(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    for prompt in ["Review the form", "Summarize it", "What changed?"] {
        send(cx, prompt);
        advance(cx);
    }
    let scroll = chat.update(cx, |chat, cx| {
        chat.scroll().set_offset(Default::default());
        cx.notify();
        chat.scroll().clone()
    });
    cx.run_until_parked();
    assert!(scroll.max_offset().y > px(0.));
    click(cx, "jump-end");
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    assert!(cx.debug_bounds("jump-start").is_none());
}

#[gpui::test]
fn minimized_chat_keeps_the_header_and_controls_on_one_line(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review the payment form and all of the checkout rules");
    let popup = cx.debug_bounds("agent-popup").unwrap();
    click(cx, "agent-minimize");
    let header = cx.debug_bounds("agent-minimized").unwrap();
    assert_eq!(header.size.width, popup.size.width);
    assert_eq!(header.bottom_left(), popup.bottom_left());
    assert_eq!(header.size.height, px(42.));
    for id in [
        "prompt-editor",
        "agent-messages",
        "agent-edge-left",
        "agent-expand",
    ] {
        assert!(cx.debug_bounds(id).is_none());
    }

    cx.simulate_resize(size(px(820.), px(560.)));
    cx.run_until_parked();
    let header = cx.debug_bounds("agent-minimized").unwrap();
    let page = cx.debug_bounds("entity-Design/Payment form").unwrap();
    assert!((header.center().x - page.center().x).abs() <= px(1.));
    assert_eq!(page.bottom() - header.bottom(), px(12.));
    let mut edge = header.left();
    for id in [
        "agent-restore-title",
        "agent-conversation-actions",
        "agent-progress",
        "prompt-stop",
        "agent-open-tab",
        "agent-restore",
    ] {
        let control = cx.debug_bounds(id).expect(id);
        assert!(
            control.left() >= edge && control.right() <= header.right(),
            "{id}"
        );
        edge = control.right();
    }
    click(cx, "prompt-stop");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.conversation().runs[0].phase, Phase::Stopped)
    });
    click(cx, "agent-restore-title");
    assert!(cx.debug_bounds("agent-resume").is_some());
    click(cx, "agent-minimize");
    click(cx, "agent-open-tab");
    assert!(cx.debug_bounds("agent-tab").is_some());
    click(cx, "close-Agent");
    assert!(cx.debug_bounds("agent-popup").is_some());
}

#[gpui::test]
fn history_restores_a_reply_received_while_minimized(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review the form");
    send(cx, "/new");
    assert!(cx.debug_bounds("prompt-editor").is_some());
    click(cx, "agent-minimize");
    advance(cx);
    assert!(cx.debug_bounds("agent-unread").is_some());
    click(cx, "agent-restore");
    send(cx, "/history");
    click(cx, "picker-option-0");
    assert!(cx.debug_bounds("agent-messages").is_some());
    assert!(cx.debug_bounds("agent-unread").is_none());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 0);
        assert_eq!(chat.conversation().reply, ReplyState::Seen);
    });
    click(cx, "agent-minimize");
    click(cx, "agent-title-bar");
    assert!(cx.debug_bounds("agent-popup").is_some());
}

#[gpui::test]
fn popup_composer_spans_the_footer_and_keeps_its_position_on_focus(cx: &mut TestAppContext) {
    let (_, _, cx) = workspace(cx);
    let popup = cx.debug_bounds("agent-popup").unwrap();
    let composer = cx.debug_bounds("chat-composer").unwrap();
    assert_eq!(composer.left(), popup.left() + px(1.));
    assert_eq!(composer.right(), popup.right() - px(1.));
    assert_eq!(composer.bottom(), popup.bottom() - px(1.));

    click(cx, "prompt-editor");
    assert_eq!(cx.debug_bounds("chat-composer").unwrap(), composer);
    let attach = cx.debug_bounds("prompt-attach").unwrap();
    let model = cx.debug_bounds("prompt-model").unwrap();
    let send = cx.debug_bounds("prompt-send").unwrap();
    assert!(attach.right() < model.left() && model.right() < send.left());
    assert!(send.left() - model.right() < model.left() - attach.right());
}

#[gpui::test]
fn title_menu_only_shows_conversation_actions_below_the_title(cx: &mut TestAppContext) {
    let (_, _, cx) = workspace(cx);
    send(cx, "First");
    send(cx, "/new");
    send(cx, "Second");
    let title = cx.debug_bounds("agent-conversation-actions").unwrap();
    click(cx, "agent-conversation-actions");
    let menu = cx.debug_bounds("menu-0").unwrap();
    assert!(menu.top() >= title.bottom());
    assert!(cx.debug_bounds("menu-0-row-0").is_some());
    assert!(cx.debug_bounds("menu-0-row-1").is_some());
    assert!(cx.debug_bounds("menu-0-row-2").is_none());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("menu-0").is_none());
    assert!(cx.debug_bounds("agent-popup").is_some());
}

#[gpui::test]
fn archived_chat_keeps_its_reply_and_draft_until_restored(cx: &mut TestAppContext) {
    let (root, chat, cx) = workspace(cx);
    send(cx, "Review the form");
    click(cx, "prompt-editor");
    cx.simulate_input("What changed?");
    click(cx, "agent-conversation-actions");
    click(cx, "menu-0-row-0");
    advance(cx);
    chat.read_with(cx, |chat, _| {
        assert!(chat.history()[&0].archived);
        assert!(chat.history()[&0].complete());
        assert!(chat.conversation().runs.is_empty());
        assert!(chat.draft().prompt.is_empty());
    });
    assert!(root.read_with(cx, |g, cx| replies(g, 0, cx).is_empty()));
    assert!(cx.debug_bounds("agent-unread").is_none());
    send(cx, "/history");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_input("form");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 0);
        assert!(!chat.conversation().archived);
        assert_eq!(chat.draft().prompt, "What changed?");
    });
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_some()
    );
}

#[gpui::test]
fn delete_requires_confirmation_and_preserves_other_conversation_ids(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "First");
    send(cx, "/new");
    send(cx, "Second");
    send(cx, "/history");
    click(cx, "picker-option-0");
    click(cx, "agent-conversation-actions");
    click(cx, "menu-0-row-1");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    assert!(cx.debug_bounds("dialog-panel").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 0);
        assert!(chat.conversation().busy());
    });
    click(cx, "agent-conversation-actions");
    click(cx, "menu-0-row-1");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_keystrokes("tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.history().len(), 1);
        assert!(!chat.history().contains_key(&0));
        assert_eq!(chat.active(), 1);
        assert_eq!(chat.conversation().name, "Second");
    });
    advance(cx);
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_none()
    );
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-1")
            .is_some()
    );
}

#[gpui::test]
fn working_keeps_the_thread_and_current_question_above_the_composer(cx: &mut TestAppContext) {
    let (_, _, cx) = workspace(cx);
    for (selector, question) in [
        ("agent-question-0", "Summarize this screen"),
        ("agent-question-1", "What happens on failure?"),
    ] {
        send(cx, question);
        let status = cx.debug_bounds("agent-working").unwrap();
        let messages = cx.debug_bounds("agent-messages").unwrap();
        let question = cx.debug_bounds(selector).unwrap();
        let thinking = cx.debug_bounds("agent-thinking").unwrap();
        let editor = cx.debug_bounds("chat-composer").unwrap();
        assert!(messages.contains(&thinking.center()));
        assert!(question.bottom() <= thinking.top());
        assert!(editor.contains(&status.center()));
        assert!(cx.debug_bounds("prompt-send").is_none());
        assert!(messages.contains(&question.center()));
        assert!(messages.bottom() <= editor.top());
        if selector == "agent-question-1" {
            assert!(cx.debug_bounds("agent-copy-0").is_some());
        }
        advance(cx);
        assert!(cx.debug_bounds("agent-thinking").is_none());
    }
}

#[gpui::test]
fn stopped_run_resumes_and_finishes_while_minimized(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review the payment form");
    assert!(cx.debug_bounds("agent-working").is_some());
    let editor = cx.debug_bounds("prompt-editor").unwrap();
    assert!(cx.debug_bounds("agent-working").unwrap().top() >= editor.bottom());
    assert!(cx.debug_bounds("prompt-stop").unwrap().top() >= editor.bottom());
    click(cx, "prompt-stop");
    assert!(cx.debug_bounds("agent-thinking").is_none());
    advance(cx);
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.conversation().runs[0].phase, Phase::Stopped);
        assert_ne!(chat.conversation().reply, ReplyState::Unread);
        assert!(!chat.conversation().busy());
    });
    click(cx, "agent-resume");
    assert!(cx.debug_bounds("agent-working").is_some());
    click(cx, "agent-minimize");
    advance(cx);
    assert!(cx.debug_bounds("agent-unread").is_some());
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
    assert!(cx.debug_bounds("prompt-send").is_some());
}

#[gpui::test]
fn background_tab_finishes_with_the_entity_at_send_time(cx: &mut TestAppContext) {
    let (root, chat, cx) = workspace(cx);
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
        assert!(chat.draft().prompt.is_empty());
        let run = &conversation.runs[0];
        assert_eq!(run.phase, Phase::Complete);
        assert_eq!(run.request.entity, Some("Design/Receipt"));
        assert!(run.output().contains("Show the invoice number."));
    });
    root.read_with(cx, |g, cx| {
        assert_eq!(unread(g, 0, cx).as_deref(), Some(prompt))
    });
    click(cx, "tree-item-reply-guest-checkout-0");
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_some()
    );
    assert!(cx.debug_bounds("agent-tab").is_some());
    assert!(cx.debug_bounds("agent-messages").is_some());
    root.read_with(cx, |g, cx| assert!(unread(g, 0, cx).is_none()));
}

#[gpui::test]
fn background_reply_stays_on_its_branch_after_viewing(cx: &mut TestAppContext) {
    let (root, chat, cx) = workspace(cx);
    let prompt = "Review this payment form";
    send(cx, prompt);
    click(cx, "tree-item-branch-saved-carts");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    root.read_with(cx, |g, cx| {
        assert_eq!(replies(g, 0, cx)[0].status, "Working")
    });
    let other_reply = root.read_with(cx, |g, cx| unread(g, 1, cx));
    advance(cx);
    root.read_with(cx, |g, cx| {
        assert_eq!(unread(g, 0, cx).as_deref(), Some(prompt));
        assert_eq!(unread(g, 1, cx), other_reply);
    });
    chat.read_with(cx, |chat, _| {
        let run = &chat.conversation().runs[0];
        assert_eq!(run.request.entity, Some("Design/Payment form"));
        assert!(run.output().contains("order total"));
    });
    click(cx, "tree-item-reply-guest-checkout-0");
    assert!(cx.debug_bounds("tree-item-reply-saved-carts-0").is_some());
    assert!(
        cx.debug_bounds("tree-item-reply-guest-checkout-0")
            .is_some()
    );
    assert!(cx.debug_bounds("agent-messages").is_some());
    root.read_with(cx, |g, cx| assert!(unread(g, 0, cx).is_none()));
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
    root.read_with(cx, |g, cx| assert!(unread(g, 0, cx).is_none()));
}

#[gpui::test]
fn escape_collapses_only_the_focused_agent_and_keeps_the_draft(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    click(cx, "prompt-editor");
    cx.simulate_input("Unsent question");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("agent-restore").is_some());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.draft().prompt, "Unsent question");
        assert!(chat.conversation().runs.is_empty());
    });
}

#[gpui::test]
fn closing_a_reply_keeps_the_chat_and_allows_future_notifications(cx: &mut TestAppContext) {
    let (root, chat, cx) = workspace(cx);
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
    assert!(root.read_with(cx, |g, cx| unread(g, 0, cx).is_some()));
    click(cx, close);
    assert!(cx.debug_bounds(row).is_none());
    assert!(cx.debug_bounds("agent-restore").is_some());
    chat.read_with(cx, |chat, _| assert_eq!(chat.conversation().runs.len(), 2));
}

#[gpui::test]
fn drafts_and_pending_attachments_follow_their_conversation(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review the form");
    send(cx, "/new");
    send(cx, "Review the receipt");
    advance(cx);
    click(cx, "tree-item-reply-guest-checkout-0");
    click(cx, "prompt-editor");
    cx.simulate_input("First follow-up");
    click(cx, "prompt-model");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("right");
    click(cx, "choose-model");
    click(cx, "prompt-model-1");
    cx.simulate_keystrokes("escape");
    click(cx, "prompt-attach");
    click(cx, "tree-item-reply-guest-checkout-1");
    cx.simulate_path_prompt_response(|_| {
        Some(vec![
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
        ])
    });
    cx.run_until_parked();
    chat.read_with(cx, |chat, _| {
        assert!(chat.draft().prompt.is_empty());
        assert!(chat.draft().files.is_empty());
        assert_eq!((chat.draft().model, chat.draft().effort), (1, 2));
    });
    click(cx, "prompt-editor");
    cx.simulate_input("Second draft");
    click(cx, "tree-item-reply-guest-checkout-0");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.draft().prompt, "First follow-up");
        assert_eq!(chat.draft().files[0].name, "Cargo.toml");
    });
    click(cx, "tree-item-reply-guest-checkout-1");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.draft().prompt, "Second draft");
        assert!(chat.draft().files.is_empty());
    });
    click(cx, "tree-item-reply-guest-checkout-0");
    click(cx, "prompt-send");
    click(cx, "tree-item-reply-guest-checkout-1");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 1);
        assert_eq!(chat.draft().prompt, "Second draft");
        let sent = &chat.history()[&0].runs[1].request;
        assert_eq!(sent.prompt, "First follow-up");
        assert_eq!(sent.files[0].name, "Cargo.toml");
    });
}

#[gpui::test]
fn compact_draft_stays_in_the_same_chat_when_the_reply_arrives(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review the form");
    click(cx, "prompt-editor");
    cx.simulate_input("Summarize the brief");
    advance(cx);
    click(cx, "prompt-send");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.history().len(), 1);
        assert_eq!(
            chat.conversation().runs[1].request.prompt,
            "Summarize the brief"
        );
    });
}

#[gpui::test]
fn compact_follow_up_queues_the_draft_in_the_current_chat(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "Review the form");
    click(cx, "prompt-editor");
    cx.simulate_input("What should I change?");
    let stop = cx.debug_bounds("prompt-stop").unwrap();
    let submit = cx.debug_bounds("prompt-send").unwrap();
    assert!(stop.right() <= submit.left());
    click(cx, "prompt-send");
    assert!(cx.debug_bounds("prompt-send").is_none());
    assert!(cx.debug_bounds("prompt-stop").is_some());
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.history().len(), 1);
        assert!(chat.conversation().busy());
        assert_eq!(
            chat.conversation().queue[0].request.prompt,
            "What should I change?"
        );
    });
}

#[gpui::test]
fn stopping_a_new_conversation_leaves_the_previous_run_working(cx: &mut TestAppContext) {
    let (root, chat, cx) = workspace(cx);
    send(cx, "Review the form");
    send(cx, "/new");
    click(cx, "tab-Receipt");
    send(cx, "Review the receipt");
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 1);
        assert_eq!(chat.history().len(), 2);
        for conversation in chat.history().values() {
            assert!(conversation.busy());
            assert!(!conversation.runs[0].elapsed.is_zero());
        }
    });
    click(cx, "prompt-stop");
    advance(cx);
    chat.read_with(cx, |chat, _| {
        assert!(
            chat.history()
                .values()
                .all(|conversation| !conversation.busy())
        );
        let first = &chat.history()[&0];
        assert!(first.complete());
        assert_eq!(first.reply, ReplyState::Unread);
        assert_eq!(first.runs[0].request.entity, Some("Design/Payment form"));
        assert!(first.runs[0].output().contains("order total"));
        let second = &chat.conversation().runs[0];
        assert_eq!(second.phase, Phase::Stopped);
        assert_eq!(second.request.entity, Some("Design/Receipt"));
        assert!(second.output().is_empty());
    });
    assert_eq!(
        root.read_with(cx, |g, cx| unread(g, 0, cx)).as_deref(),
        Some("Review the form")
    );
    click(cx, "tree-item-reply-guest-checkout-0");
    chat.read_with(cx, |chat, _| {
        assert_eq!(chat.active(), 0);
        assert_eq!(chat.conversation().reply, ReplyState::Seen);
    });
}

#[gpui::test]
fn switching_before_the_first_frame_still_finishes_the_request(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    chat.update(cx, |chat, cx| {
        chat.submit("Review the form", cx);
        chat.start_conversation();
    });
    advance(cx);
    chat.read_with(cx, |chat, _| {
        assert!(chat.history()[&0].complete());
        assert_eq!(chat.history()[&0].reply, ReplyState::Unread);
        assert!(chat.conversation().runs.is_empty());
    });
}

#[gpui::test]
fn closing_one_reply_keeps_other_conversations_on_the_same_branch(cx: &mut TestAppContext) {
    let (_, chat, cx) = workspace(cx);
    send(cx, "First");
    advance(cx);
    send(cx, "/new");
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
        assert_eq!(chat.history().len(), 2);
        assert_eq!(chat.conversation().name, "First");
    });
}
