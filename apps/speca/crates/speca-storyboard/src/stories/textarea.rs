use crate::{Story, previews::Host};
use components::{Icon, Textarea};
use gpui::{div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Textarea",
    Icon::TextAlignLeft,
    "Write a description across multiple lines.",
    {
        disabled: false,
        invalid: false,
        value: text(""),
        placeholder: text("Describe the change"),
    },
    "Default" => |host, window, cx| {
        div().w(px(288.)).child(
            Textarea::new("description", value)
                .disabled(disabled)
                .invalid(invalid)
                .placeholder(placeholder)
                .on_change(mock!(cx, on_change => text(value)))
                .render(host.theme(), window, cx)
                .aria_label("Change description"),
        )
    },
    "Invalid" => props(invalid: true, value: text("Incomplete description")),
);

#[cfg(test)]
mod tests;
