use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Window layout",
    Icon::Grid,
    "Switch views in the activity bar, resize sidebars or open and close tabs.",
    fixtures::WINDOW_LAYOUT,
)
.cases(&["Sidebars open", "Sidebars closed"]);
