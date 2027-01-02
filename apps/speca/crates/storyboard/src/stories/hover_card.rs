use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::{hover_card, sheet};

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
