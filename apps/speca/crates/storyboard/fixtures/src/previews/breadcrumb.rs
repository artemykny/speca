use super::Host;
use components::{Breadcrumb, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let pages = ["Workspace", "Changes", "Update navigation"];
    let selected = pages[host.value("Page")];
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Breadcrumb::new("path", pages)
                .on_select(cx.listener(move |host, index: &usize, _, cx| {
                    host.set("Page", *index);
                    host.log(format!("Selected {}", pages[*index]));
                    cx.notify();
                }))
                .render(t),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .aria_label(selected)
                .meta_text()
                .text_color(t.muted_foreground)
                .child(format!("Selected: {selected}")),
        )
        .into_any_element()
}
