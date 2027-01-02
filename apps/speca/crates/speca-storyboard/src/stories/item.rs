use crate::Story;
use crate::previews::item;
use components::Icon;
use storyboard::Control;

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
]);

#[cfg(all(test, debug_assertions))]
mod tests;
