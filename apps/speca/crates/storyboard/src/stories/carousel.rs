use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::carousel;

pub(super) const STORY: Story = Story::component(
    "Carousel",
    Icon::ArrowRight,
    "Browse slides with the arrows, keyboard or a swipe.",
    carousel::render,
)
.controls(&[
    Control::Choice("Slide", &["Navigation", "Search", "Settings"], 0),
    Control::Toggle("Vertical", false),
]);

#[cfg(test)]
mod tests;
