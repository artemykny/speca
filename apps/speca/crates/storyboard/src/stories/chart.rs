use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::chart;

pub(super) const STORY: Story = Story::component(
    "Chart",
    Icon::ChartBar,
    "Hover over a day to inspect the number of changes.",
    chart::render,
)
.controls(&[Control::Toggle("Compare", false)])
.passive();
