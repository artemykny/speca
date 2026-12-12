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
        let busy = self.busy || self.running;
        let empty = self.value.trim().is_empty();
        let change = self.action.clone();
        let submit = self.action.clone();
        let editor = Textarea::new("message", self.value)
            .placeholder(if busy {
                "Add a follow-up to the queue…"
            } else {
                "Ask about this workspace…"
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
        let paperclip = Button::new("attach", "Attach files")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSmall)
            .icon(Icon::Paperclip)
            .icon_color(theme.muted_foreground)
            .disabled(self.disabled)
            .on_click(move |_, w, cx| attach(&PromptAction::Attach, w, cx))
            .render(Theme {
                muted: theme.accent,
                ..theme
            })
            .size(px(32.))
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
        .trigger(self.disabled, window, cx);
        let options = div()
            .flex()
            .flex_wrap()
            .min_w_0()
            .items_center()
            .gap_1()
            .child(paperclip)
            .child(picker);
        let stop = self.action.clone();
        let send = self.action;
        let actions = div()
            .flex()
            .ml_auto()
            .flex_none()
            .items_center()
            .gap_2()
            .when(self.running, |s| {
                s.child(
                    Button::new("stop", "Stop")
                        .variant(ButtonVariant::Outline)
                        .icon(Icon::Square)
                        .icon_color(theme.muted_foreground)
                        .disabled(self.disabled)
                        .on_click(move |_, w, cx| stop(&PromptAction::Stop, w, cx))
                        .render(theme)
                        .text_color(theme.muted_foreground)
                        .h(px(32.))
                        .rounded(px(Theme::RADIUS_2XL))
                        .pl_4()
                        .debug_selector(|| "prompt-stop".into()),
                )
            })
            .child(
                Button::new(
                    "send",
                    if busy {
                        "Queue message"
                    } else if self.editing {
                        "Send edited message"
                    } else {
                        "Send message"
                    },
                )
                .size(ButtonSize::IconSmall)
                .icon(Icon::ArrowUp)
                .disabled(self.disabled || empty)
                .on_click(move |_, w, cx| send(&PromptAction::Submit, w, cx))
                .render(theme)
                .size(px(32.))
                .rounded(px(Theme::RADIUS_2XL))
                .debug_selector(|| "prompt-send".into()),
            );
        InputGroup::new(self.id, editor)
            .block_end(
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .flex_wrap()
                    .gap_2()
                    .justify_between()
                    .child(options)
                    .child(actions),
            )
            .editor_style(|s| {
                s.min_h(px(80.))
                    .max_h(px(144.))
                    .px_4()
                    .py_3()
                    .justify_start()
                    .aria_label("Message the agent")
                    .debug_selector(|| "prompt-editor".into())
            })
            // Every toolbar control handles its own disabled appearance.
            .block_end_style(|s| s.px_3().pb_3().opacity(1.))
            .radius(Theme::RADIUS_3XL)
            .render(theme, window, cx)
            .bg(theme.muted)
            .when(self.disabled || !focus.is_focused(window), |s| {
                s.border_color(transparent_black())
            })
    }
}
