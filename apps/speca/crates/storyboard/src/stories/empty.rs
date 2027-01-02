use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::empty;

pub(super) const STORY: Story = Story::component(
    "Empty",
    Icon::Folder,
    "Offer a next step when a collection is empty.",
    empty::render,
)
.passive()
.controls(&[Control::Toggle("Compact", false)]);
