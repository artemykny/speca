use crate::Story;
use crate::previews::selection;
use components::Icon;
use storyboard::Control;

pub(super) const CHECKBOX: Story = Story::component(
    "Checkbox",
    Icon::Checkbox,
    "Include or exclude an item from a selection.",
    selection::checkbox,
)
.controls(&[
    Control::Toggle("Checked", false),
    Control::Toggle("Disabled", false),
    Control::Toggle("Invalid", false),
    Control::Toggle("Inverted", false),
]);

pub(super) const SWITCH: Story = Story::component(
    "Switch",
    Icon::Toggle,
    "Turn a setting on or off immediately.",
    selection::switch,
)
.controls(&[
    Control::Choice("Size", &["Default", "Small"], 0),
    Control::Toggle("Checked", false),
    Control::Toggle("Disabled", false),
    Control::Toggle("Invalid", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
