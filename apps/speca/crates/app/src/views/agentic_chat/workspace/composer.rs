use super::{AgentEvent, AgentView, column, row};
use crate::views::agentic_chat::button;
use components::{
    Attachment, AttachmentFile, Button, ButtonSize, ButtonVariant, Icon, Prompt, UiText,
};
use gpui::{App, Div, Pixels, Window, div, prelude::*, px};

pub struct AgentPrompt<'a> {
    pub prompt: Prompt,
    pub working: bool,
    pub queue: Vec<&'a str>,
    pub can_send_next: bool,
    pub files: &'a [AttachmentFile],
}

impl AgentPrompt<'_> {
    pub(super) fn extra_height(&self) -> f32 {
        let files = if self.files.is_empty() { 0. } else { 70. };
        let queue = if self.queue.is_empty() { 0. } else { 90. };
        files + queue
    }
}

impl AgentView {
    pub fn prompt(
        &self,
        data: AgentPrompt,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let effort_width = if data.working { 290. } else { 250. };
        let mut prompt = data
            .prompt
            .compact(true)
            .show_effort(width >= px(effort_width));
        if data.working {
            prompt = prompt.progress(self.run_controls(false, window, cx));
        }
        column()
            .gap_0()
            .w_full()
            .when(!data.queue.is_empty(), |s| {
                s.child(self.queue(&data.queue, data.can_send_next))
            })
            .when(!data.files.is_empty(), |s| {
                s.child(
                    div()
                        .id("agent-files")
                        .debug_selector(|| "agent-files".into())
                        .mt(px(6.))
                        .px_3()
                        .max_h(px(64.))
                        .overflow_y_scroll()
                        .child(self.files(data.files, true)),
                )
            })
            .child(
                prompt
                    .render(self.theme, window, cx)
                    .debug_selector(|| "chat-composer".into()),
            )
    }

    pub(super) fn files(
        &self,
        files: &[AttachmentFile],
        removable: bool,
    ) -> impl IntoElement + use<> {
        Attachment::group("files")
            .flex_wrap()
            .children(files.iter().enumerate().map(|(index, file)| {
                let mut item = file
                    .chip(index)
                    .on_open(self.click(AgentEvent::OpenAttachment(file.clone())));
                if removable {
                    item = item.on_remove(self.click(AgentEvent::RemoveAttachment(index)));
                }
                item.render(self.theme).min_h(px(51.))
            }))
    }

    fn queue(&self, queue: &[&str], can_send_next: bool) -> Div {
        let t = self.theme;
        column()
            .gap_0()
            .px_3()
            .py_1()
            .border_b_1()
            .border_color(t.border)
            .meta_text()
            .child(
                row()
                    .justify_between()
                    .text_color(t.muted_foreground)
                    .child(format!("Queued ({})", queue.len()))
                    .child(
                        button("Send next")
                            .size(ButtonSize::ExtraSmall)
                            .variant(ButtonVariant::Ghost)
                            .disabled(!can_send_next)
                            .on_click(self.click(AgentEvent::SendNext))
                            .render(t)
                            .debug_selector(|| "send-queued".into()),
                    ),
            )
            .child(
                div()
                    .id("queue")
                    .max_h(px(52.))
                    .overflow_y_scroll()
                    .children(queue.iter().enumerate().map(|(i, prompt)| {
                        row()
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .child((*prompt).to_owned()),
                            )
                            .child(
                                Button::new(
                                    ("remove", i),
                                    format!("Remove queued message {}", i + 1),
                                )
                                .icon(Icon::Close)
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconExtraSmall)
                                .on_click(self.click(AgentEvent::RemoveQueued(i)))
                                .render(t)
                                .debug_selector(move || format!("remove-queued-{i}")),
                            )
                    })),
            )
    }
}
