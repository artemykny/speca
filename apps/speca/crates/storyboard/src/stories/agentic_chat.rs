mod model;
pub(super) mod workspace;

use components::{
    Attachment, Button, ButtonSize, ButtonVariant, Dialog, Empty, Icon, MessageScroller, Prompt,
    PromptAction, Theme, Toast, ToastKind, Toaster, Tooltip, UiText,
};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, FocusHandle, ScrollHandle, Task, Window,
    container_query, div, prelude::*, px,
};

use self::{
    model::{Action, Conversation, Phase, ReplyState, Request},
    workspace::Mode,
};
use super::{
    entity_view,
    prompt::{EFFORTS, File, MODELS, pick_files},
};
use crate::{
    Gallery,
    catalog::{Section, Story},
};

pub(super) const STORY: Story = Story::page(
    Section::Patterns,
    "Agentic chat",
    Icon::Chat,
    "Drag the title bar to move the popup. Resize from any edge or corner. Replies are simulated for the Payment form.",
    render,
)
.cases(&["Popup", "Working", "Wide", "Tab", "Minimized", "Empty"]);

const SAMPLE_ENTITY: &str = "Design/Payment form";

fn render(g: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    workspace::mark_seen(g, cx);
    g.story.state_with(cx, || match STORY.cases[g.story.case] {
        "Wide" => Mode::Wide,
        "Tab" => Mode::Tab,
        "Minimized" => Mode::Minimized,
        _ => Mode::Popup,
    });
    let gallery = cx.entity();
    container_query(move |size, _, cx| {
        gallery.update(cx, |g, cx| {
            let agent = workspace::overlay(g, size, px(0.)..size.width, cx)
                .unwrap_or_else(|| workspace::tab(g, cx));
            div().relative().size_full().child(agent)
        })
    })
    .into_any_element()
}

fn sample(g: &Gallery, cx: &mut Context<Gallery>) -> Conversation {
    let case = STORY.cases[g.story.case];
    if case == "Empty" {
        return Conversation::new("Workspace agent".into());
    }
    Conversation::sample(
        "Payment form",
        Request {
            prompt: "Summarize the payment form".into(),
            preview_reply: entity_view::agent_summary(g, SAMPLE_ENTITY, cx),
            ..Request::default()
        },
        case == "Working",
    )
}

struct Chat {
    workspace: Option<workspace::Workspace>,
    theme: Theme,
    history: Vec<Conversation>,
    active: usize,
    draft: Request,
    panel: Option<File>,
    focus: Option<FocusHandle>,
    scroll: ScrollHandle,
    clock: Option<Task<()>>,
    toaster: Option<Toaster>,
}

impl Default for Chat {
    fn default() -> Self {
        Self {
            workspace: None,
            theme: Theme::light(),
            history: Vec::new(),
            active: 0,
            draft: Request::default(),
            panel: None,
            focus: None,
            scroll: ScrollHandle::new(),
            clock: None,
            toaster: None,
        }
    }
}

fn row() -> Div {
    div().flex().items_center().gap_2()
}

fn column() -> Div {
    div().flex().flex_col().min_w_0().gap_3()
}

fn button(label: &'static str) -> Button {
    Button::new(label, label)
        .size(ButtonSize::Small)
        .variant(ButtonVariant::Outline)
}

fn click(
    cx: &Context<Chat>,
    update: impl Fn(&mut Chat, &mut Window, &mut Context<Chat>) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |chat, _, window, cx| {
        update(chat, window, cx);
        cx.notify();
    })
}

impl Chat {
    fn conversation(&self) -> &Conversation {
        &self.history[self.active]
    }

    fn conversation_mut(&mut self) -> &mut Conversation {
        &mut self.history[self.active]
    }

    fn switch_to(&mut self, index: usize) {
        self.clock = None;
        self.active = index;
        self.draft.prompt.clear();
        self.draft.files.clear();
        self.panel = None;
        self.scroll = ScrollHandle::new();
    }

    fn notice(&self, message: &'static str, kind: ToastKind, cx: &mut Context<Self>) {
        if let Some(toaster) = &self.toaster {
            toaster.add(Toast::new(message).kind(kind), cx);
        }
    }

    fn update_sidebar(&self, cx: &mut Context<Self>) {
        if self.conversation().reply != ReplyState::Hidden {
            self.workspace.as_ref().unwrap().refresh_sidebar(cx);
        }
    }

    fn apply(&mut self, action: Action, cx: &mut Context<Self>) {
        self.clock = None;
        let Some(run) = self.conversation_mut().runs.last_mut() else {
            return;
        };
        let previous = run.phase;
        run.apply(action);
        if run.phase == previous {
            return;
        }
        if run.phase == Phase::Complete {
            self.conversation_mut().reply = if self.workspace.as_ref().unwrap().reply_unseen(cx) {
                ReplyState::Unread
            } else {
                ReplyState::Seen
            };
        }
        self.update_sidebar(cx);
    }

    fn schedule_tick(&mut self, cx: &mut Context<Self>) {
        if self.clock.is_some() {
            return;
        }
        let Some(run) = self
            .conversation()
            .runs
            .last()
            .filter(|run| run.phase.running())
        else {
            return;
        };
        let delay = run.delay();
        let start = cx.background_executor().now();
        self.clock = Some(cx.spawn(async move |chat, cx| {
            cx.background_executor().timer(delay).await;
            _ = chat.update(cx, |chat, cx| {
                chat.apply(Action::Tick(cx.background_executor().now() - start), cx);
                if chat.conversation().busy() {
                    // A change of tab or branch must not stop the run.
                    chat.schedule_tick(cx);
                }
                cx.notify();
            });
        }));
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        if self.draft.prompt.trim().is_empty() {
            return;
        }
        let request = Request {
            preview_reply: self.workspace.as_ref().unwrap().reply(cx),
            prompt: self.draft.prompt.trim().into(),
            files: std::mem::take(&mut self.draft.files),
            model: self.draft.model,
            effort: self.draft.effort,
        };
        if self.conversation().runs.is_empty() {
            self.conversation_mut().name = request
                .prompt
                .lines()
                .next()
                .unwrap_or_default()
                .chars()
                .take(48)
                .collect();
        }
        let queued = self.conversation().busy();
        self.conversation_mut().send(request);
        self.update_sidebar(cx);
        self.draft.prompt.clear();
        if queued {
            self.notice("Follow-up added to the queue", ToastKind::Info, cx);
        } else {
            self.scroll.scroll_to_bottom();
        }
    }

    fn files(
        &self,
        files: &[File],
        removable: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        Attachment::group("files")
            .flex_wrap()
            .children(files.iter().enumerate().map(|(index, file)| {
                let file = file.clone();
                let mut item = file
                    .chip(index)
                    .on_open(click(cx, move |chat, _, _| chat.panel = Some(file.clone())));
                if removable {
                    item = item.on_remove(click(cx, move |chat, _, _| {
                        chat.draft.files.remove(index);
                    }));
                }
                item.render(self.theme).min_h(px(51.))
            }))
    }

    fn queue(&self, cx: &Context<Self>) -> Div {
        let t = self.theme;
        let conversation = self.conversation();
        column()
            .gap_0()
            .px_3()
            .py_1()
            .border_t_1()
            .border_color(t.border)
            .meta_text()
            .child(
                row()
                    .justify_between()
                    .text_color(t.muted_foreground)
                    .child(format!("Queued ({})", conversation.queue.len()))
                    .child(
                        button("Send next")
                            .size(ButtonSize::ExtraSmall)
                            .variant(ButtonVariant::Ghost)
                            .disabled(!conversation.last_run_complete())
                            .on_click(click(cx, |chat, _, cx| {
                                chat.conversation_mut().send_queued();
                                chat.update_sidebar(cx);
                                chat.scroll.scroll_to_bottom();
                            }))
                            .render(t)
                            .debug_selector(|| "send-queued".into()),
                    ),
            )
            .child(
                div()
                    .id("queue")
                    .max_h(px(52.))
                    .overflow_y_scroll()
                    .children(conversation.queue.iter().enumerate().map(|(i, request)| {
                        row()
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .child(request.prompt.clone()),
                            )
                            .child(
                                Button::new(
                                    ("remove", i),
                                    format!("Remove queued message {}", i + 1),
                                )
                                .icon(Icon::Close)
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconExtraSmall)
                                .on_click(click(cx, move |chat, _, cx| {
                                    chat.conversation_mut().queue.remove(i);
                                    chat.update_sidebar(cx);
                                }))
                                .render(t)
                                .debug_selector(move || format!("remove-queued-{i}")),
                            )
                    })),
            )
    }

    fn prompt(&self, cx: &Context<Self>) -> Prompt {
        Prompt::new("composer", self.draft.prompt.clone(), MODELS)
            .model(self.draft.model)
            .effort(EFFORTS, self.draft.effort)
            .running(self.conversation().busy())
            .focus_handle(self.focus.as_ref().unwrap())
            .on_action(cx.listener(|chat, action: &PromptAction, _, cx| {
                match action {
                    PromptAction::Edit(text) => chat.draft.prompt.clone_from(text),
                    PromptAction::SelectModel(model) => chat.draft.model = *model,
                    PromptAction::SelectEffort(effort) => chat.draft.effort = *effort,
                    PromptAction::Submit => chat.send(cx),
                    PromptAction::Stop => chat.apply(Action::Stop, cx),
                    PromptAction::Attach => pick_files(cx, |chat, result, cx| match result {
                        Ok(files) => chat.draft.files.extend(files),
                        Err(error) => chat.notice(error, ToastKind::Error, cx),
                    }),
                }
                cx.notify();
            }))
    }
}

impl Render for Chat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.schedule_tick(cx);
        let toaster = Toaster::new("chat-notices", window, cx);
        self.toaster = Some(toaster.clone());
        self.workspace_view(self.workspace.as_ref().unwrap(), window, cx)
            .child(toaster.render(self.theme, window, cx))
            .when_some(self.panel.as_ref(), |s, file| {
                s.child(
                    Dialog::new("metadata", file.name.clone())
                        .description(format!(
                            "Local attachment · {} bytes. This preview uses only the file name and size.",
                            file.size
                        ))
                        .on_action(cx.listener(|chat, _, _, cx| {
                            chat.panel = None;
                            cx.notify();
                        }))
                        .render(self.theme, window, cx),
                )
            })
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{catalog::StoryState, stories::left_sidebar::click, tests::focus_story};
    use gpui::{TestAppContext, size};
    use std::time::Duration;

    #[gpui::test]
    fn cases_use_the_workspace_agent_and_reset_the_conversation(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(980.), px(640.)));
        for (case, selector) in [
            "agent-popup",
            "agent-working",
            "agent-wide",
            "agent-tab",
            "agent-restore",
            "agent-popup",
        ]
        .into_iter()
        .enumerate()
        {
            gallery.update(cx, |g, cx| {
                g.story = StoryState::new(&STORY, case);
                cx.notify();
            });
            cx.run_until_parked();
            assert!(cx.debug_bounds(selector).is_some(), "{}", STORY.cases[case]);
        }
        assert!(cx.debug_bounds("agent-messages").is_none());
        click(cx, "agent-expand");
        click(cx, "agent-open-tab");
        click(cx, "agent-dock");
        assert!(cx.debug_bounds("agent-popup").is_some());
        assert!(cx.debug_bounds("agent-messages").is_none());
    }

    #[gpui::test]
    fn composer_keeps_model_effort_and_queued_follow_ups(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1080.), px(780.)));
        cx.run_until_parked();
        let chat = gallery.update(cx, |g, cx| g.story.state::<Chat>(cx));
        click(cx, "agent-expand");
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
            assert_eq!(conversation.queue[0].prompt, "What happens on failure?");
            assert!(chat.draft.prompt.is_empty());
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
}
