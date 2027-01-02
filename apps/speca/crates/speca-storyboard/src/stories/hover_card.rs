use crate::Story;
use crate::previews::{hover_card, sheet};
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Hover card",
    Icon::User,
    "A reviewer profile anchored to a name.",
    hover_card::render,
)
.controls(&[
    Control::Toggle("Pin open", true),
    Control::Choice("Side", sheet::SIDES, 2),
])
.passive();

#[cfg(all(test, debug_assertions))]
mod tests;
