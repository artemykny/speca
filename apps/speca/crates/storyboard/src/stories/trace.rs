use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::trace;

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
