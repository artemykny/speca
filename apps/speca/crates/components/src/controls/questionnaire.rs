use std::{collections::HashMap, rc::Rc};

use gpui::{
    App, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, div, prelude::*, px,
};

use super::{Listener, interactive};
use crate::{Button, ButtonVariant, Icon, Input, Theme};

#[derive(Clone, Copy)]
pub enum QuestionnaireShortcuts {
    Letters,
    Numbers,
}

impl QuestionnaireShortcuts {
    fn key(self, index: usize) -> Option<char> {
        match self {
            Self::Letters if index < 26 => Some((b'A' + index as u8) as char),
            Self::Numbers if index < 9 => Some((b'1' + index as u8) as char),
            _ => None,
        }
    }
}

pub struct QuestionnaireChoice {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
}

impl QuestionnaireChoice {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub struct QuestionnaireItem {
    name: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    choices: Vec<QuestionnaireChoice>,
    placeholder: SharedString,
    required: bool,
    multiple: bool,
    disabled: bool,
}

impl QuestionnaireItem {
    pub fn new(name: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            description: None,
            placeholder: "".into(),
            choices: Vec::new(),
            required: false,
            multiple: false,
            disabled: false,
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn choice(mut self, choice: QuestionnaireChoice) -> Self {
        self.choices.push(choice);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Clone, Default)]
pub struct QuestionnaireState {
    current: usize,
    answers: HashMap<SharedString, Vec<SharedString>>,
    invalid: bool,
    submitted: bool,
}

enum Action {
    Select(usize),
    Text(SharedString),
    Previous,
    Skip,
    Next,
}

impl QuestionnaireState {
    pub fn current(&self) -> usize {
        self.current
    }

    pub fn submitted(&self) -> bool {
        self.submitted
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn values(&self, name: &str) -> &[SharedString] {
        self.answers
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn value(&self, name: &str) -> &str {
        self.values(name)
            .first()
            .map(|value| &**value)
            .unwrap_or_default()
    }

    fn apply(&mut self, action: Action, item: &QuestionnaireItem, last: bool) {
        self.submitted = false;
        self.invalid = false;
        match action {
            Action::Select(index) => {
                let Some(choice) = item.choices.get(index) else {
                    return;
                };
                if item.disabled || choice.disabled {
                    return;
                }
                let answers = self.answers.entry(item.name.clone()).or_default();
                if !item.multiple {
                    answers.clear();
                }
                if let Some(position) = answers.iter().position(|answer| answer == &choice.value) {
                    answers.remove(position);
                } else {
                    answers.push(choice.value.clone());
                }
            }
            Action::Text(value) => {
                self.answers.insert(item.name.clone(), vec![value]);
            }
            Action::Previous => self.current = self.current.saturating_sub(1),
            Action::Skip | Action::Next => {
                if matches!(action, Action::Skip) && !item.required {
                    self.answers.remove(&item.name);
                }
                if item.required && self.value(&item.name).trim().is_empty() {
                    self.invalid = true;
                } else if last {
                    self.submitted = true;
                } else {
                    self.current += 1;
                }
            }
        }
    }
}

pub struct Questionnaire {
    id: ElementId,
    state: QuestionnaireState,
    items: Vec<QuestionnaireItem>,
    shortcuts: Option<QuestionnaireShortcuts>,
    submit: SharedString,
    on_change: Option<Box<Listener<QuestionnaireState>>>,
}

impl Questionnaire {
    pub fn new(id: impl Into<ElementId>, state: &QuestionnaireState) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            items: Vec::new(),
            shortcuts: None,
            submit: "Submit".into(),
            on_change: None,
        }
    }

    pub fn item(mut self, item: QuestionnaireItem) -> Self {
        if !item.disabled {
            self.items.push(item);
        }
        self
    }

    pub fn shortcuts(mut self, shortcuts: QuestionnaireShortcuts) -> Self {
        self.shortcuts = Some(shortcuts);
        self
    }

    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.submit = label.into();
        self
    }

    /// Retain the supplied state for the next render. Check `submitted()` for a valid submission.
    pub fn on_change(
        mut self,
        listener: impl Fn(&QuestionnaireState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(listener));
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .min_w_0()
            .w_full()
            .gap_6()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.foreground);
        let total = self.items.len();
        if total == 0 {
            return root;
        }
        let mut state = self.state;
        state.current = state.current.min(total - 1);
        let current = state.current;
        let item = Rc::new(self.items.into_iter().nth(current).unwrap());
        let last = current + 1 == total;
        let dispatch = {
            let item = item.clone();
            let state = state.clone();
            Rc::new(move |action, window: &mut Window, cx: &mut App| {
                let mut next = state.clone();
                next.apply(action, &item, last);
                if let Some(on_change) = &self.on_change {
                    on_change(&next, window, cx);
                }
            })
        };
        let mut root = root.when(total > 1, |s| {
            s.child(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.muted_foreground)
                    .child(format!("Question {} of {}", current + 1, total)),
            )
        });
        let mut question = div().flex().flex_col().min_w_0().gap_5().child(
            div()
                .child(
                    div()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(item.title.clone()),
                )
                .when_some(item.description.clone(), |s, text| {
                    s.child(div().text_color(theme.muted_foreground).child(text))
                }),
        );
        if item.choices.is_empty() {
            let change = dispatch.clone();
            let submit = dispatch.clone();
            let input = Input::new(item.name.clone(), state.value(&item.name).to_owned())
                .placeholder(item.placeholder.clone())
                .invalid(state.invalid)
                .on_change(move |text, window, cx| {
                    change(Action::Text(text.clone().into()), window, cx)
                })
                .on_submit(move |_, window, cx| submit(Action::Next, window, cx));
            question = question.child(window.with_id(self.id, |window| {
                input
                    .render(theme, window, cx)
                    .aria_label(item.title.clone())
            }));
        } else {
            let mut keymap = Vec::new();
            let choices = item.choices.iter().enumerate().map(|(index, choice)| {
                let checked = state.values(&item.name).contains(&choice.value);
                let shortcut = if !choice.disabled
                    && let Some(key) = self.shortcuts.and_then(|keys| keys.key(keymap.len()))
                {
                    keymap.push((key, index));
                    Some(key)
                } else {
                    None
                };
                let offset = px(if choice.description.is_some() {
                    2.
                } else {
                    1.8
                });
                let mut row = interactive(
                    index.into(),
                    if item.multiple {
                        Role::CheckBox
                    } else {
                        Role::RadioButton
                    },
                    theme,
                    choice.disabled,
                )
                .aria_label(choice.label.clone())
                .aria_toggled(checked.into())
                .items_start()
                .min_h(px(44.))
                .gap_3()
                .px_4()
                .py_3()
                .border_1()
                .rounded(px(Theme::RADIUS_XL))
                .focus_visible(|s| {
                    let bg = if checked {
                        theme.background.blend(theme.primary.opacity(0.1))
                    } else {
                        theme.background
                    };
                    s.bg(bg)
                        .border_color(theme.ring)
                        .shadow(vec![theme.focus_ring(0.5)])
                })
                .border_color(if state.invalid {
                    theme.destructive
                } else if checked {
                    theme.primary.opacity(0.4)
                } else {
                    theme.border
                })
                .when(checked, |s| s.bg(theme.primary.opacity(0.1)))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .mt(offset)
                        .size(px(16.))
                        .border_1()
                        .border_color(theme.input)
                        .bg(theme.background)
                        .when_else(item.multiple, |s| s.rounded(px(5.)), |s| s.rounded_full())
                        .when(checked, |s| {
                            s.bg(theme.primary).border_color(theme.primary).when_else(
                                item.multiple,
                                |s| {
                                    s.child(
                                        Icon::CheckRegular.render(14., theme.primary_foreground),
                                    )
                                },
                                |s| {
                                    s.child(
                                        div()
                                            .size(px(if theme.dark { 10. } else { 8. }))
                                            .rounded_full()
                                            .bg(theme.primary_foreground),
                                    )
                                },
                            )
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .line_height(px(19.25))
                        .child(choice.label.clone())
                        .when_some(choice.description.clone(), |s, text| {
                            s.child(div().mt_1().text_color(theme.muted_foreground).child(text))
                        }),
                )
                .when_some(shortcut, |s, key| {
                    s.child(
                        div()
                            .relative()
                            .top(offset)
                            .size(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .border_1()
                            .border_color(theme.primary.opacity(0.1))
                            .bg(theme.background.opacity(0.8))
                            .font_family(if cfg!(target_os = "macos") {
                                "Menlo"
                            } else {
                                "monospace"
                            })
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(10.))
                            .line_height(px(10.))
                            .text_color(theme.muted_foreground)
                            .child(key.to_string()),
                    )
                });
                if !choice.disabled {
                    let select = dispatch.clone();
                    row = row
                        .when(!checked, |s| s.hover(|s| s.bg(theme.muted)))
                        .on_click(move |_, window, cx| select(Action::Select(index), window, cx));
                }
                row
            });
            question = question.child(div().flex().flex_col().gap_3().children(choices));
            if !keymap.is_empty() {
                let select = dispatch.clone();
                root = root.tab_index(0).on_key_down(move |event, window, cx| {
                    let key = &event.keystroke;
                    if key.modifiers.platform || key.modifiers.control || key.modifiers.alt {
                        return;
                    }
                    if let Some((_, index)) = keymap
                        .iter()
                        .find(|(shortcut, _)| key.key.eq_ignore_ascii_case(&shortcut.to_string()))
                    {
                        select(Action::Select(*index), window, cx);
                        cx.stop_propagation();
                    }
                });
            }
        }
        let previous = dispatch.clone();
        let skip = dispatch.clone();
        root.child(question)
            .when(state.invalid, |s| {
                s.aria_description("Answer this question to continue.")
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(current > 0, |s| {
                        s.child(
                            Button::new("previous", "Previous")
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_, window, cx| {
                                    previous(Action::Previous, window, cx)
                                })
                                .render(theme),
                        )
                    })
                    .child(div().flex_1())
                    .when(!item.required, |s| {
                        s.child(
                            Button::new("skip", "Skip")
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_, window, cx| skip(Action::Skip, window, cx))
                                .render(theme),
                        )
                    })
                    .child(
                        Button::new("next", if last { self.submit } else { "Next".into() })
                            .on_click(move |_, window, cx| dispatch(Action::Next, window, cx))
                            .render(theme),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_steps_preserve_answers_when_revisited() {
        let first = QuestionnaireItem::new("status", "Status")
            .required(true)
            .choice(QuestionnaireChoice::new("archived", "Archived").disabled(true))
            .choice(QuestionnaireChoice::new("draft", "Draft"));
        let last = QuestionnaireItem::new("name", "Name").required(true);
        let mut state = QuestionnaireState::default();
        state.apply(Action::Select(0), &first, false);
        state.apply(Action::Next, &first, false);
        assert!(state.invalid());
        assert_eq!(state.current(), 0);
        state.apply(Action::Select(1), &first, false);
        state.apply(Action::Next, &first, false);
        assert_eq!(state.current(), 1);
        state.apply(Action::Text(" ".into()), &last, true);
        state.apply(Action::Next, &last, true);
        assert!(!state.submitted());
        state.apply(Action::Text("Update navigation".into()), &last, true);
        state.apply(Action::Previous, &last, true);
        assert_eq!(state.value("status"), "draft");
        state.apply(Action::Next, &first, false);
        state.apply(Action::Next, &last, true);
        assert!(state.submitted());
        assert_eq!(state.value("name"), "Update navigation");
    }

    #[test]
    fn multiple_choices_toggle_and_skip_clears_the_answer() {
        let item = QuestionnaireItem::new("parts", "Parts")
            .multiple(true)
            .choice(QuestionnaireChoice::new("a", "A"))
            .choice(QuestionnaireChoice::new("b", "B"));
        let mut state = QuestionnaireState::default();
        for index in [0, 1, 0] {
            state.apply(Action::Select(index), &item, true);
        }
        assert_eq!(state.values("parts"), &["b"]);
        state.apply(Action::Skip, &item, true);
        assert!(state.values("parts").is_empty());
        assert!(state.submitted());
    }
}
