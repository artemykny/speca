use crate::Story;
use crate::previews::entity_view::{self, Edit, edit};
use components::Icon;
use storyboard::{scenario, view};

const SAVE: &str = if cfg!(target_os = "macos") {
    "Press ⌘S"
} else {
    "Press Ctrl+S"
};

pub(super) const SCENARIO: Story = scenario!(
    "Edit an entity",
    Icon::Pencil,
    "Edit the Payment form’s step number or change its brief to allow guest checkout. The tab dot marks unsaved edits.",
    "Payment form" => edit(Edit::Open), [("Open brief", 4), ("Enter 3", 2), ("Enter 3a", 1)];
    "Invalid number" => edit(Edit::Invalid), [("Correct to 3", 2), ("Restore 2", 0)];
    "Unsaved edit" => edit(Edit::NumberDraft), [(SAVE, 3), ("Restore 2", 0)];
    "Changes saved" => edit(Edit::NumberSaved), [];
    "Current brief" => edit(Edit::Brief), [("Allow guest payments", 5)];
    "Unsaved brief" => edit(Edit::BriefDraft), [(SAVE, 6), ("Undo edit", 4)];
    "Brief saved" => edit(Edit::BriefSaved), [("Edits proposed", 7)];
    "Review pending" => edit(Edit::Pending), [("Edits approved", 8), ("Revision approved", 9)];
    "Updated form" => edit(Edit::Accepted), [];
    "Revised form" => edit(Edit::Revised), [];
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
.cases(&["Default", "Read-only"]);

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
