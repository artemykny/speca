use crate::Story;
use crate::previews::dropdown_menu;
use components::Icon;
use storyboard::Control;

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
