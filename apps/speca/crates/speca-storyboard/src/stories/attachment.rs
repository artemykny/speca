use crate::Story;
use crate::previews::attachment;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Attachment",
    Icon::Paperclip,
    "A file card with an upload status and removal action.",
    attachment::render,
)
.controls(&[
    Control::Choice(
        "State",
        &["Idle", "Uploading", "Processing", "Error", "Done"],
        4,
    ),
    Control::Choice("Size", &["Default", "Small", "Extra small"], 0),
    Control::Toggle("Vertical", false),
    Control::Toggle("Open on click", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
