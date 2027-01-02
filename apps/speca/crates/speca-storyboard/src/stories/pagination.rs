use crate::Story;
use crate::previews::pagination;
use components::Icon;
use storyboard::Control;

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
