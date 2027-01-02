use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::alert_dialog;

pub(super) const STORY: Story = Story::component(
    "Alert dialog",
    Icon::Warning,
    "Ask for confirmation before discarding a draft.",
    alert_dialog::render,
)
.passive()
.controls(&[
    Control::Choice("Size", &["Default", "Small"], 0),
    Control::Toggle("Icon", false),
    Control::Toggle("Disabled", false),
]);
