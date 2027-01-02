use super::Host;
use components::{Icon, Tabs, TabsVariant, Theme, UiText};
use gpui::{AnyElement, Context, Window, container_query, div, prelude::*, px};

const LABELS: &[&str] = &["Overview", "Files", "History"];

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    if host.case() == 2 {
        return documents(host, cx);
    }
    let selected = host.value("Selected tab");
    let variant = [TabsVariant::Default, TabsVariant::Line][host.case()];
    let content = [
        "Review the proposed navigation changes.",
        "No files have changed yet.",
        "No commits yet.",
    ];
    div()
        .w(px(288.))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .child(
            Tabs::new("example", LABELS, selected)
                .variant(variant)
                .on_select(cx.listener(|host, index: &usize, _, cx| {
                    host.set("Selected tab", *index);
                    host.log(format!("Selected {}", LABELS[*index]));
                    cx.notify();
                }))
                .render(host.theme())
                .aria_label("Change details"),
        )
        .child(div().px(px(10.)).ui_text().child(content[selected]))
        .into_any_element()
}

fn documents<H: Host>(host: &H, cx: &mut Context<H>) -> AnyElement {
    let theme = host.theme();
    let names = ["Cart", "Checkout", "Orders"];
    let selected = host.value("Selected tab");
    let entries = names
        .into_iter()
        .map(|name| (name.into(), Icon::FileText, name == "Checkout"));
    let select = cx.listener(move |g, index: &usize, _, cx| {
        g.set("Selected tab", *index);
        g.log(format!("Selected {}", names[*index]));
        cx.notify();
    });
    let close = cx.listener(move |g, index: &usize, _, cx| {
        g.log(format!("Clicked Close on {}", names[*index]));
        cx.notify();
    });
    container_query(move |size, _, _| {
        Tabs::documents("documents", entries, selected, size.width.into(), close)
            .on_select(select)
            .render(theme)
            .aria_label("Open tabs")
    })
    .w_full()
    .max_w(px(462.))
    .h(px(Theme::SMALL_CONTROL_HEIGHT))
    .into_any_element()
}
