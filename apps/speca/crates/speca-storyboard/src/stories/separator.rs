use crate::Story;
use crate::previews::separator;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Separator",
    Icon::Minus,
    "Separate adjacent sections with a rule.",
    separator::render,
)
.controls(&[Control::Toggle("Vertical", false)])
.passive();
