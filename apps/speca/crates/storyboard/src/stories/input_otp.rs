use super::input;
use crate::{Gallery, catalog::Story};
use components::{Icon, InputOtp, Label, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Input OTP",
    Icon::Keyboard,
    "Type or paste a six-digit verification code.",
    render,
)
.controls(input::STATES);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    let value = input::value(gallery, cx);
    let disabled = gallery.story.enabled("Disabled");
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Label::new("Verification code")
                .disabled(disabled)
                .for_control(&focus)
                .render(gallery.theme),
        )
        .child(
            InputOtp::new("verification", &value)
                .focus_handle(&focus)
                .disabled(disabled)
                .invalid(gallery.story.enabled("Invalid"))
                .on_change(input::change(cx))
                .render(gallery.theme, window, cx)
                .aria_label("Verification code"),
        )
        .child(
            div()
                .meta_text()
                .text_color(gallery.theme.muted_foreground)
                .child(if value.len() == 6 {
                    "Code complete."
                } else {
                    "Enter six digits."
                }),
        )
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn rejected_otp_characters_do_not_emit_edits(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input OTP");
    cx.simulate_input("abc");
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    cx.simulate_input("123456");
    let edits = gallery.read_with(cx, |g, _| g.story.actions.len());
    cx.simulate_keystrokes("home");
    cx.simulate_input("x");
    cx.simulate_input("1");
    cx.simulate_input("9");
    gallery.update(cx, |g, cx| {
        assert_eq!(input::value(g, cx), "193456");
        assert_eq!(g.story.actions.len(), edits + 1);
    });
}
