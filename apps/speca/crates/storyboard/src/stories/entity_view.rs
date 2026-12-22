use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Entity view",
    Icon::FileText,
    "Edit workspace entities or follow Go references into the read-only standard library sample. Build and test results are simulated.",
    fixtures::ENTITIES,
)
.cases(&[
    "Screen",
    "Feature",
    "Folder",
    "Entity type",
    "Invalid fields",
    "Go module",
    "Go package",
    "Go file",
    "Go struct",
    "Go interface",
    "Go function",
    "Go method",
    "Go test",
    "External Go interface",
]);
