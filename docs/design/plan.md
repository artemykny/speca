# Workspace design plan

Prototype the remaining interactions in the [Workspace screen](../../apps/speca/crates/app/src/screens/workspace.rs). Use the same checkout project and [shared controls](../../apps/speca/crates/components/) across [Storyboard iterations](README.md#design-in-small-iterations). Open comparisons and approvals in a separate review tab.

## Refresh and propagate changes

In **Refresh conflict**, review [conflicting files](../specification/changes/refresh-conflicts.md) in the propagation diff viewer. **Before** shows the disk version and **After** shows the refresh proposal. Choose **Keep disk** or **Accept refresh** in the file header. The [workspace mockup](mockups/index.html) uses the same controls.

In **Current iteration**, select an [iteration title](../specification/changes/iteration-history.md) to open its review. [Approve edits](../specification/changes/iteration-approval.md) on an individual row or use **Approve all changes** in the header. Completed rows show how the edits were approved.

## Other workspace views

| Area | Open design question |
| --- | --- |
| [Child actions](../specification/entities/README.md) | Where do users create, rename, move or delete children and inspect affected references? |
| [Entity types](../specification/entity-types/README.md) | How do users edit fields and child collections, manage packages and see which entities an update affects? |
| [Repository setup](../specification/workspace/workspace-setup.md) | How do users review and confirm the first commit, choose the root type and fill in its fields? |
| [Field dependencies](../specification/workspace/dependency-navigation.md) | How do users follow a reference to a content field and compare its recorded and current versions? |
| [Merge recovery](../specification/version-control/branch-merging.md) | How do users recover from a failed merge or retry worktree removal without repeating a successful merge? |
