use crate::catalog::Story;
use components::Icon;
use fixtures::previews::label;

pub(super) const STORY: Story = Story::component(
    "Label",
    Icon::Type,
    "Click the label to focus its control.",
    label::render,
);
