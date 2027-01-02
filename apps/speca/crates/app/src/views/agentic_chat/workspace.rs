mod composer;
mod panel;
mod resize;
mod transcript;

pub use composer::AgentPrompt;
pub use panel::{AgentHeader, ChatSlots};
pub use resize::{PanelLayout, Sizing};
pub use transcript::{Exchange, ReplyStatus, Subject, Transcript};

use super::{
    Action, Chat, ChatClient, Conversation, Panel, Phase, ReplyState, Request, ResponseStream,
    Theme, column, row,
};
use crate::{WorkspaceScreen, entities::Catalog, models::chat::AgentRole, views::window_layout};
use components::AttachmentFile;
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, Entity, Pixels, SharedString, Size, WeakEntity,
    Window, prelude::*, px,
};
use std::rc::Rc;

const COLUMN_WIDTH: f32 = 720.;
const COLUMN_INSET: f32 = 22.;
const HEADER_HEIGHT: f32 = 40.;
const MIN_TRANSCRIPT_HEIGHT: f32 = 220.;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Popup,
    Wide,
    #[default]
    Minimized,
    Tab,
}

impl Mode {
    fn compact(self) -> bool {
        matches!(self, Self::Popup | Self::Minimized)
    }

    pub(crate) fn inset(self, g: &WorkspaceScreen, cx: &App) -> f32 {
        match self {
            Self::Popup => g.session().agent.sizing.read(cx).inset(),
            Self::Minimized if g.session().agent.chat.read(cx).has_messages() => {
                HEADER_HEIGHT + 2. + resize::MARGIN
            }
            _ => 0.,
        }
    }
}

pub(crate) fn mode(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) -> Mode {
    if window_layout::agent_is_tab(g, cx) {
        Mode::Tab
    } else {
        g.session().agent.mode
    }
}

pub(in crate::views) fn busy(g: &WorkspaceScreen, branch: usize, cx: &App) -> bool {
    g.session_for(branch)
        .agent
        .chat
        .read(cx)
        .history
        .values()
        .any(Conversation::busy)
}

pub struct Reply {
    pub conversation: usize,
    pub title: String,
    pub status: &'static str,
    pub unread: bool,
    pub complete: bool,
}

pub fn replies(g: &WorkspaceScreen, branch: usize, cx: &App) -> Vec<Reply> {
    g.session_for(branch)
        .agent
        .chat
        .read(cx)
        .open_conversations()
        .rev()
        .filter_map(|(index, conversation)| {
            // Only completed replies can be dismissed. Show unfinished first runs too.
            let complete = conversation.complete();
            if complete && conversation.reply == ReplyState::Hidden {
                return None;
            }
            let unread = conversation.reply == ReplyState::Unread;
            let status = match conversation.runs.last()?.phase {
                Phase::Complete if !conversation.queue.is_empty() => "Queued",
                Phase::Complete if unread => "New reply",
                Phase::Complete => "Replied",
                phase => phase.status(),
            };
            Some(Reply {
                conversation: index,
                title: conversation.name.clone(),
                status,
                unread,
                complete,
            })
        })
        .collect()
}

pub(in crate::views) fn close_reply(
    g: &WorkspaceScreen,
    branch: usize,
    index: usize,
    cx: &mut Context<WorkspaceScreen>,
) -> bool {
    g.session_for(branch).agent.chat.update(cx, |chat, cx| {
        let Some(conversation) = chat.history.get_mut(&index) else {
            return false;
        };
        if conversation.archived || !conversation.complete() {
            return false;
        }
        conversation.reply = ReplyState::Hidden;
        cx.notify();
        true
    })
}

fn visible(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) -> bool {
    match mode(g, cx) {
        Mode::Minimized => false,
        Mode::Tab => window_layout::agent_is_current(g, cx),
        Mode::Popup | Mode::Wide => true,
    }
}

// A visible reply stays in the branch list until the user closes it.
pub fn mark_seen(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    let chat = &g.session().agent.chat;
    if chat.read(cx).conversation().reply == ReplyState::Unread && visible(g, cx) {
        chat.update(cx, |chat, _| {
            chat.conversation_mut().reply = ReplyState::Seen
        });
    }
}

pub(in crate::views) fn show_reply(
    g: &mut WorkspaceScreen,
    index: usize,
    cx: &mut Context<WorkspaceScreen>,
) {
    g.session().agent.chat.update(cx, |chat, cx| {
        if chat.active != index {
            chat.switch_to(index);
            cx.notify();
        }
    });
    match mode(g, cx) {
        Mode::Tab => window_layout::open_agent(g, cx),
        Mode::Minimized => {
            g.session_mut().agent.mode = Mode::Popup;
            cx.notify();
        }
        Mode::Popup | Mode::Wide => {}
    }
}

pub(super) struct Workspace {
    root: WeakEntity<WorkspaceScreen>,
    pub(super) catalog: Catalog,
    branch: usize,
    pub(super) branch_name: SharedString,
    active_branch: bool,
    review: bool,
    pub(super) path: Option<&'static str>,
    mode: Mode,
    sizing: Entity<resize::Sizing>,
    area: resize::Area,
}

impl Workspace {
    pub(super) fn reply_unseen(&self, cx: &mut Context<Chat>) -> bool {
        self.root
            .update(cx, |g, cx| g.branch != self.branch || !visible(g, cx))
            .unwrap_or(false)
    }

    pub(super) fn refresh_sidebar(&self, cx: &mut Context<Chat>) {
        let _ = self.root.update(cx, |_, cx| cx.notify());
    }

    fn show(&self, mode: Mode, cx: &mut Context<Chat>) {
        let _ = self.root.update(cx, |g, cx| {
            let mut next = mode;
            if mode == Mode::Tab {
                window_layout::open_agent(g, cx);
                // Closing the tab brings the agent back to the bottom.
                next = Mode::Popup;
            } else if self.mode == Mode::Tab {
                window_layout::dock_agent(g, cx);
            }
            g.session_mut().agent.mode = next;
            cx.notify();
        });
    }

    pub(super) fn prepare(
        &self,
        client: &dyn ChatClient,
        request: &Request,
        cx: &mut Context<Chat>,
    ) -> Option<Box<dyn ResponseStream>> {
        self.root
            .update(cx, |g, cx| client.prepare(request, g, cx))
            .ok()
    }
}

pub fn overlay(
    g: &WorkspaceScreen,
    size: Size<Pixels>,
    document: std::ops::Range<Pixels>,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let mode = mode(g, cx);
    (mode != Mode::Tab).then(|| agent(g, mode, resize::Area { size, document }, cx))
}

pub fn tab(cx: &mut Context<WorkspaceScreen>) -> AnyElement {
    let root = cx.entity();
    gpui::container_query(move |size, _, cx| {
        root.update(cx, |g, cx| {
            agent(
                g,
                Mode::Tab,
                resize::Area {
                    size,
                    document: px(0.)..size.width,
                },
                cx,
            )
        })
    })
    .into_any_element()
}

fn agent(
    g: &WorkspaceScreen,
    mode: Mode,
    area: resize::Area,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let agent = &g.session().agent;
    let root = cx.weak_entity();
    let branch = &g.sidebar.branches.read(cx).local[&g.branch];
    let branch_name = branch.name.clone();
    let active_branch = branch.active;
    let review = g.session().navigation.read(cx).review_path().is_some();
    let path = window_layout::active_path(g, cx);
    agent.chat.update(cx, |chat, cx| {
        let changed = chat.theme.dark != g.theme.dark
            || chat.workspace.as_ref().is_none_or(|w| {
                w.mode != mode
                    || w.area != area
                    || w.path != path
                    || w.review != review
                    || w.branch_name != branch_name
                    || w.active_branch != active_branch
            });
        chat.theme = g.theme;
        chat.workspace = Some(Workspace {
            root,
            catalog: g.sidebar.catalog.clone(),
            branch: g.branch,
            branch_name,
            active_branch,
            review,
            path,
            mode,
            sizing: agent.sizing.clone(),
            area,
        });
        if changed {
            cx.notify();
        }
    });
    agent.chat.clone().into_any_element()
}

impl Chat {
    fn has_messages(&self) -> bool {
        self.open_conversations()
            .any(|(_, entry)| !entry.runs.is_empty())
    }

    pub(super) fn show(&self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        self.workspace.as_ref().unwrap().show(mode, cx);
        if mode == Mode::Minimized {
            window.blur(cx);
        } else {
            window.focus(&self.focus, cx);
        }
    }

    pub(super) fn can_resume(&self) -> bool {
        self.conversation().resumable()
            && (self.conversation().role == AgentRole::Explorer
                || self.workspace.as_ref().is_some_and(|w| w.active_branch))
    }

    pub(super) fn workspace_view(
        &self,
        workspace: &Workspace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = AgentView {
            theme: self.theme,
            listener: Some(Rc::new(cx.listener(Self::on_event))),
        };
        let mode = workspace.mode;
        let minimized = mode == Mode::Minimized;
        if minimized && !self.has_messages() {
            return view.launcher(
                workspace.area.size.width - workspace.area.document.end,
                window,
                cx,
            );
        }
        let layout = PanelLayout {
            mode,
            area: workspace.area.clone(),
            sizing: workspace.sizing.clone(),
            review: workspace.review,
            owner: cx.entity_id(),
            document_owner: Some(workspace.root.entity_id()),
        };
        let conversation = self.conversation();
        let working = conversation.busy();
        let run = conversation.runs.last();
        let empty = run.is_none() && self.draft.prompt.is_empty() && self.draft.files.is_empty();
        let header = AgentHeader {
            title: conversation.name.clone().into(),
            branch: workspace.branch_name.clone(),
            unread: self.open_conversations().any(|(i, entry)| {
                (minimized || i != self.active) && entry.reply == ReplyState::Unread
            }),
            background_busy: !working && self.open_conversations().any(|(_, entry)| entry.busy()),
            working,
            resume: conversation.resumable().then(|| self.can_resume()),
            thread: self.active,
            can_archive: !empty,
            can_delete: !empty || self.open_conversations().count() > 1,
        };
        let slots = (!minimized).then(|| {
            let history = run.is_some();
            let preferred = workspace.sizing.read(cx).height(mode);
            let show_transcript = !mode.compact()
                || history
                || preferred.is_some_and(|height| height >= px(MIN_TRANSCRIPT_HEIGHT));
            let messages =
                show_transcript.then(|| view.conversation(self.transcript(workspace), window, cx));
            let mut prompt = self
                .prompt(cx)
                .slash_commands(self.commands(mode), cx.listener(Self::run_command));
            if !working {
                if conversation.queues_follow_ups() {
                    prompt = prompt.busy(true);
                } else if let Some(path) = workspace.path {
                    prompt = if workspace.review {
                        prompt.placeholder("Ask about this refresh…")
                    } else if run.is_some_and(|run| run.request.entity == Some(path)) {
                        prompt.placeholder("Ask a follow-up…")
                    } else {
                        prompt.placeholder(format!("Ask about {}…", workspace.catalog.label(path)))
                    };
                }
            }
            let composer = AgentPrompt {
                prompt,
                working,
                queue: conversation
                    .queue
                    .iter()
                    .map(|run| run.request.prompt.as_str())
                    .collect(),
                can_send_next: conversation.last_run_complete(),
                files: &self.draft.files,
            };
            let extra = composer.extra_height();
            let prompt = view.prompt(composer, layout.width(cx), window, cx);
            ChatSlots {
                conversation: messages,
                prompt: prompt.into_any_element(),
                history,
                extra,
            }
        });
        view.panel(&layout, header, slots, window, cx)
    }

    fn transcript(&self, workspace: &Workspace) -> Transcript<'_> {
        let subject = |path| {
            let catalog = &workspace.catalog;
            let kind = catalog.kind(catalog.key(path));
            let (icon, tint) = catalog.icon(kind, self.theme);
            Subject {
                name: catalog.label(path),
                kind,
                icon,
                tint,
                link: Some((path, catalog.display_path(path))),
            }
        };
        let conversation = self.conversation();
        let runs = &conversation.runs;
        let exchanges = runs
            .iter()
            .enumerate()
            .map(|(index, run)| {
                let status = if run.phase.running() {
                    ReplyStatus::Working
                } else if run.phase.resumable() {
                    let latest = index + 1 == runs.len();
                    let reason = match run.phase {
                        _ if latest && !self.can_resume() => {
                            "Activate the branch to resume this refresh."
                        }
                        Phase::Interrupted => match conversation.role {
                            AgentRole::Explorer => "Explorer stopped on exit",
                            AgentRole::Refresher => "Refresher stopped on exit",
                        },
                        _ => run.phase.status(),
                    };
                    ReplyStatus::Stopped {
                        reason,
                        resume: latest.then(|| self.can_resume()),
                    }
                } else {
                    ReplyStatus::Complete {
                        source: run.request.entity.map(subject),
                        elapsed_seconds: run.elapsed.as_secs(),
                    }
                };
                Exchange {
                    prompt: &run.request.prompt,
                    files: &run.request.files,
                    output: run.output(),
                    status,
                }
            })
            .collect();
        Transcript {
            thread: self.active,
            scroll: self.scroll.clone(),
            compact: workspace.mode == Mode::Popup,
            exchanges,
            empty: workspace.path.filter(|_| runs.is_empty()).map(subject),
            suggest: self.draft.prompt.trim().is_empty(),
        }
    }

    fn on_event(&mut self, event: &AgentEvent, window: &mut Window, cx: &mut Context<Self>) {
        match *event {
            AgentEvent::Show(mode) => self.show(mode, window, cx),
            AgentEvent::Escape(mode) => {
                if self.panel.is_some() {
                    return;
                }
                match mode {
                    Mode::Tab => window.blur(cx),
                    Mode::Wide => self.show(Mode::Popup, window, cx),
                    _ => self.show(Mode::Minimized, window, cx),
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            AgentEvent::Archive { minimized } => {
                self.archive_conversation(cx);
                if !minimized {
                    window.focus(&self.focus, cx);
                }
            }
            AgentEvent::Delete => self.panel = Some(Panel::Delete),
            AgentEvent::OpenAttachment(ref file) => {
                self.panel = Some(Panel::Attachment(file.clone()))
            }
            AgentEvent::RemoveAttachment(index) => {
                self.draft.files.remove(index);
            }
            AgentEvent::SendNext => {
                self.conversation_mut().send_queued();
                self.receive_next(cx);
                self.update_sidebar(cx);
                self.scroll.scroll_to_bottom();
            }
            AgentEvent::RemoveQueued(index) => {
                self.conversation_mut().queue.remove(index);
                self.update_sidebar(cx);
            }
            AgentEvent::Stop => self.apply(Action::Stop, cx),
            AgentEvent::Resume => self.apply(Action::Resume, cx),
            AgentEvent::Summarize(ref name) => {
                self.draft.prompt = format!("Summarize {name}");
                window.focus(&self.focus, cx);
            }
            AgentEvent::OpenSource(path) => {
                let workspace = self.workspace.as_ref().unwrap();
                if workspace.mode == Mode::Wide {
                    workspace.show(Mode::Popup, cx);
                }
                let _ = workspace
                    .root
                    .update(cx, |g, cx| window_layout::open_file(g, path, cx));
            }
        }
        cx.notify();
    }
}

enum AgentEvent {
    Show(Mode),
    Escape(Mode),
    Archive { minimized: bool },
    Delete,
    Stop,
    Resume,
    OpenAttachment(AttachmentFile),
    RemoveAttachment(usize),
    SendNext,
    RemoveQueued(usize),
    Summarize(SharedString),
    OpenSource(&'static str),
}

type Listener = dyn Fn(&AgentEvent, &mut Window, &mut App);

/// The chat, conversation and composer share a theme and optional application actions.
pub struct AgentView {
    theme: Theme,
    listener: Option<Rc<Listener>>,
}

impl AgentView {
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            listener: None,
        }
    }

    fn click(&self, event: AgentEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
        let listener = self.listener.clone();
        move |_, window, cx| {
            if let Some(listener) = &listener {
                listener(&event, window, cx);
            }
        }
    }
}
