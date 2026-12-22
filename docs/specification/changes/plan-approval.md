# Approving a plan

## Sources

- [Plan approval](../../product/changes/plan.md#approval)
- [Plan proposals](../../product/changes/plan.md#proposals)
- [Planning iterations](../../product/changes/plan.md#iterations)
- [Plan comments](../../product/changes/plan.md#comments)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Worktrees](../../product/version-control/worktrees.md)
- [Entity and content field deletion](../../product/entities/deletion.md)
- [Moving children](../../product/entities/structure.md#children)
- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Removing a type](../../product/entity-types/definition.md#removing-a-type)
- [Entity dependencies](../../product/entities/dependencies.md)
- [External entities](../../product/entities/external-entities.md)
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
| Ready plan | One remaining comment after deleting another | No |
| Ready plan | None | Yes |

**When** the user deletes the last comment on the ready plan with no other feedback pending

**Then**

- The user can approve the plan without sending a response to the Planner.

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
- It also uses `v1` of `checkout`’s external dependency `X`.
- `login` is unchanged.

**When** the user approves the plan

**Then**

- If approval fails, Speca starts a new planning iteration and applies neither edit.

| Change to `checkout` since review | Approval succeeds for both edits |
| --- | --- |
| None | Yes |
| Its content advances to `v5` | No |
| `intent` advances to `v3` | No |
| `audience` at `v2` replaces `intent` | No |
| The brief gains an `audience` field | No |
| The brief loses `intent` | No |
| `tax` advances to `v4` | No |
| `X` advances to `v2` while the worktree stays unchanged | No |
| `fees` at `v3` replaces `tax` | No |
| The user adds a dependency on `fees` | No |
| The user removes the dependency on `tax` | No |

### Find the target after a path change

**Given**

- A ready plan changes the owner of `features/login` from `Identity` to `Accounts`.
- The user changed the path in Speca after review. The feature’s content and brief are unchanged.
- Both possible parents, `features` and `archive`, are at version `v2`. All other approval checks pass.

**When** the user approves the plan

**Then**

| Path change | Expected result |
| --- | --- |
| Rename `login` to `sign-in` | Speca sets the owner of `features/sign-in` to `Accounts`. No entity appears at the old path. |
| Move `login` to `archive` | Speca starts a new planning iteration because the parent dependency changed. The owner of `archive/login` remains `Identity`. |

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

- The plan is ready on an active branch and all feedback has been sent.

**When** the user approves the plan

**Then**

- In every case with a change since review, Speca starts a new planning iteration without applying any edits.

| Proposed deletion | Only change since review | Expected result |
| --- | --- | --- |
| `checkout`, its out-of-scope child `tax-spec`, and references to `checkout` and `checkout.legacy` | None | Speca removes both entities and both references without a separate prompt. |
| `checkout` and its out-of-scope child `tax-spec` | The user saves a new rate of 7% in `tax-spec`. | `tax-spec` remains under `checkout` with the saved rate of 7%. |
| `checkout` and its child `tax-spec` | The user moves `invoice-spec` under `checkout` without changing its content. | Both children remain under `checkout`. |
| `checkout` and its child `tax-spec` | The user moves `tax-spec` to `archive`. | `checkout` remains in place and `archive` keeps `tax-spec`. |
| `checkout` and its child `tax-spec` | A file outside the scope now references `tax-spec.rate`. | Both entities and the new reference remain. |
| `checkout.legacy` and its references | None | Speca removes the field and the listed references without a separate prompt. |
| `checkout.legacy` and its references | An out-of-scope file, `tests.md`, now references the field. | The field and all references remain. |
| The `legacy` field from the `Feature` type | A new `Feature` now has a `legacy` field. | Every instance keeps its field. |
| The `Feature` type and its only remaining use, the instance `login` | None | Speca removes `login` and the type together. |
| The unused `Feature` type | None | Speca removes the type. |
| The unused `Feature` type | The user creates `login` as a `Feature`. | The type and its new instance remain. |
| The unused `Spec` type | `Feature` now declares an empty collection of `Spec` children. | The type and the collection remain. |
