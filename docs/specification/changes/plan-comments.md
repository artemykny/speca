# Commenting on a plan

## Sources

- [Plan comments](../../product/changes/plan.md#comments)

## Scenarios

### Edit one of two comments before sending feedback

**Given**

- The current iteration contains a plan and an edit to `tax.md`. The user has already commented on the plan summary.

**When** the user saves a second comment on selected text elsewhere in the plan, the original file, or the proposed file

**Then**

- Both comments are attached to the next response.
- The user cannot remove either attachment while keeping its comment on the text.

**When** the user edits the second comment

**Then**

- The selection shows the revised text.
- The next response includes the revised comment exactly once.

**When** the user deletes the second comment

**Then**

- The second selection no longer has a comment.
- Only the comment on the summary remains attached to the response.
- The summary still shows the original comment.
