use super::{AgentEvent, AgentView, COLUMN_INSET, COLUMN_WIDTH, column, row};
use crate::views::agentic_chat::button;
use components::{
    AttachmentFile, Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant, Empty, Icon, Message,
    MessageAlign, MessageScroller, Tooltip,
};
use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, Role, ScrollHandle, SharedString, Stateful, Window,
    div, prelude::*, px,
};

pub struct Subject {
    pub name: SharedString,
    pub kind: &'static str,
    pub icon: Icon,
    pub tint: Hsla,
    pub link: Option<(&'static str, String)>,
}

pub enum ReplyStatus {
    Working,
    Stopped {
        reason: &'static str,
        resume: Option<bool>,
    },
    Complete {
        source: Option<Subject>,
        elapsed_seconds: u64,
    },
}

pub struct Exchange<'a> {
    pub prompt: &'a str,
    pub files: &'a [AttachmentFile],
    pub output: &'a str,
    pub status: ReplyStatus,
}

#[derive(Default)]
pub struct Transcript<'a> {
    pub thread: usize,
    pub scroll: ScrollHandle,
    pub compact: bool,
    pub exchanges: Vec<Exchange<'a>>,
    pub empty: Option<Subject>,
    pub suggest: bool,
}

impl AgentView {
    pub fn conversation(
        &self,
        data: Transcript,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let compact = data.compact;
        let t = self.theme;
        let mut messages = MessageScroller::new("agent-transcript", &data.scroll)
            .label("Agent conversation")
            .show_jump_to_start(false)
            .padding(if compact { 12. } else { COLUMN_INSET })
            .padding_x(if compact { 18. } else { COLUMN_INSET })
            .max_content_width(COLUMN_WIDTH)
            .gap(26.)
            .follow(true);

        if data.exchanges.is_empty() {
            messages = messages.center_single_item(true).child(self.empty(
                compact,
                data.empty,
                data.suggest,
            ));
        }
        for (index, exchange) in data.exchanges.into_iter().enumerate() {
            let mut user = Message::new().align(MessageAlign::End).bubble(
                Bubble::new(exchange.prompt.to_owned())
                    .variant(BubbleVariant::Tinted)
                    .max_width_fraction(0.86),
            );
            if !exchange.files.is_empty() {
                user = user.child(self.files(exchange.files, false));
            }
            let pair = column().id(("agent-exchange", index)).gap(px(18.)).child(
                user.render(t)
                    .debug_selector(move || format!("agent-question-{index}")),
            );
            let mut reply = Message::new().inset(false).content_gap(8.).children(
                exchange
                    .output
                    .split("\n\n")
                    .filter(|text| !text.is_empty())
                    .map(|text| div().line_height(px(21.)).child(text.to_owned())),
            );

            match exchange.status {
                ReplyStatus::Working if exchange.output.is_empty() => {
                    reply = reply.child(
                        Message::activity("agent-thinking", "Thinking", t)
                            .debug_selector(|| "agent-thinking".into())
                            .line_height(px(21.)),
                    );
                }
                ReplyStatus::Working => {}
                ReplyStatus::Stopped { reason, resume } => {
                    reply = reply.footer(
                        footer()
                            .child(
                                div()
                                    .id(("agent-stopped", index))
                                    .debug_selector(move || format!("agent-stopped-{index}"))
                                    .role(Role::Status)
                                    .aria_label(reason)
                                    .min_w_0()
                                    .flex_1()
                                    .child(reason),
                            )
                            .when_some(resume, |s, enabled| s.child(self.resume_button(enabled))),
                    );
                }
                ReplyStatus::Complete {
                    source,
                    elapsed_seconds,
                } => {
                    let copy = window.with_element_namespace(("thread", data.thread), |window| {
                        Button::copy(
                            ("copy-reply", index),
                            "Copy reply",
                            exchange.output.to_owned(),
                            window,
                            cx,
                        )
                        .size(ButtonSize::IconSmall)
                        .icon_color(t.muted_foreground)
                        .render(t)
                        .mr(px(-5.))
                        .debug_selector(move || format!("agent-copy-{index}"))
                    });
                    reply = reply.footer(
                        footer()
                            .when_some(source, |s, source| {
                                s.child(self.source(source, index, window, cx))
                            })
                            .child(div().flex_1())
                            .child(Icon::Clock.render(12., t.muted_foreground))
                            .child(format!("{elapsed_seconds}s"))
                            .child(
                                Tooltip::new(("copy-tip", index), copy, "Copy reply")
                                    .render(t, window, cx),
                            ),
                    );
                }
            }
            messages = messages.child(pair.child(reply.render(t)));
        }
        messages
            .render(t, window, cx)
            .flex_1()
            .when(compact, |s| s.h_auto())
            .debug_selector(|| "agent-messages".into())
    }

    fn empty(&self, compact: bool, subject: Option<Subject>, suggest: bool) -> Div {
        let t = self.theme;
        let Some(Subject {
            name,
            kind,
            icon,
            tint,
            ..
        }) = subject
        else {
            return Empty::new("Select an entity to get started")
                .compact(compact)
                .render(t);
        };
        let mut empty = Empty::new(name.clone()).compact(compact);
        if !compact {
            empty = empty.media(icon.render(30., tint)).description(format!(
                "Ask about this {}’s brief and content.",
                kind.to_lowercase()
            ));
        }
        if suggest {
            empty = empty.content(
                button("Summarize")
                    .on_click(self.click(AgentEvent::Summarize(name)))
                    .render(t)
                    .debug_selector(|| "agent-suggest".into()),
            );
        }
        empty.render(t)
    }

    fn source(
        &self,
        subject: Subject,
        index: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let t = self.theme;
        let Subject {
            name,
            icon,
            tint,
            link,
            ..
        } = subject;
        let Some((path, label)) = link else {
            return row()
                .gap(px(5.))
                .min_w_0()
                .child(icon.render(14., tint))
                .child(div().truncate().child(name))
                .into_any_element();
        };
        let source = Button::new(("agent-source", index), name.clone())
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::ExtraSmall)
            .aria_label(format!("Open {name}"))
            .icon(icon)
            .icon_color(tint)
            .on_click(self.click(AgentEvent::OpenSource(path)))
            .render(t)
            .debug_selector(move || format!("agent-source-{index}"))
            .ml(px(-6.))
            .text_color(t.muted_foreground)
            .child(Icon::ArrowSquareOut.render(11., t.muted_foreground));
        Tooltip::new(("source-tip", index), source, format!("Open {label}"))
            .render(t, window, cx)
            .into_any_element()
    }
}

fn footer() -> Div {
    row()
        .w_full()
        .min_w_0()
        .gap(px(6.))
        .font_weight(FontWeight::NORMAL)
}
