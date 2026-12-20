use crate::catalog::Story;
use components::Icon;
use fixtures::previews::calendar;

pub(super) const STORY: Story = Story::component(
    "Calendar",
    Icon::Grid,
    "Browse months and select or clear a date.",
    calendar::render,
);
