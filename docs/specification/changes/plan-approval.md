# Approving a plan

## Sources

- [Plan approval](../../product/changes/plan.md#approval)
- [Planning iterations](../../product/changes/plan.md#iterations)
- [Plan comments](../../product/changes/plan.md#comments)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Worktrees](../../product/version-control/worktrees.md)
- [Entity and content field deletion](../../product/entities/deletion.md)
- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Removing a type](../../product/entity-types/definition.md#removing-a-type)
- [Entity dependencies](../../product/entities/dependencies.md)
- [Entity and field versions](../../product/entities/versions.md)

## Scenarios

### Check whether approval is available

**Given**

- The target branch is active. The affected files have no unsaved edits.

**When** the user checks whether they can approve the plan

**Then**

| Planner response | Unsent feedback | Approval available |
| --- | --- | --- |
| Questions alone | None | No |
| Draft with questions | None | No |
| Ready plan | A request for revisions | No |
| Ready plan | An attached comment | No |
| Ready plan | None | Yes |

### Activate the target branch before applying a plan

**Given**

- The user prepared a plan on the inactive branch `billing` to change the rate in `tax.md` from 5% to 6%. The plan is ready and all feedback has been sent.
- The active branch `checkout` has an uncommitted rate of 7% in its own copy.

**When** the user tries to apply the plan while `billing` is inactive

**Then**

- Speca requires the user to activate `billing`.
- Neither branch changes.

**When** the user activates `billing`

**Then**

- The plan is available for approval against the `billing` worktree.

**When** the user approves the plan

**Then**

- The uncommitted rate on `checkout` stays at 7%.

| State of `tax.md` in the `billing` worktree | Expected result on `billing` |
| --- | --- |
| Matches the recorded 5% version | Speca applies the change to 6%. |
| Changed to 8% since planning | The rate stays at 8%. Speca starts a new planning iteration. |

### Detect a change to the second entity

**Given**

- A ready plan changes `login` and `checkout`. All feedback has been sent.
- The proposal uses `checkout` at `v4`, its brief field `intent` at `v2`, and its dependency `tax` at `v3`.
- `login` is unchanged.

**When** the user approves the plan

**Then**

| Change to `checkout` since review | Expected result |
| --- | --- |
| None | Speca applies both edits. |
| Its content advances to `v5` | New planning iteration, neither edit applied. |
| `intent` advances to `v3` | New planning iteration, neither edit applied. |
| `audience` at `v2` replaces `intent` | New planning iteration, neither edit applied. |
| The brief gains an `audience` field | New planning iteration, neither edit applied. |
| The brief loses `intent` | New planning iteration, neither edit applied. |
| `tax` advances to `v4` | New planning iteration, neither edit applied. |
| `fees` at `v3` replaces `tax` | New planning iteration, neither edit applied. |
| The user adds a dependency on `fees` | New planning iteration, neither edit applied. |
| The user removes the dependency on `tax` | New planning iteration, neither edit applied. |

### Recheck a field outside the plan scope

**Given**

- A ready plan edits only `checkout`. All feedback has been sent.
- The only reference from `checkout` to the out-of-scope entity `tax` is `tax.rate` at `v3`.
- The user edited one content field of `tax` after review. Nothing else changed.

**When** the user approves the plan

**Then**

- The user’s edit to `tax` stays intact.

| Changed field | Expected result |
| --- | --- |
| `tax.owner` | Speca applies the edit to `checkout`. |
| `tax.rate` | Speca starts a new planning iteration and leaves `checkout` unchanged. |

### Recheck a proposed deletion

**Given**

- The plan is ready and all feedback has been sent. The recorded fields, dependencies, and versions still match the workspace.

**When** the user approves the plan

**Then**

| Proposed deletion | Change since review | Expected result |
| --- | --- | --- |
| `checkout` and references to `checkout` and `checkout.legacy` | None | Speca removes the entity and both references without a separate prompt. |
| `checkout` and its child `tax-spec` | A file outside the scope now references `tax-spec.rate`. | A new iteration starts with no edits applied. Both entities and the new reference remain. |
| `checkout.legacy` and its references | None | Speca removes the field and the listed references without a separate prompt. |
| `checkout.legacy` and its references | An out-of-scope file, `tests.md`, now references the field. | A new iteration starts with no edits applied. The field and all references remain. |
| `checkout.legacy` and its references | `tests.md` no longer references the field. | A new iteration starts with no edits applied. The field and remaining references stay intact. |
| The `legacy` field from the `Feature` type | A new `Feature` now has a `legacy` field. | A new iteration starts with no edits applied. Every instance keeps its field. |
| The unused `Feature` type | None | Speca removes the type. |
| The unused `Feature` type | The user creates `login` as a `Feature`. | A new iteration starts with no edits applied. The type and its new instance remain. |
| The unused `Spec` type | `Feature` now declares an empty collection of `Spec` children. | A new iteration starts with no edits applied. The type and the collection remain. |
