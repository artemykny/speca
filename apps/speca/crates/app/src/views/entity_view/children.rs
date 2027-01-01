use super::{
    Field, Group, Inspector, Kind, SelectFile, WorkspaceScreen, column, display, fields, markdown,
};
use crate::{
    models::inspector::children::Destination,
    views::child_actions::{self, Edit, Editor, Origin},
};
use components::{Badge, BadgeVariant, Collapsible, Icon, Table, TableColumn, TableRow, UiText};
use gpui::{Context, Div, FontWeight, Stateful, Window, div, prelude::*, px};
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
            Self::Name => TableColumn::flex("Name", 1.3, px(88.)),
            Self::Brief(field) if field.kind.is_block() => {
                TableColumn::flex(field.name, 2.1, px(80.))
            }
            Self::Brief(field) => TableColumn::flex(field.name, 1., px(94.)),
        }
    }
}

pub(super) fn tables(
    path: Name,
    open: SelectFile,
    bottom_inset: f32,
    g: &WorkspaceScreen,
    window: &mut Window,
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
        let dest = Destination {
            parent: path,
            field: title,
        };
        let add = child_actions::add_button(dest, g, window, cx);
        let adding = Editor::current(g, Origin::Table)
            .is_some_and(|editor| matches!(editor.edit, Edit::New(d, _) if d == dest));
        if paths.is_empty() && add.is_none() {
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
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(toggle)
                        .children(add),
                )
                .when(expanded && (adding || !paths.is_empty()), |s| {
                    let rows = paths
                        .into_iter()
                        .map(|p| Child::new(p, session.inspector.read(cx)))
                        .collect::<Vec<_>>();
                    s.child(table(dest, &rows, open, bottom_inset, g, window, cx))
                }),
        );
    }
    sections
}

fn table(
    dest: Destination,
    rows: &[Child],
    open: SelectFile,
    bottom_inset: f32,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let catalog = &g.sidebar.catalog;
    let t = g.theme;
    let title = dest.field;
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
    let mut layout: Vec<_> = columns.iter().copied().map(Column::layout).collect();
    let actions = g.can_edit(catalog.key(dest.parent), cx)
        && rows.iter().any(|row| catalog.editable_child(row.path));
    if actions {
        layout.push(TableColumn::from(""));
    }
    let mut table = Table::new(title, layout);
    let editing = Editor::current(g, Origin::Table);
    for child in rows {
        let path = child.path;
        let name = catalog.label(path);
        let (icon, tint) = catalog.icon(child.kind, t);
        if let Some(editor) = editing
            && editor.edit == Edit::Rename(path)
        {
            table = table.row(
                editor_row(editor, dest, bottom_inset, g, window, cx)
                    .id(path)
                    .aria_label(format!("Rename {name}")),
            );
            continue;
        }
        let mut row = TableRow::new()
            .id(path)
            .aria_label(format!("Open {name}"))
            .on_click(cx.listener(move |g, _, _, cx| open(g, path, cx)));
        for col in &columns {
            let value = components::selection::field(name.clone(), || match col {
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
                            .child(components::selection::text(name.clone())),
                    ),
                Column::Brief(f) => match child.field(f.name) {
                    None => div().text_color(t.muted_foreground).child("—"),
                    Some((_, None)) => div().text_color(t.destructive).child("Unset"),
                    Some((field, Some(value))) => brief_value(*field, value, g),
                },
            });
            row = row.cell(value);
        }
        if actions && let Some(menu) = child_actions::row_menu(path, g, window, cx) {
            row = row.cell(menu);
        }
        table = table.row(row);
    }
    if let Some(editor) = editing
        && let Edit::New(target, kind) = editor.edit
        && target == dest
    {
        table = table.row(
            editor_row(editor, dest, bottom_inset, g, window, cx)
                .id("new-child")
                .aria_label(format!("New {kind}")),
        );
    }
    table
        .render(t)
        .aria_label(title)
        .debug_selector(move || format!("child-table-{title}"))
}

fn editor_row(
    editor: &Editor,
    dest: Destination,
    bottom_inset: f32,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> TableRow {
    let input = editor.render(g, window, cx);
    if !editor.take_reveal() {
        return TableRow::spanning(input);
    }
    // Reveal the draft and validation message above the floating chat control.
    let scroll = g.session().editor.read(cx).scroll[dest.parent].clone();
    let content = div()
        .flex()
        .flex_1()
        .min_w_0()
        .child(input)
        .on_children_prepainted(move |children, window, _| {
            let Some(row) = children.first() else { return };
            let viewport = scroll.bounds();
            let top = viewport.top() + px(6.);
            let bottom = viewport.bottom() - px(bottom_inset.max(48.));
            let delta = if row.top() < top {
                top - row.top()
            } else if row.bottom() > bottom {
                bottom - row.bottom()
            } else {
                return;
            };
            let mut offset = scroll.offset();
            offset.y += delta;
            scroll.set_offset(offset);
            window.on_next_frame(|window, _| window.refresh());
        });
    TableRow::spanning(content)
}

fn brief_value(field: Field, value: &Value, g: &WorkspaceScreen) -> Div {
    let t = g.theme;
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
            .child(div().min_w_0().child(components::selection::text(
                g.sidebar.catalog.reference_label(s),
            ))),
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
