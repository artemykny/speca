use super::Host;
use components::{Button, ButtonGroup, ButtonSize, ButtonVariant, Icon, Orientation};
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let action = |id, label, icon| {
        Button::new(id, label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .icon(icon)
            .disabled(host.enabled("Disabled"))
            .on_click(cx.listener(move |host, _, _, cx| {
                host.log(format!("Clicked {label}"));
                cx.notify();
            }))
    };
    ButtonGroup::new("zoom-controls")
        .orientation(if host.enabled("Vertical") {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        })
        .button_with(action("out", "Zoom out", Icon::Minus), |s| {
            s.debug_selector(|| "zoom-out".into())
        })
        .text("100%")
        .button(action("in", "Zoom in", Icon::Plus))
        .render(t)
        .debug_selector(|| "zoom-group".into())
        .aria_label("Zoom controls")
        .into_any_element()
}
