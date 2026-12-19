mod resize;

#[cfg(all(test, debug_assertions))]
mod tests;

use super::{
    Action, Button, ButtonSize, ButtonVariant, Chat, Conversation, Empty, Icon, MessageScroller,
    Phase, ReplyState, Request, Theme, Tooltip, click, column, row,
};
use crate::{
    Gallery,
    stories::{entity_view, window_layout},
};
use components::{
    Bubble, BubbleVariant, DropdownMenu, DropdownMenuSize, MenuItem, MessageAlign, OverlayAlign,
    OverlaySide, Placement, Spinner, UiText,
};
use gpui::{
    AnyElement, App, Context, Div, Entity, Pixels, Role, Size, Stateful, WeakEntity, Window, div,
    prelude::*, px,
};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::stories) enum Mode {
    #[default]
    Popup,
    Wide,
    Minimized,
    Tab,
}

impl Mode {
    pub(in crate::stories) fn inset(self, g: &Gallery, cx: &mut Context<Gallery>) -> f32 {
        match self {
            Self::Popup => g.story.state::<resize::Sizing>(cx).read(cx).inset(),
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

pub(in crate::stories) fn seed_reply(g: &Gallery, branch: usize, cx: &mut Context<Gallery>) {
    if g.story.existing_state::<Chat>(branch).is_some() {
        return;
    }
    let prompt = "Cart summary";
    let reply = Conversation::sample(
        prompt,
        Request {
            prompt: prompt.into(),
            preview_reply:
                "The cart keeps items across visits and updates totals as quantities change.".into(),
            ..Request::default()
        },
        false,
    );
    g.story.state_in::<Chat>(branch, cx).update(cx, |chat, _| {
        chat.history.push(reply);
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
        .history
        .iter()
        .enumerate()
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
        let conversation = &mut chat.history[index];
        if !conversation.complete() {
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
        if chat.active != index && !chat.conversation().busy() {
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

    pub(super) fn reply(&self, cx: &mut Context<Chat>) -> String {
        self.gallery
            .update(cx, |g, cx| {
                let path = if g.story.definition.name == super::STORY.name {
                    Some(super::SAMPLE_ENTITY)
                } else {
                    window_layout::active_path(g, cx)
                };
                path.map(|path| entity_view::agent_summary(g, path, cx))
            })
            .ok()
            .flatten()
            .unwrap_or_else(|| {
                "Select an entity in the workspace to include its brief and content in the preview."
                    .into()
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

pub(in crate::stories) fn tab(g: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    agent(g, Mode::Tab, resize::Area::default(), cx)
}

fn agent(g: &Gallery, mode: Mode, area: resize::Area, cx: &mut Context<Gallery>) -> AnyElement {
    let chat = g.story.state::<Chat>(cx);
    let gallery = cx.weak_entity();
    let sizing = g.story.state::<resize::Sizing>(cx);
    let sample = (g.story.definition.name == super::STORY.name && chat.read(cx).history.is_empty())
        .then(|| super::sample(g, cx));
    chat.update(cx, |chat, cx| {
        if chat.history.is_empty() {
            chat.history
                .push(sample.unwrap_or_else(|| Conversation::new("Workspace agent".into())));
        }
        if chat.focus.is_none() {
            chat.focus = Some(cx.focus_handle().tab_index(0).tab_stop(true));
        }
        let changed = chat.theme.dark != g.theme.dark
            || chat
                .workspace
                .as_ref()
                .is_none_or(|w| w.mode != mode || w.area != area);
        chat.theme = g.theme;
        chat.workspace = Some(Workspace {
            gallery,
            branch: g.story.scope(),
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
    fn show(&self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        self.workspace.as_ref().unwrap().show(mode, cx);
        if mode == Mode::Minimized {
            window.blur(cx);
        } else if !(mode == Mode::Popup && self.conversation().busy())
            && let Some(focus) = &self.focus
        {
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
        let working = run.filter(|r| r.phase.running());
        let floating = mode != Mode::Tab;
        let frame = div().ui_text().text_color(t.foreground).when_else(
            floating,
            |s| s.absolute().inset_0(),
            |s| s.size_full(),
        );
        if mode == Mode::Minimized {
            let unread = self.conversation().reply == ReplyState::Unread;
            let label = if unread {
                "View agent reply"
            } else {
                "Restore agent"
            };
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
                    .shadow(t.shadow_lg())
                    .when(working.is_some() || unread, |s| {
                        s.child(
                            div()
                                .absolute()
                                .top_0()
                                .right_0()
                                .size(px(10.))
                                .rounded_full()
                                .border_2()
                                .border_color(t.background)
                                .bg(t.blue()),
                        )
                    });
            return frame
                .right(workspace.area.size.width - workspace.area.document.end)
                .flex()
                .items_end()
                .justify_end()
                .p(px(12.))
                .child(Tooltip::new("restore-agent-tip", restore, label).render(t, window, cx));
        }
        let compact = mode == Mode::Popup;
        let history = run.is_some() && working.is_none();
        let preferred = workspace.sizing.read(cx).height(mode);
        let transcript = !compact || history || preferred.is_some_and(|h| h >= px(220.));
        let extra = if compact && working.is_some() {
            0.
        } else {
            // Reserve room for attachments and queued prompts above the editor.
            let files = if self.draft.files.is_empty() { 0. } else { 64. };
            let queue = if self.conversation().queue.is_empty() {
                0.
            } else {
                85.
            };
            files + queue
        };
        let mut card = div()
            .id("workspace-agent")
            .occlude()
            .debug_selector(move || match mode {
                Mode::Tab => "agent-tab".into(),
                Mode::Wide => "agent-wide".into(),
                _ => "agent-popup".into(),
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
                s.border_1()
                    .border_color(t.border)
                    .rounded(px(Theme::RADIUS_XL))
                    .shadow(t.shadow_lg())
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
            .child(self.workspace_header(workspace, working.is_some(), window, cx));
        if transcript {
            card = card.child(self.workspace_messages(compact, window, cx));
        } else if preferred.is_some() {
            card = card.child(div().flex_1());
        }
        if let Some(run) = working.filter(|_| compact) {
            let time = run.elapsed.as_secs();
            let stop = Button::icon_action("stop", "Stop", Icon::Square.render(14., t.foreground))
                .on_click(click(cx, |chat, _, cx| chat.apply(Action::Stop, cx)))
                .render(t)
                .rounded_full()
                .bg(t.secondary)
                .debug_selector(|| "prompt-stop".into());
            card = card.child(
                row()
                    .flex_none()
                    .h(px(46.))
                    .border_t_1()
                    .border_color(t.border)
                    .pl(px(14.))
                    .pr(px(10.))
                    .debug_selector(|| "agent-working".into())
                    .child(
                        div()
                            .id("show-progress")
                            .role(Role::Status)
                            .flex_1()
                            .text_color(t.muted_foreground)
                            .cursor_pointer()
                            .on_click(click(cx, |chat, window, cx| {
                                chat.show(Mode::Wide, window, cx);
                            }))
                            .child(if time == 0 {
                                "Working…".to_string()
                            } else {
                                format!("Working for {time}s")
                            }),
                    )
                    .child(Tooltip::new("stop-tip", stop, "Stop").render(t, window, cx)),
            );
        } else {
            if !self.conversation().queue.is_empty() {
                card = card.child(self.queue(cx));
            }
            if !self.draft.files.is_empty() {
                card = card.child(
                    div()
                        .id("agent-files")
                        .max_h(px(64.))
                        .overflow_y_scroll()
                        .px_3()
                        .child(self.files(&self.draft.files, true, cx)),
                );
            }
            card = card.child(
                self.prompt(cx)
                    .compact(true)
                    .render(t, window, cx)
                    .debug_selector(|| "chat-composer".into())
                    .flex_none(),
            );
        }
        if !floating {
            return frame.child(card);
        }
        let minimum = if history || !compact {
            px(220. + extra)
        } else if working.is_some() {
            px(86.)
        } else {
            px(118. + extra)
        };
        let default_height = if !compact {
            Some(workspace.area.size.height - px(62.))
        } else if history {
            Some(px(336. + extra))
        } else {
            None
        };
        let height = preferred.or(default_height).map(|h| h.max(minimum));
        workspace.floating_window(frame, card, height, minimum, cx)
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
        let title = self.conversation().name.clone();
        let trigger = Button::new("conversations", "")
            .popup_trigger()
            .aria_label("Conversations")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .render(t)
            .debug_selector(|| "agent-conversations".into())
            .flex_shrink_1()
            .min_w_0()
            .gap(px(6.))
            .px(px(8.))
            .child(div().min_w_0().truncate().child(title))
            .child(
                Icon::ChevronDown
                    .render(12., t.muted_foreground)
                    .flex_none(),
            );
        let mut items = vec![
            MenuItem::new(0, "New conversation")
                .icon(Icon::Plus)
                .disabled(working),
            MenuItem::separator(),
        ];
        items.extend(self.history.iter().enumerate().rev().map(|(i, entry)| {
            MenuItem::new(i + 1, entry.name.clone())
                .radio(i == self.active)
                .disabled(working)
        }));
        let conversations = DropdownMenu::new("agent-history", trigger, items)
            .size(DropdownMenuSize::Small)
            .placement(Placement {
                align: OverlayAlign::Start,
                ..Placement::new(if mode == Mode::Popup {
                    OverlaySide::Top
                } else {
                    OverlaySide::Bottom
                })
            })
            .on_select(cx.listener(|chat, index: &usize, window, cx| {
                if *index == 0 {
                    // Keep conversation indices stable for the branch list.
                    chat.history
                        .push(Conversation::new("Workspace agent".into()));
                    chat.switch_to(chat.history.len() - 1);
                } else if chat.active != index - 1 {
                    chat.switch_to(index - 1);
                }
                if let Some(focus) = &chat.focus {
                    window.focus(focus, cx);
                }
                cx.notify();
            }))
            .render(t, window, cx)
            .min_w_0();
        let mut header = row()
            .h(px(38.))
            .flex_none()
            .px(px(6.))
            .gap(px(2.))
            .child(div().flex().min_w_0().flex_shrink_1().child(conversations))
            .when_else(
                mode == Mode::Tab,
                |s| s.child(div().flex_1()),
                |s| s.child(workspace.title_bar(cx)),
            )
            .when(working, |s| {
                s.child(Spinner::new().size(13.).color(t.muted_foreground).render(t))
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
        header = if mode == Mode::Wide {
            header.child(control(
                "agent-compact",
                "Return to compact view",
                Icon::Collapse,
                Mode::Popup,
            ))
        } else {
            header.child(control(
                "agent-expand",
                "Expand agent",
                Icon::Expand,
                Mode::Wide,
            ))
        };
        header
            .child(control(
                "agent-open-tab",
                "Open in tab",
                Icon::ArrowSquareOut,
                Mode::Tab,
            ))
            .child(control(
                "agent-minimize",
                "Minimize agent",
                Icon::Minus,
                Mode::Minimized,
            ))
    }

    fn workspace_messages(
        &self,
        compact: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let mut messages = MessageScroller::new("agent-transcript", &self.scroll)
            .label("Agent conversation")
            .show_jump_buttons(false)
            .padding(if compact { 12. } else { 16. })
            .max_content_width(760.)
            .gap(24.)
            .follow(true);
        if self.conversation().runs.is_empty() {
            let suggest = "Summarize the current entity";
            let button = super::button(suggest)
                .wrap(true)
                .on_click(click(cx, move |chat, window, cx| {
                    chat.draft.prompt = suggest.into();
                    if let Some(focus) = &chat.focus {
                        window.focus(focus, cx);
                    }
                }))
                .render(t);
            messages = messages.center_single_item(true);
            messages = if compact {
                messages.child(row().justify_center().child(button))
            } else {
                messages.child(
                    Empty::new("Ask about your workspace")
                        .icon(Icon::Robot)
                        .description(
                            "This preview uses simulated replies based on the selected entity.",
                        )
                        .content(button)
                        .render(t),
                )
            };
        }
        for (index, run) in self.conversation().runs.iter().enumerate() {
            let latest = index + 1 == self.conversation().runs.len();
            let user = Bubble::new(run.request.prompt.clone())
                .align(MessageAlign::End)
                .variant(BubbleVariant::Tinted)
                .max_width_fraction(0.9)
                .render(t);
            let mut answer = column()
                .id(("agent-exchange", index))
                .gap(px(10.))
                .child(user);
            if !run.request.files.is_empty() {
                answer = answer.child(self.files(&run.request.files, false, cx));
            }
            let status = if run.phase == Phase::Complete {
                format!("Worked for {}s · Preview", run.elapsed.as_secs())
            } else {
                run.phase.status().to_owned()
            };
            answer = answer.child(
                row()
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(status)
                    .when(latest && run.phase == Phase::Stopped, |s| {
                        s.child(
                            super::button("Resume")
                                .size(ButtonSize::ExtraSmall)
                                .on_click(click(cx, |chat, _, cx| chat.apply(Action::Resume, cx)))
                                .render(t)
                                .debug_selector(|| "agent-resume".into()),
                        )
                    }),
            );
            if !run.output().is_empty() {
                answer = answer.child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(21.))
                        .child(run.output().to_owned()),
                );
            }
            messages = messages.child(answer);
        }
        messages
            .render(t, window, cx)
            .flex_1()
            .debug_selector(|| "agent-messages".into())
    }
}
