use super::Host;
use components::{Button, Empty, Icon};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    Empty::new("No changes yet")
        .compact(host.enabled("Compact"))
        .description("Create a draft to start editing.")
        .icon(Icon::Folder)
        .content(Button::new("create", "Create draft").render(t))
        .render(t)
        .w(px(448.))
        .max_w_full()
        .into_any_element()
}
