use crate::Story;
use crate::previews::badge;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Badge",
    Icon::Tag,
    "Show the status of an entity or a proposed change.",
    badge::render,
)
.cases(&["Playground", "Statuses"])
.controls(&[Control::Choice(
    "Variant",
    &[
        "Default",
        "Secondary",
        "Outline",
        "Ghost",
        "Destructive",
        "Link",
        "Accent",
    ],
    0,
)])
.passive();
