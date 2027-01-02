use crate::Story;
use crate::previews::sheet;
use components::Icon;
use storyboard::Control;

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
