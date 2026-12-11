# Resolving conflicting refresh edits

## Sources

- [Approval conflicts](../../product/changes/entity-refresh.md#approval-conflicts)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### File changed on disk

**Given**

- The agent read `tax.md` with a rate of 5% and proposed 6%. The file on disk now contains 7%.

**When** Speca prepares to apply the proposal

**Then**

- Speca reports the conflict and pauses the edit to `tax.md`.

**When** the user resolves the conflict

**Then**

| Choice | Expected result |
| --- | --- |
| Keep the disk version | The rate stays at 7%. |
| Accept the refresh version | The rate becomes 6%. |
| Merge | The user can combine the two versions manually or with AI assistance. |

### Check the merged text

**Given**

- The user has merged the two versions of `tax.md`.

**When** the user runs the Verify agent

**Then**

- The agent checks the merged text against the brief, dependencies, and user feedback.
