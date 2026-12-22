# Editing workspace content directly

## Sources

- [Direct edits](../../product/workspace/configuration.md#direct-edits)
- [External entities](../../product/entities/external-entities.md#workspace-changes)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Plan proposals](../../product/changes/plan.md#proposals)
- [Plan approval](../../product/changes/plan.md#approval)
- [Refresh approval](../../product/changes/refresh.md#approval)
- [Refresh conflicts](../../product/changes/refresh.md#conflicts)

## Scenarios

### Assign a different owner

**Given**

- The user has opened the `checkout` feature on the selected branch. Its `owner` field contains `Payments`.

**When** the user tries to change `owner` to `Orders` directly

**Then**

- No planning iteration starts.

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

### Save an edit while a proposal awaits approval

**Given**

- On an active branch, a plan or refresh proposes changing the rate in `tax.md` from 5% to 6%.
- The user has typed 8% in the editor without saving. All other approval checks pass.

**When** Speca checks the proposal for manual or automatic approval

**Then**

- Approval pauses.
- The editor still shows 8%.
- The file on disk still shows 5%.

**When** the user saves `tax.md`

**Then**

- The file on disk contains 8%.

| Proposal | Result of rechecking the saved file |
| --- | --- |
| Plan | The version mismatch starts a new planning iteration. |
| Refresh | Speca reports a conflict between the saved 8% and the proposed 6%. |

### Save files outside the scope of a deletion

**Given**

- A ready plan on an active branch deletes `checkout.legacy`. It lists references to remove from `guide.md` in scope and from `tests.md` and `notes.md` outside it.
- The user has removed the references in `tests.md` and `notes.md` without saving either file.

**When** the user approves the plan

**Then**

- Approval pauses with `checkout.legacy` intact.
- All three files still contain their references on disk.
- Both removals remain in the editor.

**When** the user saves only `tests.md`

**Then**

- Only `tests.md` has lost its reference on disk.
- Approval stays paused.

**When** the user saves `notes.md`

**Then**

- Speca starts a new planning iteration because the references listed for removal have changed.
- The reference in `guide.md` still resolves to `checkout.legacy`.
- The references remain absent from `tests.md` and `notes.md`.

### Approve a plan with an unrelated draft open

**Given**

- A ready plan changes only `tax.md` on an active branch. All approval checks pass.
- The user has typed `Call the supplier` in `notes.md` without saving. The plan does not depend on this file.

**When** the user approves the plan

**Then**

- The worktree contains the proposed change to `tax.md`.
- The editor still shows `Call the supplier` in `notes.md`.
- The copy of `notes.md` on disk is unchanged.
