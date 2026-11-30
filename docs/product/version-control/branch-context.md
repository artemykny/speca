# Branch context

A branch's context consists of its open tabs. Switching between active branches saves the current branch's context and restores the selected branch's context.

Running agents continue in their branch's worktree when the user switches branches. Pending reviews remain available when switching branches. Closing a branch or merging it into another branch clears its pending reviews.

Closing Speca stops all running agents. The user can resume the same sessions after reopening the app.

Saved branch contexts persist across Speca restarts. Activating a branch restores its saved context if one exists. Closing a branch preserves its saved context; deleting its Git branch deletes the context.
