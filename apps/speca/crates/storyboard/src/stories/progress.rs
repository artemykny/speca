use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::progress;

pub(super) const STORY: Story = Story::component(
    "Progress",
    Icon::Layers,
    "Show how much of a task is complete.",
    progress::render,
)
.passive()
.controls(&[
    Control::Choice("Progress", &["0%", "25%", "50%", "75%", "100%"], 1),
    Control::Toggle("File count", false),
]);
