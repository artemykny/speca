use crate::Story;
use crate::previews::empty;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Empty",
    Icon::Folder,
    "Offer a next step when a collection is empty.",
    empty::render,
)
.passive()
.controls(&[Control::Toggle("Compact", false)]);
