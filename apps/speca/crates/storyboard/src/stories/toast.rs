use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::toast;

pub(super) const STORY: Story = Story::component(
    "Toast",
    Icon::CheckCircle,
    "Show notifications and hover over the stack to inspect each one.",
    toast::render,
)
.controls(&[
    Control::Choice(
        "Type",
        &["Success", "Info", "Warning", "Error", "Loading", "Neutral"],
        0,
    ),
    Control::Toggle("Action", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
