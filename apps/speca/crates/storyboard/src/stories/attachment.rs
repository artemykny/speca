use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::attachment;

pub(super) const STORY: Story = Story::component(
    "Attachment",
    Icon::Paperclip,
    "Open or remove a file and inspect its upload state.",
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
