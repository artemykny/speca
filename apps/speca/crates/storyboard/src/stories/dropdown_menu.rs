use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::dropdown_menu;

pub(super) const STORY: Story = Story::component(
    "Dropdown menu",
    Icon::ChevronDown,
    "Choose an action or change a notification preference.",
    dropdown_menu::render,
)
.controls(&[
    Control::Choice("Size", &["Default", "Small"], 0),
    Control::Toggle("Watching", false),
])
.cases(&["Actions", "Submenus"]);

#[cfg(all(test, debug_assertions))]
mod tests;
