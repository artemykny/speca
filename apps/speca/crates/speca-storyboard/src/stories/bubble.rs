use crate::Story;
use crate::previews::bubble;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Bubble",
    Icon::Chat,
    "Compare incoming and outgoing message styles.",
    bubble::render,
)
.controls(&[
    Control::Choice(
        "Variant",
        &[
            "Default",
            "Secondary",
            "Muted",
            "Tinted",
            "Outline",
            "Ghost",
            "Destructive",
        ],
        0,
    ),
    Control::Toggle("Reaction", false),
])
.passive();
