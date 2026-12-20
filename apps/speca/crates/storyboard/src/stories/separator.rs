use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::separator;

pub(super) const STORY: Story = Story::component(
    "Separator",
    Icon::Minus,
    "Separate adjacent sections with a rule.",
    separator::render,
)
.controls(&[Control::Toggle("Vertical", false)])
.passive();
