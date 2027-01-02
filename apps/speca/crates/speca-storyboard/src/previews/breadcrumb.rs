use super::Host;
use components::Breadcrumb;
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let pages = ["Workspace", "Changes", "Update navigation"];
    Breadcrumb::new("path", pages)
        .on_select(cx.listener(move |host, index: &usize, _, cx| {
            host.log(format!("Selected {}", pages[*index]));
            cx.notify();
        }))
        .render(host.theme())
        .into_any_element()
}
