use super::Host;
use components::{ButtonVariant, Drawer};
use gpui::{AnyElement, Context, Window, prelude::*};

use super::{
    dialog::trigger,
    sheet::{details, side},
};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    trigger(host, cx, "Open drawer", ButtonVariant::Outline)
        .when(host.enabled("Open"), |s| {
            let mut drawer = Drawer::new(details(cx))
                .side(side(host))
                .modal(host.enabled("Modal"))
                .swipe_handle(host.enabled("Swipe handle"));
            if host.enabled("Snap points") {
                drawer = drawer.snap_points([0.45, 0.8]);
            }
            s.child(drawer.render(host.theme(), window, cx))
        })
        .into_any_element()
}
