use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{
    Icon, Questionnaire, QuestionnaireChoice, QuestionnaireItem, QuestionnaireShortcuts,
    QuestionnaireState,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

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
    let saved = gallery.story.state::<String>(cx);
    let result = saved.read(cx).clone();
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
                    saved.update(cx, |result, _| {
                        *result = if gallery.story.case == 0 {
                            format!("Saved {} as {}.", next.value("name"), next.value("status"))
                        } else {
                            format!("Selected {} checks.", next.values("checks").len())
                        };
                    });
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
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(gallery.theme.muted_foreground)
                .when(!result.is_empty(), |s| s.child(result)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::StoryState;
    use gpui::{KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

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
        cx.simulate_keystrokes("shift-tab down");
        answers.read_with(cx, |state, _| assert!(state.value("status").is_empty()));
        activate(cx, "enter");
        answers.read_with(cx, |state, _| assert!(state.invalid()));
        cx.simulate_keystrokes("down");
        answers.read_with(cx, |state, _| {
            assert!(!state.invalid());
            assert_eq!(state.value("status"), "review");
        });
        cx.simulate_keystrokes("right");
        answers.read_with(cx, |state, _| assert_eq!(state.value("status"), "draft"));
        cx.simulate_keystrokes("up");
        cx.simulate_keystrokes("tab");
        activate(cx, "enter");
        answers.read_with(cx, |state, _| {
            assert_eq!(state.value("status"), "review");
            assert_eq!(state.current(), 1);
        });
        cx.simulate_keystrokes("down");
        activate(cx, "enter");
        answers.read_with(cx, |state, _| assert!(!state.invalid()));
        cx.simulate_keystrokes("tab tab");
        activate(cx, "enter");
        answers.read_with(cx, |state, _| assert!(state.invalid()));
        cx.simulate_input("Navigation");
        cx.simulate_keystrokes("enter");
        answers.read_with(cx, |state, _| {
            assert_eq!(state.value("name"), "Navigation");
            assert!(state.submitted());
        });
        cx.simulate_keystrokes("tab");
        activate(cx, "enter");
        cx.simulate_keystrokes("down");
        answers.read_with(cx, |state, _| {
            assert_eq!(state.current(), 0);
            assert_eq!(state.value("status"), "review");
        });
        gallery.update(cx, |gallery, cx| {
            assert_eq!(
                gallery.story.state::<String>(cx).read(cx),
                "Saved Navigation as review."
            );
        });
    }

    #[gpui::test]
    fn multiple_choice_navigation_skips_disabled_answers(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 1);
            gallery.story.set("Shortcuts", 2);
            gallery.expanded = true;
            gallery
        });
        let answers = gallery.update(cx, |gallery, cx| {
            gallery.story.state::<QuestionnaireState>(cx)
        });
        cx.simulate_keystrokes("shift-tab 1");
        let keystroke =
            cx.update(|_, cx| Keystroke::parse_with_os("1", cx.platform_info().os).unwrap());
        cx.simulate_event(KeyDownEvent {
            keystroke,
            is_held: true,
            prefer_character_input: false,
        });
        cx.simulate_keystrokes("up");
        activate(cx, "space");
        answers.read_with(cx, |state, _| {
            assert_eq!(state.values("checks"), &["focus", "mobile"]);
        });
        cx.simulate_keystrokes("3 down");
        activate(cx, "space");
        answers.read_with(cx, |state, _| {
            assert_eq!(state.values("checks"), &["mobile"])
        });
        cx.simulate_keystrokes("ctrl-enter");
        answers.read_with(cx, |state, _| assert!(state.submitted()));
    }
}
