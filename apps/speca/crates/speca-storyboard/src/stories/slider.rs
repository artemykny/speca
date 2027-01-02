use crate::Story;
use crate::previews::slider;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Slider",
    Icon::Toggle,
    "Adjust the preview scale in ten percent steps.",
    slider::render,
)
.controls(&[
    Control::Toggle("Disabled", false),
    Control::Toggle("Vertical", false),
    Control::Toggle("Range", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
