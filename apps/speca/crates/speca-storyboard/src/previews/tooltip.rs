use super::Host;
use components::{Button, ButtonVariant, Placement, Tooltip};
use gpui::{AnyElement, Context, Window, prelude::*};

use super::sheet::side;

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let button = Button::new("save", "Save")
        .variant(ButtonVariant::Outline)
        .on_click(cx.listener(|host, _, _, cx| {
            host.log("Clicked Save");
            cx.notify();
        }))
        .render(host.theme())
        .debug_selector(|| "tooltip-trigger".into());
    Tooltip::new("hint", button, "Save your changes")
        .pinned(host.enabled("Pin open"))
        .placement(Placement::new(side(host)))
        .render(host.theme(), window, cx)
        .into_any_element()
}
