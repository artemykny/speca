use crate::Story;
use crate::previews::chart;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Chart",
    Icon::ChartBar,
    "Hover over a day to inspect the number of changes.",
    chart::render,
)
.controls(&[Control::Toggle("Compare", false)])
.passive();
