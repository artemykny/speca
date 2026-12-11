# Commenting on a plan

## Sources

- [Reviewing proposals](../../product/changes/planning.md#reviewing-proposals)

## Scenarios

### Attach a comment to the next response

**Given**

- The current iteration contains a plan and an edit to `tax.md`.

**When** the user saves a comment on selected text in the plan, original file, or proposed file

**Then**

- The next response includes the comment as an attachment.

**When** the user detaches the comment

**Then**

- The next response no longer includes the attachment.
- The comment remains on the selection.

**When** the user edits the comment

**Then**

- The selection shows the revised text.

**When** the user deletes the comment

**Then**

- The comment is gone from that iteration.
