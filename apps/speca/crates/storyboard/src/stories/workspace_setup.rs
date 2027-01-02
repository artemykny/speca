use crate::catalog::Story;
use components::Icon;
use fixtures::previews::workspace_setup;

const GROUP: &str = "Workspace setup";

pub(super) const FOLDER_REVIEW: Story = Story::view(
    "Folder review",
    Icon::Folder,
    "The initial branch, planned files and root entity type.",
    workspace_setup::folder_review,
)
.group(GROUP)
.composable()
.cases(&[
    "New folder",
    "Existing Git",
    "Invalid branch",
    "Brief conflict",
]);

pub(super) const ROOT_TYPE_PICKER: Story = Story::view(
    "Root type picker",
    Icon::Search,
    "Local and marketplace choices for the root entity.",
    workspace_setup::root_type_picker,
)
.group(GROUP)
.composable()
.cases(&["Default", "No results", "Install failed"]);

pub(super) const MARKETPLACE_TREE: Story = Story::view(
    "Marketplace tree",
    Icon::Layers,
    "Packages and their entity types grouped by marketplace.",
    workspace_setup::marketplace_tree,
)
.group(GROUP)
.cases(&["Expanded", "Collapsed", "Selected"]);

pub(super) const ROOT_TYPE_DETAILS: Story = Story::view(
    "Root type details",
    Icon::Type,
    "A root type’s brief, content fields and children.",
    workspace_setup::root_type_details,
)
.group(GROUP);

pub(super) const MARKETPLACE_CONNECTION: Story = Story::view(
    "Marketplace connection",
    Icon::Plus,
    "The repository URL and marketplace name.",
    workspace_setup::marketplace_connection,
)
.group(GROUP)
.cases(&["Default", "Invalid URL"]);

pub(super) const STORY: Story = Story::screen(
    "Workspace setup",
    Icon::Folder,
    "The initial setup for the checkout folder.",
    workspace_setup::screen,
);

#[cfg(all(test, debug_assertions))]
mod tests;
