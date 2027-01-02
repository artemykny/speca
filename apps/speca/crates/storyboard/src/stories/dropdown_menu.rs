use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::dropdown_menu;

pub(super) const STORY: Story = Story::component(
    "Dropdown menu",
    Icon::ChevronDown,
    "Action rows with a checkbox or a nested radio group.",
    dropdown_menu::render,
)
.controls(&[
    Control::Toggle("Pin open", true),
    Control::Choice("Size", &["Default", "Small"], 0),
    Control::Toggle("Watching", false),
])
.cases(&["Actions", "Submenus"]);

#[cfg(all(test, debug_assertions))]
mod tests;
