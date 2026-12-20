use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::slider;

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
