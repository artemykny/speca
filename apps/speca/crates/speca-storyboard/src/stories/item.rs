use crate::{Story, previews::Host};
use components::{Collapsible, Icon, Item, ItemMedia, ItemSize, ItemVariant, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Item",
    Icon::File,
    "Combine a summary with an action for one item.",
    {
        variant: ItemVariant::Outline,
        size: ItemSize::Default,
        action: slot(
            "Button" { "Label" => "Mark reviewed", "Variant" => "Outline", "Size" => "Small" },
            "Toggle", "Badge", "None",
        ),
        title: text("Update navigation"),
        description: text("Three files are ready for review."),
    },
    |host, _, _| {
        let mut item = Item::new(title)
            .variant(variant)
            .size(size)
            .media(ItemMedia::Icon(Icon::FileText))
            .description(description);
        if let Some(action) = action {
            item = item.action(action);
        }
        item.render(host.theme()).w(px(448.)).max_w_full()
    },
    "Selectable rows" => selectable_rows,
);

fn selectable_rows<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let open = host.value_or("Expanded", 1) != 0;
    let selected = host.value("Selected");
    let heading = Collapsible::new("refreshes", "Refreshes", open)
        .on_change(cx.listener(|g, expanded: &bool, _, cx| {
            g.set("Expanded", (*expanded).into());
            g.log(if *expanded {
                "Expanded refreshes"
            } else {
                "Collapsed refreshes"
            });
            cx.notify();
        }))
        .render_compact_trigger(t);
    div()
        .flex()
        .flex_col()
        .w(px(288.).min(window.viewport_size().width * 0.85))
        .p(px(6.))
        .gap(px(1.))
        .compact_text()
        .bg(t.sidebar)
        .rounded_lg()
        .child(heading)
        .when(open, |s| {
            s.children(
                ["Guest checkout", "Cart totals"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, name)| {
                        let item = if i == 0 {
                            Item::compact(name, Icon::FileText, t.blue())
                                .description("Ready for review")
                        } else {
                            Item::compact(name, Icon::CheckCircle, t.chart[2]).action(
                                div()
                                    .compact_meta_text()
                                    .text_color(t.muted_foreground)
                                    .child("Done"),
                            )
                        };
                        item.render_selectable(name, selected == i, t)
                            .debug_selector(move || format!("refresh-{i}"))
                            .on_click(cx.listener(move |g, _, _, cx| {
                                g.set("Selected", i);
                                g.log(format!("Selected {name}"));
                                cx.notify();
                            }))
                    }),
            )
        })
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests;
