use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::breadcrumb;

pub(super) const STORY: Story = Story::component(
    "Breadcrumb",
    Icon::ChevronRight,
    "Navigate to a parent of the current page.",
    breadcrumb::render,
)
.controls(&[Control::Choice(
    "Page",
    &["Workspace", "Changes", "Update navigation"],
    2,
)]);
