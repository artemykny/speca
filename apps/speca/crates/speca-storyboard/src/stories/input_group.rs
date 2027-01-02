use crate::Story;
use crate::previews::input_group;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Input group",
    Icon::Search,
    "Combine text entry with an icon and a search action.",
    input_group::render,
)
.controls(&[Control::Choice("Size", &["Default", "Small"], 0)]);

#[cfg(all(test, debug_assertions))]
mod tests;
