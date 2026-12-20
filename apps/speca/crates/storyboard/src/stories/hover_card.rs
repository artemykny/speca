use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::{hover_card, sheet};

pub(super) const STORY: Story = Story::component(
    "Hover card",
    Icon::User,
    "Hover over the reviewer or focus the link to preview their profile.",
    hover_card::render,
)
.controls(&[Control::Choice("Side", sheet::SIDES, 2)])
.passive();

#[cfg(all(test, debug_assertions))]
mod tests;
