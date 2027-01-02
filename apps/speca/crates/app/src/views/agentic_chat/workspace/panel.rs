use super::{
    AgentEvent, AgentView, COLUMN_WIDTH, HEADER_HEIGHT, MIN_TRANSCRIPT_HEIGHT, Mode, PanelLayout,
    column, resize, row,
};
use components::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuSize, Icon, MenuItem, Spinner,
    Theme, Tooltip, UiText,
};
use gpui::{
    AnyElement, App, Div, FontWeight, Pixels, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

#[derive(Default)]
pub struct AgentHeader {
    pub title: SharedString,
    pub branch: SharedString,
    pub unread: bool,
    pub background_busy: bool,
    pub working: bool,
    pub resume: Option<bool>,
    pub(super) thread: usize,
    pub(super) can_archive: bool,
    pub(super) can_delete: bool,
}

impl AgentHeader {
    pub fn new(title: impl Into<SharedString>, branch: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            branch: branch.into(),
            ..Self::default()
        }
    }
}

pub struct ChatSlots {
    pub conversation: Option<Stateful<Div>>,
    pub prompt: AnyElement,
    pub(super) history: bool,
    pub(super) extra: f32,
}

impl ChatSlots {
    pub fn new(conversation: Stateful<Div>, prompt: impl IntoElement) -> Self {
        Self {
            conversation: Some(conversation),
            prompt: prompt.into_any_element(),
            history: true,
            extra: 0.,
        }
    }
}

impl AgentView {
    pub fn launcher(&self, right: Pixels, window: &mut Window, cx: &mut App) -> Div {
        let t = self.theme;
        let label = "Restore agent";
        let restore =
            Button::icon_action("restore-agent", label, Icon::Chat.render(17., t.foreground))
                .on_click(self.click(AgentEvent::Show(Mode::Popup)))
                .render(t)
                .occlude()
                .size(px(32.))
                .rounded_full()
                .bg(t.background)
                .border_color(t.border)
                .debug_selector(|| "agent-restore".into())
                .shadow(t.shadow_lg());

        div()
            .absolute()
            .inset_0()
            .ui_text()
            .text_color(t.foreground)
            .right(right)
            .flex()
            .items_end()
            .justify_end()
            .p(px(resize::MARGIN))
            .child(Tooltip::new("restore-agent-tip", restore, label).render(t, window, cx))
    }

    pub fn panel(
        &self,
        layout: &PanelLayout,
        header: AgentHeader,
        slots: Option<ChatSlots>,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let t = self.theme;
        let mode = layout.mode;
        let floating = mode != Mode::Tab;
        let frame = div().ui_text().text_color(t.foreground).when_else(
            floating,
            |s| s.absolute().inset_0(),
            |s| s.size_full(),
        );

        let compact = mode.compact();
        let preferred = layout.sizing.read(cx).height(mode);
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
            .aria_label(format!("Workspace agent on {}", header.branch))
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
            .when_some(self.listener.clone(), |card, listener| {
                card.on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        listener(&AgentEvent::Escape(mode), window, cx);
                    }
                })
            })
            .child(self.header(layout, header, window, cx));
        let Some(ChatSlots {
            conversation,
            prompt,
            history,
            extra,
        }) = slots
        else {
            // Dock the header without moving or resizing the saved popup.
            return frame
                .left(layout.area.document.start)
                .right(layout.area.size.width - layout.area.document.end)
                .flex()
                .items_end()
                .justify_center()
                .when(layout.review, |s| s.justify_end().pr(px(resize::MARGIN)))
                .pb(px(resize::MARGIN))
                .child(card.w(layout.width(cx)));
        };
        if let Some(messages) = conversation {
            // Fit a short exchange and let longer conversations scroll above the composer.
            card = card.child(messages.when(compact && preferred.is_none(), |s| {
                s.flex_auto().max_h(px(276.))
            }));
        } else if preferred.is_some() {
            card = card.child(div().flex_1());
        }
        let footer = column()
            .w_full()
            .max_w(px(COLUMN_WIDTH))
            .mx_auto()
            .gap_0()
            .when(!compact, |s| s.px_1().pb_2())
            .child(prompt);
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
        let default_height = (!compact).then(|| layout.area.size.height - px(62.));
        let height = preferred.or(default_height).map(|h| h.max(minimum));
        layout.floating_window(frame, card, height, minimum, cx)
    }

    pub(super) fn run_controls(&self, minimized: bool, window: &mut Window, cx: &mut App) -> Div {
        let t = self.theme;
        let stop = Button::icon_action(
            "stop",
            "Stop",
            div().size(px(9.)).rounded(px(2.)).bg(t.primary_foreground),
        )
        .hover_bg(t.primary.opacity(0.85))
        .on_click(self.click(AgentEvent::Stop))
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
                .on_click(self.click(AgentEvent::Show(Mode::Wide)))
                .render(t)
                .size(px(24.))
                .debug_selector(|| "agent-progress".into());
                s.mr(px(5.)).child(progress)
            })
            .child(Tooltip::new("stop-tip", stop, "Stop").render(t, window, cx))
    }

    pub(super) fn resume_button(&self, enabled: bool) -> impl IntoElement + use<> {
        super::super::button("Resume")
            .size(ButtonSize::ExtraSmall)
            .disabled(!enabled)
            .on_click(self.click(AgentEvent::Resume))
            .render(self.theme)
            .debug_selector(|| "agent-resume".into())
    }

    fn branch_label(
        &self,
        name: SharedString,
        window: &mut Window,
        cx: &mut App,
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

    fn header(
        &self,
        layout: &PanelLayout,
        data: AgentHeader,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let t = self.theme;
        let mode = layout.mode;
        let minimized = mode == Mode::Minimized;
        let mut header = row()
            .h(px(HEADER_HEIGHT))
            .flex_none()
            .px(px(8.))
            .gap(px(2.));
        let branch = data.branch;
        let context = format!("{} on {branch}", data.title);
        let title = row()
            .min_w_0()
            .gap(px(6.))
            .child(
                column()
                    .gap_0()
                    .child(div().compact_text().truncate().child(data.title))
                    .child(self.branch_label(branch, window, cx)),
            )
            .when_else(
                data.unread,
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
                    s.when(data.background_busy, |s| {
                        s.child(Spinner::new().size(13.).color(t.blue()).render(t))
                    })
                },
            );
        let caret = Icon::ChevronDown
            .render(12., t.muted_foreground)
            .flex_none();
        let trigger = if minimized {
            header = header.child(
                Button::icon_action("restore-title", format!("Restore {context}"), title)
                    .on_click(self.click(AgentEvent::Show(Mode::Popup)))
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

        let actions = if let Some(listener) = self.listener.clone() {
            const ARCHIVE: usize = 0;
            const DELETE: usize = 1;
            let items = [
                MenuItem::new(ARCHIVE, "Archive").disabled(!data.can_archive),
                MenuItem::new(DELETE, "Delete…")
                    .destructive(true)
                    .disabled(!data.can_delete),
            ];
            DropdownMenu::new(("agent-actions", data.thread), trigger, items)
                .size(DropdownMenuSize::Small)
                .on_select(move |index, window, cx| {
                    let event = match *index {
                        ARCHIVE => AgentEvent::Archive { minimized },
                        DELETE => AgentEvent::Delete,
                        _ => return,
                    };
                    listener(&event, window, cx);
                })
                .render(t, window, cx)
                .min_w_0()
                .into_any_element()
        } else {
            trigger.into_any_element()
        };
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
                    .on_click(self.click(AgentEvent::Show(Mode::Popup)))
                    .into_any_element(),
                _ => layout.title_bar(cx).into_any_element(),
            })
            .when(minimized && data.working, |s| {
                s.child(self.run_controls(true, window, cx))
            })
            .when_some(data.resume.filter(|_| minimized), |s, enabled| {
                s.child(self.resume_button(enabled))
            })
            .when(!mode.compact(), |s| {
                s.border_b_1().border_color(t.border.opacity(0.55))
            });
        let mut control = |id: &'static str, label: &'static str, icon: Icon, next| {
            let button = Button::icon_action(id, label, icon.render(15., t.muted_foreground))
                .on_click(self.click(AgentEvent::Show(next)))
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
