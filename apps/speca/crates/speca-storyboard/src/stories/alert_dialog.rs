use crate::Story;
use crate::previews::alert_dialog;
use components::Icon;
use storyboard::Control;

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
