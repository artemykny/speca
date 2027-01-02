use crate::{Story, previews::Host};
use components::{Button, ButtonGroup, ButtonSize, ButtonVariant, Icon, Orientation};
use gpui::prelude::*;
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Button group",
    Icon::Button,
    "Group related actions around a shared value.",
    { vertical: false, disabled: false },
    |host, _, cx| {
        let t = host.theme();

        let action = |id, label, icon| {
            Button::new(id, label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Icon)
                .icon(icon)
                .disabled(disabled)
                .on_click(cx.listener(move |host, _, _, cx| {
                    host.log(format!("Clicked {label}"));
                    cx.notify();
                }))
        };
        ButtonGroup::new("zoom-controls")
            .orientation(if vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .button_with(action("out", "Zoom out", Icon::Minus), |s| {
                s.debug_selector(|| "zoom-out".into())
            })
            .text("100%")
            .button(action("in", "Zoom in", Icon::Plus))
            .render(t)
            .debug_selector(|| "zoom-group".into())
            .aria_label("Zoom controls")
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
