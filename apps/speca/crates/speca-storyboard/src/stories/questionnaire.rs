use crate::{Story, previews::Host};
use components::{
    Icon, Questionnaire, QuestionnaireChoice, QuestionnaireItem, QuestionnaireShortcuts,
    QuestionnaireState,
};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Questionnaire",
    Icon::Checkbox,
    "Single choice, multiple choice and text answers with optional keyboard shortcuts.",
    { shortcuts: choice(&["None", "Letters", "Numbers"], 0), multiple: false },
    "Single choice" => |host, window, cx| {
        let state = host.state::<QuestionnaireState>(cx);
        let mut questionnaire = Questionnaire::new("survey", state.read(cx));
        if multiple {
            questionnaire = questionnaire.item(
                QuestionnaireItem::new("checks", "Which checks should run?")
                    .multiple(true)
                    .choice(QuestionnaireChoice::new("focus", "Keyboard focus"))
                    .choice(QuestionnaireChoice::new("mobile", "Narrow layouts"))
                    .choice(QuestionnaireChoice::new("contrast", "Color contrast").disabled(true)),
            );
        } else {
            questionnaire = questionnaire
                .item(
                    QuestionnaireItem::new("status", "Which status fits this change?")
                        .description("Select one option to continue.")
                        .choice(QuestionnaireChoice::new("draft", "Draft"))
                        .choice(QuestionnaireChoice::new("review", "In review"))
                        .required(true),
                )
                .item(
                    QuestionnaireItem::new("name", "What is the change called?")
                        .placeholder("Update navigation")
                        .required(true),
                );
        }
        questionnaire = match shortcuts {
            1 => questionnaire.shortcuts(QuestionnaireShortcuts::Letters),
            2 => questionnaire.shortcuts(QuestionnaireShortcuts::Numbers),
            _ => questionnaire,
        };
        let form = questionnaire
            .submit_label("Save answers")
            .on_change(cx.listener(move |host, next: &QuestionnaireState, _, cx| {
                if next.submitted() {
                    host.log("Submitted");
                } else if next.invalid() {
                    host.log("Required answer missing");
                } else if state.read(cx).current() != next.current() {
                    host.log(format!("Opened question {}", next.current() + 1));
                }
                state.update(cx, |state, _| *state = next.clone());
                cx.notify();
            }))
            .render(host.theme(), window, cx);
        div()
            .id("questions")
            .w(px(448.).min(window.viewport_size().width * 0.85) + px(12.))
            .max_w_full()
            .max_h_full()
            .overflow_y_scroll()
            .p(px(6.))
            .child(form)
    },
    "Multiple choice" => props(multiple: true),
    "Text" => state(QuestionnaireState::at(1)),
    "Error" => state(QuestionnaireState::default().with_error()),
);

#[cfg(test)]
mod tests;
