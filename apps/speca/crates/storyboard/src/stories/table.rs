use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::table;

pub(super) const STORY: Story = Story::component(
    "Table",
    Icon::Table,
    "Compare workspace entities and their review status.",
    table::render,
)
.controls(&[Control::Choice(
    "Selected row",
    &["First", "Second", "Third", "None"],
    3,
)]);

#[cfg(all(test, debug_assertions))]
mod tests;
