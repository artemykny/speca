use crate::{Story, previews::Host};
use components::{Card, CardSize, Icon};
use gpui::{prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Card",
    Icon::Box,
    "Group related information and actions.",
    {
        compact: false,
        action: slot("Badge" { "Variant" => "Secondary" }, "Button", "Toggle", "None"),
        content: slot("None", "Item", "Progress", "Button"),
        footer: slot("None", "Button", "Badge", "Toggle"),
        title: text("Update navigation"),
        description: text("Group related files by feature."),
    },
    |host, _, _| {
        let mut card = Card::new()
            .size(if compact { CardSize::Small } else { CardSize::Default })
            .title(title)
            .description(description);
        if let Some(action) = action {
            card = card.action(action);
        }
        if let Some(content) = content {
            card = card.content(content);
        }
        if let Some(footer) = footer {
            card = card.footer(footer);
        }
        card.render(host.theme()).w(px(320.)).max_w_full()
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
