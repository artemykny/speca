use crate::{Story, previews::Host};
use components::{Icon, Tree, TreeItem};
use gpui::{ScrollHandle, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Tree",
    Icon::Folder,
    "Use the arrow keys to browse a hierarchy and Enter to select a page.",
    { expanded: true, selected_page: choice(PAGES, 0) },
    |host, window, cx| {
        let t = host.theme();
        let checkout = TreeItem::new("checkout", "Checkout", 0)
            .icon(Icon::Folder, t.chart[1])
            .selected(!expanded && selected_page < 2)
            .branch(
                expanded,
                cx.listener(move |host, _, _, cx| {
                    host.set("Expanded", (!expanded).into());
                    host.log(if expanded {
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
                    .selected(index == selected_page)
                    .on_activate(cx.listener(move |host, _, _, cx| {
                        host.set("Selected page", index);
                        host.log(format!("Selected {name}"));
                        cx.notify();
                    })),
            );
        }
        let scroll = host.state::<ScrollHandle>(cx);
        Tree::new("pages", scroll.read(cx), items)
            .render(t, window, cx)
            .aria_label("Pages")
            .w(px(288.))
            .bg(t.sidebar)
            .rounded_lg()
    },
);

const PAGES: &[&str] = &["Payment form", "Receipt", "Order history"];

#[cfg(test)]
mod tests;
