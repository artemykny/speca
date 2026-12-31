pub(crate) mod simulation;

use app::{
    WorkspaceScreen,
    models::chat::{AgentRole, Conversation, Query, ReplyState, Request, Run},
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
        Run::new(
            request,
            simulation::reply(response, Duration::from_secs(30)),
        )
    } else {
        Run::completed(request, response, Duration::from_secs(4))
    });
    g.session_mut().agent.restore(conversation, mode, cx);
}

pub(crate) fn after_restart(g: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    // The payment form isn't ready for review yet.
    g.sidebar.branches.update(cx, |branches, _| {
        let checkout = branches.local.get_mut(&0).unwrap();
        checkout.review = &[];
        checkout.waiting = &[];
    });
    let mut refresh = Conversation::new("Guest payment".into());
    refresh.role = AgentRole::Refresher;
    refresh.runs.push(interrupted(
        SAMPLE_ENTITY,
        "Update the payment form for guest checkout.",
        "Checkout now lets guests pay without an account.",
        "The proposed form makes sign-in optional. I checked that returning shoppers can still use their saved cards.",
    ));
    g.session_for_mut(0).agent.restore(refresh, Mode::Popup, cx);

    let mut explorer = Conversation::new("Cart quantities".into());
    explorer.runs.push(interrupted(
        "Product/Cart",
        "What happens to quantities when a shopper returns?",
        "The cart keeps quantities across visits.",
        "Adding the same variant increases the quantity on its existing line and updates the subtotal.",
    ));
    let agent = &mut g.session_for_mut(1).agent;
    agent.chat().update(cx, |chat, _| chat.start_conversation());
    agent.restore(explorer, Mode::Minimized, cx);
}

fn interrupted(entity: &'static str, prompt: &str, partial: &str, remaining: &str) -> Run {
    let request = Request {
        prompt: prompt.into(),
        entity: Some(entity),
        effort: 1,
        ..Request::default()
    };
    let elapsed = Duration::from_secs(4);
    let stream = simulation::reply(
        format!("{partial} {remaining}"),
        elapsed + Duration::from_secs(2),
    );
    Run::interrupted(request, partial.into(), elapsed, stream)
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
