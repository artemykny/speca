use super::{Host, sheet};
use components::Drawer;
use gpui::{AnyElement, Context, Window};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let mut drawer = Drawer::new(sheet::details())
        .side(sheet::side(host))
        .modal(host.enabled("Modal"))
        .swipe_handle(host.enabled("Swipe handle"));
    if host.enabled("Snap points") {
        drawer = drawer.snap_points([0.45, 0.8]);
    }
    drawer.render(host.theme(), window, cx)
}
