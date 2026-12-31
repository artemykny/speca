mod commands;
mod stream;
pub mod workspace;

use std::{
    collections::{BTreeMap, HashMap},
    rc::Rc,
};

use components::{
    AlertDialog, Attachment, AttachmentFile, Button, ButtonSize, ButtonVariant, Dialog,
    DialogAction, Icon, Prompt, PromptAction, Theme, Toast, ToastKind, Toaster, Tooltip, UiText,
    pick_files,
};
use gpui::{
    App, ClickEvent, Context, Div, Entity, FocusHandle, ScrollHandle, Task, Window, div,
    prelude::*, px,
};

use self::workspace::Mode;
use crate::models::chat::{Action, Conversation, Phase, Query, ReplyState, Request, Run};
pub use crate::prompt::{ChatClient, ChatConfig, ResponseStream, Update};

pub struct Agent {
    chat: Entity<Chat>,
    mode: Mode,
    sizing: Entity<workspace::Sizing>,
    detached_path: Option<&'static str>,
}

impl Agent {
    pub(crate) fn new(client: Option<Rc<dyn ChatClient>>, cx: &mut App) -> Self {
        Self {
            chat: cx.new(|cx| Chat::new(client, cx)),
            mode: Mode::default(),
            sizing: cx.new(|_| workspace::Sizing::default()),
            detached_path: None,
        }
    }

    pub fn chat(&self) -> Entity<Chat> {
        self.chat.clone()
    }

    pub fn detach(&mut self, path: &'static str, mode: Mode) {
        self.detached_path = Some(path);
        self.mode = mode;
    }

    pub fn restore(&mut self, conversation: Conversation, mode: Mode, cx: &mut App) {
        self.mode = mode;
        self.chat.update(cx, |chat, cx| {
            chat.tasks.remove(&chat.active);
            *chat.conversation_mut() = conversation;
            cx.notify();
        });
    }
}

enum Panel {
    Attachment(AttachmentFile),
    History,
    Delete,
}

pub struct Chat {
    client: Option<Rc<dyn ChatClient>>,
    config: ChatConfig,
    workspace: Option<workspace::Workspace>,
    theme: Theme,
    // Sidebar rows, pending file pickers and background replies all use stable IDs.
    history: BTreeMap<usize, Conversation>,
    next_id: usize,
    active: usize,
    draft: Request,
    panel: Option<Panel>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    tasks: HashMap<usize, Task<()>>,
    toaster: Option<Toaster>,
}

impl Chat {
    fn new(client: Option<Rc<dyn ChatClient>>, cx: &mut Context<Self>) -> Self {
        let config = client
            .as_ref()
            .map(|client| client.config())
            .unwrap_or_default();
        let draft = Request {
            effort: config.default_effort,
            ..Request::default()
        };
        let conversation = Conversation::new("Workspace agent".into());
        Self {
            workspace: None,
            theme: Theme::light(),
            history: BTreeMap::from([(0, conversation)]),
            next_id: 1,
            active: 0,
            draft,
            client,
            config,
            panel: None,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            scroll: ScrollHandle::new(),
            tasks: HashMap::new(),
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
    pub fn history(&self) -> &BTreeMap<usize, Conversation> {
        &self.history
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn draft(&self) -> &Request {
        &self.draft
    }

    pub fn entity_path(&self) -> Option<&'static str> {
        self.workspace.as_ref()?.path
    }

    pub fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    pub fn conversation(&self) -> &Conversation {
        &self.history[&self.active]
    }

    fn conversation_mut(&mut self) -> &mut Conversation {
        self.history.get_mut(&self.active).unwrap()
    }

    fn open_conversations(&self) -> impl DoubleEndedIterator<Item = (usize, &Conversation)> {
        self.history
            .iter()
            .filter_map(|(&id, chat)| (!chat.archived).then_some((id, chat)))
    }

    fn switch_to(&mut self, index: usize) {
        if self.active == index || !self.history.contains_key(&index) {
            return;
        }
        self.history
            .get_mut(&self.active)
            .unwrap()
            .swap_draft(&mut self.draft);
        self.active = index;
        let next = self.history.get_mut(&index).unwrap();
        next.archived = false;
        next.swap_draft(&mut self.draft);
        self.panel = None;
        self.scroll = ScrollHandle::new();
    }

    fn notice(
        &self,
        message: impl Into<gpui::SharedString>,
        kind: ToastKind,
        cx: &mut Context<Self>,
    ) {
        if let Some(toaster) = &self.toaster {
            toaster.add(Toast::new(message).kind(kind), cx);
        }
    }

    fn update_sidebar(&self, cx: &mut Context<Self>) {
        self.workspace.as_ref().unwrap().refresh_sidebar(cx);
    }

    pub fn start_conversation(&mut self) {
        let id = self.next_id;
        self.next_id += 1;
        self.history
            .insert(id, Conversation::new("Workspace agent".into()));
        self.switch_to(id);
    }

    fn leave_conversation(&mut self) -> usize {
        let current = self.active;
        let next = self
            .open_conversations()
            .rev()
            .map(|(id, _)| id)
            .find(|&id| id != current);
        if let Some(id) = next {
            self.switch_to(id);
        } else {
            self.start_conversation();
        }
        current
    }

    fn archive_conversation(&mut self, cx: &mut Context<Self>) {
        let id = self.leave_conversation();
        self.history.get_mut(&id).unwrap().archived = true;
        self.update_sidebar(cx);
    }

    fn delete_conversation(&mut self, cx: &mut Context<Self>) {
        let id = self.leave_conversation();
        self.tasks.remove(&id);
        self.history.remove(&id);
        self.update_sidebar(cx);
    }

    pub fn submit(&mut self, prompt: &str, cx: &mut Context<Self>) {
        self.draft.prompt = prompt.into();
        self.send_query(Query::Message, cx);
        cx.notify();
    }

    fn send_query(&mut self, query: Query, cx: &mut Context<Self>) {
        if self.draft.prompt.trim().is_empty() {
            return;
        }
        let (Some(client), Some(workspace)) = (&self.client, &self.workspace) else {
            return;
        };
        self.draft.entity = workspace.path;
        self.draft.query = query;
        self.draft.prompt = self.draft.prompt.trim().into();
        let Some(stream) = workspace.prepare(client.as_ref(), &self.draft, cx) else {
            return;
        };
        let request = std::mem::take(&mut self.draft);
        self.draft.model = request.model;
        self.draft.effort = request.effort;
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
        let queued = self.conversation().queues_follow_ups();
        self.conversation_mut().send(Run::new(request, stream));
        self.receive_next(cx);
        self.update_sidebar(cx);
        if !queued {
            self.scroll.scroll_to_bottom();
        }
    }

    fn files(
        &self,
        files: &[AttachmentFile],
        removable: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        Attachment::group("files")
            .flex_wrap()
            .children(files.iter().enumerate().map(|(index, file)| {
                let file = file.clone();
                let mut item = file.chip(index).on_open(click(cx, move |chat, _, _| {
                    chat.panel = Some(Panel::Attachment(file.clone()))
                }));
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
            .border_b_1()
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
                                chat.receive_next(cx);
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
                    .children(conversation.queue.iter().enumerate().map(|(i, run)| {
                        row()
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .child(run.request.prompt.clone()),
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

    fn attach(&self, cx: &mut Context<Self>) {
        let index = self.active;
        pick_files(cx, move |chat, result, cx| match result {
            Ok(files) if index == chat.active => chat.draft.files.extend(files),
            Ok(files) => {
                if let Some(conversation) = chat.history.get_mut(&index) {
                    conversation.draft_files.extend(files);
                }
            }
            Err(error) => chat.notice(error, ToastKind::Error, cx),
        });
    }

    fn prompt(&self, cx: &Context<Self>) -> Prompt {
        Prompt::new(
            ("composer", self.active),
            self.draft.prompt.clone(),
            self.config.models.iter().copied(),
        )
        .disabled(self.client.is_none())
        .model(self.draft.model)
        .effort(self.config.efforts.iter().copied(), self.draft.effort)
        .focus_handle(&self.focus)
        .on_action(cx.listener(move |chat, action: &PromptAction, _, cx| {
            match action {
                PromptAction::Edit(text) => chat.draft.prompt.clone_from(text),
                PromptAction::SelectModel(model) => chat.draft.model = *model,
                PromptAction::SelectEffort(effort) => chat.draft.effort = *effort,
                PromptAction::Submit => chat.send_query(Query::Message, cx),
                PromptAction::Stop => chat.apply(Action::Stop, cx),
                PromptAction::Attach => chat.attach(cx),
            }
            cx.notify();
        }))
    }
}

impl Render for Chat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.receive_next(cx);
        let toaster = Toaster::new("chat-notices", window, cx);
        self.toaster = Some(toaster.clone());
        self.workspace_view(self.workspace.as_ref().unwrap(), window, cx)
            .child(toaster.render(self.theme, window, cx))
            .when_some(self.panel.as_ref(), |s, panel| {
                s.child(match panel {
                    Panel::History => self.history_dialog(window, cx),
                    Panel::Attachment(file) => Dialog::new("metadata", file.name.clone())
                        .description(format!(
                            "Local attachment · {} bytes. Only the file name and size are available.",
                            file.size
                        ))
                        .on_action(cx.listener(|chat, _, _, cx| {
                            chat.panel = None;
                            cx.notify();
                        }))
                        .render(self.theme, window, cx),
                    Panel::Delete => {
                        let dialog = Dialog::new("delete-conversation", "Delete conversation?")
                            .description(format!(
                                "“{}” and all its messages will be removed. This can’t be undone.",
                                self.conversation().name
                            ))
                            .cancel("Cancel")
                            .confirm("Delete")
                            .on_action(cx.listener(|chat, action, _, cx| {
                                chat.panel = None;
                                if *action == DialogAction::Confirm {
                                    chat.delete_conversation(cx);
                                }
                                cx.notify();
                            }));
                        AlertDialog::new(dialog)
                            .small(true)
                            .render(self.theme, window, cx)
                    }
                })
            })
    }
}
