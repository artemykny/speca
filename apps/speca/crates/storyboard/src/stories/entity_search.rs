use crate::catalog::Story;
use components::Icon;
use fixtures::previews::entity_search;

pub(super) const STORY: Story = Story::view(
    "Search",
    Icon::Search,
    "Highlighted entity matches and type filter in the sidebar.",
    entity_search::render,
)
.group("Sidebar")
.cases(&["Results", "Empty"]);

pub(super) const DIALOG: Story = Story::view(
    "Search dialog",
    Icon::Search,
    "Search results with a preview of the selected entity at wider sizes.",
    entity_search::dialog,
)
.group("Sidebar")
.composable();

#[cfg(all(test, debug_assertions))]
mod tests;
