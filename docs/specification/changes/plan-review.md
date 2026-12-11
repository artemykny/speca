# Reviewing a proposed change

## Sources

- [Reviewing proposals](../../product/changes/planning.md#reviewing-proposals)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Resolve an open question

**Given**

- The user requests a tax estimate without specifying where to display it.

**When** the Planner returns questions alone

**Then**

- The Planner asks where to show the estimate.
- The user can choose a suggested answer or write one.

### Revise a draft and decide its scope

**Given**

- A draft covers `cart.md` and `tax.md`. The Planner asks whether to include a dependency, `tax.ts`.

**When** the user reviews the proposed files

**Then**

- The user can compare the original and proposed text of each file.

**When** the user sends a scope decision and a request to shorten the explanation in `cart.md`

**Then**

| Answer | Next proposal |
| --- | --- |
| Include `tax.ts` | The Planner shortens the explanation and includes the code change. |
| Keep the original scope | The Planner shortens the explanation and limits edits to the documentation. |

### Inspect the impact of a deletion

**Given**

- `cart.md` is in scope and `tests.md` is outside it. Both contain references to `checkout.legacy`.

**When** the Planner proposes deleting the `legacy` field

**Then**

- The proposal lists both files and identifies the references that applying the plan would remove from each.
