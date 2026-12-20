use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::navigation_menu;

pub(super) const STORY: Story = Story::component(
    "Navigation menu",
    Icon::Tabs,
    "Navigate to a workspace view or open settings.",
    navigation_menu::render,
)
.controls(&[Control::Choice("Page", navigation_menu::PAGES, 0)]);

#[cfg(all(test, debug_assertions))]
mod tests;
