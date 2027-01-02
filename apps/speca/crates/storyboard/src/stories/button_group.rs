use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::button_group;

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
