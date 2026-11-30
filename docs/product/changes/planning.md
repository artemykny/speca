# Change planning

Starting a plan opens a form with two inputs:

- **Entities to plan** — which entities the plan should cover, such as "product documentation and design".
- **Message** — what the user wants to change.

The user fills in both inputs and submits the form to start the first planning iteration.

The plan is a Markdown file containing:

- A summary of the change.
- The affected files and proposed changes to their contents.
- Any dependency outside the selected scope that also needs an edit.

## Reviewing proposals

The agent can return questions alone, a draft plan with questions, or a plan ready for approval. The user can compare each file's original and proposed content.

The agent asks questions when something is unclear or there are multiple ways to proceed. The user can choose a suggested answer or provide their own.

The user can comment on selected text in the plan or in either the original or proposed file content. Comments can be edited or deleted. Saving a comment attaches it to the next response to the agent; removing the attachment keeps the comment. Comments belong to the iteration where they were created and are visible only in that iteration.

The user can request revisions to the plan or proposed file changes. The agent incorporates the user's feedback, answers, and scope changes into the next plan iteration.

The user can approve a ready plan when no feedback remains unsent. If any entity in the plan has a different version from the one used to prepare it, Speca blocks the entire plan. Otherwise, approval applies the proposed file changes.

## Plan history

The user can inspect earlier plans, proposed file content, questions, and submitted responses, including attached comments. Earlier iterations are read-only. The user returns to the latest iteration to continue reviewing or responding.

After completion, the full plan remains available for review in a temporary local archive.
