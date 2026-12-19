mod picker;

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, SharedString, Stateful, Window, div, prelude::*, px,
    transparent_black,
};

use super::Listener;
use crate::{Button, ButtonSize, ButtonVariant, Icon, InputGroup, Textarea, Theme, Tooltip};

pub enum PromptAction {
    Edit(String),
    SelectModel(usize),
    SelectEffort(usize),
    Attach,
    Submit,
    Stop,
}

/// Controlled chat composer. The caller owns the draft, attachments and run state.
pub struct Prompt {
    id: ElementId,
    value: SharedString,
    models: Vec<SharedString>,
    model: usize,
    efforts: Vec<SharedString>,
    effort: usize,
    busy: bool,
    running: bool,
    editing: bool,
    compact: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    action: Rc<Listener<PromptAction>>,
}

impl Prompt {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        models: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            models: models.into_iter().map(Into::into).collect(),
            model: 0,
            efforts: Vec::new(),
            effort: 0,
            busy: false,
            running: false,
            editing: false,
            compact: false,
            disabled: false,
            focus: None,
            action: Rc::new(|_, _, _| {}),
        }
    }

    pub fn model(mut self, index: usize) -> Self {
        self.model = index;
        self
    }

    pub fn effort(
        mut self,
        efforts: impl IntoIterator<Item = impl Into<SharedString>>,
        index: usize,
    ) -> Self {
        self.efforts = efforts.into_iter().map(Into::into).collect();
        self.effort = index;
        self
    }

    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    /// Fit a short composer flush against the bottom of a chat panel.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn focus_handle(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn on_action(
        mut self,
        handler: impl Fn(&PromptAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Rc::new(handler);
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        window.with_element_namespace(self.id.clone(), |window| self.composer(theme, window, cx))
    }

    fn composer(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let focus = self.focus.unwrap_or_else(|| {
            window
                .use_keyed_state("prompt-focus", cx, |_, cx| {
                    cx.focus_handle().tab_index(0).tab_stop(true)
                })
                .read(cx)
                .clone()
        });
        let compact = self.compact;
        let busy = self.busy || self.running;
        let empty = self.value.trim().is_empty();
        let change = self.action.clone();
        let submit = self.action.clone();
        let editor = Textarea::new("message", self.value)
            .placeholder(match (compact, busy) {
                (true, false) => "Ask the agent…",
                (true, true) => "Queue a follow-up…",
                (false, false) => "Ask about this workspace…",
                (false, true) => "Add a follow-up to the queue…",
            })
            .focus_handle(&focus)
            .disabled(self.disabled)
            .on_change(move |text, w, cx| change(&PromptAction::Edit(text.clone()), w, cx))
            .on_submit(move |text, w, cx| {
                if !text.trim().is_empty() {
                    submit(&PromptAction::Submit, w, cx);
                }
            });
        let attach = self.action.clone();
        let attach = Button::new("attach", "Attach files")
            .variant(ButtonVariant::Ghost)
            .size(if compact {
                ButtonSize::IconSmall
            } else {
                ButtonSize::Icon
            })
            .icon(if compact { Icon::Plus } else { Icon::Paperclip })
            .icon_color(theme.muted_foreground)
            .disabled(self.disabled)
            .on_click(move |_, w, cx| attach(&PromptAction::Attach, w, cx))
            .render(Theme {
                muted: theme.accent,
                ..theme
            })
            .debug_selector(|| "prompt-attach".into())
            .when(!self.disabled, |button| {
                Tooltip::new("attach-tip", button, "Attach files").render(theme, window, cx)
            });
        let picker = picker::ModelPicker {
            models: self.models,
            model: self.model,
            efforts: self.efforts,
            effort: self.effort,
            action: self.action.clone(),
            theme,
        }
        .trigger(self.disabled, compact, window, cx);
        let options = div()
            .flex()
            .min_w_0()
            .items_center()
            .when_else(compact, |s| s.gap(px(2.)), |s| s.flex_wrap().gap_1())
            .child(attach)
            .child(picker);
        let stop = self.action.clone();
        let send = self.action;
        let label = if busy {
            "Queue message"
        } else if self.editing {
            "Send edited message"
        } else {
            "Send message"
        };
        let disabled = self.disabled || empty;
        let send = if compact {
            let ink = if disabled {
                theme.muted_foreground
            } else {
                theme.primary_foreground
            };
            Button::icon_action("send", label, Icon::ArrowUp.render(16., ink))
                .hover_bg(theme.blue().opacity(0.88))
        } else {
            Button::new("send", label)
                .size(ButtonSize::Icon)
                .icon(Icon::ArrowUp)
        }
        .disabled(disabled)
        .on_click(move |_, w, cx| send(&PromptAction::Submit, w, cx))
        .render(theme)
        .when(compact, |s| {
            s.rounded_full().opacity(1.).bg(if disabled {
                theme.secondary
            } else {
                theme.blue()
            })
        })
        .debug_selector(|| "prompt-send".into());
        let actions = div()
            .flex()
            .ml_auto()
            .flex_none()
            .items_center()
            .gap_2()
            .when(compact, |s| s.gap_1())
            .when(self.running, |s| {
                let button = if compact {
                    Button::icon_action("stop", "Stop", Icon::Square.render(14., theme.foreground))
                        .hover_bg(theme.accent)
                } else {
                    Button::new("stop", "Stop")
                        .variant(ButtonVariant::Outline)
                        .icon(Icon::Square)
                        .icon_color(theme.muted_foreground)
                }
                .disabled(self.disabled)
                .on_click(move |_, w, cx| stop(&PromptAction::Stop, w, cx))
                .render(theme)
                .text_color(theme.muted_foreground)
                .debug_selector(|| "prompt-stop".into())
                .when(compact, |s| s.rounded_full().bg(theme.secondary))
                .when(compact && !self.disabled, |s| {
                    Tooltip::new("stop-tip", s, "Stop").render(theme, window, cx)
                });
                s.child(button)
            })
            .child(send);
        let group = InputGroup::new(self.id, editor)
            .block_end(
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .when_else(compact, |s| s.gap_1(), |s| s.flex_wrap().gap_2())
                    .justify_between()
                    .child(options)
                    .child(actions),
            )
            .editor_style(move |s| {
                s.when_else(
                    compact,
                    |s| s.min_h(px(40.)).max_h(px(100.)).px(px(14.)).py(px(10.)),
                    |s| s.min_h(px(80.)).max_h(px(144.)).px_4().py_3(),
                )
                .justify_start()
                .aria_label("Message the agent")
                .debug_selector(|| "prompt-editor".into())
            })
            // Every toolbar control handles its own disabled appearance.
            .block_end_style(move |s| {
                s.opacity(1.).when_else(
                    compact,
                    |s| s.pt_0().pl(px(8.)).pr(px(10.)).pb(px(9.)),
                    |s| s.px_3().pb_3(),
                )
            });
        if compact {
            return group
                .radius(0.)
                .ring_width(0.)
                .render(theme, window, cx)
                .bg(transparent_black())
                .border_0()
                .border_t_1()
                .border_color(theme.border);
        }
        group
            .radius(Theme::RADIUS_XL)
            .render(theme, window, cx)
            .bg(theme.muted)
            .when(self.disabled || !focus.is_focused(window), |s| {
                s.border_color(transparent_black())
            })
    }
}
