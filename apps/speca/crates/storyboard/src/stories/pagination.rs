use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::pagination;

pub(super) const STORY: Story = Story::component(
    "Pagination",
    Icon::More,
    "Choose a page or step through the results.",
    pagination::render,
)
.controls(&[
    Control::Toggle("Long list", false),
    Control::Toggle("Compact", false),
]);
