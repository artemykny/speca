# Editing workspace content directly

## Sources

- [Direct edits](../../product/workspace/configuration.md#direct-edits)
- [External entities](../../product/entities/external-entities.md#workspace-changes)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Refresh approval](../../product/changes/refresh.md#approval)
- [Refresh conflicts](../../product/changes/refresh.md#conflicts)

## Scenarios

### Assign a different owner

**Given**

- The user has opened the `checkout` feature on the selected branch. Its `owner` field contains `Payments`.

**When** the user tries to change `owner` to `Orders` directly

**Then**

| Selected branch | Expected result |
| --- | --- |
| Default branch | The field is read-only and still contains `Payments`. |
| Inactive non-default branch | The field stays at `Payments` and the branch stays inactive. |
| Active branch | The editor shows `Orders`. The worktree still contains `Payments`. |

### Keep the external target read-only on an active branch

**Given**

- On an active branch, workspace entity `A` refers to external entity `X`.

**When** the user tries to edit the content of `X`

**Then**

- `X` stays read-only.
- `A` remains editable.

**When** an agent tries to edit `X`

**Then**

- The external content stays unchanged.

### Save an edit while a refresh awaits approval

**Given**

- On an active branch, a refresh proposes changing the rate in `tax.md` from 5% to 6%.
- The user has typed 8% in the editor without saving. All other approval checks pass.

**When** Speca checks the proposal for manual or automatic approval

**Then**

- Approval pauses.
- The editor still shows 8%.
- The file on disk still shows 5%.

**When** the user saves `tax.md`

**Then**

- The file on disk contains 8%.
- Speca reports a conflict between the saved 8% and the proposed 6%.

### Approve a refresh with an unrelated draft open

**Given**

- A refresh proposes edits only to `tax.md` on an active branch. All approval checks pass.
- The user has typed `Call the supplier` in an unrelated file, `notes.md`, without saving.

**When** the user approves the refresh

**Then**

- The worktree contains the proposed change to `tax.md`.
- The editor still shows `Call the supplier` in `notes.md`.
- The copy of `notes.md` on disk is unchanged.
