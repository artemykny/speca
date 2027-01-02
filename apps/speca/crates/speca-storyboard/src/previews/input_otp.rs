use super::Host;
use super::input;
use components::{InputOtp, Label, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let value = host
        .state_with(cx, || (host.case() == 1).then(|| "193456".to_owned()))
        .read(cx)
        .clone()
        .unwrap_or_default();
    let disabled = host.enabled("Disabled");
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
            InputOtp::new("verification", &value)
                .focus_handle(&focus)
                .disabled(disabled)
                .invalid(host.enabled("Invalid"))
                .on_change(input::change(cx))
                .render(host.theme(), window, cx)
                .aria_label("Verification code"),
        )
        .child(
            div()
                .meta_text()
                .text_color(host.theme().muted_foreground)
                .child(if value.len() == 6 {
                    "Code complete."
                } else {
                    "Enter six digits."
                }),
        )
        .into_any_element()
}
