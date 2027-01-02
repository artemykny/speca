use super::Host;
use components::{
    Questionnaire, QuestionnaireChoice, QuestionnaireItem, QuestionnaireShortcuts,
    QuestionnaireState,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let state = host.state_with(cx, || match host.case() {
        2 => QuestionnaireState::at(1),
        3 => QuestionnaireState::default().with_error(),
        _ => QuestionnaireState::default(),
    });
    let answers = state.read(cx);
    let mut questionnaire = Questionnaire::new("survey", answers);
    if host.case() != 1 {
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
    } else {
        questionnaire = questionnaire.item(
            QuestionnaireItem::new("checks", "Which checks should run?")
                .multiple(true)
                .choice(QuestionnaireChoice::new("focus", "Keyboard focus"))
                .choice(QuestionnaireChoice::new("mobile", "Narrow layouts"))
                .choice(QuestionnaireChoice::new("contrast", "Color contrast").disabled(true)),
        );
    }
    questionnaire = match host.value("Shortcuts") {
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
        .into_any_element()
}
