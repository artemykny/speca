use crate::{Story, previews::Host};
use components::{Icon, Toggle, ToggleSize, ToggleVariant, UiText};
use gpui::{FontWeight, div, prelude::*};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Toggle",
    Icon::TextB,
    "Turn a formatting option on or off.",
    {
        pressed: false,
        variant: ToggleVariant::Outline,
        size: ToggleSize::Default,
        disabled: false,
    },
    |host, _, cx| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(
                Toggle::new("bold", "Bold text", pressed)
                    .icon(Icon::TextB)
                    .variant(variant)
                    .size(size)
                    .disabled(disabled)
                    .on_click(mock!(cx, on_click => toggle(pressed)))
                    .render(host.theme())
                    .debug_selector(|| "bold-toggle".into()),
            )
            .when(!host.nested(), |s| s.child(
                div()
                    .ui_text()
                    .when(pressed, |s| s.font_weight(FontWeight::BOLD))
                    .child("Preview text"),
            ))
    },
);
