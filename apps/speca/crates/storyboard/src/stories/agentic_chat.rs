use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Agentic chat",
    Icon::Chat,
    "Type / for commands. Drag the title bar to move the popup or resize from any edge. Replies are simulated for the Payment form.",
    fixtures::AGENTIC_CHAT,
)
.cases(&["Popup", "Working", "Wide", "Tab", "Minimized", "Empty"]);
