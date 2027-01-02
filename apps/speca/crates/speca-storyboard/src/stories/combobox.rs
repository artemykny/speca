use crate::Story;
use crate::previews::combobox;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Combobox",
    Icon::Search,
    "A searchable picker with one selection or multiple chips.",
    combobox::render,
)
.cases(&["Default", "Selected", "Chips", "Open", "Empty"])
.controls(&[
    Control::Toggle("Small", false),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
