use crate::Story;
use crate::previews::button;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Button",
    Icon::Button,
    "Trigger an action with a click or a key press.",
    button::render,
)
.cases(&["Playground", "Variants", "Sizes"])
.controls(&[
    Control::Choice("Variant", button::VARIANT_NAMES, 0),
    Control::Choice("Size", button::SIZE_NAMES, 2),
    Control::Choice("Icon", &["None", "Leading", "Only"], 0),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
