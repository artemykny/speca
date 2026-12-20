use super::Host;
use components::{Button, Empty, Icon, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let width = px(448.).min(window.viewport_size().width * 0.85);

    if host.enabled("Created") {
        let status = "New draft created.";
        return div()
            .id("status")
            .role(Role::Status)
            .aria_label(status)
            .w(width)
            .ui_text()
            .text_center()
            .p_6()
            .child(status)
            .into_any_element();
    }
    Empty::new("No changes yet")
        .compact(host.enabled("Compact"))
        .description("Create a draft to start editing.")
        .icon(Icon::Folder)
        .content(
            Button::new("create", "Create draft")
                .on_click(cx.listener(|host, _, _, cx| {
                    host.set("Created", 1);
                    host.log("Created a draft");
                    cx.notify();
                }))
                .render(t),
        )
        .render(t)
        .w(width)
        .into_any_element()
}
