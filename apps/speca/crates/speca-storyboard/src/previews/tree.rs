use super::Host;
use components::{Icon, Tree, TreeItem};
use gpui::{AnyElement, Context, ScrollHandle, Window, prelude::*, px};

pub const PAGES: &[&str] = &["Payment form", "Receipt", "Order history"];

pub fn render<H: Host>(g: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = g.theme();
    let expanded = g.enabled("Expanded");
    let selected = g.value("Selected page");
    let checkout = TreeItem::new("checkout", "Checkout", 0)
        .icon(Icon::Folder, t.chart[1])
        .selected(!expanded && selected < 2)
        .branch(
            expanded,
            cx.listener(move |g, _, _, cx| {
                g.set("Expanded", (!expanded).into());
                g.log(if expanded {
                    "Collapsed Checkout"
                } else {
                    "Expanded Checkout"
                });
                cx.notify();
            }),
        );
    let mut items = vec![checkout];
    for (index, &name) in PAGES.iter().enumerate() {
        let nested = index < 2;
        if nested && !expanded {
            continue;
        }
        items.push(
            TreeItem::new(name, name, nested.into())
                .icon(Icon::FileText, t.muted_foreground)
                .selected(index == selected)
                .on_activate(cx.listener(move |g, _, _, cx| {
                    g.set("Selected page", index);
                    g.log(format!("Selected {name}"));
                    cx.notify();
                })),
        );
    }
    let scroll = g.state::<ScrollHandle>(cx);
    Tree::new("pages", scroll.read(cx), items)
        .render(t, window, cx)
        .aria_label("Pages")
        .w(px(288.))
        .bg(t.sidebar)
        .rounded_lg()
        .into_any_element()
}
