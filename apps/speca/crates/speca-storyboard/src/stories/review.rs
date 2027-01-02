use crate::Story;
use crate::previews::review::{
    self, ConflictStep, GuestReview, conflict, guest_review,
    receipt::{self, Stage},
};
use components::Icon;
use storyboard::scenario;

pub(super) const SCENARIO: Story = scenario!(
    "Review edits",
    Icon::GitDiff,
    "Refresh the Payment form for guest checkout. Compare edits, comment on a field or retry a blocked approval.",
    "Ready to refresh" => guest_review(GuestReview::Ready), [("Start refresh", 1), ("Act independently", 8)];
    "Refreshing" => guest_review(GuestReview::Running), [("Edits proposed", 3), ("No edits needed", 6), ("Refresh fails", 2)];
    "Refresh failed" => review::failed, [("Retry refresh", 1)];
    "Proposed edits" => guest_review(GuestReview::Proposed), [("Approve edits", 4), ("Add feedback", 10), ("Approval blocked", 5)];
    "Edits approved" => guest_review(GuestReview::Accepted), [];
    "Approval blocked" => guest_review(GuestReview::Blocked), [("Retry refresh", 1)];
    "No changes" => review::unchanged(false), [("Approve refresh", 7)];
    "Refresh approved" => review::unchanged(true), [];
    "Automatic mode" => guest_review(GuestReview::AutomaticReady), [("Start refresh", 9)];
    "Auto-approved" => guest_review(GuestReview::Automatic), [];
    "Feedback added" => guest_review(GuestReview::Feedback), [("Show comments", 11), ("Request revisions", 12)];
    "Comments open" => guest_review(GuestReview::Comments), [("Close comments", 10)];
    "Revised edits" => guest_review(GuestReview::Revised), [("Approve revision", 13)];
    "Revision approved" => guest_review(GuestReview::Approved), [];
);

pub(super) const PROPAGATE: Story = scenario!(
    "Propagate changes",
    Icon::Branch,
    "Update Receipt after the Payment form changes. Review how guests receive their receipt.",
    "Receipt outdated" => receipt::show(Stage::Ready), [("Start propagation", 1)];
    "Updating Receipt" => receipt::show(Stage::Running), [("Review Receipt", 2)];
    "Receipt proposal" => receipt::show(Stage::Review), [("Approve edits", 3)];
    "Propagation complete" => receipt::show(Stage::Done), [];
);

pub(super) const CONFLICT: Story = scenario!(
    "Resolve a conflict",
    Icon::Warning,
    "Save a draft button label and choose between your edit and the agent’s proposal.",
    "Approval paused" => conflict(ConflictStep::Draft), [("Save file", 1)];
    "Saved edit conflicts" => conflict(ConflictStep::Saved), [
        ("Keep disk", 2),
        ("Accept refresh", 4),
        ("Checkout changes", 3),
    ];
    "Kept disk version" => conflict(ConflictStep::Kept), [];
    "Dependency changed" => conflict(ConflictStep::Outdated), [("Keep disk", 5), ("Accept refresh", 4)];
    "Accepted refresh" => conflict(ConflictStep::Accepted), [];
    "Refreshing again" => conflict(ConflictStep::Running), [("Checks pass", 6)];
    "Saved label verified" => conflict(ConflictStep::Verified), [];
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
