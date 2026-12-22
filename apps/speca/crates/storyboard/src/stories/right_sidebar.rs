use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Right sidebar",
    Icon::Info,
    "Click a reference to open it. Use + to add a dependency or right-click one to remove it.",
    fixtures::RIGHT_SIDEBAR,
)
.group("Sidebar")
.cases(&["Outdated", "Fresh"]);
