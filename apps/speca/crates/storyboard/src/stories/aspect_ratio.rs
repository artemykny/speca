use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::aspect_ratio;

pub(super) const STORY: Story = Story::component(
    "Aspect ratio",
    Icon::Expand,
    "Preserve the proportions of a preview as its width changes.",
    aspect_ratio::render,
)
.controls(&[Control::Choice("Ratio", &["16:9", "4:3", "1:1"], 0)])
.passive();
