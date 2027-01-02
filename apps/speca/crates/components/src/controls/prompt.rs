mod commands;
mod picker;

use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, SharedString, Stateful, Window, div, prelude::*,
    px,
};

use super::Listener;
use crate::{Button, ButtonSize, ButtonVariant, Icon, InputGroup, Textarea, Theme, Tooltip};

#[derive(Clone, Copy)]
pub enum PromptMenu {
    Effort,
    Models,
}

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
    placeholder: Option<SharedString>,
    commands: Option<commands::Commands>,
    models: Vec<SharedString>,
    model: usize,
    efforts: Vec<SharedString>,
    effort: usize,
    show_effort: bool,
    busy: bool,
    running: bool,
    progress: Option<AnyElement>,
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
            placeholder: None,
            commands: None,
            models: models.into_iter().map(Into::into).collect(),
            model: 0,
            efforts: Vec::new(),
            effort: 0,
            show_effort: true,
            busy: false,
            running: false,
            progress: None,
            editing: false,
            compact: false,
            disabled: false,
            focus: None,
            action: Rc::new(|_, _, _| {}),
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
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

    /// Hide the effort label on narrow toolbars. It remains editable in the picker.
    pub fn show_effort(mut self, show: bool) -> Self {
        self.show_effort = show;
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

    /// Replace the idle send button with progress controls. A draft restores
    /// the send button alongside them so the user can queue a follow-up.
    pub fn progress(mut self, controls: impl IntoElement) -> Self {
        self.progress = Some(controls.into_any_element());
        self
    }

    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    /// Blend the composer into the footer of a chat window.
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

    pub fn render(mut self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        window.with_element_namespace(self.id.clone(), |window| {
            let focus = self.focus.take().unwrap_or_else(|| {
                window
                    .use_keyed_state("prompt-focus", cx, |_, cx| {
                        cx.focus_handle().tab_index(0).tab_stop(true)
                    })
                    .read(cx)
                    .clone()
            });
            if !self.disabled
                && let Some(commands) = self.commands.take()
            {
                return commands.render(self, focus, theme, window, cx);
            }
            self.composer(focus, theme, window, cx)
        })
    }

    /// Render the composer’s model control with its menu open in the surrounding layout.
    pub fn render_menu(
        mut self,
        menu: PromptMenu,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        window.with_element_namespace(self.id.clone(), |window| {
            self.picker(Some(menu), theme, window, cx)
        })
    }

    fn picker(
        &mut self,
        menu: Option<PromptMenu>,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        picker::ModelPicker {
            models: std::mem::take(&mut self.models),
            model: self.model,
            efforts: std::mem::take(&mut self.efforts),
            effort: self.effort,
            action: self.action.clone(),
            menu,
            theme,
        }
        .trigger(self.disabled, self.compact, self.show_effort, window, cx)
    }

    fn composer(
        mut self,
        focus: FocusHandle,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let picker = self.picker(None, theme, window, cx);
        let stop = self.action.clone();
        let compact = self.compact;
        let has_progress = self.progress.is_some();
        let busy = self.busy || self.running || has_progress;
        let empty = self.value.trim().is_empty();
        let change = self.action.clone();
        let submit = self.action.clone();
        let placeholder = self.placeholder.unwrap_or_else(|| {
            match (compact, busy) {
                (true, false) => "Ask the agent…",
                (true, true) => "Queue a follow-up…",
                (false, false) => "Ask about this workspace…",
                (false, true) => "Add a follow-up to the queue…",
            }
            .into()
        });
        let editor = Textarea::new("message", self.value)
            .placeholder(placeholder)
            .focus_handle(&focus)
            .disabled(self.disabled)
            .on_change(move |text, w, cx| change(&PromptAction::Edit(text.clone()), w, cx))
            .on_submit(move |text, w, cx| {
                if !text.trim().is_empty() {
                    submit(&PromptAction::Submit, w, cx);
                }
            });
        let attach = self.action.clone();
        let attach = if compact {
            Button::icon_action(
                "attach",
                "Attach files",
                Icon::Plus.render(18., theme.foreground),
            )
            .hover_bg(theme.accent)
        } else {
            Button::new("attach", "Attach files")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .icon(Icon::Paperclip)
                .icon_color(theme.muted_foreground)
        }
        .disabled(self.disabled)
        .on_click(move |_, w, cx| attach(&PromptAction::Attach, w, cx))
        .render(theme)
        .debug_selector(|| "prompt-attach".into())
        .when(!self.disabled, |button| {
            Tooltip::new("attach-tip", button, "Attach files").render(theme, window, cx)
        });
        let options = div()
            .flex()
            .min_w_0()
            .items_center()
            .gap_1()
            .when_else(compact, |s| s.flex_1().justify_between(), |s| s.flex_wrap())
            .child(attach)
            .child(picker);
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
                theme.muted_foreground.opacity(0.82)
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
            .children(self.progress)
            .when(self.running && !has_progress, |s| {
                let button = Button::new("stop", "Stop")
                    .variant(ButtonVariant::Outline)
                    .icon(Icon::Square)
                    .icon_color(theme.muted_foreground)
                    .disabled(self.disabled)
                    .on_click(move |_, w, cx| stop(&PromptAction::Stop, w, cx))
                    .render(theme)
                    .text_color(theme.muted_foreground)
                    .debug_selector(|| "prompt-stop".into());
                s.child(button)
            })
            .when(!has_progress || !empty, |s| s.child(send));
        let group = InputGroup::new(self.id, editor)
            .block_end(
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .gap_2()
                    .when(!compact, |s| s.flex_wrap())
                    .justify_between()
                    .child(options)
                    .child(actions),
            )
            .editor_style(move |s| {
                s.when_else(
                    compact,
                    |s| s.min_h(px(46.)).max_h(px(106.)).px(px(18.)).py(px(13.)),
                    |s| s.min_h(px(80.)).max_h(px(144.)).px_4().py_3(),
                )
                .justify_start()
                .aria_label("Message the agent")
                .debug_selector(|| "prompt-editor".into())
            })
            // Every toolbar control handles its own disabled appearance.
            .block_end_style(move |s| s.opacity(1.).px_3().pb_3().when(compact, |s| s.pt_0()));
        if compact {
            return group.bordered(false).render(theme, window, cx);
        }
        group
            .radius(Theme::RADIUS_2XL)
            .render(theme, window, cx)
            .bg(theme.popover)
            .when(self.disabled || !focus.is_focused(window), |s| {
                s.border_color(theme.border)
            })
    }
}
