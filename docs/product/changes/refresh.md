# Entity refresh

Only [valid workspace entities](../entities/validity.md) can refresh. On an [active branch](../version-control/branches.md#activation), users can start a standalone refresh even if the entity is fresh.

The [Refresher](../agents/roles.md) checks the entity’s content against its context. It can edit the content, create or [delete](../entities/deletion.md) children, update their [briefs](../entities/brief.md#permissions) and [dependencies](../entities/dependencies.md), and validate the proposed changes.

## Context

- The entity’s type, instructions for that type, and generic agent instructions.
- The parent, brief, comments, dependencies, and complete current content of the entity.
- The entity’s [children](../entities/structure.md#children), including their briefs and dependencies.

## Comments

User comments on an entity guide its next refresh iteration. At the end of the iteration, Speca hides the comments it addressed. If the refresh fails, unaddressed comments remain visible and carry over to the retry.

## Result

The Refresher reports the result with one of two calls.

- The Refresher calls `success(summary)` only after verifying that the entity meets every requirement in its brief, dependencies, and user feedback. The summary reports validation results and explains what changed or why no edit was needed.
- If the Refresher cannot finish, it calls `error(details)` with the cause, any changes already made, and any unfinished validation.

| Failure | Required details |
| --- | --- |
| Contradictions | Each contradiction and the entities involved |
| Critical lack of information | Questions needed to resolve the missing information |
| Generic error | A description of the failure |

When the refresh completes, Speca records the brief field and dependency versions the Refresher used. These versions serve as the baseline for [freshness checks](../entities/freshness.md).

## Approval

Outside propagation, Speca automatically approves valid, conflict-free results for **Act independently**. For **Ask first**, the user approves the result even when no edits are needed.

Speca [checks for unsaved edits](../workspace/configuration.md#direct-edits) and can block approval if proposed edits fail validation, including when they would violate a [dependency graph constraint](../entities/validity.md#graph-constraints). For [joint approval](propagation.md#approval), Speca validates the combined edits. Once an entity’s edits pass approval, Speca applies them to the branch’s [worktree](../version-control/worktrees.md).

## Conflicts

Before applying edits, Speca compares each affected file on disk with the version the Refresher used. If a file changed, Speca reports the conflict and pauses edits to that file alone.

The user can keep the disk version, accept the proposed version, or merge the two manually or with AI assistance. The user can ask the Verify agent to check the merged content.

If the user keeps the disk version and the entity is still outdated, Speca automatically refreshes it again. During propagation, the [iteration rules](propagation.md#iterations) determine when it runs.

## Retries

After a failed refresh or blocked approval, the user can inspect the error and start a new refresh iteration. Speca retries automatically when it blocks approval for an entity whose [agent autonomy](../entities/agent-autonomy.md) is **Act independently**.
