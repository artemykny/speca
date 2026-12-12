# Branch context

A branch's context consists of its open tabs. Switching between active branches saves the current branch's context and restores the selected branch's context.

When the user switches branches, running agents continue in their original worktrees and pending reviews remain available.

Closing a branch clears its pending reviews. When you [merge the default branch `main` into another branch](branches.md#merge-a-branch), Speca preserves `main`'s context and pending reviews.

Closing Speca stops all running agents. The user can resume the same sessions after reopening the app.

Saved branch contexts persist across Speca restarts. Activating a branch restores its saved context if one exists. Closing a branch preserves its saved context; deleting its Git branch deletes the context.
