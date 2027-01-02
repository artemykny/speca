use crate::{Story, previews::Host};
use components::{Badge, BadgeVariant, Icon, Table, TableRow};
use gpui::{FontWeight, div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Table",
    Icon::Table,
    "Compare workspace entities and their review status.",
    { selected_row: choice(&["First", "Second", "Third", "None"], 3) },
    |host, _, cx| {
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
                    .selected(i == selected_row)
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
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
