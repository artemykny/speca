use crate::Story;
use crate::previews::review;
use components::Icon;
use storyboard::Scenario;

pub(super) const SCENARIO: Story = Story::scenario(
    "Review edits",
    Icon::GitDiff,
    "Refresh the Payment form for guest checkout. Review the result, request changes or retry a failed refresh.",
    review::scenario,
    &Scenario::new([
        ("Ready to refresh", &[("Start refresh", 1)]),
        (
            "Refreshing",
            &[
                ("Edits proposed", 3),
                ("No edits needed", 4),
                ("Refresh fails", 2),
            ],
        ),
        ("Refresh failed", &[("Retry refresh", 1)]),
        (
            "Proposed edits",
            &[("Approve edits", 6), ("Request changes", 5)],
        ),
        ("No changes", &[("Approve refresh", 7)]),
        ("Feedback added", &[("Request revisions", 8)]),
        ("Edits approved", &[]),
        ("Refresh approved", &[]),
        ("Revised edits", &[("Approve revision", 9)]),
        ("Revision approved", &[]),
    ]),
);

pub(super) const PROPAGATION: Story = Story::view(
    "Propagation",
    Icon::Branch,
    "The iteration toolbar stays visible above changes awaiting approval.",
    review::propagation,
)
.group("Review")
.composable()
.cases(&["Default", "Approval error"]);

pub(super) const CHANGE_ROW: Story = Story::view(
    "Change row",
    Icon::Rows,
    "An expanded entity with its review controls and change details.",
    review::change_row,
)
.group("Review")
.composable()
.cases(&["Default", "No changes"]);

pub(super) const REVIEW: Story = Story::view(
    "Change review",
    Icon::GitDiff,
    "A fixed summary and comparison controls above the scrolling document.",
    review::review,
)
.group("Review")
.composable();

pub(super) const HEADER: Story = Story::view(
    "Review header",
    Icon::Rows,
    "Review status, summary, warnings and available actions.",
    review::header,
)
.group("Review")
.cases(&[
    "Default",
    "Refreshing",
    "Failed",
    "Blocked",
    "Conflict",
    "Approved",
]);

pub(super) const EDITS: Story = Story::view(
    "Proposed edits",
    Icon::GitDiff,
    "Text highlights and field values in a comparison.",
    review::edits,
)
.group("Review")
.cases(&["Inline", "Side by side", "Read-only", "Empty"]);

pub(super) const SOURCE: Story = Story::view(
    "Source diff",
    Icon::Code,
    "Line numbers, change markers and syntax highlighting across revisions.",
    review::code,
)
.group("Review")
.cases(&["Inline", "Side by side"]);

pub(super) const COMMENTS: Story = Story::view(
    "Comments",
    Icon::ChatCircle,
    "General feedback and comments attached to a selection.",
    review::comments,
)
.group("Review")
.cases(&["List", "New comment", "Edit comment"]);

#[cfg(all(test, debug_assertions))]
mod tests;
