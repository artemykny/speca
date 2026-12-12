use super::input;
use crate::{Gallery, catalog::Story};
use components::{Icon, InputOtp, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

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
        .w(px(232.))
        .flex()
        .flex_col()
        .gap_3()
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
                .text_color(gallery.theme.muted_foreground)
                .child(if value.len() == 6 {
                    "Code complete."
                } else {
                    "Enter six digits."
                }),
        )
        .into_any_element()
}
