use components::{Button, ButtonSize, ButtonVariant, Icon, Textarea, Theme};
use gpui::{
    Context, Div, FocusHandle, FontWeight, Hsla, KeyDownEvent, Role, SharedString, Window, div,
    prelude::*, px,
};

use super::{Answer, column, measure};
use crate::{WorkspaceScreen, models::plan::Question};

pub(super) fn indicator(answered: bool, t: Theme) -> (Icon, Hsla, &'static str) {
    if answered {
        (Icon::CheckCircle, t.chart[2], "Answered")
    } else {
        (Icon::ChatCircle, t.blue(), "Open question")
    }
}

fn close_editor(
    g: &mut WorkspaceScreen,
    id: &'static str,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    g.session_mut().plan.drafts.remove(id);
    window.focus(&g.focus, cx);
    cx.notify();
}

fn save_custom(
    g: &mut WorkspaceScreen,
    id: &'static str,
    value: &str,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    let value = value.trim();
    if !value.is_empty() {
        g.session_mut()
            .plan
            .answers
            .insert(id, Answer::Custom(value.into()));
        close_editor(g, id, window, cx);
    }
}

fn description(text: &'static str, t: Theme) -> Div {
    div()
        .w_full()
        .text_size(px(12.5))
        .line_height(px(17.))
        .font_weight(FontWeight::NORMAL)
        .text_color(t.muted_foreground)
        .child(text)
}

fn choices(
    question: &'static Question,
    draft: Option<&Answer>,
    focus: &FocusHandle,
    t: Theme,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let id = question.id;
    column()
        .gap(px(6.))
        .children(question.choices.iter().enumerate().map(|(i, answer)| {
            let selected = matches!(draft, Some(Answer::Suggested(index)) if *index == i);
            Button::new(("choice", i), answer.title)
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Outline)
                .hover_bg(t.blue().opacity(0.08))
                .on_click(cx.listener(move |g, _, w, cx| {
                    g.session_mut()
                        .plan
                        .answers
                        .insert(id, Answer::Suggested(i));
                    close_editor(g, id, w, cx);
                }))
                .render(Theme {
                    border: if selected { t.blue() } else { t.border },
                    ..t
                })
                .aria_description(answer.text)
                .aria_selected(selected)
                .debug_selector(move || format!("plan-choice-{id}-{i}"))
                .flex_col()
                .items_start()
                .w_full()
                .h_auto()
                .whitespace_normal()
                .px(px(12.))
                .py(px(5.))
                .gap(px(1.))
                .line_height(px(17.))
                .bg(if t.dark { t.card } else { t.background })
                .when(selected, |button| {
                    button
                        .track_focus(focus)
                        .bg(t.selection_fill())
                        .text_color(t.selection_text())
                        .pr(px(34.))
                        .child(
                            div()
                                .absolute()
                                .right(px(10.))
                                .top(px(6.))
                                .debug_selector(move || format!("plan-selected-{id}-{i}"))
                                .child(Icon::Check.render(15., t.blue())),
                        )
                })
                .child(description(answer.text, t))
        }))
}

fn custom_answer(
    g: &WorkspaceScreen,
    question: &'static Question,
    focus: FocusHandle,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let Question { id, text, .. } = *question;
    let state = &g.session().plan;
    let editing = state.answers.contains_key(id);
    let cancel = Button::new("cancel", "Cancel")
        .variant(ButtonVariant::Ghost)
        .on_click(cx.listener(move |g, _, w, cx| close_editor(g, id, w, cx)))
        .render(g.theme)
        .text_color(g.theme.muted_foreground)
        .debug_selector(move || format!("plan-cancel-{id}"));
    let Some(Answer::Custom(draft)) = state.drafts.get(id).cloned() else {
        let write = Button::new("write", "Write an answer")
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Link)
            .on_click(cx.listener(move |g, _, window, cx| {
                g.session_mut()
                    .plan
                    .drafts
                    .insert(id, Answer::Custom(SharedString::default()));
                window.focus(&focus, cx);
                cx.notify();
            }))
            .render(g.theme)
            .h(px(22.))
            .px(px(12.))
            .text_color(g.theme.blue())
            .aria_description(text)
            .debug_selector(move || format!("plan-write-{id}"));
        return div()
            .id(("answer-actions".into(), id))
            .flex()
            .items_center()
            .child(write)
            .when(editing, |row| row.child(cancel.ml_auto().h(px(22.))));
    };
    let blue = g.theme.blue();
    let t = Theme {
        input: blue.opacity(0.14),
        ring: blue,
        primary: blue,
        secondary: blue.opacity(0.22),
        ..g.theme
    };
    let empty = draft.trim().is_empty();
    let input = Textarea::new(("answer-field".into(), id), draft.clone())
        .focus_handle(&focus)
        .placeholder("Your answer…")
        .on_change(cx.listener(move |g, value: &String, _, cx| {
            g.session_mut()
                .plan
                .drafts
                .insert(id, Answer::Custom(value.clone().into()));
            cx.notify();
        }))
        .on_submit(cx.listener(move |g, value: &String, w, cx| save_custom(g, id, value, w, cx)))
        .render(t, window, cx)
        .flex_1()
        .min_h(px(Theme::CONTROL_HEIGHT))
        .max_h(px(136.))
        .py(px(5.))
        .text_size(px(13.))
        .aria_label(format!("Answer to {text}"))
        .aria_description("Enter saves your answer. Shift+Enter adds a line.")
        .debug_selector(move || format!("plan-input-{id}"))
        .when(!focus.is_focused(window), |input| {
            input
                .bg(blue.opacity(0.05))
                .hover(|s| s.border_color(blue.opacity(0.4)))
        });
    let action = if editing { "Save" } else { "Submit" };
    let submit = Button::new("submit", action)
        .aria_label(format!("{action} answer"))
        .variant(if empty {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Default
        })
        .disabled(empty)
        .on_click(cx.listener(move |g, _, w, cx| save_custom(g, id, &draft, w, cx)))
        .render(t)
        .debug_selector(move || format!("plan-submit-{id}"));
    div()
        .id(("answer-row".into(), id))
        .flex()
        .items_end()
        .gap(px(8.))
        .child(input)
        .child(cancel)
        .child(submit)
        .debug_selector(move || format!("plan-editor-{id}"))
}

fn saved(question: &'static Question, answer: &Answer, t: Theme) -> Div {
    let id = question.id;
    let body = div()
        .id("answer")
        .role(Role::Label)
        .debug_selector(move || format!("plan-answer-{id}"))
        .min_w_0();
    let body = match answer {
        Answer::Suggested(index) => {
            let choice = &question.choices[*index];
            body.aria_label(choice.title)
                .aria_description(choice.text)
                .flex()
                .flex_col()
                .gap(px(1.))
                .text_size(px(13.))
                .line_height(px(17.))
                .font_weight(FontWeight::MEDIUM)
                .child(choice.title)
                .child(description(choice.text, t))
        }
        Answer::Custom(text) => body
            .aria_label(text.clone())
            .text_size(px(14.))
            .line_height(px(20.))
            .child(text.clone()),
    };
    div().pl(px(26.)).child(body)
}

pub(super) fn render(
    g: &WorkspaceScreen,
    question: &'static Question,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let id = question.id;
    let state = &g.session().plan;
    let answer = state.answer(id);
    let draft = state.drafts.get(id);
    let focus = window
        .use_keyed_state(("answer-focus".into(), id), cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        })
        .read(cx)
        .clone();
    let answered = answer.is_some();
    let editing = !answered && state.answers.contains_key(id);
    let (icon, tint, status) = indicator(answered, t);
    let heading = div()
        .flex()
        .items_start()
        .gap(px(8.))
        .child(div().flex_none().pt(px(1.)).child(icon.render(18., tint)))
        .child(
            div()
                .debug_selector(move || format!("plan-prompt-{id}"))
                .flex_1()
                .min_w_0()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(question.text),
        )
        .when_some(answer, |heading, answer| {
            let previous = answer.clone();
            let focus = focus.clone();
            heading.child(
                Button::new("edit", "Edit")
                    .size(ButtonSize::ExtraSmall)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(move |g, _, window, cx| {
                        g.session_mut().plan.drafts.insert(id, previous.clone());
                        window.focus(&focus, cx);
                        cx.notify();
                    }))
                    .render(t)
                    .h(px(20.))
                    .text_color(t.muted_foreground)
                    .debug_selector(move || format!("plan-edit-{id}")),
            )
        });
    let content = if let Some(answer) = answer {
        saved(question, answer, t)
    } else {
        column()
            .gap(px(8.))
            .child(choices(question, draft, &focus, t, cx))
            .child(custom_answer(g, question, focus, window, cx))
    };
    measure().pt(px(12.)).child(
        column()
            .id(("question".into(), id))
            .role(Role::Group)
            .aria_label(question.text)
            .aria_description(if editing { "Editing answer" } else { status })
            .debug_selector(move || format!("plan-question-{id}"))
            .when_some(draft, |panel, draft| {
                let keep =
                    !editing && matches!(draft, Answer::Custom(text) if !text.trim().is_empty());
                panel.on_key_down(cx.listener(move |g, event: &KeyDownEvent, w, cx| {
                    if event.keystroke.key == "escape" {
                        if keep {
                            w.focus(&g.focus, cx);
                        } else {
                            close_editor(g, id, w, cx);
                        }
                        cx.stop_propagation();
                    }
                }))
            })
            .gap(px(if answered { 3. } else { 8. }))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(Theme::RADIUS_XL))
            .border_1()
            .border_color(tint.opacity(if t.dark { 0.24 } else { 0.16 }))
            .bg(tint.opacity(if t.dark { 0.12 } else { 0.055 }))
            .child(heading)
            .child(content),
    )
}
