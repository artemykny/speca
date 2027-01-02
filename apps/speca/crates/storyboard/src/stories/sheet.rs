use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::sheet;

pub(super) const STORY: Story = Story::component(
    "Sheet",
    Icon::PanelLeft,
    "Inspect a change in a panel along the window edge.",
    sheet::render,
)
.passive()
.controls(&[
    Control::Choice("Side", sheet::SIDES, 1),
    Control::Toggle("Close button", true),
]);
