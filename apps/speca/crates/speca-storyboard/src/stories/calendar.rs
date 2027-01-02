use crate::Story;
use crate::previews::calendar;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Calendar",
    Icon::Grid,
    "Browse months and select or clear a date.",
    calendar::render,
);
