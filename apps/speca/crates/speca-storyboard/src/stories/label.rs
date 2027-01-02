use super::input;
use crate::{Story, previews::Host};
use components::{Icon, Input, Label};
use gpui::{div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Label",
    Icon::Type,
    "Click the label to focus its control.",
    {
        label: text("Change name"),
        value: text(""),
        placeholder: text("Update navigation"),
        disabled: false,
    },
    |host, window, cx| {
        let focus = input::focus(window, cx);
        let theme = host.theme();
        div()
            .w(px(288.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Label::new(label.clone())
                    .for_control(&focus)
                    .disabled(disabled)
                    .render(theme)
                    .debug_selector(|| "name-label".into()),
            )
            .child(
                Input::new("name", value)
                    .placeholder(placeholder)
                    .focus_handle(&focus)
                    .disabled(disabled)
                    .on_change(mock!(cx, on_change => text(value)))
                    .render(theme, window, cx)
                    .aria_label(label),
            )
    },
);
