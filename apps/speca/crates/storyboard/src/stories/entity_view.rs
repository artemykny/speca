use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Entity view",
    Icon::FileText,
    "Click a field to edit it in place. Reset restores the sample values.",
    fixtures::ENTITIES,
)
.cases(&[
    "Screen",
    "Feature",
    "Folder",
    "Entity type",
    "Invalid fields",
]);
