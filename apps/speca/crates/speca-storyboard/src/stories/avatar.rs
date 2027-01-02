use crate::Story;
use crate::previews::avatar;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Avatar",
    Icon::User,
    "Show a profile image or initials and group collaborators.",
    avatar::render,
)
.controls(&[
    Control::Choice("Size", &["Small", "Default", "Large"], 1),
    Control::Toggle("Badge", false),
])
.passive();
