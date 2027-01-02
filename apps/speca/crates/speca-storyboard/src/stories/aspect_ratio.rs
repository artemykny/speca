use crate::Story;
use crate::previews::aspect_ratio;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Aspect ratio",
    Icon::Expand,
    "Preserve the proportions of a preview as its width changes.",
    aspect_ratio::render,
)
.controls(&[Control::Choice("Ratio", &["16:9", "4:3", "1:1"], 0)])
.passive();
