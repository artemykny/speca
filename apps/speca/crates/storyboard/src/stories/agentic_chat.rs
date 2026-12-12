mod model;
mod panels;
mod run;

use components::{
    Attachment, AttachmentSize, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Empty,
    Icon, InputGroup, Kbd, Marker, MarkerVariant, MessageScrollPosition, MessageScroller, Select,
    Textarea, Theme, Toast, ToastKind, Toaster, Toggle, ToggleGroup, ToggleSize, Tooltip,
};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, FocusHandle, FontWeight, PathPromptOptions,
    ScrollHandle, Task, Window, div, prelude::*, px, transparent_black,
};

use self::model::{Action, Conversation, File, MODELS, PROMPT, Phase, Request};
use crate::{Gallery, catalog::Story};

pub(super) const STORY: Story = Story::page(
    "Patterns",
    "Agentic chat",
    Icon::Chat,
    "Try a local review with simulated tools, approvals and streaming responses.",
    render,
)
.cases(&[
    "Complete",
    "Approval",
    "Clarify",
    "Streaming",
    "Error",
    "Empty",
]);

const SUGGESTIONS: [&str; 3] = [
    "Review keyboard navigation",
    "Summarize the proposed change",
    "Check the mobile layout",
];

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let chat = gallery.story.state::<Chat>(cx);
    chat.update(cx, |chat, cx| {
        if chat.history.is_empty() {
            let phase = [
                Some(Phase::Complete),
                Some(Phase::Approval),
                Some(Phase::Clarification),
                Some(Phase::Streaming),
                Some(Phase::Error),
                None,
            ][gallery.story.case];
            chat.history = vec![
                Conversation::new("Navigation review".into(), phase, PROMPT),
                Conversation::new(
                    "Search experience".into(),
                    Some(Phase::Complete),
                    "Review search results and suggest clearer empty states.",
                ),
                Conversation::new(
                    "Release checklist".into(),
                    Some(Phase::Complete),
                    "Prepare a release checklist for the workspace.",
                ),
            ];
            chat.focus = Some(cx.focus_handle().tab_index(0).tab_stop(true));
        }
        if chat.theme.dark != gallery.theme.dark {
            chat.theme = gallery.theme;
            cx.notify();
        }
    });
    chat.into_any_element()
}

#[derive(Clone)]
enum Panel {
    History,
    Settings,
    New,
    Restore(usize),
    Source(usize),
    File(File),
    Artifact { run: usize, tab: usize },
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ChatWidth {
    Compact,
    #[default]
    Standard,
    Wide,
}

impl ChatWidth {
    fn padding(self) -> f32 {
        if self == Self::Compact { 16. } else { 32. }
    }
}

struct Chat {
    width: ChatWidth,
    theme: Theme,
    history: Vec<Conversation>,
    active: usize,
    search: String,
    draft: Request,
    edit: Option<usize>,
    panel: Option<Panel>,
    focus: Option<FocusHandle>,
    scroll: ScrollHandle,
    clock: Option<Task<()>>,
    toaster: Option<Toaster>,
}

impl Default for Chat {
    fn default() -> Self {
        Self {
            theme: Theme::light(),
            history: Vec::new(),
            active: 0,
            search: String::new(),
            draft: Request::default(),
            edit: None,
            panel: None,
            focus: None,
            scroll: ScrollHandle::new(),
            clock: None,
            width: ChatWidth::default(),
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

fn icon(label: &'static str, icon: Icon) -> Button {
    Button::new(label, label)
        .size(ButtonSize::IconSmall)
        .variant(ButtonVariant::Ghost)
        .icon(icon)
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

fn open(cx: &Context<Chat>, panel: Panel) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    click(cx, move |chat, _, _| chat.panel = Some(panel.clone()))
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
        self.edit = None;
        self.panel = None;
        self.scroll = ScrollHandle::new();
    }

    fn notice(&self, message: &'static str, kind: ToastKind, cx: &mut Context<Self>) {
        if let Some(toaster) = &self.toaster {
            toaster.add(Toast::new(message).kind(kind), cx);
        }
    }

    fn apply(&mut self, action: Action) {
        self.clock = None;
        if let Some(run) = self.conversation_mut().runs.last_mut() {
            run.apply(action);
        }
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
        self.clock = Some(cx.spawn(async move |chat, cx| {
            cx.background_executor().timer(delay).await;
            _ = chat.update(cx, |chat, cx| {
                chat.apply(Action::Tick);
                cx.notify();
            });
        }));
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        if self.draft.prompt.trim().is_empty() {
            return;
        }
        let request = Request {
            prompt: self.draft.prompt.trim().into(),
            ..self.draft.clone()
        };
        let queued = self.conversation().busy();
        let edit = self.edit.take();
        self.conversation_mut().send(request, edit);
        self.draft.prompt.clear();
        self.draft.files.clear();
        if queued {
            self.notice("Follow-up added to the queue", ToastKind::Info, cx);
        } else {
            self.scroll.scroll_to_bottom();
        }
    }

    fn attach(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Attach".into()),
        });
        cx.spawn(async move |chat, cx| {
            let paths = match paths.await {
                Ok(Ok(Some(paths))) => paths,
                Ok(Ok(None)) => return,
                _ => {
                    _ = chat.update(cx, |chat, cx| {
                        chat.notice("Could not open the file picker", ToastKind::Error, cx);
                        cx.notify();
                    });
                    return;
                }
            };
            let files = cx
                .background_executor()
                .spawn(async move {
                    paths
                        .into_iter()
                        .map(|path| {
                            let name = path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned();
                            let size = path.metadata()?.len();
                            Ok(File { name, size })
                        })
                        .collect::<std::io::Result<Vec<_>>>()
                })
                .await;
            _ = chat.update(cx, |chat, cx| {
                match files {
                    Ok(files) => chat.draft.files.extend(files),
                    Err(_) => chat.notice("Could not read the file metadata", ToastKind::Error, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save(&self, name: &'static str, data: String, cx: &mut Context<Self>) {
        let directory = std::env::home_dir().unwrap_or_default();
        let path = cx.prompt_for_new_path(&directory, Some(name));
        cx.spawn(async move |chat, cx| {
            let (message, kind) = match path.await {
                Ok(Ok(Some(path))) => {
                    let result = cx
                        .background_executor()
                        .spawn(async move { std::fs::write(path, data) })
                        .await;
                    if result.is_ok() {
                        ("File saved", ToastKind::Success)
                    } else {
                        ("Could not save file", ToastKind::Error)
                    }
                }
                Ok(Ok(None)) => return,
                _ => ("Could not open the save dialog", ToastKind::Error),
            };
            _ = chat.update(cx, |chat, cx| {
                chat.notice(message, kind, cx);
                cx.notify();
            });
        })
        .detach();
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
                let mut item = Attachment::new(index, file.name.clone())
                    .size(AttachmentSize::Small)
                    .icon(Icon::FileText)
                    .max_content_width(160.)
                    .description(format!("{} KB", (file.size as f64 / 1024.).round().max(1.)))
                    .on_open(open(cx, Panel::File(file.clone())));
                if removable {
                    item = item.on_remove(click(cx, move |chat, _, _| {
                        chat.draft.files.remove(index);
                    }));
                }
                item.render(self.theme).min_h(px(51.))
            }))
    }

    fn header(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let export = icon("Export conversation", Icon::DownloadSimple)
            .on_click(click(cx, |chat, _, cx| {
                chat.save("conversation.json", chat.conversation().export(), cx)
            }))
            .render(t);
        let settings = icon("Agent settings", Icon::Gear)
            .on_click(open(cx, Panel::Settings))
            .render(t)
            .debug_selector(|| "chat-settings".into());
        row()
            .flex_none()
            .min_h(px(64.))
            .gap_3()
            .debug_selector(|| "chat-header".into())
            .px(px(if self.width == ChatWidth::Compact {
                16.
            } else {
                24.
            }))
            .when(self.width != ChatWidth::Wide, |s| {
                s.child(
                    icon("Open conversations", Icon::Sidebar)
                        .on_click(open(cx, Panel::History))
                        .render(t),
                )
            })
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(self.conversation().name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(t.muted_foreground)
                            .child("Workspace agent"),
                    ),
            )
            .child(
                row()
                    .gap_1()
                    .child(self.context(window, cx))
                    .child(
                        Tooltip::new("export-tip", export, "Export conversation")
                            .render(t, window, cx),
                    )
                    .child(
                        Tooltip::new("settings-tip", settings, "Agent settings")
                            .render(t, window, cx),
                    ),
            )
    }

    fn suggestions(&self, empty: bool, cx: &Context<Self>) -> Div {
        row()
            .when_else(
                empty,
                |s| s.flex_col().gap_4().w_full().max_w(px(384.)).text_left(),
                |s| s.flex_wrap().pb_2(),
            )
            .children(
                empty
                    .then_some(PROMPT)
                    .into_iter()
                    .chain(SUGGESTIONS)
                    .map(|text| {
                        button(text)
                            .wrap(empty)
                            .size(if empty {
                                ButtonSize::Default
                            } else {
                                ButtonSize::Small
                            })
                            .on_click(click(cx, move |chat, window, cx| {
                                chat.draft.prompt = text.into();
                                if let Some(focus) = &chat.focus {
                                    window.focus(focus, cx);
                                }
                            }))
                            .render(self.theme)
                            .max_w_full()
                            .when(empty, |s| {
                                s.w_full()
                                    .py_3()
                                    .justify_between()
                                    .child(Icon::ArrowUp.render(16., self.theme.foreground))
                            })
                    }),
            )
    }

    fn messages(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        let conversation = self.conversation();
        let mut scroller = MessageScroller::new("chat", &self.scroll)
            .label("Conversation messages")
            .initial(MessageScrollPosition::Start)
            .follow(false)
            .gap(36.)
            .padding(32.)
            .padding_x(self.width.padding())
            .max_content_width(768.);
        if conversation.runs.is_empty() {
            scroller = scroller.center_single_item(true).child(
                Empty::new("What would you like to change?")
                    .description(
                        "Explore the workspace, review an\nidea, or prepare a draft with an agent.",
                    )
                    .icon(Icon::Robot)
                    .content(self.suggestions(true, cx))
                    .render(t)
                    .flex_none()
                    .px_0(),
            );
        } else {
            scroller = scroller.child(
                Marker::new("Today · Local example")
                    .variant(MarkerVariant::Separator)
                    .render(t)
                    .debug_selector(|| "chat-marker".into()),
            );
            for (index, run) in conversation.runs.iter().enumerate() {
                scroller = scroller.child(self.run(index, run, window, cx));
            }
            if conversation
                .runs
                .last()
                .is_some_and(|run| run.phase == Phase::Complete)
            {
                scroller = scroller.child(self.suggestions(false, cx));
            }
        }
        scroller.render(t, window, cx).flex_1().into_any_element()
    }

    fn queue(&self, cx: &Context<Self>) -> Div {
        let t = self.theme;
        let conversation = self.conversation();
        column()
            .gap_2()
            .bg(t.muted.opacity(0.3))
            .rounded(px(Theme::RADIUS_XL))
            .border_1()
            .border_color(t.border)
            .p_3()
            .child(
                row()
                    .font_weight(FontWeight::MEDIUM)
                    .justify_between()
                    .child(format!("Queued follow-ups ({})", conversation.queue.len()))
                    .child(
                        button("Send next")
                            .size(ButtonSize::ExtraSmall)
                            .variant(ButtonVariant::Ghost)
                            .disabled(!conversation.can_dequeue())
                            .on_click(click(cx, |chat, _, _| {
                                chat.conversation_mut().send_queued();
                                chat.scroll.scroll_to_bottom();
                            }))
                            .render(t),
                    ),
            )
            .child(
                div()
                    .id("queue")
                    .max_h(px(68.))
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
                                .size(ButtonSize::IconSmall)
                                .on_click(click(cx, move |chat, _, _| {
                                    chat.conversation_mut().queue.remove(i);
                                }))
                                .render(t),
                            )
                    })),
            )
    }

    fn composer(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let busy = self.conversation().busy();
        let running = self
            .conversation()
            .runs
            .last()
            .is_some_and(|run| run.phase.running());
        let editor = Textarea::new("message", self.draft.prompt.clone())
            .placeholder(if busy {
                "Add a follow-up to the queue…"
            } else {
                "Ask about this workspace…"
            })
            .focus_handle(self.focus.as_ref().unwrap())
            .on_change(cx.listener(|chat, text: &String, _, cx| {
                chat.draft.prompt.clone_from(text);
                cx.notify();
            }))
            .on_submit(cx.listener(|chat, _, _, cx| {
                chat.send(cx);
                cx.notify();
            }));
        let muted = Theme {
            foreground: t.muted_foreground,
            ..t
        };
        let attach = icon("Attach files", Icon::Paperclip)
            .on_click(click(cx, Self::attach))
            .render(muted);
        let options = row()
            .flex_wrap()
            .gap_1()
            .child(Tooltip::new("attach-tip", attach, "Attach files").render(t, window, cx))
            .child(
                Select::new("model", MODELS)
                    .selected(self.draft.model)
                    .small(true)
                    .on_select(cx.listener(|chat, i: &usize, _, cx| {
                        chat.draft.model = *i;
                        cx.notify();
                    }))
                    .render(t, window, cx)
                    .border_0()
                    .bg(transparent_black())
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(t.muted_foreground)
                    .aria_label("Demo model"),
            )
            .child(
                ToggleGroup::new(
                    "mode",
                    [("Agent", false), ("Ask", true)].map(|(label, ask)| {
                        Toggle::new(label, label, self.draft.ask == ask)
                            .on_click(click(cx, move |chat, _, _| chat.draft.ask = ask))
                    }),
                )
                .spacing(0.)
                .size(ToggleSize::Small)
                .render(muted)
                .aria_label("Conversation mode"),
            );
        let send = row()
            .when(running, |s| {
                s.child(
                    button("Stop")
                        .size(ButtonSize::Default)
                        .icon(Icon::Square)
                        .icon_color(t.muted_foreground)
                        .on_click(click(cx, |chat, _, _| chat.apply(Action::Stop)))
                        .render(t)
                        .text_color(t.muted_foreground)
                        .rounded(px(Theme::RADIUS_2XL))
                        .pl_4(),
                )
            })
            .child(
                icon(
                    if busy {
                        "Queue message"
                    } else if self.edit.is_some() {
                        "Send edited message"
                    } else {
                        "Send message"
                    },
                    Icon::ArrowUp,
                )
                .variant(ButtonVariant::Default)
                .disabled(self.draft.prompt.trim().is_empty())
                .on_click(click(cx, |chat, _, cx| chat.send(cx)))
                .render(t)
                .size(px(32.))
                .rounded(px(Theme::RADIUS_2XL)),
            );
        column()
            .flex_none()
            .self_center()
            .w_full()
            .max_w(px(768.))
            .px(px(self.width.padding()))
            .pt_2()
            .pb_4()
            .text_size(px(12.))
            .line_height(px(16.))
            .when(!self.conversation().queue.is_empty(), |s| {
                s.child(self.queue(cx))
            })
            .when(self.edit.is_some(), |s| {
                s.child(
                    row()
                        .justify_between()
                        .text_color(t.muted_foreground)
                        .child("Editing your message. Sending starts a new run.")
                        .child(
                            button("Cancel edit")
                                .size(ButtonSize::ExtraSmall)
                                .variant(ButtonVariant::Ghost)
                                .on_click(click(cx, |chat, _, _| {
                                    chat.edit = None;
                                    chat.draft.prompt.clear();
                                    chat.draft.files.clear();
                                }))
                                .render(t)
                                .text_color(t.muted_foreground),
                        ),
                )
            })
            .when(!self.draft.files.is_empty(), |s| {
                s.child(self.files(&self.draft.files, true, cx))
            })
            .child(
                InputGroup::new("composer", editor)
                    .block_end(
                        row()
                            .w_full()
                            .flex_wrap()
                            .justify_between()
                            .child(options)
                            .child(send),
                    )
                    .editor_style(|s| {
                        s.min_h(px(80.))
                            .max_h(px(144.))
                            .px_4()
                            .py_3()
                            .justify_start()
                    })
                    .block_end_style(|s| s.px_3().pb_3())
                    .radius(Theme::RADIUS_3XL)
                    .render(t, window, cx)
                    .bg(t.muted)
                    .when(!self.focus.as_ref().unwrap().is_focused(window), |s| {
                        s.border_color(transparent_black())
                    })
                    .aria_label("Message the agent")
                    .debug_selector(|| "chat-composer".into()),
            )
            .child(
                row()
                    .justify_between()
                    .text_color(t.muted_foreground)
                    .text_size(px(11.))
                    .line_height(px(16.5))
                    .child("Demo only · No connected model or workspace")
                    .when(self.width != ChatWidth::Compact, |s| {
                        s.child(
                            row()
                                .gap(px(2.5))
                                .child(Kbd::new("Shift").render(t))
                                .child("+")
                                .child(Kbd::new("Enter").render(t))
                                .child("for a new line"),
                        )
                    }),
            )
    }
}

impl Render for Chat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.schedule_tick(cx);
        let toaster = Toaster::new("chat-notices", window, cx);
        self.toaster = Some(toaster.clone());
        let current = self.width;
        let chat = cx.weak_entity();
        div()
            .size_full()
            .debug_selector(|| "chat-shell".into())
            .on_children_prepainted(move |children, _, cx| {
                // Use the preview width, which excludes the storyboard navigation.
                let Some(bounds) = children.first() else {
                    return;
                };
                let width = if bounds.size.width >= px(1024.) {
                    ChatWidth::Wide
                } else if bounds.size.width >= px(640.) {
                    ChatWidth::Standard
                } else {
                    ChatWidth::Compact
                };
                if current != width {
                    let chat = chat.clone();
                    cx.defer(move |cx| {
                        _ = chat.update(cx, |chat, cx| {
                            chat.width = width;
                            cx.notify();
                        });
                    });
                }
            })
            .child(
                div()
                    .flex()
                    .size_full()
                    .bg(self.theme.background)
                    .text_color(self.theme.foreground)
                    .when(current == ChatWidth::Wide, |s| {
                        s.child(self.history(window, cx).w(px(240.)).flex_none())
                    })
                    .child(
                        column()
                            .flex_1()
                            .gap_0()
                            .min_h_0()
                            .child(self.header(window, cx))
                            .child(self.messages(window, cx))
                            .child(self.composer(window, cx)),
                    ),
            )
            .child(toaster.render(self.theme, window, cx))
            .when_some(self.panel.clone(), |s, panel| {
                s.child(self.panel(panel, window, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::StoryState;
    use gpui::{TestAppContext, size};
    use std::time::Duration;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn chat_matches_the_transcript_and_composer_widths(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 0);
            gallery.expanded = true;
            gallery
        });
        let chat = gallery.update(cx, |gallery, cx| gallery.story.state::<Chat>(cx));
        for width in [820., 1280., 600.] {
            cx.simulate_resize(size(px(width), px(780.)));
            cx.run_until_parked();
            let header = cx.debug_bounds("chat-header").unwrap();
            let marker = cx.debug_bounds("chat-marker").unwrap();
            let composer = cx.debug_bounds("chat-composer").unwrap();
            let viewport = chat.read_with(cx, |chat, _| chat.scroll.bounds());
            assert_eq!(
                marker.size.width,
                if width < 640. {
                    viewport.size.width - px(32.)
                } else {
                    px(704.)
                }
            );
            assert_eq!(header.size.height, px(64.));
            assert_eq!(composer.size.height, px(132.));
            assert_eq!(composer.left(), marker.left());
            assert_eq!(composer.right(), marker.right());
            assert_eq!(marker.top() - viewport.top(), px(32.));
            assert_eq!(composer.top() - viewport.bottom(), px(8.));
            assert_eq!(
                viewport.left() - cx.debug_bounds("chat-shell").unwrap().left(),
                if width >= 1024. { px(240.) } else { px(0.) }
            );
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn chat_controls_open_panels_and_apply_the_selected_draft(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 0);
            gallery.expanded = true;
            gallery
        });
        cx.simulate_resize(size(px(1160.), px(1000.)));
        let chat = gallery.update(cx, |gallery, cx| gallery.story.state::<Chat>(cx));
        let click = |cx: &mut gpui::VisualTestContext, selector: &'static str| {
            let target = cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("missing {selector}"));
            cx.simulate_click(target.center(), gpui::Modifiers::none());
            cx.executor().advance_clock(Duration::from_millis(250));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        };
        click(cx, "chat-context");
        assert_eq!(
            cx.debug_bounds("popover").unwrap().size,
            size(px(288.), px(256.))
        );
        click(cx, "context-source-0");
        chat.read_with(cx, |chat, _| {
            assert!(matches!(chat.panel, Some(Panel::Source(0))))
        });
        assert_eq!(
            cx.debug_bounds("dialog-panel").unwrap().size.width,
            px(384.)
        );
        cx.simulate_keystrokes("escape");
        click(cx, "chat-settings");
        assert_eq!(
            cx.debug_bounds("dialog-panel").unwrap().size.width,
            px(448.)
        );
        click(cx, "clarify");
        click(cx, "settings-done");
        chat.update(cx, |chat, cx| {
            assert!(chat.draft.clarify);
            assert!(chat.panel.is_none());
            chat.scroll.scroll_to_bottom();
            cx.notify();
        });
        cx.run_until_parked();
        click(cx, "review-draft");
        chat.read_with(cx, |chat, _| {
            assert!(matches!(chat.panel, Some(Panel::Artifact { .. })))
        });
        click(cx, "apply-draft");
        chat.read_with(cx, |chat, _| assert!(chat.conversation().runs[0].applied));
    }

    #[gpui::test]
    fn composer_sends_and_queues_while_waiting_for_approval(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 5);
            gallery
        });
        cx.simulate_resize(size(px(1160.), px(780.)));
        let chat = gallery.update(cx, |gallery, cx| gallery.story.state::<Chat>(cx));
        chat.update_in(cx, |chat, window, cx| {
            chat.focus.as_ref().unwrap().focus(window, cx);
        });
        cx.simulate_input("Review");
        cx.simulate_keystrokes("shift-enter");
        cx.simulate_input("navigation");
        cx.simulate_keystrokes("enter");
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        chat.read_with(cx, |chat, _| {
            let run = &chat.conversation().runs[0];
            assert_eq!(run.request.prompt, "Review\nnavigation");
            assert_eq!(run.phase, Phase::Approval);
            assert!(chat.scroll.bounds().size.height > px(100.));
        });
        cx.simulate_input("Check");
        cx.simulate_keystrokes("enter");
        chat.read_with(cx, |chat, _| {
            assert_eq!(chat.conversation().queue[0].prompt, "Check");
            assert!(chat.draft.prompt.is_empty());
        });
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn approving_runs_tools_and_streams_the_draft(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 1);
            gallery
        });
        cx.simulate_resize(size(px(1160.), px(780.)));
        let chat = gallery.update(cx, |gallery, cx| gallery.story.state::<Chat>(cx));
        chat.update(cx, |chat, cx| {
            chat.scroll.scroll_to_bottom();
            cx.notify();
        });
        cx.run_until_parked();
        let before = chat.read_with(cx, |chat, _| chat.scroll.offset());
        let approve = cx.debug_bounds("approve-plan").unwrap();
        cx.simulate_click(approve.center(), gpui::Modifiers::none());
        chat.read_with(cx, |chat, _| {
            assert_eq!(chat.conversation().runs[0].phase, Phase::Tools);
            assert_eq!(chat.scroll.offset(), before);
        });
        for _ in 0..24 {
            cx.executor().advance_clock(Duration::from_secs(1));
            cx.run_until_parked();
        }
        chat.read_with(cx, |chat, _| {
            let run = &chat.conversation().runs[0];
            assert_eq!(run.phase, Phase::Complete);
            assert_eq!(run.step, model::TOOLS.len());
            assert!(run.output().contains(PROMPT));
        });
    }
}
