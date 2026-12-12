use crate::Theme;
use gpui::{
    AnyElement, App, AvailableSpace, Div, ElementId, FontWeight, Role, SharedString, Stateful,
    Window, container_query, div, prelude::*, px, relative, size,
};

#[derive(Default)]
pub struct TableRow {
    cells: Vec<AnyElement>,
    selected: bool,
}

impl TableRow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cell(mut self, content: impl IntoElement) -> Self {
        self.cells.push(content.into_any_element());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

pub struct Table {
    id: ElementId,
    columns: Vec<SharedString>,
    rows: Vec<TableRow>,
    footer: Option<TableRow>,
    caption: Option<SharedString>,
}

impl Table {
    pub fn new(
        id: impl Into<ElementId>,
        columns: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            columns: columns.into_iter().map(Into::into).collect(),
            rows: vec![],
            footer: None,
            caption: None,
        }
    }

    pub fn caption(mut self, text: impl Into<SharedString>) -> Self {
        self.caption = Some(text.into());
        self
    }

    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    pub fn footer(mut self, row: TableRow) -> Self {
        self.footer = Some(row);
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .role(Role::Table)
            .aria_column_count(self.columns.len())
            .when_some(self.caption.clone(), |s, c| s.aria_label(c))
            .w_full()
            .overflow_x_scroll()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(t.foreground)
            .child(TableContent(self, t))
    }
}

#[derive(IntoElement)]
struct TableContent(Table, Theme);

impl RenderOnce for TableContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self(table, t) = self;
        let last_body_row = table.rows.len();
        let header = table
            .columns
            .into_iter()
            .fold(TableRow::new(), |row, label| row.cell(label));
        let rows = std::iter::once(header)
            .chain(table.rows)
            .chain(table.footer);

        // A nowrap column's minimum width is its widest cell, including padding.
        // Reuse the measured elements when the table distributes the extra space.
        let mut widths = Vec::new();
        let mut measured = Vec::new();
        for (i, row) in rows.enumerate() {
            let header = i == 0;
            let footer = i > last_body_row;
            let mut cells = Vec::with_capacity(row.cells.len());
            widths.resize(widths.len().max(row.cells.len()), px(0.));
            window.with_element_namespace(i, |window| {
                for (j, content) in row.cells.into_iter().enumerate() {
                    let mut cell = div()
                        .id(j)
                        .role(if header {
                            Role::ColumnHeader
                        } else {
                            Role::Cell
                        })
                        .aria_column_index(j)
                        .debug_selector(|| format!("table-cell-{i}-{j}"))
                        .flex()
                        .items_center()
                        .size_full()
                        .px_2()
                        .whitespace_nowrap()
                        .when(header || footer, |s| s.font_weight(FontWeight::MEDIUM))
                        .child(content)
                        .into_any_element();
                    let intrinsic = cell.layout_as_root(
                        size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                        window,
                        cx,
                    );
                    widths[j] = widths[j].max(intrinsic.width);
                    cells.push(
                        container_query(move |_, _, _| cell)
                            .h_auto()
                            .min_h(intrinsic.height),
                    );
                }
            });
            // The browser centers the shared border on the header's lower edge.
            let row = div()
                .id(i)
                .role(Role::Row)
                .aria_row_index(i)
                .flex()
                .w_full()
                .border_color(t.border)
                .when(header || i < last_body_row, |s| s.border_b_1())
                .when(footer, |s| s.border_t_1().bg(t.muted.opacity(0.5)))
                .when(!header && !footer, |s| s.aria_selected(row.selected))
                .when_else(header, |s| s.min_h(px(40.5)), |s| s.py_2())
                .when_else(
                    row.selected,
                    |s| s.bg(t.muted),
                    |s| s.hover(|s| s.bg(t.muted.opacity(0.5))),
                );
            measured.push((row, cells));
        }

        let total = widths.iter().copied().sum::<gpui::Pixels>();
        div()
            .min_w(total)
            .w_full()
            .children(measured.into_iter().map(|(row, cells)| {
                row.children(
                    cells
                        .into_iter()
                        .zip(&widths)
                        .map(|(cell, width)| cell.w(relative(*width / total))),
                )
            }))
            .when_some(table.caption, |s, c| {
                s.child(
                    div()
                        .mt_4()
                        .text_center()
                        .text_color(t.muted_foreground)
                        .child(c),
                )
            })
    }
}
