use components::{
    AlertDialog, Badge, BadgeVariant, Button, ButtonVariant, Checkbox, Dialog, DialogAction, Icon,
    Input, OverlaySide, Popover, Progress, Sheet, Switch, Table, TableRow, Tabs, ToastKind,
};
use gpui::{AnyElement, Context, Div, FontWeight, Window, div, prelude::*, px};

use super::{
    Chat, Conversation, Panel, button, click, column,
    model::TOOLS,
    open, row,
    run::{PATCH, SOURCES, code},
};

fn format_count(value: u64) -> String {
    let mut digits = value.to_string();
    for index in (1..digits.len()).rev().skip(2).step_by(3) {
        digits.insert(index, ',');
    }
    digits
}

impl Chat {
    pub(super) fn panel(
        &self,
        panel: Panel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.theme;
        let dialog = |id, title: String| {
            Dialog::new(id, title).on_action(cx.listener(|chat, _, _, cx| {
                chat.panel = None;
                cx.notify();
            }))
        };
        let panel = match panel {
            Panel::Settings => {
                return dialog("settings", "Agent settings".into())
                    .description("Configure the next message in this local example.")
                    .body(self.settings(cx))
                    .footer(
                        Button::new("done", "Done")
                            .on_click(click(cx, |chat, _, _| chat.panel = None))
                            .render(t)
                            .debug_selector(|| "settings-done".into())
                            .w_full(),
                    )
                    .render(t, window, cx);
            }
            Panel::History => {
                return Sheet::new(
                    dialog("history", "Conversations".into())
                        .description("Choose a conversation or start a new one.")
                        .body(self.history(window, cx)),
                )
                .side(OverlaySide::Left)
                .show_header(false)
                .render(t, window, cx);
            }
            Panel::New | Panel::Restore(_) => {
                let (title, description) = if matches!(panel, Panel::New) {
                    (
                        "Start a new conversation?",
                        "This resets the active demo conversation.",
                    )
                } else {
                    (
                        "Restore this checkpoint?",
                        "Later messages and queued follow-ups will be removed from this demo.",
                    )
                };
                let confirm = Dialog::new("confirm", title)
                    .description(description)
                    .cancel("Cancel")
                    .confirm("Confirm")
                    .on_action(cx.listener(move |chat, action: &DialogAction, _, cx| {
                        if *action == DialogAction::Confirm {
                            if let Panel::Restore(index) = panel {
                                chat.conversation_mut().runs.truncate(index + 1);
                                chat.conversation_mut().queue.clear();
                                chat.edit = None;
                                chat.scroll.scroll_to_bottom();
                            } else {
                                let name = format!("New conversation {}", chat.history.len() - 2);
                                chat.history.insert(0, Conversation::new(name, None, ""));
                                chat.switch_to(0);
                            }
                            chat.notice("Conversation updated", ToastKind::Success, cx);
                        }
                        chat.panel = None;
                        cx.notify();
                    }));
                return AlertDialog::new(confirm).render(t, window, cx);
            }
            Panel::Source(index) => {
                let (name, path, text) = SOURCES[index];
                dialog("source-inspector", name.into())
                    .description(path)
                    .body(
                        div().px_6().pb_6().child(
                            div()
                                .border_l_2()
                                .border_color(t.primary.opacity(0.4))
                                .pl_4()
                                .line_height(px(28.))
                                .child(text),
                        ),
                    )
            }
            Panel::File(file) => dialog("metadata", file.name.clone())
                .description("Attached file metadata. File contents are not uploaded or read.")
                .body(
                    column()
                        .px_6()
                        .pb_6()
                        .gap_2()
                        .child(format!("Name: {}", file.name))
                        .child(format!("Size: {} bytes", format_count(file.size)))
                        .child(
                            Badge::new("Local attachment")
                                .variant(BadgeVariant::Outline)
                                .render(t)
                                .self_start(),
                        ),
                ),
            Panel::Artifact { run, tab } => dialog("artifact", "Navigation change".into())
                .description("Review the proposed artifact and simulated checks.")
                .body(self.artifact(run, tab, cx)),
        };
        Sheet::new(panel).render(t, window, cx)
    }

    pub(super) fn context(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let t = self.theme;
        let tokens = self
            .conversation()
            .runs
            .iter()
            .map(|run| {
                run.request.prompt.encode_utf16().count() + run.output().encode_utf16().count()
            })
            .sum::<usize>()
            .div_ceil(4);
        let trigger = button("Context")
            .popup_trigger()
            .variant(ButtonVariant::Ghost)
            .render(t)
            .debug_selector(|| "chat-context".into())
            .child(
                Badge::new(SOURCES.len().to_string())
                    .variant(BadgeVariant::Secondary)
                    .render(t)
                    .ml_1(),
            );
        let body = column()
            .gap_8()
            .child(
                div()
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("Conversation context"),
            )
            .child(
                column()
                    .child(
                        row()
                            .justify_between()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Estimated tokens"),
                            )
                            .child(
                                div()
                                    .text_color(t.muted_foreground)
                                    .child(format!("{} / 8,000", format_count(tokens as u64))),
                            ),
                    )
                    .child(
                        Progress::new("context", tokens as f32 / 80.)
                            .render(t)
                            .aria_label("Estimated tokens"),
                    ),
            )
            .child(column().gap_2().children(SOURCES.iter().enumerate().map(
                |(i, &(name, _, _))| {
                    button(name)
                        .variant(ButtonVariant::Ghost)
                        .icon(Icon::FileText)
                        .on_click(open(cx, Panel::Source(i)))
                        .render(t)
                        .debug_selector(move || format!("context-source-{i}"))
                        .pl_3()
                        .justify_start()
                },
            )));
        Popover::new("context-popover", trigger, body).render(t, window, cx)
    }

    fn settings(&self, cx: &Context<Self>) -> Div {
        let t = self.theme;
        let tools = column()
            .child("Available tools")
            .children(TOOLS.iter().enumerate().map(|(i, &(name, _, _))| {
                Checkbox::new(i, name, self.draft.tools[i])
                    .label_gap(12.)
                    .on_click(click(cx, move |chat, _, _| chat.draft.tools[i] ^= true))
                    .render(t)
            }));
        let option = |id: &'static str, label: &'static str, value: bool, toggle: fn(&mut Self)| {
            row()
                .gap_3()
                .child(
                    div()
                        .id(label)
                        .flex_1()
                        .cursor_pointer()
                        .on_click(click(cx, move |chat, _, _| toggle(chat)))
                        .child(label),
                )
                .child(
                    Switch::new(id, value)
                        .on_click(click(cx, move |chat, _, _| toggle(chat)))
                        .render(t)
                        .debug_selector(move || id.into())
                        .aria_label(label),
                )
        };
        column()
            .gap_6()
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(19.25))
            .child(tools)
            .child(option("require-approval", "Require plan approval", self.draft.require_approval, |chat| chat.draft.require_approval ^= true))
            .child(option("clarify", "Ask a clarification question", self.draft.clarify, |chat| chat.draft.clarify ^= true))
            .child(option("fail", "Simulate a tool failure", self.draft.fail, |chat| chat.draft.fail ^= true))
            .child(
                div()
                    .line_height(px(21.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(t.muted_foreground)
                    .child("When approval is off, the selected tools run after planning. A failed tool succeeds when retried."),
            )
    }

    pub(super) fn history(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let busy = self.conversation().busy();
        let query = self.search.to_lowercase();
        let history = column()
            .gap_5()
            .p_4()
            .h_full()
            .bg(t.sidebar)
            .child(
                row()
                    .px_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_lg()
                            .size(px(28.))
                            .bg(t.primary)
                            .child(Icon::Robot.render(16., t.primary_foreground)),
                    )
                    .child(
                        div()
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Speca"),
                    )
                    .child(div().flex_1())
                    .child(Badge::new("Demo").variant(BadgeVariant::Outline).render(t)),
            )
            .child(
                Button::new("new-conversation", "New conversation")
                    .variant(ButtonVariant::Outline)
                    .icon(Icon::Plus)
                    .disabled(busy)
                    .on_click(open(cx, Panel::New))
                    .render(t)
                    .pl_4()
                    .justify_start(),
            )
            .child(
                Input::new("find-conversation", self.search.clone())
                    .placeholder("Find a conversation…")
                    .on_change(cx.listener(|chat, text: &String, _, cx| {
                        chat.search.clone_from(text);
                        cx.notify();
                    }))
                    .render(t, window, cx)
                    .aria_label("Search conversations"),
            );
        let mut conversations = column()
            .id("conversation-list")
            .gap_1()
            .min_h_0()
            .flex_1()
            .overflow_y_scroll();
        let mut matches = 0;
        for (i, conversation) in self.history.iter().enumerate() {
            if !conversation.name.to_lowercase().contains(&query) {
                continue;
            }
            matches += 1;
            conversations = conversations.child(
                Button::new(i, conversation.name.clone())
                    .icon(Icon::ChatCircle)
                    .wrap(true)
                    .variant(if self.active == i {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .disabled(busy && self.active != i)
                    .on_click(click(cx, move |chat, _, _| {
                        if chat.active != i {
                            chat.switch_to(i);
                        }
                        chat.panel = None;
                    }))
                    .render(t)
                    .justify_start()
                    .pl_4()
                    .py_2(),
            );
        }
        history
            .child(conversations.when(matches == 0, |s| {
                s.child(div().px_2().text_color(t.muted_foreground).child("No matching conversations."))
            }))
            .child(
                column()
                    .border_t_1()
                    .border_color(t.border)
                    .pt_4()
                    .child(
                        div()
                            .text_color(t.muted_foreground)
                            .text_size(px(12.))
                            .line_height(px(19.5))
                            .child("Interactive example. Responses, sources, and tool results are simulated."),
                    )
                    .child(
                        button("Agent settings")
                            .icon(Icon::Gear)
                            .variant(ButtonVariant::Ghost)
                            .on_click(open(cx, Panel::Settings))
                            .render(t)
                            .pl_3()
                            .w_full()
                            .justify_start(),
                    ),
            )
    }

    fn artifact(&self, index: usize, tab: usize, cx: &Context<Self>) -> Div {
        let t = self.theme;
        let run = &self.conversation().runs[index];
        column()
            .gap_5()
            .px_6()
            .pb_6()
            .child(
                Tabs::new("artifact-tabs", &["Preview", "Changes", "Checks"], tab)
                    .on_select(cx.listener(move |chat, tab: &usize, _, cx| {
                        chat.panel = Some(Panel::Artifact {
                            run: index,
                            tab: *tab,
                        });
                        cx.notify();
                    }))
                    .render(t)
                    .self_start()
                    .mb_1()
                    .aria_label("Artifact view"),
            )
            .when_else(
                tab == 2,
                |s| {
                    let mut table = Table::new("checks", ["Simulated check", "Result"]);
                    for name in [
                        "Active branch visible",
                        "Keyboard focus preserved",
                        "Narrow layout fits",
                    ] {
                        let result = if run.request.tools[2] {
                            "Passed"
                        } else {
                            "Not requested"
                        };
                        table = table.row(
                            TableRow::new().cell(name).cell(
                                Badge::new(result)
                                    .variant(BadgeVariant::Secondary)
                                    .render(t),
                            ),
                        );
                    }
                    s.child(table.render(t))
                },
                |s| s.child(code(tab == 1, t)),
            )
            .child(
                row()
                    .flex_wrap()
                    .child(
                        Button::new(
                            "apply",
                            if run.applied {
                                "Applied locally"
                            } else {
                                "Apply demo draft"
                            },
                        )
                        .icon(Icon::CheckRegular)
                        .variant(ButtonVariant::Default)
                        .disabled(run.applied)
                        .on_click(click(cx, move |chat, _, cx| {
                            chat.conversation_mut().runs[index].applied = true;
                            chat.notice("Draft applied in this demo", ToastKind::Success, cx)
                        }))
                        .render(t)
                        .debug_selector(|| "apply-draft".into())
                        .pl_4(),
                    )
                    .child(
                        Button::new("download", "Download code")
                            .variant(ButtonVariant::Outline)
                            .icon(Icon::DownloadSimple)
                            .on_click(click(cx, |chat, _, cx| {
                                chat.save("navigation.tsx", PATCH.into(), cx)
                            }))
                            .render(t)
                            .pl_4(),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(t.muted_foreground)
                    .child("This action changes only the example state."),
            )
    }
}
