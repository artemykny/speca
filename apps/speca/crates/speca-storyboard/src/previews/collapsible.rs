use super::Host;
use components::{Collapsible, Icon, Item};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    Collapsible::new("files", "Changed files", host.enabled("Expanded"))
        .content(
            div()
                .debug_selector(|| "changed-files".into())
                .flex()
                .flex_col()
                .text_color(t.foreground)
                .children(["navigation.md", "search.md", "settings.md"].map(|file| {
                    Item::compact(file, Icon::FileText, t.muted_foreground)
                        .render(t)
                        .px_0()
                })),
        )
        .on_change(cx.listener(|host, expanded: &bool, _, cx| {
            host.set("Expanded", usize::from(*expanded));
            host.log(if *expanded {
                "Show files"
            } else {
                "Hide files"
            });
            cx.notify();
        }))
        .render(t)
        .w(px(384.))
        .into_any_element()
}
