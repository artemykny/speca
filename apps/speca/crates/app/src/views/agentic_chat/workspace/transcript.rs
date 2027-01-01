use super::{
    Button, ButtonSize, ButtonVariant, COLUMN_INSET, COLUMN_WIDTH, Chat, Icon, Mode, Phase,
    Tooltip, Workspace, click, column, row, window_layout,
};
use crate::{
    models::chat::{AgentRole, Run},
    views::agentic_chat::button,
};
use components::{Bubble, BubbleVariant, Empty, Message, MessageAlign, MessageScroller};
use gpui::{AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};

impl Chat {
    pub(super) fn workspace_messages(
        &self,
        workspace: &Workspace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let compact = workspace.mode == Mode::Popup;
        let t = self.theme;
        let mut messages = MessageScroller::new("agent-transcript", &self.scroll)
            .label("Agent conversation")
            .show_jump_to_start(false)
            .padding(if compact { 12. } else { COLUMN_INSET })
            .padding_x(if compact { 18. } else { COLUMN_INSET })
            .max_content_width(COLUMN_WIDTH)
            .gap(26.)
            .follow(true);
        let runs = &self.conversation().runs;
        if runs.is_empty() {
            messages = messages
                .center_single_item(true)
                .child(self.empty(workspace, cx));
        }
        for (index, run) in runs.iter().enumerate() {
            let mut user = Message::new().align(MessageAlign::End).bubble(
                Bubble::new(run.request.prompt.clone())
                    .variant(BubbleVariant::Tinted)
                    .max_width_fraction(0.86),
            );
            if !run.request.files.is_empty() {
                user = user.child(self.files(&run.request.files, false, cx));
            }
            let exchange = column().id(("agent-exchange", index)).gap(px(18.)).child(
                user.render(t)
                    .debug_selector(move || format!("agent-question-{index}")),
            );
            let mut reply = Message::new().inset(false).content_gap(8.).children(
                run.output()
                    .split("\n\n")
                    .filter(|text| !text.is_empty())
                    .map(|text| div().line_height(px(21.)).child(text.to_owned())),
            );
            if !run.phase.running() {
                reply = reply.footer(self.reply_footer(workspace, index, run, window, cx));
            } else if run.output().is_empty() {
                reply = reply.child(
                    Message::activity("agent-thinking", "Thinking", t)
                        .debug_selector(|| "agent-thinking".into())
                        .line_height(px(21.)),
                );
            }
            messages = messages.child(exchange.child(reply.render(t)));
        }
        messages
            .render(t, window, cx)
            .flex_1()
            .debug_selector(|| "agent-messages".into())
    }

    fn empty(&self, workspace: &Workspace, cx: &Context<Self>) -> Div {
        let t = self.theme;
        let compact = workspace.mode == Mode::Popup;
        let Some(path) = workspace.path else {
            return Empty::new("Select an entity to get started")
                .compact(compact)
                .render(t);
        };
        let name = workspace.catalog.label(path);
        let kind = workspace.catalog.kind(workspace.catalog.key(path));
        let (icon, tint) = workspace.catalog.icon(kind, t);
        let mut empty = Empty::new(name.clone()).compact(compact);
        if !compact {
            empty = empty.media(icon.render(30., tint)).description(format!(
                "Ask about this {}’s brief and content.",
                kind.to_lowercase()
            ));
        }
        if self.draft.prompt.trim().is_empty() {
            empty = empty.content(
                button("Summarize")
                    .on_click(click(cx, move |chat, window, cx| {
                        chat.draft.prompt = format!("Summarize {name}");
                        window.focus(&chat.focus, cx);
                    }))
                    .render(t)
                    .debug_selector(|| "agent-suggest".into()),
            );
        }
        empty.render(t)
    }

    fn reply_footer(
        &self,
        workspace: &Workspace,
        index: usize,
        run: &Run,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let footer = row()
            .w_full()
            .min_w_0()
            .gap(px(6.))
            .font_weight(FontWeight::NORMAL);
        if run.phase.resumable() {
            let latest = index + 1 == self.conversation().runs.len();
            let reason = match run.phase {
                _ if latest && !self.can_resume() => "Activate the branch to resume this refresh.",
                Phase::Interrupted => match self.conversation().role {
                    AgentRole::Explorer => "Explorer stopped on exit",
                    AgentRole::Refresher => "Refresher stopped on exit",
                },
                _ => run.phase.status(),
            };
            return footer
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
                .when(latest, |s| s.child(self.resume_button(cx)));
        }
        let copy = window.with_element_namespace(("thread", self.active), |window| {
            Button::copy(
                ("copy-reply", index),
                "Copy reply",
                run.output().to_owned(),
                window,
                cx,
            )
            .size(ButtonSize::IconSmall)
            .icon_color(t.muted_foreground)
            .render(t)
            .mr(px(-5.))
            .debug_selector(move || format!("agent-copy-{index}"))
        });
        footer
            .when_some(run.request.entity, |s, path| {
                s.child(self.source(workspace, path, index, window, cx))
            })
            .child(div().flex_1())
            .child(Icon::Clock.render(12., t.muted_foreground))
            .child(format!("{}s", run.elapsed.as_secs()))
            .child(Tooltip::new(("copy-tip", index), copy, "Copy reply").render(t, window, cx))
    }

    fn source(
        &self,
        workspace: &Workspace,
        path: &'static str,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.theme;
        let name = workspace.catalog.label(path);
        let (icon, tint) = workspace
            .catalog
            .icon(workspace.catalog.kind(workspace.catalog.key(path)), t);
        if workspace.standalone {
            return row()
                .gap(px(5.))
                .min_w_0()
                .child(icon.render(14., tint))
                .child(div().truncate().child(name))
                .into_any_element();
        }
        let source = Button::new(("agent-source", index), name.clone())
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::ExtraSmall)
            .aria_label(format!("Open {name}"))
            .icon(icon)
            .icon_color(tint)
            .on_click(click(cx, move |chat, _, cx| {
                let workspace = chat.workspace.as_ref().unwrap();
                if workspace.mode == Mode::Wide {
                    workspace.show(Mode::Popup, cx);
                }
                let _ = workspace
                    .root
                    .update(cx, |g, cx| window_layout::open_file(g, path, cx));
            }))
            .render(t)
            .debug_selector(move || format!("agent-source-{index}"))
            .ml(px(-6.))
            .text_color(t.muted_foreground)
            .child(Icon::ArrowSquareOut.render(11., t.muted_foreground));
        Tooltip::new(
            ("source-tip", index),
            source,
            format!("Open {}", workspace.catalog.display_path(path)),
        )
        .render(t, window, cx)
        .into_any_element()
    }
}
