use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px, transparent_black,
};

use super::{Listener, interactive, tabs::group_focus};
use crate::{
    Button, ButtonSize, ButtonVariant, Icon, InputGroup, Orientation, Select, Textarea, Theme,
    Tooltip,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PromptMode {
    #[default]
    Agent,
    Ask,
}

impl PromptMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Agent => "Agent",
            Self::Ask => "Ask",
        }
    }
}

pub enum PromptAction {
    Edit(String),
    SelectModel(usize),
    SelectMode(PromptMode),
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
    mode: PromptMode,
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
            mode: PromptMode::Agent,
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

    pub fn mode(mut self, mode: PromptMode) -> Self {
        self.mode = mode;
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

    fn modes(&self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let modes = [PromptMode::Agent, PromptMode::Ask];
        let handles = window.use_keyed_state("mode-focus", cx, |_, cx| {
            Rc::<[_]>::from(modes.map(|_| cx.focus_handle().tab_index(0)))
        });
        let handles = handles.read(cx);
        let current = handles.iter().position(|h| h.is_focused(window));
        div()
            .id("mode")
            .role(Role::Group)
            .aria_label("Conversation mode")
            .flex()
            .flex_none()
            .p(px(2.))
            .rounded_full()
            .bg(theme.secondary)
            .children(modes.into_iter().enumerate().map(|(i, mode)| {
                let selected = mode == self.mode;
                let label = mode.label();
                let action = self.action.clone();
                let button = interactive(label.into(), Role::Button, theme, self.disabled)
                    .debug_selector(move || label.into())
                    .aria_label(label)
                    .aria_toggled(selected.into())
                    .justify_center()
                    .rounded_full()
                    .w(px(54.))
                    .h(px(24.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.muted_foreground)
                    .when(selected, |s| {
                        s.bg(theme.background)
                            .text_color(theme.foreground)
                            .shadow(vec![theme.surface_ring()])
                    })
                    .focus_visible(|s| s.shadow(vec![theme.focus_ring(1.).spread_radius(px(2.))]))
                    .when(!selected && !self.disabled, |s| {
                        s.hover(|s| s.bg(theme.accent).text_color(theme.foreground))
                    })
                    .child(label);
                if self.disabled {
                    return button;
                }
                group_focus(
                    button,
                    handles,
                    i,
                    current.map_or(selected, |n| n == i),
                    Orientation::Horizontal,
                )
                .on_click(move |_, w, cx| {
                    if !selected {
                        action(&PromptAction::SelectMode(mode), w, cx);
                    }
                })
            }))
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        window.with_element_namespace(self.id.clone(), |window| self.composer(theme, window, cx))
    }

    fn composer(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let modes = self.modes(theme, window, cx);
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
        let select = self.action.clone();
        let model = Select::new("model", self.models)
            .selected(self.model)
            .disabled(self.disabled)
            .pill()
            .on_select(move |i, w, cx| select(&PromptAction::SelectModel(*i), w, cx))
            .render(theme, window, cx)
            .w(px(108.))
            .flex_none()
            .aria_label("Model")
            .debug_selector(|| "prompt-model".into());
        let options = div()
            .flex()
            .flex_wrap()
            .min_w_0()
            .items_center()
            .gap_1()
            .child(paperclip)
            .child(model)
            .child(modes);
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
