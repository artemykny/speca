use super::Host;
use components::{
    Questionnaire, QuestionnaireChoice, QuestionnaireItem, QuestionnaireShortcuts,
    QuestionnaireState, UiText,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let state = host.state::<QuestionnaireState>(cx);
    let saved = host.state::<String>(cx);
    let result = saved.read(cx).clone();
    let answers = state.read(cx);
    let mut questionnaire = Questionnaire::new("survey", answers);
    if host.case() == 0 {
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
                saved.update(cx, |result, _| {
                    *result = if host.case() == 0 {
                        format!("Saved {} as {}.", next.value("name"), next.value("status"))
                    } else {
                        format!("Selected {} checks.", next.values("checks").len())
                    };
                });
                host.log("Saved answers");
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
        .child(
            div()
                .id("result")
                .role(Role::Status)
                .aria_label(result.clone())
                .mt_4()
                .meta_text()
                .text_color(host.theme().muted_foreground)
                .when(!result.is_empty(), |s| s.child(result)),
        )
        .into_any_element()
}
