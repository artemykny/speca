use super::Host;
use components::{Badge, BadgeVariant, Table, TableRow};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let mut table =
        Table::new("entities", ["Entity", "Type", "Status"]).caption("Workspace entities");
    for (i, (name, kind, status, variant)) in [
        ("Checkout", "Feature", "Approved", BadgeVariant::Default),
        (
            "Payment form",
            "Screen",
            "Needs review",
            BadgeVariant::Outline,
        ),
        (
            "Billing address",
            "Component",
            "In progress",
            BadgeVariant::Accent,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (icon, tint) = app::entities::kind_icon(kind, t);
        table = table.row(
            TableRow::new()
                .selected(i == host.value("Selected row"))
                .aria_label(format!("Select {name}"))
                .on_click(cx.listener(move |host, _, _, cx| {
                    host.set("Selected row", i);
                    host.log(format!("Selected {name}"));
                    cx.notify();
                }))
                .cell(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(icon.render(14., tint))
                        .child(name),
                )
                .cell(kind)
                .cell(Badge::new(status).variant(variant).render(t)),
        );
    }
    table
        .render(t)
        .max_w(px(672.))
        .debug_selector(|| "entities-table".into())
        .into_any_element()
}
