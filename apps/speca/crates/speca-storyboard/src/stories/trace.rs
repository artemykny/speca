use crate::Story;
use crate::previews::trace;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Trace",
    Icon::Layers,
    "Expand a review step to inspect individual files.",
    trace::render,
)
.controls(&[
    Control::Choice("Status", &["Done", "Running", "Error", "Pending"], 0),
    Control::Toggle("Expanded", false),
]);
