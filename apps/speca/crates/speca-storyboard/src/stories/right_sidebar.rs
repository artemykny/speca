use crate::Story;
use crate::previews::right_sidebar::{self, Dependency, inspect};
use components::Icon;
use storyboard::scenario;

pub(super) const SCENARIO: Story = scenario!(
    "Check dependencies",
    Icon::Info,
    "Follow the Payment form version in the inspector and see when Receipt needs a refresh.",
    "Both current" => inspect(Dependency::Current), [("Brief changed", 1)];
    "Payment form outdated" => inspect(Dependency::BriefChanged), [("Form approved", 2)];
    "Receipt outdated" => inspect(Dependency::FormApproved), [("Receipt approved", 3)];
    "Both updated" => inspect(Dependency::ReceiptApproved), [];
);

pub(super) const STORY: Story = Story::view(
    "Inspector",
    Icon::Info,
    "Entity status, custom content and versioned references in the right sidebar.",
    right_sidebar::render,
)
.group("Sidebar")
.composable()
.cases(&[
    "Outdated",
    "Fresh",
    "Field references",
    "Invalid",
    "Proposed changes",
]);

#[cfg(all(test, debug_assertions))]
mod tests;
