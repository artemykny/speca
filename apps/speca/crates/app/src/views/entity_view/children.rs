use super::{
    Field, Group, Inspector, Kind, SelectFile, WorkspaceScreen, column, display, fields, file_name,
    markdown,
};
use crate::entities::Catalog;
use components::{
    Badge, BadgeVariant, Collapsible, Icon, Table, TableColumn, TableRow, Theme, UiText,
};
use gpui::{Context, Div, FontWeight, Stateful, div, prelude::*, px};
use serde_json::Value;
use std::collections::HashSet;

type Name = &'static str;

struct Child {
    path: Name,
    kind: Name,
    brief: Vec<(Field, Option<Value>)>,
}

impl Child {
    fn new(path: Name, model: &Inspector) -> Self {
        let key = model.catalog().key(path);
        let mut brief = fields::values(key, model);
        brief.retain(|(field, _)| field.group == Group::Brief);
        Self {
            path,
            kind: model.catalog().kind(key),
            brief,
        }
    }

    fn field(&self, name: Name) -> Option<&(Field, Option<Value>)> {
        self.brief.iter().find(|(field, _)| field.name == name)
    }
}

#[derive(Clone, Copy)]
enum Column {
    Name,
    Brief(Field),
}

impl Column {
    fn layout(self) -> TableColumn {
        match self {
            Self::Name => TableColumn::flex("Name", 1.3, px(92.)),
            Self::Brief(field) if field.kind.is_block() => {
                TableColumn::flex(field.name, 2.1, px(84.))
            }
            Self::Brief(field) => TableColumn::flex(field.name, 1., px(102.)),
        }
    }
}

pub(super) fn tables(
    path: Name,
    open: SelectFile,
    g: &WorkspaceScreen,
    cx: &mut Context<WorkspaceScreen>,
) -> Vec<Stateful<Div>> {
    let session = g.session();
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let kind = catalog.kind(catalog.key(path));
    let mut sections = Vec::new();
    for field in catalog.schema(kind).children {
        let title = field.name;
        let paths: Vec<_> = catalog.members(path, title).collect();
        if paths.is_empty() {
            continue;
        }
        let expanded = !session.editor.read(cx).collapsed(path, title);
        let toggle = Collapsible::new("heading", title, expanded)
            .on_change(cx.listener(move |g, open: &bool, _, cx| {
                g.session().editor.update(cx, |view, _| {
                    view.set_collapsed(path, title, !open);
                });
                cx.notify();
            }))
            .render_compact_trigger(t)
            .debug_selector(move || format!("toggle-table-{title}"))
            .px_0()
            .gap(px(7.))
            .heading_text()
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(t.muted_foreground)
                    .child(paths.len().to_string()),
            );
        sections.push(
            column()
                .id(title)
                .gap(px(3.))
                .child(toggle)
                .when(expanded, |s| {
                    let rows = paths
                        .into_iter()
                        .map(|p| Child::new(p, session.inspector.read(cx)))
                        .collect::<Vec<_>>();
                    s.child(table(title, &rows, open, catalog, t, cx))
                }),
        );
    }
    sections
}

fn table(
    title: Name,
    rows: &[Child],
    open: SelectFile,
    catalog: &Catalog,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    // Mixed collections can include children with different brief schemas.
    let mut seen = HashSet::new();
    let mut columns = vec![Column::Name];
    for (field, _) in rows.iter().flat_map(|row| &row.brief) {
        if seen.insert(field.name) {
            columns.push(Column::Brief(*field));
        }
    }
    // Leave the most room for prose, after shorter reference and choice columns.
    columns[1..].sort_by_key(|col| matches!(col, Column::Brief(f) if f.kind.is_block()));
    let mut table = Table::new(title, columns.iter().copied().map(Column::layout));
    for child in rows {
        let path = child.path;
        let name = file_name(path);
        let (icon, tint) = catalog.icon(child.kind, t);
        let mut row = TableRow::new()
            .id(path)
            .aria_label(format!("Open {name}"))
            .on_click(cx.listener(move |g, _, _, cx| open(g, path, cx)));
        for col in &columns {
            let value = components::selection::field(name, || match col {
                Column::Name => div()
                    .flex()
                    .items_center()
                    .font_weight(FontWeight::MEDIUM)
                    .gap(px(6.))
                    .child(icon.render(14., tint))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(components::selection::text(name)),
                    ),
                Column::Brief(f) => match child.field(f.name) {
                    None => div().text_color(t.muted_foreground).child("—"),
                    Some((_, None)) => div().text_color(t.destructive).child("Unset"),
                    Some((field, Some(value))) => brief_value(*field, value, t),
                },
            });
            row = row.cell(value);
        }
        table = table.row(row);
    }
    table
        .render(t)
        .aria_label(title)
        .debug_selector(move || format!("child-table-{title}"))
}

fn brief_value(field: Field, value: &Value, t: Theme) -> Div {
    let text = div().text_color(t.foreground.blend(t.muted_foreground.opacity(0.32)));
    match (field.kind, value) {
        (Kind::Markdown, Value::String(s)) if !s.is_empty() => {
            text.child(markdown::preview(s, t).ui_text())
        }
        (Kind::Entity(_), Value::String(s)) => div()
            .flex()
            .items_center()
            .gap(px(5.))
            .child(Icon::Box.render(14., t.chart[2]))
            .child(
                div()
                    .min_w_0()
                    .child(components::selection::text(s.clone())),
            ),
        (Kind::Choice(choices), Value::String(s)) if choices.contains(&s.as_str()) => {
            let variant = if s == "Required" {
                BadgeVariant::Accent
            } else {
                BadgeVariant::Secondary
            };
            div()
                .flex()
                .child(Badge::new(s.clone()).variant(variant).wrap(true).render(t))
        }
        _ => display::preview(field.kind, value, t),
    }
}
