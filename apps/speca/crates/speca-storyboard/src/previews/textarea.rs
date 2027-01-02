use super::Host;
use super::input;
use components::Textarea;
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let area: Textarea = input::description(host, cx);
    div()
        .w(px(288.))
        .child(
            area.render(host.theme(), window, cx)
                .aria_label("Change description"),
        )
        .into_any_element()
}
