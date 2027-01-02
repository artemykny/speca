use crate::Story;
use crate::previews::{entity_search, entity_view, entity_view::edit};
use components::Icon;
use storyboard::{scenario, view};

pub(super) const SCENARIO: Story = scenario!(
    "Edit an entity",
    Icon::Pencil,
    "Find the Payment form and change its Step field from 2 to 3.",
    "Search results" => entity_search::dialog, [("Open Payment form", 1)];
    "Payment form" => edit(2, None), [("Enter 3", 3), ("Enter 3a", 2)];
    "Invalid number" => edit("3a", Some(false)), [("Correct to 3", 3), ("Restore 2", 1)];
    "Unsaved edit" => edit(3, Some(true)), [("Save", 4), ("Restore 2", 1)];
    "Changes saved" => edit(3, None), [];
);

pub(super) const STORY: Story = Story::view(
    "Entity view",
    Icon::FileText,
    "The reading column, from the header and brief to content and child collections.",
    entity_view::render,
)
.group("Entity")
.composable();

pub(super) const HEADER: Story = Story::view(
    "Entity header",
    Icon::Rows,
    "Document actions and the link to the parent entity.",
    entity_view::header,
)
.group("Entity")
.cases(&["Default", "Unsaved", "Read-only"]);

pub(super) const BRIEF: Story = Story::view(
    "Brief",
    Icon::Info,
    "The disclosure and divider around the entity’s brief fields.",
    entity_view::brief,
)
.group("Entity")
.composable();

pub(super) const FIELD_GROUP: Story = Story::view(
    "Field group",
    Icon::Grid,
    "How labels, values and validation messages align across fields.",
    entity_view::fields,
)
.group("Entity")
.composable()
.cases(&["Default", "Error", "Read-only"]);

pub(super) const FIELD_EDITOR: Story = Story::view(
    "Field editor",
    Icon::Pencil,
    "Inline controls for individual values and collections.",
    entity_view::editor,
)
.group("Entity")
.cases(&[
    "Text",
    "Empty",
    "Selection",
    "Checkbox",
    "Markdown",
    "List",
    "Map",
]);

pub(super) const CHILDREN: Story = Story::view(
    "Children",
    Icon::Table,
    "A child collection with a count and columns from child briefs.",
    entity_view::children,
)
.group("Entity")
.cases(&["Expanded", "Collapsed", "Empty", "New child"]);

pub(super) const CHILD_DIALOG: Story = view!(
    "Child dialog",
    Icon::Layers,
    "The affected paths and incoming references when moving or deleting a child.",
    "Move" => entity_view::move_child,
    "Delete" => entity_view::delete_child,
)
.group("Entity");

#[cfg(all(test, debug_assertions))]
mod tests;
