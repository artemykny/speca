use super::super::right_sidebar::kind_icon;
use super::{
    ENTRIES, Field, Gallery, Group, Inspector, Kind, SelectFile, View, column, display, file_name,
    heading, markdown, parent, sample,
};
use components::{Badge, BadgeVariant, Icon, Table, TableColumn, TableRow, Theme, UiText};
use gpui::{Context, Div, FontWeight, Role, Stateful, div, prelude::*, px};
use serde_json::Value;
use std::collections::HashSet;

type Name = &'static str;

pub(super) fn members(path: Name, field: Name) -> impl Iterator<Item = Name> {
    ENTRIES.iter().copied().filter(move |&entry| {
        parent(entry) == Some(path) && Inspector::child_field(file_name(entry)) == field
    })
}

struct Child {
    path: Name,
    brief: Vec<(Field, Option<Value>)>,
}

impl Child {
    fn new(path: Name, model: &Inspector) -> Self {
        let mut brief = sample::fields(file_name(path), model);
        brief.retain(|(field, _)| field.group == Group::Brief);
        Self { path, brief }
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
    g: &Gallery,
    cx: &mut Context<Gallery>,
) -> Vec<Stateful<Div>> {
    let model = g.story.state::<Inspector>(cx);
    let view = g.story.state::<View>(cx);
    let t = g.theme;
    let kind = Inspector::kind(file_name(path));
    let mut sections = Vec::new();
    for field in sample::child_fields(kind) {
        let title = field.name;
        let key = (path, title);
        let paths: Vec<_> = members(path, title).collect();
        if paths.is_empty() {
            continue;
        }
        let expanded = !view.read(cx).collapsed_tables.contains(&key);
        let arrow = if expanded {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let toggle = div()
            .id("heading")
            .flex()
            .items_center()
            .gap(px(7.))
            .min_h(px(26.))
            .role(Role::Button)
            .aria_expanded(expanded)
            .aria_label(title)
            .tab_index(0)
            .debug_selector(move || format!("toggle-table-{title}"))
            .cursor_pointer()
            .rounded(px(Theme::RADIUS_SM))
            .focus_visible(|s| s.shadow(vec![t.focus_ring(0.6)]))
            .hover(|s| s.bg(t.muted))
            .child(arrow.render(14., t.muted_foreground))
            .child(heading(title))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(t.muted_foreground)
                    .child(paths.len().to_string()),
            )
            .on_click(cx.listener(move |g, _, _, cx| {
                g.story.state::<View>(cx).update(cx, |view, _| {
                    if !view.collapsed_tables.remove(&key) {
                        view.collapsed_tables.insert(key);
                    }
                });
                cx.notify();
            }));
        sections.push(
            column()
                .id(title)
                .gap(px(3.))
                .child(toggle)
                .when(expanded, |s| {
                    let rows = paths
                        .into_iter()
                        .map(|p| Child::new(p, model.read(cx)))
                        .collect::<Vec<_>>();
                    s.child(table(title, &rows, open, t, cx))
                }),
        );
    }
    sections
}

fn table(
    title: Name,
    rows: &[Child],
    open: SelectFile,
    t: Theme,
    cx: &Context<Gallery>,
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
        let (icon, tint) = kind_icon(Inspector::kind(name), t);
        let mut row = TableRow::new()
            .id(path)
            .aria_label(format!("Open {name}"))
            .on_click(cx.listener(move |g, _, _, cx| open(g, path, cx)));
        for col in &columns {
            let value = match col {
                Column::Name => div()
                    .flex()
                    .items_center()
                    .font_weight(FontWeight::MEDIUM)
                    .gap(px(6.))
                    .child(icon.render(14., tint))
                    .child(div().min_w_0().flex_1().child(name)),
                Column::Brief(f) => match child.field(f.name) {
                    None => div().text_color(t.muted_foreground).child("—"),
                    Some((_, None)) => div().text_color(t.destructive).child("Unset"),
                    Some((field, Some(value))) => brief_value(*field, value, t),
                },
            };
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
            .child(div().min_w_0().child(s.clone())),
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
