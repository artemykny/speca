use super::Host;
use components::{Button, ButtonGroup, ButtonSize, ButtonVariant, Icon, Orientation};
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let zoom = host.value_or("Zoom", 100);
    let action = |id, label, icon, next: usize| {
        Button::new(id, label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .icon(icon)
            .disabled(!(50..=150).contains(&next))
            .on_click(cx.listener(move |host, _, _, cx| {
                host.set("Zoom", next);
                host.log(format!("Zoom {next}%"));
                cx.notify();
            }))
    };
    ButtonGroup::new("zoom-controls")
        .orientation(if host.enabled("Vertical") {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        })
        .button_with(action("out", "Zoom out", Icon::Minus, zoom - 10), |s| {
            s.debug_selector(|| "zoom-out".into())
        })
        .text(format!("{zoom}%"))
        .button(action("in", "Zoom in", Icon::Plus, zoom + 10))
        .render(t)
        .debug_selector(|| "zoom-group".into())
        .aria_label("Zoom controls")
        .into_any_element()
}
