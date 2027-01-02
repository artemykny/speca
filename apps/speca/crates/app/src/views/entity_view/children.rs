use super::{
    ChildName, Field, Group, Inspector, Kind, WorkspaceScreen, column, display, fields, markdown,
    open_file,
};
use crate::{
    models::inspector::children::Destination,
    views::child_actions::{self, Edit, Editor, Origin},
};
use components::{
    Badge, BadgeVariant, Collapsible, Icon, Table, TableColumn, TableRow, Theme, UiText,
};
use gpui::{Context, Div, FontWeight, Hsla, SharedString, Stateful, Window, div, prelude::*, px};
use serde_json::Value;
use std::collections::HashSet;

type Name = &'static str;

pub struct Child {
    pub path: Name,
    pub label: SharedString,
    pub icon: (Icon, Hsla),
    pub brief: Vec<(Field, Option<Value>)>,
}

impl Child {
    fn new(path: Name, model: &Inspector, t: Theme) -> Self {
        let catalog = model.catalog();
        let key = catalog.key(path);
        let mut brief = fields::values(key, model);
        brief.retain(|(field, _)| field.group == Group::Brief);
        for (field, value) in &mut brief {
            if matches!(field.kind, Kind::Entity(_))
                && let Some(Value::String(reference)) = value
            {
                *reference = catalog.reference_label(reference).to_string();
            }
        }
        Self {
            path,
            label: catalog.label(path),
            icon: catalog.icon(catalog.kind(key), t),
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

pub struct Children {
    title: Name,
    count: usize,
    toggle: Collapsible,
    add: Option<Stateful<Div>>,
    table: Option<Stateful<Div>>,
}

impl Children {
    fn heading(title: Name, count: usize, expanded: bool) -> Self {
        Self {
            title,
            count,
            toggle: Collapsible::new("heading", title, expanded),
            add: None,
            table: None,
        }
    }

    pub fn new(
        title: Name,
        rows: &[Child],
        expanded: bool,
        editable: bool,
        creating: Option<ChildName>,
        t: Theme,
    ) -> Self {
        let mut section = Self::heading(title, rows.len(), expanded);
        if editable {
            section.add = Some(
                child_actions::add_trigger(title, t)
                    .render(t)
                    .size(px(22.))
                    .debug_selector(move || format!("add-child-{title}")),
            );
        }
        if expanded && (!rows.is_empty() || creating.is_some()) {
            let new_row = creating.map(|input| new_child(input.kind, TableRow::spanning(input)));
            section.table = Some(table(title, rows, editable, t, new_row, |child, row| {
                if editable {
                    row.cell(child_actions::row_trigger(child.path, &child.label, t))
                } else {
                    row
                }
            }));
        }
        section
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let title = self.title;
        let toggle = self
            .toggle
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
                    .child(self.count.to_string()),
            );
        column()
            .id(title)
            .gap(px(3.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(toggle)
                    .children(self.add),
            )
            .children(self.table)
    }
}

pub(super) fn tables(
    path: Name,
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
        if paths.is_empty() && add.is_none() {
            continue;
        }
        let expanded = !session.editor.read(cx).collapsed(path, title);
        let mut section = Children::heading(title, paths.len(), expanded);
        section.add = add;
        section.toggle = section
            .toggle
            .on_change(cx.listener(move |g, open: &bool, _, cx| {
                g.session().editor.update(cx, |view, _| {
                    view.set_collapsed(path, title, !open);
                });
                cx.notify();
            }));
        if expanded {
            let editing = Editor::current(g, Origin::Table);
            let mut new_row = None;
            if let Some(editor) = editing
                && let Edit::New(target, kind) = editor.edit
                && target == dest
            {
                new_row = Some(new_child(
                    kind,
                    editor_row(editor, dest, bottom_inset, g, window, cx),
                ));
            }
            if new_row.is_some() || !paths.is_empty() {
                let rows = paths
                    .into_iter()
                    .map(|p| Child::new(p, session.inspector.read(cx), t))
                    .collect::<Vec<_>>();
                let actions = g.can_edit(catalog.key(path), cx)
                    && rows.iter().any(|row| catalog.editable_child(row.path));
                section.table = Some(table(title, &rows, actions, t, new_row, |child, row| {
                    let path = child.path;
                    if let Some(editor) = editing
                        && editor.edit == Edit::Rename(path)
                    {
                        return editor_row(editor, dest, bottom_inset, g, window, cx)
                            .id(path)
                            .aria_label(format!("Rename {}", child.label));
                    }
                    let mut row =
                        row.on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)));
                    if actions && let Some(menu) = child_actions::row_menu(path, g, window, cx) {
                        row = row.cell(menu);
                    }
                    row
                }));
            }
        }
        sections.push(section.render(t));
    }
    sections
}

fn table(
    title: Name,
    rows: &[Child],
    actions: bool,
    t: Theme,
    new_row: Option<TableRow>,
    mut decorate: impl FnMut(&Child, TableRow) -> TableRow,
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
    let mut layout: Vec<_> = columns.iter().copied().map(Column::layout).collect();
    if actions {
        layout.push(TableColumn::from(""));
    }
    let mut table = Table::new(title, layout);
    for child in rows {
        let name = &child.label;
        let (icon, tint) = child.icon;
        let mut row = TableRow::new()
            .id(child.path)
            .aria_label(format!("Open {name}"));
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
                    Some((field, Some(value))) => brief_value(*field, value, t),
                },
            });
            row = row.cell(value);
        }
        table = table.row(decorate(child, row));
    }
    if let Some(new_row) = new_row {
        table = table.row(new_row);
    }
    table
        .render(t)
        .aria_label(title)
        .debug_selector(move || format!("child-table-{title}"))
}

fn new_child(kind: Name, row: TableRow) -> TableRow {
    row.id("new-child").aria_label(format!("New {kind}"))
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
    let scroll = g.session().editor.read(cx).scroll[dest.parent].clone();
    let content = div().flex().flex_1().min_w_0().child(input);
    TableRow::spanning(super::reveal_row(content, scroll, bottom_inset))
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
