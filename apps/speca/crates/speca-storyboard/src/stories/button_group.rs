use crate::Story;
use crate::previews::button_group;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Button group",
    Icon::Button,
    "Group related actions around a shared value.",
    button_group::render,
)
.controls(&[
    Control::Toggle("Vertical", false),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
