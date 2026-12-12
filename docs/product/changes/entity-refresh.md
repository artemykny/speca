# Entity refresh

Refresh uses an agent to update an [entity](../entities/structure.md) from its context. Only [valid entities](../entities/validity.md) can refresh.

## Context

- Entity type.
- Agent instructions for the entity type.
- Generic agent instructions.
- Parent.
- Brief.
- Comments on the entity.
- Dependencies.
- Current content of the whole entity.
- Children, including:
  - Briefs.
  - Dependencies.

## Comments

The user adds comments to guide the next refresh iteration. When the iteration ends, Speca hides the comments it addressed. If the refresh fails, any unaddressed comments remain visible and carry into the retry.

## Changes

The agent checks the current content against its context. It can perform these tasks during refresh:

- Modify content.
- Modify children:
  - Creation.
  - [Brief edits](../entities/brief.md#permissions).
  - Deletion.
  - Dependency updates.
- Validate changes.

## Approval

Speca can block approval if the proposed edits fail validation, including when they would violate a [dependency graph constraint](../entities/validity.md#graph-constraints).

### Approval conflicts

Before applying refresh edits, Speca compares each affected file on disk with the version the agent used. If a file changed, Speca reports the conflict and pauses edits to that file. The user can keep the disk version, accept the refresh version, or merge the two in a side-by-side editor. The user can merge manually or with AI assistance.

After a merge, the user can run the [Verify agent](../agents/roles.md) to check the merged content.

## Result

The agent reports the refresh result with one of two calls.

### Success

The agent calls `success(summary)` only when it verifies that the entity meets all requirements in its brief, dependencies, and user feedback. The summary reports the validation results and explains what changed or why no edit was needed.

### Error

`error(details)` reports a problem that prevents successful completion:

- **Contradictions** — a list of contradictions and the entities involved.
- **Critical lack of information** — a list of questions needed to resolve the missing information.
- **Generic error** — a description of another failure, such as being unable to check correctness because tests cannot run.

Error details include any changes already made and validation left incomplete.

## Retrying a refresh

After a refresh fails or its [approval is blocked](#approval), the user can view the error and start a new refresh iteration. Speca retries automatically when it blocks approval for an entity whose [agent autonomy](../entities/agent-autonomy.md) is **Act independently**.

## Dependency versions

When a refresh completes, Speca records which dependency versions the agent used. These versions serve as the baseline for [freshness checks](../entities/freshness.md).
