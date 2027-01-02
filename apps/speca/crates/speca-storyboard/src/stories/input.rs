use crate::{Story, previews::Host};
use components::{Icon, Input, InputSize};
use gpui::{App, Context, FocusHandle, Window, div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Input",
    Icon::Type,
    "Enter a single line of text.",
    {
        size: InputSize::Default,
        disabled: false,
        invalid: false,
        value: text(""),
        placeholder: text("Describe the change"),
    },
    "Default" => |host, window, cx| {
        div().w(px(288.)).child(
            Input::new("description", value)
                .size(size)
                .disabled(disabled)
                .invalid(invalid)
                .placeholder(placeholder)
                .on_change(mock!(cx, on_change => text(value)))
                .on_submit(submit(cx))
                .render(host.theme(), window, cx)
                .debug_selector(|| "description-input".into())
                .aria_label("Change description"),
        )
    },
    "Invalid" => props(invalid: true, value: text("Incomplete description")),
);

pub(super) fn focus(window: &mut Window, cx: &mut App) -> FocusHandle {
    components::control_focus("label-focus", window, cx)
}

pub(super) fn submit<H: Host>(
    cx: &Context<H>,
) -> impl Fn(&String, &mut Window, &mut App) + 'static {
    cx.listener(|host, value: &String, _, cx| {
        host.log(format!("Submitted “{value}”"));
        cx.notify();
    })
}

#[cfg(test)]
mod tests;
