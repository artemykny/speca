use crate::catalog::Story;
use components::Icon;
use fixtures::previews::breadcrumb;

pub(super) const STORY: Story = Story::component(
    "Breadcrumb",
    Icon::ChevronRight,
    "A path from the workspace to the current page.",
    breadcrumb::render,
);
