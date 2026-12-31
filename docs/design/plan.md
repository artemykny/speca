# Workspace design plan

Prototype the remaining interactions in the [Workspace screen](../../apps/speca/crates/app/src/screens/workspace.rs). Use the same checkout project and [shared controls](../../apps/speca/crates/components/) across [Storyboard iterations](README.md#design-in-small-iterations). Open comparisons and approvals in a separate review tab.

## Refresh and propagate changes

1. Use the [merge editor mockup](mockups/index.html) to explore [per-file conflicts](../specification/changes/refresh-conflicts.md). Show where users can keep either version, merge edits and request verification.
2. Preview [propagation](../product/changes/propagation.md) after a direct edit or an external version change. Show ready entities, blocking dependencies and the effects of cancellation.
3. Connect [iteration history](../specification/changes/iteration-history.md) to the current review. Distinguish automatic progress from [individual and joint approval](../specification/changes/iteration-approval.md).

## Other workspace views

| Area | Open design question |
| --- | --- |
| [Repository setup](../specification/workspace/workspace-setup.md) | How do users inspect the proposed first commit and configure the root entity? |
| [Child actions](../specification/entities/README.md) | Where do users create, rename, move or delete children and inspect affected references? |
| [Dependencies](../specification/workspace/dependency-navigation.md) | How do users follow a reference in either direction and compare recorded and current entity or field versions? |
| [Entity types](../specification/entity-types/README.md) | How do users define fields and child collections, manage packages and inspect the impact of updates? |
| [Version control](../specification/version-control/README.md) | How do users inspect commits, manage branches and recover from a failed merge or worktree removal? |
