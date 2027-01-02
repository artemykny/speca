use crate::Story;
use crate::previews::entity_types::{self, PackageStep, package_step};
use components::Icon;
use storyboard::scenario;

pub(super) const SCENARIO: Story = scenario!(
    "Update a package",
    Icon::Box,
    "Review the Writing update or see which references prevent removing Specification.",
    "Update available" => package_step(PackageStep::Available), [("Review update", 1), ("Type still in use", 2)];
    "Impact report" => package_step(PackageStep::Review), [("Apply update", 3), ("Cancel", 0)];
    "Blocked by usage" => package_step(PackageStep::Blocked), [("Cancel", 0)];
    "Update applied" => package_step(PackageStep::Applied), [];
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
