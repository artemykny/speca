use super::input;
use crate::{Story, previews::Host};
use components::{Icon, InputOtp, Label, UiText};
use gpui::{div, prelude::*};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Input OTP",
    Icon::Keyboard,
    "Six digit slots for a verification code.",
    { disabled: false, invalid: false, code: text("") },
    "Empty" => |host, window, cx| {
        let focus = input::focus(window, cx);
        let complete = code.chars().filter(char::is_ascii_digit).count() >= 6;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Label::new("Verification code")
                    .disabled(disabled)
                    .for_control(&focus)
                    .render(host.theme()),
            )
            .child(
                InputOtp::new("verification", &code)
                    .focus_handle(&focus)
                    .disabled(disabled)
                    .invalid(invalid)
                    .on_change(mock!(cx, on_change => text(code)))
                    .render(host.theme(), window, cx)
                    .aria_label("Verification code"),
            )
            .child(
                div()
                    .meta_text()
                    .text_color(host.theme().muted_foreground)
                    .child(if complete {
                        "Code complete."
                    } else {
                        "Enter six digits."
                    }),
            )
    },
    "Filled" => props(code: text("193456")),
);

#[cfg(test)]
mod tests;
