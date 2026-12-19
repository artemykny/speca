use super::{
    ENTRIES, Fields, Gallery, Inspector, SelectFile, column, display, file_name, heading, parent,
    sample,
};
use components::Theme;
use gpui::{Context, Div, FontWeight, Role, Stateful, div, prelude::*, px, relative};

pub(super) fn members(
    path: &'static str,
    field: &'static str,
) -> impl Iterator<Item = &'static str> {
    ENTRIES.iter().copied().filter(move |&entry| {
        parent(entry) == Some(path) && Inspector::child_field(file_name(entry)) == field
    })
}

pub(super) fn tables(
    path: &'static str,
    model: &Inspector,
    open: SelectFile,
    t: Theme,
    cx: &Context<Gallery>,
) -> impl Iterator<Item = Stateful<Div>> {
    let kind = Inspector::kind(file_name(path));
    sample::child_fields(kind).iter().filter_map(move |field| {
        let mut items = members(path, field.name).peekable();
        items.peek()?;
        let title = field.name;
        let table = column()
            .id("children")
            .role(Role::Table)
            .aria_label(title)
            .aria_column_count(2)
            .debug_selector(move || format!("child-table-{title}"))
            .border_1()
            .border_color(t.border)
            .rounded(px(8.))
            .overflow_hidden()
            .child(
                div()
                    .id("head")
                    .role(Role::Row)
                    .aria_row_index(0)
                    .flex()
                    .py(px(6.))
                    .bg(t.muted.opacity(0.55))
                    .text_color(t.muted_foreground)
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .child(cell(0, Role::ColumnHeader).child("Name"))
                    .child(cell(1, Role::ColumnHeader).child("Brief")),
            )
            .children(
                items
                    .enumerate()
                    .map(|(index, child)| row(child, index + 1, model, open, t, cx)),
            );
        Some(
            column()
                .id(title)
                .gap(px(9.))
                .child(heading(title))
                .child(table),
        )
    })
}

// Both columns wrap within the document, including in a narrow split view.
fn cell(index: usize, role: Role) -> Stateful<Div> {
    div()
        .id(index)
        .role(role)
        .aria_column_index(index)
        .min_w_0()
        .px(px(11.))
        .when_else(
            index == 0,
            |s| s.w(relative(0.36)).max_w(px(184.)).flex_none(),
            |s| s.flex_1(),
        )
}

fn row(
    path: &'static str,
    index: usize,
    model: &Inspector,
    open: SelectFile,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let name = file_name(path);
    let fields = sample::fields(name, model);
    let brief = display::group(Fields::ChildBrief(path), &fields, t, cx);
    let label = cell(0, Role::Cell)
        .debug_selector(move || format!("child-name-{path}"))
        .text_size(px(14.))
        .line_height(px(21.))
        .font_weight(FontWeight::MEDIUM)
        .child(name);
    let description = cell(1, Role::Cell)
        .debug_selector(move || format!("child-brief-{path}"))
        .when(brief.is_none(), |s| {
            s.text_color(t.muted_foreground).child("—")
        })
        .children(brief);
    div()
        .id(path)
        .role(Role::Row)
        .aria_row_index(index)
        .aria_label(format!("Open {name}"))
        .debug_selector(move || format!("child-{path}"))
        .flex()
        .items_start()
        .py(px(9.))
        .border_t_1()
        .border_color(t.border.opacity(0.8))
        .cursor_pointer()
        .tab_index(0)
        .hover(|s| s.bg(t.muted.opacity(0.45)))
        .active(|s| s.bg(t.muted))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(1.).spread_radius(px(1.)).inset()]))
        .child(label)
        .child(description)
        .on_click(cx.listener(move |g, _, _, cx| open(g, path, cx)))
}
