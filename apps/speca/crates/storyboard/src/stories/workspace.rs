use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::screen(
    "Workspace screen",
    Icon::Sidebar,
    "Review a plan, edit entities or ask the workspace agent in a popup or tab. Responses are simulated.",
    fixtures::WORKSPACE,
)
.cases(&["Shop design", "Go shop", "Guest checkout plan"]);
