use super::input;
use crate::{Story, previews::Host};
use components::{Field, Icon, Input, Label};
use gpui::{prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Field",
    Icon::Pencil,
    "A labeled input with help text and an optional validation message.",
    { invalid: false, disabled: false, value: text("") },
    "Default" => |host, window, cx| {
        let focus = input::focus(window, cx);
        let theme = host.theme();
        let control = Input::new("name", value)
            .invalid(invalid)
            .disabled(disabled)
            .focus_handle(&focus)
            .on_change(mock!(cx, on_change => text(value)))
            .render(theme, window, cx)
            .aria_label("Change name");
        let mut field = Field::new(
            "field",
            Label::new("Change name").disabled(disabled).for_control(&focus),
            control,
        )
        .description("Choose a name that describes the edit.");
        if invalid {
            field = field.error("Enter a change name.");
        }
        field.render(theme).w(px(384.)).max_w_full()
    },
    "Error" => props(invalid: true),
);

#[cfg(all(test, debug_assertions))]
mod tests;
