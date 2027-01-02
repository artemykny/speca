use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::navigation_menu;

pub(super) const STORY: Story = Story::component(
    "Navigation menu",
    Icon::Tabs,
    "Inline links and a menu of related destinations.",
    navigation_menu::render,
)
.controls(&[Control::Toggle("Pin open", true)]);

#[cfg(all(test, debug_assertions))]
mod tests;
