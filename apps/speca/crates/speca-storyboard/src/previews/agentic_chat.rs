use super::prompt::{EFFORTS, MODELS};
use super::{Host, entity_view::PAYMENT, left_sidebar::BRANCH, placeholder};
use app::{
    entities::kind_icon,
    views::agentic_chat::commands::{ATTACH, DEPENDENCIES, NEW, SUMMARIZE, TAB},
    views::agentic_chat::workspace::{
        AgentHeader, AgentPrompt, AgentView, ChatSlots, Exchange, Mode, PanelLayout, ReplyStatus,
        Sizing, Subject, Transcript,
    },
};
use components::{AttachmentFile, Icon, Prompt, Theme, UiText};
use gpui::{AnyElement, App, Context, ScrollHandle, Window, container_query, div, prelude::*, px};

fn header() -> AgentHeader {
    AgentHeader::new("Checkout summary", BRANCH)
}

fn transcript(t: Theme, case: usize, compact: bool, scroll: ScrollHandle) -> Transcript<'static> {
    let (icon, tint) = kind_icon("Screen", t);
    let subject = Subject {
        name: PAYMENT.into(),
        kind: "Screen",
        icon,
        tint,
        link: None,
    };
    let mut transcript = Transcript {
        compact,
        scroll,
        ..Transcript::default()
    };
    let (output, status) = match case {
        1 => ("", ReplyStatus::Working),
        2 => (
            "Shoppers can review the total and pay by card without leaving checkout.",
            ReplyStatus::Stopped {
                reason: "Explorer stopped on exit",
                resume: Some(true),
            },
        ),
        3 => {
            transcript.empty = Some(subject);
            transcript.suggest = true;
            return transcript;
        }
        _ => (
            "Let shoppers check the final amount and pay by card without leaving checkout.\n\nShow the order total alongside the saved card. Let shoppers use a different card without replacing their default.",
            ReplyStatus::Complete {
                source: Some(subject),
                elapsed_seconds: 4,
            },
        ),
    };
    transcript.exchanges.push(Exchange {
        prompt: "Summarize this screen",
        files: &[],
        output,
        status,
    });
    transcript
}

fn composer(case: usize, files: &[AttachmentFile]) -> AgentPrompt<'_> {
    let text = match case {
        3 => "Check the billing address against the design.",
        4 => "/",
        _ => "",
    };
    let prompt = Prompt::new("composer", text, MODELS).effort(EFFORTS, 1);
    AgentPrompt {
        prompt: if case == 1 {
            prompt
        } else {
            prompt.placeholder("Ask a follow-up…")
        },
        queue: if case == 2 {
            vec![
                "What happens if the payment fails?",
                "Which fields are required?",
            ]
        } else {
            vec![]
        },
        working: case == 1,
        can_send_next: true,
        files,
    }
}

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let mode = [Mode::Popup, Mode::Wide, Mode::Tab][host.case()];
    panel(host, mode, 0, cx)
}

pub fn scenario<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let conversation = [3, 1, 2, 0][host.case()];
    panel(host, Mode::Tab, conversation, cx)
}

fn panel<H: Host>(host: &H, mode: Mode, conversation: usize, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let structure = host.structure();
    let sizing = host.state::<Sizing>(cx);
    let scroll = host.state::<ScrollHandle>(cx).read(cx).clone();
    let owner = cx.entity_id();
    container_query(move |size, window, cx| {
        let view = AgentView::new(t);
        let layout = PanelLayout::new(mode, size, sizing, owner);
        let slots = if structure {
            ChatSlots::new(
                placeholder("Conversation", Icon::Chat, t)
                    .id("agent-transcript")
                    .flex_1()
                    .when(mode == Mode::Popup, |s| s.h(px(211.))),
                placeholder("Agent prompt", Icon::ArrowUp, t).h(px(86.)),
            )
        } else {
            ChatSlots::new(
                view.conversation(
                    transcript(t, conversation, mode == Mode::Popup, scroll),
                    window,
                    cx,
                ),
                view.prompt(
                    composer(usize::from(conversation == 1), &[]),
                    layout.width(cx),
                    window,
                    cx,
                ),
            )
        };
        let mut header = header();
        header.working = conversation == 1;
        div()
            .relative()
            .size_full()
            .child(view.panel(&layout, header, Some(slots), window, cx))
    })
    .into_any_element()
}

pub fn conversation<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let scroll = host.state::<ScrollHandle>(cx).read(cx).clone();
    div()
        .size_full()
        .flex()
        .flex_col()
        .ui_text()
        .child(AgentView::new(t).conversation(
            transcript(t, host.case(), false, scroll),
            window,
            cx,
        ))
        .into_any_element()
}

pub fn prompt<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let case = host.case();
    let files = if case == 3 {
        vec![
            AttachmentFile {
                name: "checkout.md".into(),
                size: 1892,
            },
            AttachmentFile {
                name: "billing-address.png".into(),
                size: 84117,
            },
        ]
    } else {
        vec![]
    };
    container_query(move |size, window, cx| {
        let width = size.width.min(px(PanelLayout::POPUP_WIDTH));
        let prompt = AgentView::new(t).prompt(composer(case, &files), width, window, cx);
        let menu = (case == 4).then(|| {
            Prompt::command_menu(&[SUMMARIZE, DEPENDENCIES, NEW, ATTACH, TAB], 0, width, t)
        });
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .ui_text()
            .child(
                div()
                    .w(width)
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(menu)
                    .child(prompt.flex_none()),
            )
    })
    .into_any_element()
}

pub fn minimized(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    AgentView::new(t)
        .launcher(px(0.), window, cx)
        .into_any_element()
}

pub fn bar<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let mut header = header();
    match host.case() {
        1 => return minimized(t, window, cx),
        2 => header.unread = true,
        3 => header.working = true,
        _ => {}
    }
    let sizing = host.state::<Sizing>(cx);
    let owner = cx.entity_id();
    container_query(move |size, window, cx| {
        let layout = PanelLayout::new(Mode::Minimized, size, sizing, owner);
        div()
            .relative()
            .size_full()
            .child(AgentView::new(t).panel(&layout, header, None, window, cx))
    })
    .into_any_element()
}
