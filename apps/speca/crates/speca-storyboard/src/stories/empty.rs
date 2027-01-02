use crate::{Story, previews::Host};
use components::{Empty, Icon};
use gpui::{prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Empty",
    Icon::Folder,
    "Offer a next step when a collection is empty.",
    {
        compact: false,
        content: slot("Button" { "Label" => "Create draft" }, "Badge", "Toggle", "None"),
        title: text("No changes yet"),
        description: text("Create a draft to start editing."),
    },
    |host, _, _| {
        let mut empty = Empty::new(title)
            .compact(compact)
            .description(description)
            .icon(Icon::Folder);
        if let Some(content) = content {
            empty = empty.content(content);
        }
        empty.render(host.theme()).w(px(448.)).max_w_full()
    },
);
