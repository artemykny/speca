use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::screen(
    "Workspace setup",
    Icon::Folder,
    "Initialize checkout with a local Workspace or choose a root type. Git and marketplace operations are simulated.",
    fixtures::WORKSPACE_SETUP,
)
.cases(&[
    "New folder",
    "Existing Git",
    "Brief exists",
    "Brief appears",
    "Install fails",
    "Empty folder",
]);
