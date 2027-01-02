use crate::{Story, previews::Host};
use components::{Icon, Tabs, TabsVariant, Theme, UiText};
use gpui::{AnyElement, Context, Window, container_query, div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Tabs",
    Icon::Tabs,
    "Tab selection, underline styling and document controls.",
    {
        selected_tab: choice(&["First", "Second", "Third"], 0),
        line: false,
    },
    "Default" => |host, _, cx| {
        let variant = if line { TabsVariant::Line } else { TabsVariant::Default };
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
                Tabs::new("example", &["Overview", "Files", "History"], selected_tab)
                    .variant(variant)
                    .on_select(mock!(cx, on_select => select(selected_tab)))
                    .render(host.theme())
                    .aria_label("Change details"),
            )
            .child(div().px(px(10.)).ui_text().child(content[selected_tab]))
    },
    "Line" => props(line: true),
    "Documents" => documents,
);

fn documents<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let theme = host.theme();
    let selected_tab = host.value("Selected tab");
    let entries = ["Cart", "Checkout", "Orders"]
        .into_iter()
        .map(|name| (name.into(), Icon::FileText, name == "Checkout"));
    let select = mock!(cx, on_select => select(selected_tab));
    let close = mock!(cx, on_close);
    container_query(move |size, _, _| {
        Tabs::documents("documents", entries, selected_tab, size.width.into(), close)
            .on_select(select)
            .render(theme)
            .aria_label("Open tabs")
    })
    .w_full()
    .max_w(px(462.))
    .h(px(Theme::SMALL_CONTROL_HEIGHT))
    .into_any_element()
}

#[cfg(test)]
mod tests;
