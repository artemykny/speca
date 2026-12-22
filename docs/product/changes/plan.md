# Change plan

Users can plan changes on any branch except the [default branch](../version-control/repositories.md#default-branch). A plan requires a message describing the requested change and a scope identifying the entities to cover.

## Proposals

Users select each entity in scope individually, even when its [parent](../entities/structure.md#children) is already in scope.

The Markdown plan summarizes the change, proposes edits for each affected file in scope, and identifies dependencies outside the scope that need changes. If the [Planner](../agents/roles.md) recommends adding a dependency to the scope, the user decides whether to include it.

When the Planner proposes deleting an entity, it lists all descendants for deletion without changing the selected scope.

For a proposed [deletion of an entity or content field](../entities/deletion.md) in scope, the plan lists every file containing a dependency reference the deletion would invalidate, including files outside the scope. For each file, it identifies the references Speca will remove when it applies the approved plan.

## Iterations

The Planner can return questions alone, a draft with questions, or a plan ready for approval. It asks questions when something is unclear or there are multiple ways to proceed. Users can choose suggested answers or write their own.

Users can compare each file’s original and proposed content and request revisions to the plan or the proposed edits. The Planner incorporates their feedback, answers, and scope changes into the next iteration.

Earlier iterations are read-only. Users can inspect their plans, proposed file content, questions, and submitted responses with attached comments.

Speca keeps the full plan in a local archive for 30 days after completion. [Merging the branch](../version-control/branches.md#merges) or restarting Speca preserves the archived plan and its expiration date.

## Comments

Users can comment on selected text in the plan or in a file’s original or proposed content. Comments belong to the iteration where the user made them and are visible only there. Users can edit or delete comments in the current iteration.

Every saved comment in the current iteration stays attached to the next response to the Planner. Deleting a comment removes it from both the selected text and the response.

## Approval

Approval requires a ready plan and no unsent feedback. If the target branch is inactive, the user must [activate it](../version-control/branches.md#activation) before Speca can apply the plan.

Speca records the following for each entity the plan would change.

- The entity’s [version ID](../entities/versions.md).
- Each brief field and its version ID.
- Each [dependency](../entities/dependencies.md) and its version ID.
- The entities, fields, and references each proposed deletion would remove.
- Whether a [type proposed for removal](../entity-types/definition.md#removing-a-type) is in use.

Once [affected files are saved](../workspace/configuration.md#direct-edits), Speca compares the recorded items with the target branch’s [worktree](../version-control/worktrees.md) and the current versions of any [external dependencies](../entities/external-entities.md). If all items match, Speca applies the approved plan only to that worktree. Any mismatch starts a new planning iteration without applying any edits.
