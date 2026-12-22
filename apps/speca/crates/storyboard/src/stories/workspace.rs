use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::screen(
    "Workspace screen",
    Icon::Sidebar,
    "Edit entities and ask the workspace agent in a popup or tab. Responses are simulated.",
    fixtures::WORKSPACE,
)
.cases(&["Shop design", "Go shop"]);
