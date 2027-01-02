use crate::{Story, previews::Host};
use components::{Alert, AlertVariant, Icon};
use gpui::{prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Alert",
    Icon::Info,
    "Communicate a status or a problem that needs attention.",
    {
        variant: AlertVariant::Default,
        title: text("Ready for review"),
        description: text("Your draft contains three updated files."),
        action: slot("None", "Button" { "Size" => "Small" }, "Badge"),
    },
    |host, window, _| {
        let icon = match variant {
            AlertVariant::Default => Icon::Info,
            AlertVariant::Destructive => Icon::Warning,
        };
        let mut alert = Alert::new("notice", title)
            .variant(variant)
            .description(description)
            .icon(icon);
        if let Some(action) = action {
            alert = alert.action(action);
        }
        alert.render(host.theme()).w(px(448.).min(window.viewport_size().width * 0.85))
    },
    "Error" => props(
        variant: AlertVariant::Destructive,
        title: text("Could not save"),
        description: text("Check your connection and try again."),
        action: slot("Button" { "Label" => "Retry", "Variant" => "Outline" }),
    ),
);
