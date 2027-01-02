use crate::Story;
use crate::previews::toast;
use components::Icon;
use storyboard::Control;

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
