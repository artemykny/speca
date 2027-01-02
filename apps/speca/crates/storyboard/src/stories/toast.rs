use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::toast;

pub(super) const STORY: Story = Story::component(
    "Toast",
    Icon::CheckCircle,
    "A notification with an optional action, alone or in a stack.",
    toast::render,
)
.passive()
.cases(&["Default", "Stacked", "Expanded"])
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
