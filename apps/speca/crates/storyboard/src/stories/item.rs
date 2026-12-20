use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::item;

pub(super) const STORY: Story = Story::component(
    "Item",
    Icon::File,
    "Combine a summary with an action for one item.",
    item::render,
)
.cases(&["Playground", "Selectable rows"])
.controls(&[
    Control::Choice("Variant", &["Default", "Outline", "Muted"], 1),
    Control::Choice("Size", &["Default", "Small", "Extra small"], 0),
    Control::Toggle("Reviewed", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
