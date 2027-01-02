use crate::Story;
use crate::previews::{native_select, radio_group};
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Native select",
    Icon::ChevronDown,
    "Organize related options under a group label.",
    native_select::render,
)
.controls(&[
    Control::Choice("Status", &radio_group::STATUSES, 0),
    Control::Toggle("Small", false),
    Control::Toggle("Disabled", false),
    Control::Toggle("Pin open", false),
]);
