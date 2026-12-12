# Change planning

Starting a plan opens a form with two inputs:

- **Entities to plan** — which entities the plan should cover, such as "product documentation and design".
- **Message** — what the user wants to change.

The user fills in both inputs and submits the form to start the first planning iteration.

The Markdown plan includes the following items.

- A summary of the change.
- Proposed edits for each affected file within the selected scope.
- Dependencies outside the selected scope that need changes.

## Reviewing proposals

The agent can return questions alone, a draft plan with questions, or a plan ready for approval. The user can compare each file's original and proposed content.

The agent asks questions when something is unclear or there are multiple ways to proceed. The user can choose a suggested answer or provide their own.

The user can comment on selected text in the plan or in either the original or proposed file content. Comments can be edited or deleted. Saving a comment attaches it to the next response to the agent; removing the attachment keeps the comment. Comments belong to the iteration where they were created and are visible only in that iteration.

The user can request revisions to the plan or proposed file changes. If the agent recommends expanding the scope to include a dependency, the user decides whether to include it. The agent incorporates the user's feedback, answers, and scope changes into the next plan iteration.

When the agent proposes [deleting an entity or content field](../entities/dependencies.md#deleting-an-entity-or-content-field) within the selected scope, it lists every file containing a dependency reference the deletion would invalidate, including files outside that scope. For each file, the proposal shows which references Speca will remove when it applies the approved plan.

For each entity the plan proposes to change, Speca records the following.

- The entity’s version ID.
- Each brief field and its version ID.
- Each [dependency](../entities/dependencies.md) and its version ID.
- The entities, fields, and references each proposed deletion would remove.
- Whether a [type proposed for removal](../entity-types/definition.md#removing-a-type) is in use.

The user can approve a ready plan when no feedback remains unsent. On approval, Speca rechecks each item against the workspace. If anything has changed, Speca starts a new planning iteration without applying any edits. Otherwise, it applies the plan.

## Plan history

The user can inspect earlier plans, proposed file content, questions, and submitted responses, including attached comments. Earlier iterations are read-only. The user returns to the latest iteration to continue reviewing or responding.

After completion, the full plan remains available for review in a temporary local archive.
