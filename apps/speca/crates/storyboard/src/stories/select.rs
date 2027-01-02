use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::select;

pub(super) const STORY: Story = Story::component(
    "Select",
    Icon::ChevronDown,
    "Choose a change status from a list.",
    select::render,
)
.controls(&[
    Control::Choice("Status", &select::STATUSES, 0),
    Control::Toggle("Small", false),
    Control::Toggle("Disabled", false),
    Control::Toggle("Pin open", false),
]);

#[cfg(test)]
mod tests;
