mod resize;
mod transcript;

#[cfg(all(test, debug_assertions))]
mod tests;

use super::{
    Action, Button, ButtonSize, ButtonVariant, Chat, Conversation, Icon, Panel, Phase, ReplyState,
    Request, Theme, Tooltip, click, column, commands::Query, row,
};
use crate::{
    Gallery,
    stories::{entity_view, left_sidebar::file_name, right_sidebar::Inspector, window_layout},
};
use components::{DropdownMenu, DropdownMenuSize, MenuItem, Spinner, UiText};
use gpui::{
    AnyElement, App, Context, Div, Entity, Pixels, Role, Size, WeakEntity, Window, div, prelude::*,
    px,
};

const COLUMN_WIDTH: f32 = 720.;
const COLUMN_INSET: f32 = 22.;
const HEADER_HEIGHT: f32 = 40.;
const MIN_TRANSCRIPT_HEIGHT: f32 = 220.;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::stories) enum Mode {
    #[default]
    Popup,
    Wide,
    Minimized,
    Tab,
}

impl Mode {
    fn compact(self) -> bool {
        matches!(self, Self::Popup | Self::Minimized)
    }

    pub(in crate::stories) fn inset(self, g: &Gallery, cx: &mut Context<Gallery>) -> f32 {
        match self {
            Self::Popup => g.story.state::<resize::Sizing>(cx).read(cx).inset(),
            Self::Minimized if g.story.state::<Chat>(cx).read(cx).has_messages() => {
                HEADER_HEIGHT + 2. + resize::MARGIN
            }
            _ => 0.,
        }
    }
}

pub(in crate::stories) fn mode(g: &Gallery, cx: &mut Context<Gallery>) -> Mode {
    if g.story.definition.name != super::STORY.name && window_layout::agent_is_tab(g, cx) {
        Mode::Tab
    } else {
        *g.story.state::<Mode>(cx).read(cx)
    }
}

pub(in crate::stories) fn busy(g: &Gallery, branch: usize, cx: &App) -> bool {
    g.story
        .existing_state::<Chat>(branch)
        .is_some_and(|chat| chat.read(cx).history.values().any(Conversation::busy))
}

pub(in crate::stories) fn seed_reply(g: &Gallery, branch: usize, cx: &mut Context<Gallery>) {
    if g.story.existing_state::<Chat>(branch).is_some() {
        return;
    }
    let prompt = "Cart summary";
    let reply = Conversation::sample(
        prompt,
        Request {
            prompt: prompt.into(),
            entity: Some("Product/Cart"),
            preview_reply:
                "The cart keeps items across visits and updates totals as quantities change.".into(),
            ..Request::default()
        },
        false,
    );
    g.story.state_in::<Chat>(branch, cx).update(cx, |chat, _| {
        chat.history.insert(0, reply);
        chat.conversation_mut().reply = ReplyState::Unread;
    });
    g.story
        .state_in::<Mode>(branch, cx)
        .update(cx, |mode, _| *mode = Mode::Minimized);
}

pub(in crate::stories) struct Reply {
    pub conversation: usize,
    pub title: String,
    pub status: &'static str,
    pub unread: bool,
    pub complete: bool,
}

pub(in crate::stories) fn replies(g: &Gallery, branch: usize, cx: &App) -> Vec<Reply> {
    let Some(chat) = g.story.existing_state::<Chat>(branch) else {
        return Vec::new();
    };
    chat.read(cx)
        .open_conversations()
        .rev()
        .filter_map(|(index, conversation)| {
            let unread = match conversation.reply {
                ReplyState::Hidden => return None,
                ReplyState::Unread => true,
                ReplyState::Seen => false,
            };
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
                complete: conversation.complete(),
            })
        })
        .collect()
}

pub(in crate::stories) fn close_reply(
    g: &Gallery,
    branch: usize,
    index: usize,
    cx: &mut Context<Gallery>,
) -> bool {
    let Some(chat) = g.story.existing_state::<Chat>(branch) else {
        return false;
    };
    chat.update(cx, |chat, cx| {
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

fn visible(g: &Gallery, cx: &mut Context<Gallery>) -> bool {
    match mode(g, cx) {
        Mode::Minimized => false,
        Mode::Tab => {
            g.story.definition.name == super::STORY.name || window_layout::agent_is_current(g, cx)
        }
        Mode::Popup | Mode::Wide => true,
    }
}

// A visible reply stays in the branch list until the user closes it.
pub(in crate::stories) fn mark_seen(g: &Gallery, cx: &mut Context<Gallery>) {
    if let Some(chat) = g.story.existing_state::<Chat>(g.story.scope())
        && chat.read(cx).conversation().reply == ReplyState::Unread
        && visible(g, cx)
    {
        chat.update(cx, |chat, _| {
            chat.conversation_mut().reply = ReplyState::Seen
        });
    }
}

pub(in crate::stories) fn show_reply(g: &mut Gallery, index: usize, cx: &mut Context<Gallery>) {
    g.story.state::<Chat>(cx).update(cx, |chat, cx| {
        if chat.active != index {
            chat.switch_to(index);
            cx.notify();
        }
    });
    match mode(g, cx) {
        Mode::Tab => window_layout::open_agent(g, cx),
        Mode::Minimized => {
            g.story
                .state::<Mode>(cx)
                .update(cx, |mode, _| *mode = Mode::Popup);
            cx.notify();
        }
        Mode::Popup | Mode::Wide => {}
    }
}

pub(super) struct Workspace {
    gallery: WeakEntity<Gallery>,
    branch: usize,
    standalone: bool,
    pub(super) path: Option<&'static str>,
    mode: Mode,
    sizing: Entity<resize::Sizing>,
    area: resize::Area,
}

impl Workspace {
    pub(super) fn reply_unseen(&self, cx: &mut Context<Chat>) -> bool {
        self.gallery
            .update(cx, |g, cx| {
                g.story.scope() != self.branch || !visible(g, cx)
            })
            .unwrap_or(false)
    }

    pub(super) fn refresh_sidebar(&self, cx: &mut Context<Chat>) {
        let _ = self.gallery.update(cx, |_, cx| cx.notify());
    }

    fn show(&self, mode: Mode, cx: &mut Context<Chat>) {
        let _ = self.gallery.update(cx, |g, cx| {
            let mut next = mode;
            if g.story.definition.name != super::STORY.name {
                if mode == Mode::Tab {
                    window_layout::open_agent(g, cx);
                    // Closing the tab brings the agent back to the bottom.
                    next = Mode::Popup;
                } else if self.mode == Mode::Tab {
                    window_layout::dock_agent(g, cx);
                }
            }
            g.story
                .state::<Mode>(cx)
                .update(cx, |state, _| *state = next);
            cx.notify();
        });
    }

    pub(super) fn reply(&self, query: Query, cx: &mut Context<Chat>) -> String {
        self.gallery
            .update(cx, |g, cx| {
                self.path.map(|path| match query {
                    Query::Summary => entity_view::agent_summary(g, path, cx),
                    Query::Dependencies => g
                        .story
                        .state::<Inspector>(cx)
                        .read(cx)
                        .dependency_summary(file_name(path)),
                })
            })
            .ok()
            .flatten()
            .unwrap_or_else(|| {
                "Select an entity in the workspace so I can read its brief and content.".into()
            })
    }
}

pub(in crate::stories) fn overlay(
    g: &Gallery,
    size: Size<Pixels>,
    document: std::ops::Range<Pixels>,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let mode = mode(g, cx);
    (mode != Mode::Tab).then(|| agent(g, mode, resize::Area { size, document }, cx))
}

pub(in crate::stories) fn tab(cx: &mut Context<Gallery>) -> AnyElement {
    let gallery = cx.entity();
    gpui::container_query(move |size, _, cx| {
        gallery.update(cx, |g, cx| {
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

fn agent(g: &Gallery, mode: Mode, area: resize::Area, cx: &mut Context<Gallery>) -> AnyElement {
    let chat = g.story.state::<Chat>(cx);
    let gallery = cx.weak_entity();
    let sizing = g.story.state::<resize::Sizing>(cx);
    let standalone = g.story.definition.name == super::STORY.name;
    let path = if standalone {
        Some(super::SAMPLE_ENTITY)
    } else {
        window_layout::active_path(g, cx)
    };
    let sample = (standalone && chat.read(cx).history.is_empty()).then(|| super::sample(g, cx));
    chat.update(cx, |chat, cx| {
        if chat.history.is_empty() {
            chat.history.insert(
                0,
                sample.unwrap_or_else(|| Conversation::new("Workspace agent".into())),
            );
        }
        if chat.focus.is_none() {
            chat.focus = Some(cx.focus_handle().tab_index(0).tab_stop(true));
        }
        let changed = chat.theme.dark != g.theme.dark
            || chat
                .workspace
                .as_ref()
                .is_none_or(|w| w.mode != mode || w.area != area || w.path != path);
        chat.theme = g.theme;
        chat.workspace = Some(Workspace {
            gallery,
            branch: g.story.scope(),
            standalone,
            path,
            mode,
            sizing,
            area,
        });
        if changed {
            cx.notify();
        }
    });
    chat.into_any_element()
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
        } else if let Some(focus) = &self.focus {
            window.focus(focus, cx);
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
            .aria_label("Workspace agent")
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
        } else if let Some(path) = workspace.path {
            prompt = if run.is_some_and(|run| run.request.entity == Some(path)) {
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
        let title = row()
            .min_w_0()
            .gap(px(6.))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(self.conversation().name.clone()),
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
                Button::icon_action("restore-title", "Restore agent", title)
                    .on_click(click(cx, |chat, window, cx| {
                        chat.show(Mode::Popup, window, cx)
                    }))
                    .render(t)
                    .debug_selector(|| "agent-restore-title".into())
                    .w_auto()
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
                .aria_label("Conversation actions")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .render(t)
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
                        if !minimized && let Some(focus) = &chat.focus {
                            window.focus(focus, cx);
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
