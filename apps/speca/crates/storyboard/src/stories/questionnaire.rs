use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{
    Icon, Questionnaire, QuestionnaireChoice, QuestionnaireItem, QuestionnaireShortcuts,
    QuestionnaireState,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Questionnaire",
    Icon::Checkbox,
    "Collect a status and change name in two steps.",
    render,
)
.controls(&[Control::Choice(
    "Shortcuts",
    &["None", "Letters", "Numbers"],
    0,
)])
.cases(&["Required", "Multiple choice"]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let state = gallery.story.state::<QuestionnaireState>(cx);
    let answers = state.read(cx);
    let mut questionnaire = Questionnaire::new("survey", answers);
    if gallery.story.case == 0 {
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
    let result = if !answers.submitted() {
        None
    } else if gallery.story.case == 0 {
        Some(format!(
            "Saved {} as {}.",
            answers.value("name"),
            answers.value("status")
        ))
    } else {
        Some(format!(
            "Selected {} checks.",
            answers.values("checks").len()
        ))
    };
    questionnaire = match gallery.story.value("Shortcuts") {
        1 => questionnaire.shortcuts(QuestionnaireShortcuts::Letters),
        2 => questionnaire.shortcuts(QuestionnaireShortcuts::Numbers),
        _ => questionnaire,
    };
    let form = questionnaire
        .submit_label("Save answers")
        .on_change(
            cx.listener(move |gallery, next: &QuestionnaireState, _, cx| {
                if next.submitted() {
                    gallery.story.log("Saved answers");
                } else if next.invalid() {
                    gallery.story.log("Required answer missing");
                } else if state.read(cx).current() != next.current() {
                    gallery
                        .story
                        .log(format!("Opened question {}", next.current() + 1));
                }
                state.update(cx, |state, _| *state = next.clone());
                cx.notify();
            }),
        )
        .render(gallery.theme, window, cx);
    div()
        .id("questions")
        .w(px(460.))
        .max_w_full()
        .max_h_full()
        .overflow_y_scroll()
        .p(px(6.))
        .child(form)
        .child(
            div()
                .mt_4()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(gallery.theme.muted_foreground)
                .children(result),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::StoryState;
    use gpui::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

    fn activate(cx: &mut VisualTestContext, key: &str) {
        let keystroke =
            cx.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent { keystroke });
    }

    #[gpui::test]
    fn validates_and_submits_with_the_keyboard(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 0);
            gallery.expanded = true;
            gallery
        });
        let answers = gallery.update(cx, |gallery, cx| {
            gallery.story.state::<QuestionnaireState>(cx)
        });
        cx.simulate_keystrokes("shift-tab");
        activate(cx, "enter");
        answers.read_with(cx, |state, _| assert!(state.invalid()));
        cx.simulate_keystrokes("shift-tab");
        activate(cx, "space");
        cx.simulate_keystrokes("tab");
        activate(cx, "enter");
        answers.read_with(cx, |state, _| {
            assert_eq!(state.value("status"), "review");
            assert_eq!(state.current(), 1);
        });
        cx.simulate_keystrokes("shift-tab shift-tab");
        cx.simulate_input("Navigation");
        cx.simulate_keystrokes("enter");
        answers.read_with(cx, |state, _| {
            assert_eq!(state.value("name"), "Navigation");
            assert!(state.submitted());
        });
    }
}
