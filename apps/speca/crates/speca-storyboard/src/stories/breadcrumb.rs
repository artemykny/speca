use crate::{Story, previews::Host};
use components::{Breadcrumb, Icon};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Breadcrumb",
    Icon::ChevronRight,
    "A path from the workspace to the current page.",
    {
        workspace: text("Workspace"),
        section: text("Changes"),
        current_page: text("Update navigation"),
    },
    |host, _, cx| {
        Breadcrumb::new("path", [workspace, section, current_page])
            .on_select(mock!(cx, on_select))
            .render(host.theme())
    },
);
