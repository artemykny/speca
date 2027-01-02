use crate::Story;
use crate::previews::label;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Label",
    Icon::Type,
    "Click the label to focus its control.",
    label::render,
);
