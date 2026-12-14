# Reviewing a proposed change

## Sources

- [Plan proposals](../../product/changes/plan.md#proposals)
- [Planning iterations](../../product/changes/plan.md#iterations)
- [Plan comments](../../product/changes/plan.md#comments)
- [Entity and content field deletion](../../product/entities/deletion.md)

## Scenarios

### Resolve an open question

**Given**

- The user requests a tax estimate without specifying where to display it.

**When** the Planner responds with questions alone

**Then**

- The Planner asks where to show the estimate.

**When** the user answers the question

**Then**

| Answer | Next proposal |
| --- | --- |
| Choose the suggested answer `In the cart summary` | The plan proposes showing the estimate in the cart summary. |
| Write `Below the payment total` | The plan proposes showing the estimate below the payment total. |

### Revise a draft and decide its scope

**Given**

- The request covers `cart.md` and `tax.md`. The Planner recommends expanding the scope to include a dependency, `tax.ts`.

**When** the Planner returns a draft

**Then**

- The draft asks whether to include `tax.ts`.
- The user can compare the original and proposed text of each file.

**When** the user sends a scope decision with a request to summarize rounding and an attached comment asking for a shorter explanation in `cart.md`

**Then**

- The next plan summary mentions rounding.
- The proposed explanation in `cart.md` is shorter.

| Answer | Scope of proposed edits |
| --- | --- |
| Include `tax.ts` | `cart.md`, `tax.md`, and `tax.ts` |
| Keep the original scope | `cart.md` and `tax.md` only |

### Narrow the scope of a ready plan

**Given**

- A ready plan proposes showing estimated tax in `cart.md` and updating the calculation in its dependency `tax.ts`.

**When** the user requests a revision that removes `tax.ts` from scope but keeps the estimate in the cart

**Then**

- The next iteration still proposes the edit to `cart.md`.
- It lists the calculation change as work outside the scope.
- Only the earlier iteration contains proposed code for `tax.ts`.

### Inspect the impact of a deletion

**Given**

- The user selected only `checkout` and `cart.md`. The child `tax-spec` under `checkout` contains `example.md`.
- Both `cart.md` and the out-of-scope `tests.md` reference `checkout.legacy`.
- `notes.md` references the whole `checkout` entity. `rates.md` references `tax-spec.rate`.

**When** the Planner proposes a deletion

**Then**

- The scope still contains only `checkout` and `cart.md`.

| Proposed deletion | Entities listed for deletion | References listed for removal |
| --- | --- | --- |
| The `legacy` field | None | Only the references to `checkout.legacy` in `cart.md` and `tests.md`. |
| The `checkout` entity | `checkout`, `tax-spec`, and `example.md` | All four references, including the one to `tax-spec.rate` in `rates.md`. |
