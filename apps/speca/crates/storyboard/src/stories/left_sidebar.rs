use crate::catalog::Story;
use fixtures::{Activity, Example};

const fn sidebar(activity: Activity, description: &'static str) -> Story {
    Story::view(
        activity.name(),
        activity.icon(),
        description,
        Example::sidebar(activity),
    )
    .group("Sidebar")
}

pub(super) const WORKSPACE: Story = sidebar(
    Activity::Workspace,
    if cfg!(target_os = "macos") {
        "Option-click a folder to expand or collapse all folders."
    } else {
        "Alt-click a folder to expand or collapse all folders."
    },
);

pub(super) const PLAN: Story = sidebar(
    Activity::Plan,
    "Find plans that need input, drafts and archived requests.",
);

pub(super) const CHANGES: Story = sidebar(
    Activity::Changes,
    "Follow each propagation iteration and see what is waiting to refresh.",
);

pub(super) const COMMIT: Story = sidebar(
    Activity::Commit,
    "Stage files and commit changes on the current branch.",
);

pub(super) const BRANCHES: Story = sidebar(
    Activity::Branches,
    "Expand a commit to see its affected files. Right-click a local branch to manage it.",
);
