# Workspace design plan

Prototype the remaining interactions in the [Workspace screen](../../apps/speca/crates/storyboard/src/stories/workspace_screen.rs). Use the same checkout project and [shared controls](../../apps/speca/crates/components/) across [Storyboard iterations](README.md#design-in-small-iterations). Keep file comparisons and approvals in the main view.

## Branches and editing

1. Design [inspection and activation of inactive branches](../product/version-control/branches.md#activation). Make it clear when users can plan, edit or apply changes.
2. Show which branch each [agent conversation](../../apps/speca/crates/storyboard/src/stories/agentic_chat.rs) belongs to. Let users [resume agents after a restart](../specification/workspace/session-restoration.md).
3. Mark [unsaved files](../specification/workspace/direct-editing.md) in tabs. Let users save affected files from a paused review.

## Plan and review a change

1. Pair the change request in [New plan](../specification/changes/plan-creation.md) with a scope picker that lets users select parents and children independently.
2. Let users answer [Planner questions](../specification/changes/plan-review.md) with or without a draft. Show scope decisions and deletion impact alongside proposed edits.
3. Let users request revisions and preview the [inline comments](../specification/changes/plan-comments.md) attached from the plan or either side of a file comparison.
4. Distinguish the current proposal from [earlier iterations and archived plans](../specification/changes/plan-history.md). Explain why [approval](../specification/changes/plan-approval.md) is blocked or why the Planner started another iteration.

## Refresh and propagate changes

1. Design a [standalone refresh](../product/changes/refresh.md) for one entity. Cover feedback, validation results, approval with or without edits, and retries.
2. Use the [merge editor mockup](mockups/index.html) to explore [per-file conflicts](../specification/changes/refresh-conflicts.md). Show where users can keep either version, merge edits and request verification.
3. Preview [propagation](../product/changes/propagation.md) after a direct edit or an approved plan. Show ready entities, blocking dependencies and the effects of cancellation.
4. Connect [iteration history](../specification/changes/iteration-history.md) to the current review. Distinguish automatic progress from [individual and joint approval](../specification/changes/iteration-approval.md).

## Other workspace views

| Area | Open design question |
| --- | --- |
| [Repository setup](../specification/workspace/workspace-setup.md) | How do users inspect the proposed first commit and configure the root entity? |
| [Child actions](../specification/entities/README.md) | Where do users create, rename, move or delete children and inspect affected references? |
| [Dependencies](../specification/workspace/dependency-navigation.md) | How do users follow a reference in either direction and compare recorded and current entity or field versions? |
| [Entity types](../specification/entity-types/README.md) | How do users define fields and child collections, manage packages and inspect the impact of updates? |
| [Version control](../specification/version-control/README.md) | How do users inspect commits, manage branches and recover from a failed merge or worktree removal? |
