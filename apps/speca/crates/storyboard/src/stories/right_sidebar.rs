use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Right sidebar",
    Icon::Info,
    "Add dependencies with + or right-click a dependency to remove it.",
    fixtures::RIGHT_SIDEBAR,
)
.group("Sidebar")
.cases(&["Outdated", "Fresh"]);
