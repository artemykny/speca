use crate::Story;
use crate::previews::entity_types;
use components::Icon;
use storyboard::Scenario;

pub(super) const SCENARIO: Story = Story::scenario(
    "Update a package",
    Icon::Box,
    "Review the Writing package update and see what happens if a type is still in use.",
    entity_types::scenario,
    &Scenario::new([
        ("Update available", &[("Review update", 1), ("Blocked", 2)]),
        ("Impact report", &[("Apply update", 3), ("Cancel", 4)]),
        ("Blocked by usage", &[("Inspect Feature", 5), ("Cancel", 4)]),
        ("Update applied", &[]),
        ("Update canceled", &[]),
        ("Feature references", &[]),
    ]),
);

pub(super) const DEFINITION: Story = Story::view(
    "Type definition",
    Icon::Tag,
    "The fields and children of an entity type, grouped by their role.",
    entity_types::definition,
)
.group("Entity types")
.composable()
.cases(&["Default", "Read-only"]);

pub(super) const MEMBERS: Story = Story::view(
    "Type members",
    Icon::Table,
    "Field requirements and child structures in the definition table.",
    entity_types::members,
)
.group("Entity types")
.cases(&["Fields", "Children", "Empty"]);

pub(super) const PACKAGES: Story = Story::view(
    "Type packages",
    Icon::Box,
    "Local, installed and SDK packages with dependencies and usage counts.",
    entity_types::packages,
)
.group("Entity types");

pub(super) const SOURCE: Story = Story::view(
    "Package source",
    Icon::DownloadSimple,
    "Package selection from a marketplace or Git repository.",
    entity_types::source,
)
.group("Entity types")
.cases(&["Marketplace", "Git repository", "Not found"]);

pub(super) const UPDATE: Story = Story::view(
    "Package update",
    Icon::GitDiff,
    "The proposed revision and its impact on existing entities.",
    entity_types::update,
)
.group("Entity types")
.composable()
.cases(&["Default", "Blocked"]);

#[cfg(all(test, debug_assertions))]
mod tests;
