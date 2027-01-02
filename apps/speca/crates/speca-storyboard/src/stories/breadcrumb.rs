use crate::Story;
use crate::previews::breadcrumb;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Breadcrumb",
    Icon::ChevronRight,
    "A path from the workspace to the current page.",
    breadcrumb::render,
);
