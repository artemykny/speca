use super::Host;
use components::{Pagination, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let count = if host.enabled("Long list") { 24 } else { 3 };
    let page = (host.value("Page") + 1).min(count);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(
            Pagination::new("pages", page, count)
                .compact(host.enabled("Compact"))
                .on_select(cx.listener(|host, index: &usize, _, cx| {
                    host.set("Page", index - 1);
                    host.log(format!("Page {index}"));
                    cx.notify();
                }))
                .render(t),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .meta_text()
                .text_color(t.muted_foreground)
                .child(format!("Page {page} of {count}")),
        )
        .into_any_element()
}
