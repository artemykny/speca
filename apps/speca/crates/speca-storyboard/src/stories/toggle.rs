use crate::Story;
use crate::previews::toggle;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Toggle",
    Icon::TextB,
    "Turn a formatting option on or off.",
    toggle::render,
)
.controls(&[
    Control::Toggle("Pressed", false),
    Control::Toggle("Outline", true),
    Control::Choice("Size", &["Small", "Default", "Large"], 1),
    Control::Toggle("Disabled", false),
]);
