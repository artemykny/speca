use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::input_group;

pub(super) const STORY: Story = Story::component(
    "Input group",
    Icon::Search,
    "Combine text entry with an icon and a search action.",
    input_group::render,
)
.controls(&[Control::Choice("Size", &["Default", "Small"], 0)]);

#[cfg(all(test, debug_assertions))]
mod tests;
