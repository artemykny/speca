use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::radio_group;

pub(super) const STORY: Story = Story::component(
    "Radio group",
    Icon::CheckCircle,
    "Choose one status with a click or an arrow key.",
    radio_group::render,
)
.controls(&[
    Control::Choice("Status", &radio_group::STATUSES, 0),
    Control::Toggle("Disabled", false),
    Control::Toggle("Invalid", false),
]);
