use crate::{Story, previews::Host};
use components::{Icon, Orientation, Separator, Theme, UiText};
use gpui::{div, prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Separator",
    Icon::Minus,
    "Separate adjacent sections with a rule.",
    { vertical: false },
    |host, _, _| {
        let t = host.theme();

        div()
            .flex()
            .ui_text()
            .gap_3()
            .when_else(
                vertical,
                |s| s.h(px(Theme::CONTROL_HEIGHT)).items_center(),
                |s| s.flex_col().w(px(288.)),
            )
            .child("Change details")
            .child(
                Separator::new()
                    .orientation(if vertical {
                        Orientation::Vertical
                    } else {
                        Orientation::Horizontal
                    })
                    .render(t),
            )
            .child(
                div()
                    .text_color(t.muted_foreground)
                    .child("Files and history"),
            )
    },
)
.passive();
