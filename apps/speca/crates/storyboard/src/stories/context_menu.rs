use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::context_menu;

pub(super) const STORY: Story = Story::component(
    "Context menu",
    Icon::Button,
    "Open actions at the pointer or from the keyboard.",
    context_menu::render,
)
.controls(&[Control::Toggle("Allow delete", false)]);

#[cfg(all(test, debug_assertions))]
mod tests;
