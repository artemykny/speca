pub(crate) mod simulation;

use app::{
    WorkspaceScreen,
    models::chat::{Conversation, Query, ReplyState, Request, Run},
    views::agentic_chat::workspace::{self, Mode},
};
use gpui::{AnyElement, Context, Window, container_query, div, prelude::*, px};
use std::time::Duration;

pub(crate) use simulation::client;
pub const MODELS: [&str; 3] = ["GPT-6.3 Astra", "GPT-5.4 mini", "GPT-5.3-Codex"];
pub const EFFORTS: [&str; 4] = ["Low", "Medium", "High", "Ultra"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatState {
    Popup,
    Working,
    Wide,
    Tab,
    Minimized,
    Empty,
}

const SAMPLE_ENTITY: &str = "Design/Payment form";

pub(crate) fn init(g: &mut WorkspaceScreen, state: ChatState, cx: &mut Context<WorkspaceScreen>) {
    let mode = match state {
        ChatState::Wide => Mode::Wide,
        ChatState::Tab => Mode::Tab,
        ChatState::Minimized => Mode::Minimized,
        ChatState::Popup | ChatState::Working | ChatState::Empty => Mode::Popup,
    };
    g.session_mut().agent.detach(SAMPLE_ENTITY, mode);
    if state == ChatState::Empty {
        return;
    }
    let request = Request {
        prompt: "Summarize this screen".into(),
        entity: Some(SAMPLE_ENTITY),
        query: Query::Summary,
        effort: 1,
        ..Request::default()
    };
    let response = simulation::agent_summary(g, SAMPLE_ENTITY, cx);
    let mut conversation = Conversation::new("Checkout summary".into());
    conversation.runs.push(if state == ChatState::Working {
        Run::new(request, simulation::working(response))
    } else {
        Run::completed(request, response, Duration::from_secs(4))
    });
    g.session_mut().agent.restore(conversation, mode, cx);
}

pub(crate) fn seed_reply(
    g: &mut WorkspaceScreen,
    branch: usize,
    cx: &mut Context<WorkspaceScreen>,
) {
    let prompt = "Cart summary";
    let mut reply = Conversation::new(prompt.into());
    reply.runs.push(Run::completed(
        Request {
            prompt: prompt.into(),
            entity: Some("Product/Cart"),
            effort: 1,
            ..Request::default()
        },
        "The cart keeps items across visits and updates totals as quantities change.".into(),
        Duration::from_secs(4),
    ));
    reply.reply = ReplyState::Unread;
    g.session_for_mut(branch)
        .agent
        .restore(reply, Mode::Minimized, cx);
}

pub(crate) fn render(
    g: &WorkspaceScreen,
    _: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    workspace::mark_seen(g, cx);
    let root = cx.entity();
    container_query(move |size, _, cx| {
        root.update(cx, |g, cx| {
            let agent = workspace::overlay(g, size, px(0.)..size.width, cx)
                .unwrap_or_else(|| workspace::tab(cx));
            div().relative().size_full().child(agent)
        })
    })
    .into_any_element()
}
