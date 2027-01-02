use super::sheet;
use crate::{Story, previews::Host};
use components::{Drawer, Icon, OverlaySide};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Drawer",
    Icon::Layers,
    "An edge panel with an optional swipe handle and snap points.",
    { side: OverlaySide::Bottom, swipe_handle: false, modal: true, snap_points: false },
    |host, window, cx| {
        let mut drawer = Drawer::new(sheet::details())
            .side(side)
            .modal(modal)
            .swipe_handle(swipe_handle);
        if snap_points {
            drawer = drawer.snap_points([0.45, 0.8]);
        }
        drawer.render(host.theme(), window, cx)
    },
)
.passive();

#[cfg(all(test, debug_assertions))]
mod tests;
