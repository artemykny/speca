use crate::Story;
use crate::previews::carousel;
use components::Icon;
use storyboard::Control;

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
