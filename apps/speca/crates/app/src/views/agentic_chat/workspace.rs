mod resize;
mod transcript;
pub(super) use resize::Sizing;

use super::{
    Action, Button, ButtonSize, ButtonVariant, Chat, ChatClient, Conversation, Icon, Panel, Phase,
    ReplyState, Request, ResponseStream, Theme, Tooltip, click, column, row,
};
use crate::{
    WorkspaceScreen,
    entities::{Catalog, file_name},
    models::chat::AgentRole,
    views::window_layout,
};
use components::{DropdownMenu, DropdownMenuSize, MenuItem, Spinner, UiText};
use gpui::{
    AnyElement, App, Context, Div, Entity, FontWeight, Pixels, Role, SharedString, Size,
    WeakEntity, Window, div, prelude::*, px,
};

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
    if g.session().agent.detached_path.is_none() && window_layout::agent_is_tab(g, cx) {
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
        Mode::Tab => {
            g.session().agent.detached_path.is_some() || window_layout::agent_is_current(g, cx)
        }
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
    catalog: Catalog,
    branch: usize,
    pub(super) branch_name: SharedString,
    active_branch: bool,
    standalone: bool,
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
            if !self.standalone {
                if mode == Mode::Tab {
                    window_layout::open_agent(g, cx);
                    // Closing the tab brings the agent back to the bottom.
                    next = Mode::Popup;
                } else if self.mode == Mode::Tab {
                    window_layout::dock_agent(g, cx);
                }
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
    let standalone = agent.detached_path.is_some();
    let review = !standalone && g.session().navigation.read(cx).review_path().is_some();
    let path = agent
        .detached_path
        .or_else(|| window_layout::active_path(g, cx));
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
            standalone,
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

    pub(super) fn workspace_view(
        &self,
        workspace: &Workspace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let mode = workspace.mode;
        let run = self.conversation().runs.last();
        let working = self.conversation().busy();
        let floating = mode != Mode::Tab;
        let frame = div().ui_text().text_color(t.foreground).when_else(
            floating,
            |s| s.absolute().inset_0(),
            |s| s.size_full(),
        );
        if mode == Mode::Minimized && !self.has_messages() {
            let label = "Restore agent";
            let restore =
                Button::icon_action("restore-agent", label, Icon::Chat.render(17., t.foreground))
                    .on_click(click(cx, |chat, window, cx| {
                        chat.show(Mode::Popup, window, cx);
                    }))
                    .render(t)
                    .occlude()
                    .size(px(32.))
                    .rounded_full()
                    .bg(t.background)
                    .border_color(t.border)
                    .debug_selector(|| "agent-restore".into())
                    .shadow(t.shadow_lg());
            return frame
                .right(workspace.area.size.width - workspace.area.document.end)
                .flex()
                .items_end()
                .justify_end()
                .p(px(resize::MARGIN))
                .child(Tooltip::new("restore-agent-tip", restore, label).render(t, window, cx));
        }
        let compact = mode.compact();
        let history = run.is_some();
        let preferred = workspace.sizing.read(cx).height(mode);
        let transcript =
            !compact || history || preferred.is_some_and(|h| h >= px(MIN_TRANSCRIPT_HEIGHT));
        let files = if self.draft.files.is_empty() { 0. } else { 70. };
        let queue = if self.conversation().queue.is_empty() {
            0.
        } else {
            90.
        };
        let extra = files + queue;
        let mut card = div()
            .id("workspace-agent")
            .occlude()
            .debug_selector(move || match mode {
                Mode::Tab => "agent-tab".into(),
                Mode::Wide => "agent-wide".into(),
                Mode::Minimized => "agent-minimized".into(),
                Mode::Popup => "agent-popup".into(),
            })
            .role(Role::Group)
            .aria_label(format!("Workspace agent on {}", workspace.branch_name))
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .w_full()
            .bg(t.background)
            .when(!floating, |s| s.h_full())
            .when(floating, |s| {
                s.bg(if t.dark { t.card } else { t.background })
                    .border_1()
                    .border_color(t.border)
                    .rounded(px(Theme::RADIUS_3XL))
                    .shadow(if compact {
                        t.shadow_lg()
                    } else {
                        t.shadow_xl()
                    })
            })
            .overflow_hidden()
            .on_key_down(
                cx.listener(move |chat, event: &gpui::KeyDownEvent, window, cx| {
                    if event.keystroke.key != "escape" || chat.panel.is_some() {
                        return;
                    }
                    if mode == Mode::Tab {
                        window.blur(cx);
                    } else {
                        let next = if mode == Mode::Wide {
                            Mode::Popup
                        } else {
                            Mode::Minimized
                        };
                        chat.show(next, window, cx);
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                }),
            )
            .child(self.workspace_header(workspace, working, window, cx));
        if mode == Mode::Minimized {
            // Dock the header without moving or resizing the saved popup.
            return frame
                .left(workspace.area.document.start)
                .right(workspace.area.size.width - workspace.area.document.end)
                .flex()
                .items_end()
                .justify_center()
                .when(workspace.review, |s| s.justify_end().pr(px(resize::MARGIN)))
                .pb(px(resize::MARGIN))
                .child(card.w(workspace.width(cx)));
        }
        if transcript {
            let messages = self.workspace_messages(workspace, window, cx);
            // Fit a short exchange and let longer conversations scroll above the composer.
            card = card.child(messages.when(compact && preferred.is_none(), |s| {
                s.h_auto().flex_auto().max_h(px(276.))
            }));
        } else if preferred.is_some() {
            card = card.child(div().flex_1());
        }
        let effort_width = if working { 290. } else { 250. };
        let mut prompt = self
            .prompt(cx)
            .compact(true)
            .show_effort(workspace.width(cx) >= px(effort_width))
            .slash_commands(self.commands(mode), cx.listener(Self::run_command));
        if working {
            prompt = prompt.progress(self.run_controls(false, window, cx));
        } else if self.conversation().queues_follow_ups() {
            prompt = prompt.busy(true);
        } else if let Some(path) = workspace.path {
            prompt = if workspace.review {
                prompt.placeholder("Ask about this refresh…")
            } else if run.is_some_and(|run| run.request.entity == Some(path)) {
                prompt.placeholder("Ask a follow-up…")
            } else {
                prompt.placeholder(format!("Ask about {}…", file_name(path)))
            };
        }
        let footer = column()
            .w_full()
            .max_w(px(COLUMN_WIDTH))
            .mx_auto()
            .gap_0()
            .when(!compact, |s| s.px_1().pb_2())
            .when(!self.conversation().queue.is_empty(), |s| {
                s.child(self.queue(cx))
            })
            .when(!self.draft.files.is_empty(), |s| {
                s.child(
                    div()
                        .id("agent-files")
                        .mt(px(6.))
                        .px_3()
                        .max_h(px(64.))
                        .overflow_y_scroll()
                        .child(self.files(&self.draft.files, true, cx)),
                )
            })
            .child(
                prompt
                    .render(t, window, cx)
                    .debug_selector(|| "chat-composer".into()),
            );
        card = card.child(
            div()
                .flex_none()
                .w_full()
                .border_t_1()
                .border_color(t.border.opacity(0.75))
                .child(footer),
        );
        if !floating {
            return frame.child(card);
        }
        let minimum = if history || !compact {
            px(MIN_TRANSCRIPT_HEIGHT + extra)
        } else {
            px(129. + extra)
        };
        let default_height = (!compact).then(|| workspace.area.size.height - px(62.));
        let height = preferred.or(default_height).map(|h| h.max(minimum));
        workspace.floating_window(frame, card, height, minimum, cx)
    }

    fn run_controls(&self, minimized: bool, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let stop = Button::icon_action(
            "stop",
            "Stop",
            div().size(px(9.)).rounded(px(2.)).bg(t.primary_foreground),
        )
        .hover_bg(t.primary.opacity(0.85))
        .on_click(click(cx, |chat, _, cx| chat.apply(Action::Stop, cx)))
        .render(t)
        .debug_selector(|| "prompt-stop".into())
        .when(minimized, |s| s.size(px(22.)))
        .rounded_full()
        .bg(t.primary);
        row()
            .debug_selector(|| "agent-working".into())
            .flex_none()
            .gap_1()
            .when(minimized, |s| {
                let progress = Button::icon_action(
                    "show-progress",
                    "Show progress",
                    Spinner::new().size(14.).color(t.muted_foreground).render(t),
                )
                .on_click(click(cx, |chat, window, cx| {
                    chat.show(Mode::Wide, window, cx)
                }))
                .render(t)
                .size(px(24.))
                .debug_selector(|| "agent-progress".into());
                s.mr(px(5.)).child(progress)
            })
            .child(Tooltip::new("stop-tip", stop, "Stop").render(t, window, cx))
    }

    pub(super) fn can_resume(&self) -> bool {
        self.conversation().resumable()
            && (self.conversation().role == AgentRole::Explorer
                || self.workspace.as_ref().is_some_and(|w| w.active_branch))
    }

    fn resume_button(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        super::button("Resume")
            .size(ButtonSize::ExtraSmall)
            .disabled(!self.can_resume())
            .on_click(click(cx, |chat, _, cx| chat.apply(Action::Resume, cx)))
            .render(self.theme)
            .debug_selector(|| "agent-resume".into())
    }

    fn branch_label(
        &self,
        name: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let t = self.theme;
        let label = row()
            .id("agent-branch")
            .gap(px(3.))
            .min_w_0()
            .compact_meta_text()
            .font_weight(FontWeight::NORMAL)
            .text_color(t.muted_foreground)
            .child(Icon::Branch.render(12., t.muted_foreground).flex_none())
            .child(div().truncate().child(name.clone()));
        Tooltip::new("agent-branch-tip", label, name.clone())
            .for_child()
            .render(t, window, cx)
            .min_w_0()
            .debug_selector(move || format!("agent-branch-{name}"))
    }

    fn workspace_header(
        &self,
        workspace: &Workspace,
        working: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let mode = workspace.mode;
        let minimized = mode == Mode::Minimized;
        let mut header = row()
            .h(px(HEADER_HEIGHT))
            .flex_none()
            .px(px(8.))
            .gap(px(2.));
        let branch = workspace.branch_name.clone();
        let context = format!("{} on {branch}", self.conversation().name);
        let title = row()
            .min_w_0()
            .gap(px(6.))
            .child(
                column()
                    .gap_0()
                    .child(
                        div()
                            .compact_text()
                            .truncate()
                            .child(self.conversation().name.clone()),
                    )
                    .child(self.branch_label(branch, window, cx)),
            )
            .when_else(
                self.open_conversations().any(|(i, entry)| {
                    (minimized || i != self.active) && entry.reply == ReplyState::Unread
                }),
                |s| {
                    s.child(
                        div()
                            .debug_selector(|| "agent-unread".into())
                            .flex_none()
                            .size(px(6.))
                            .rounded_full()
                            .bg(t.blue()),
                    )
                },
                |s| {
                    s.when(
                        !working && self.open_conversations().any(|(_, entry)| entry.busy()),
                        |s| s.child(Spinner::new().size(13.).color(t.blue()).render(t)),
                    )
                },
            );
        let caret = Icon::ChevronDown
            .render(12., t.muted_foreground)
            .flex_none();
        let trigger = if minimized {
            header = header.child(
                Button::icon_action("restore-title", format!("Restore {context}"), title)
                    .on_click(click(cx, |chat, window, cx| {
                        chat.show(Mode::Popup, window, cx)
                    }))
                    .render(t)
                    .debug_selector(|| "agent-restore-title".into())
                    .w_auto()
                    .h(px(36.))
                    .flex_shrink_1()
                    .min_w_0()
                    .px(px(3.)),
            );
            Button::icon_action("conversation-actions", "Conversation actions", caret)
                .popup_trigger()
                .render(t)
                .size(px(24.))
        } else {
            Button::new("conversation-actions", "")
                .popup_trigger()
                .aria_label(format!("Conversation actions for {context}"))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .render(t)
                .h(px(36.))
                .flex_shrink_1()
                .min_w_0()
                .gap(px(6.))
                .pl(px(2.))
                .pr(px(6.))
                .child(title)
                .child(caret)
        }
        .debug_selector(|| "agent-conversation-actions".into());
        const ARCHIVE: usize = 0;
        const DELETE: usize = 1;
        let empty = self.conversation().runs.is_empty()
            && self.draft.prompt.is_empty()
            && self.draft.files.is_empty();
        let items = [
            MenuItem::new(ARCHIVE, "Archive").disabled(empty),
            MenuItem::new(DELETE, "Delete…")
                .destructive(true)
                .disabled(empty && self.open_conversations().count() == 1),
        ];
        let actions = DropdownMenu::new(("agent-actions", self.active), trigger, items)
            .size(DropdownMenuSize::Small)
            .on_select(cx.listener(move |chat, index: &usize, window, cx| {
                match *index {
                    ARCHIVE => {
                        chat.archive_conversation(cx);
                        if !minimized {
                            window.focus(&chat.focus, cx);
                        }
                    }
                    DELETE => chat.panel = Some(Panel::Delete),
                    _ => return,
                }
                cx.notify();
            }))
            .render(t, window, cx)
            .min_w_0();
        header = header
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .when_else(minimized, |s| s.flex_none(), |s| s.flex_shrink_1())
                    .child(actions),
            )
            .child(match mode {
                Mode::Tab => div().flex_1().into_any_element(),
                Mode::Minimized => div()
                    .id("agent-title-bar")
                    .debug_selector(|| "agent-title-bar".into())
                    .cursor_pointer()
                    .h_full()
                    .flex_1()
                    .on_click(click(cx, |chat, window, cx| {
                        chat.show(Mode::Popup, window, cx)
                    }))
                    .into_any_element(),
                _ => workspace.title_bar(cx).into_any_element(),
            })
            .when(minimized && working, |s| {
                s.child(self.run_controls(true, window, cx))
            })
            .when(minimized && self.conversation().resumable(), |s| {
                s.child(self.resume_button(cx))
            })
            .when(!mode.compact(), |s| {
                s.border_b_1().border_color(t.border.opacity(0.55))
            });
        let mut control = |id: &'static str, label: &'static str, icon: Icon, next| {
            let button = Button::icon_action(id, label, icon.render(15., t.muted_foreground))
                .on_click(click(cx, move |chat, window, cx| {
                    chat.show(next, window, cx);
                }))
                .render(t)
                .debug_selector(move || id.into())
                .size(px(26.));
            Tooltip::new(id, button, label).render(t, window, cx)
        };
        if mode == Mode::Tab {
            return header.child(control(
                "agent-dock",
                "Return to popup",
                Icon::Collapse,
                Mode::Popup,
            ));
        }
        if mode == Mode::Wide {
            header = header.child(control(
                "agent-compact",
                "Return to compact view",
                Icon::Collapse,
                Mode::Popup,
            ));
        }
        header
            .child(control(
                "agent-open-tab",
                "Open in tab",
                Icon::ArrowSquareOut,
                Mode::Tab,
            ))
            .child(if minimized {
                control(
                    "agent-restore",
                    "Restore agent",
                    Icon::ChevronUp,
                    Mode::Popup,
                )
            } else {
                control(
                    "agent-minimize",
                    "Minimize agent",
                    Icon::Minus,
                    Mode::Minimized,
                )
            })
    }
}
