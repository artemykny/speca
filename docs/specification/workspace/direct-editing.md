# Editing workspace content directly

## Sources

- [Direct edits](../../product/workspace/configuration.md#direct-edits)
- [Branch activation](../../product/version-control/branches.md#activation)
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

### Approve a plan with an unrelated draft open

**Given**

- A ready plan changes only `tax.md` on an active branch. All approval checks pass.
- The user has typed `Call the supplier` in `notes.md` without saving. The plan does not depend on this file.

**When** the user approves the plan

**Then**

- The worktree contains the proposed change to `tax.md`.
- The editor still shows `Call the supplier` in `notes.md`.
- The copy of `notes.md` on disk is unchanged.
