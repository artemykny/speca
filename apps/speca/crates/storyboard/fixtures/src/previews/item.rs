use super::Host;
use components::{
    Button, ButtonSize, ButtonVariant, Collapsible, Icon, Item, ItemMedia, ItemSize, ItemVariant,
    UiText,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    if host.case() == 1 {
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
        return div()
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
            .into_any_element();
    }

    let reviewed = host.enabled("Reviewed");
    let status = if reviewed {
        "Reviewed."
    } else {
        "Awaiting review."
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .child(
            Item::new("Update navigation")
                .variant(
                    [
                        ItemVariant::Default,
                        ItemVariant::Outline,
                        ItemVariant::Muted,
                    ][host.value("Variant")],
                )
                .size(
                    [ItemSize::Default, ItemSize::Small, ItemSize::ExtraSmall][host.value("Size")],
                )
                .media(ItemMedia::Icon(Icon::FileText))
                .description("Three files are ready for review.")
                .action(
                    Button::new("review", if reviewed { "Undo" } else { "Mark reviewed" })
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(move |host, _, _, cx| {
                            host.set("Reviewed", usize::from(!reviewed));
                            host.log(if reviewed {
                                "Undid review"
                            } else {
                                "Marked reviewed"
                            });
                            cx.notify();
                        }))
                        .render(t),
                )
                .render(t),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .aria_label(status)
                .meta_text()
                .text_color(t.muted_foreground)
                .child(status),
        )
        .into_any_element()
}
