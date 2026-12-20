use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::combobox;

pub(super) const STORY: Story = Story::component(
    "Combobox",
    Icon::Search,
    "Filter options as you type, then select or clear a status.",
    combobox::render,
)
.controls(&[
    Control::Toggle("Small", false),
    Control::Toggle("Multiple", false),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
