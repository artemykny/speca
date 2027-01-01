use crate::catalog::Story;
use fixtures::Activity;

pub(super) const STORY: Story = super::left_sidebar::sidebar(
    Activity::Search,
    "Find entities by name, type, path or text on the selected branch.",
);
