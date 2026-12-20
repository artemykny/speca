use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::input;

const DISABLED: Control = Control::Toggle("Disabled", false);
const INVALID: Control = Control::Toggle("Invalid", false);
pub(super) const STATES: &[Control] = &[DISABLED, INVALID];

pub(super) const STORY: Story = Story::component(
    "Input",
    Icon::Type,
    "Enter a single line of text.",
    input::render,
)
.controls(&[
    Control::Choice("Size", &["Default", "Small"], 0),
    DISABLED,
    INVALID,
]);

#[cfg(test)]
mod tests;
