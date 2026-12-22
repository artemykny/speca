use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Plan review",
    Icon::Pencil,
    "Follow each decision into its proposed edits. Use the right sidebar to jump to a section or file.",
    fixtures::PLAN_REVIEW,
)
.cases(&["rpmguard", "IaCGenie", "Saved carts"]);
