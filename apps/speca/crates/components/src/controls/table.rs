use super::Listener;
use crate::{Theme, UiText};
use gpui::{
    AnyElement, App, AvailableSpace, ClickEvent, Div, ElementId, FontWeight, Pixels, Role,
    SharedString, Stateful, Window, container_query, div, prelude::*, px, size,
};

const CELL_PADDING_X: f32 = 6.;

/// A string heading sizes the column to its widest cell. Flexible columns
/// wrap and share the remaining width according to their weights.
pub struct TableColumn {
    label: SharedString,
    flex: Option<(f32, Pixels)>,
    divider_before: bool,
}

impl TableColumn {
    pub fn flex(label: impl Into<SharedString>, weight: f32, min_width: Pixels) -> Self {
        Self {
            label: label.into(),
            flex: Some((weight, min_width)),
            divider_before: false,
        }
    }

    pub fn divider_before(mut self, show: bool) -> Self {
        self.divider_before = show;
        self
    }
}

impl<T: Into<SharedString>> From<T> for TableColumn {
    fn from(label: T) -> Self {
        Self {
            label: label.into(),
            flex: None,
            divider_before: false,
        }
    }
}

#[derive(Default)]
pub struct TableRow {
    id: Option<ElementId>,
    cells: Vec<AnyElement>,
    spanning: Option<AnyElement>,
    selected: Option<bool>,
    label: Option<SharedString>,
    on_click: Option<Box<Listener<ClickEvent>>>,
}

impl TableRow {
    pub fn new() -> Self {
        Self::default()
    }

    /// Render one cell across all columns without changing their measured widths.
    pub fn spanning(content: impl IntoElement) -> Self {
        Self {
            spanning: Some(content.into_any_element()),
            ..Self::default()
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn cell(mut self, content: impl IntoElement) -> Self {
        self.cells.push(content.into_any_element());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(listener));
        self
    }

    fn into_parts(
        self,
        id: ElementId,
        i: usize,
        footer: bool,
        t: Theme,
    ) -> (Stateful<Div>, Vec<AnyElement>) {
        let interactive = self.on_click.is_some();
        let element = div()
            .debug_selector(|| format!("table-row-{id}"))
            .id(id)
            .role(Role::Row)
            .aria_row_index(i)
            .when_some(self.label, |s, label| s.aria_label(label))
            .when_some(self.selected, |s, selected| s.aria_selected(selected))
            .flex()
            .w_full()
            .when(footer, |s| s.border_t_1().border_color(t.border))
            .when(i > 0 && !footer, |s| {
                s.rounded(px(Theme::RADIUS_SM))
                    .when(i % 2 == 1, |s| s.bg(t.muted))
                    .when_else(
                        self.selected == Some(true),
                        |s| s.bg(t.selection_fill()),
                        |s| s.when(interactive, |s| s.hover(|s| s.bg(t.secondary))),
                    )
            })
            .when_some(self.on_click, |s, listener| {
                s.cursor_pointer()
                    .tab_index(0)
                    .active(|s| s.bg(t.pressed_fill()))
                    .focus_visible(|s| {
                        s.shadow(vec![t.focus_ring(1.).spread_radius(px(1.)).inset()])
                    })
                    .on_click(listener)
            });

        (element, self.cells)
    }
}

pub struct Table {
    id: ElementId,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    footer: Option<TableRow>,
    caption: Option<SharedString>,
}

impl Table {
    pub fn new(
        id: impl Into<ElementId>,
        columns: impl IntoIterator<Item = impl Into<TableColumn>>,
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
            .aria_row_count(1 + self.rows.len() + usize::from(self.footer.is_some()))
            .when_some(self.caption.clone(), |s, c| s.aria_label(c))
            .w_full()
            .min_w_0()
            .flex_none()
            .overflow_x_scroll()
            .ui_text()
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
            .iter()
            .fold(TableRow::new().id("header"), |row, col| {
                row.cell(
                    div()
                        .meta_text()
                        .line_height(px(19.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.muted_foreground)
                        .child(col.label.clone()),
                )
            });
        let rows = std::iter::once(header)
            .chain(table.rows)
            .chain(table.footer);
        let mut widths: Vec<_> = table
            .columns
            .iter()
            .map(|column| column.flex.map_or(px(0.), |(_, min)| min))
            .collect();
        let mut measured = Vec::new();
        for (i, mut row) in rows.enumerate() {
            let header = i == 0;
            let footer = i > last_body_row;
            let id = row.id.take().unwrap_or_else(|| i.into());
            let selected = row.selected == Some(true);
            let spanning = row.spanning.take();
            let (element, mut contents) = row.into_parts(id.clone(), i, footer, t);
            if let Some(content) = spanning {
                let cell = div()
                    .id(0)
                    .role(Role::Cell)
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .px(px(CELL_PADDING_X))
                    .py(px(6.))
                    .child(content);
                measured.push((element.child(cell), Vec::new()));
                continue;
            }

            // Keep the remaining column edges aligned even in sparse rows.
            if contents.len() < table.columns.len() {
                contents.resize_with(table.columns.len(), || div().into_any_element());
            }
            let mut cells = Vec::with_capacity(contents.len());
            window.with_element_namespace(id.clone(), |window| {
                for (j, content) in contents.into_iter().enumerate() {
                    let col = table.columns.get(j);
                    let cell = div()
                        .id(j)
                        .role(if header {
                            Role::ColumnHeader
                        } else {
                            Role::Cell
                        })
                        .aria_column_index(j)
                        .debug_selector(|| match col {
                            Some(col) if header => {
                                format!("table-header-{}-{}", table.id, col.label)
                            }
                            Some(col) => format!("table-cell-{id}-{}", col.label),
                            None => format!("table-cell-{id}-{j}"),
                        })
                        .flex()
                        .items_center()
                        .when(col.is_some_and(|c| c.divider_before), |s| {
                            s.border_l_1().border_color(t.border)
                        })
                        .px(px(CELL_PADDING_X))
                        .py(px(if header { 5. } else { 6. }));
                    let content = div()
                        .min_w_0()
                        .when(selected, |s| s.text_color(t.selection_text()))
                        .when(footer, |s| s.font_weight(FontWeight::MEDIUM))
                        .child(content);
                    if let Some((weight, min)) = col.and_then(|c| c.flex) {
                        cells.push(
                            cell.flex_1()
                                .flex_grow(weight)
                                .min_w(min)
                                .child(content.flex_1().whitespace_normal()),
                        );
                    } else {
                        // Only measure non-wrapping content. Reuse it for paint, so
                        // interactive children keep their GPUI state and focus.
                        let mut content = content
                            .flex()
                            .items_center()
                            .whitespace_nowrap()
                            .into_any_element();
                        // Premeasurement must use the same cell ID as the paint pass.
                        let intrinsic = window.with_element_namespace(j, |window| {
                            content.layout_as_root(
                                size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                                window,
                                cx,
                            )
                        });
                        if j == widths.len() {
                            widths.push(px(0.));
                        }
                        widths[j] = widths[j].max(intrinsic.width + px(CELL_PADDING_X * 2.));
                        cells.push(
                            cell.child(
                                container_query(move |_, _, _| content)
                                    .w_full()
                                    .h(intrinsic.height),
                            ),
                        );
                    }
                }
            });
            measured.push((element, cells));
        }

        let total: Pixels = widths.iter().copied().sum();
        let flexible = table.columns.iter().any(|column| column.flex.is_some());
        div()
            .min_w(total)
            .w_full()
            .children(measured.into_iter().map(|(row, cells)| {
                row.children(cells.into_iter().enumerate().map(|(j, cell)| {
                    if table.columns.get(j).is_some_and(|c| c.flex.is_some()) {
                        cell
                    } else if flexible {
                        cell.flex_none().w(widths[j])
                    } else {
                        cell.flex_1().min_w(widths[j]).flex_grow(widths[j].into())
                    }
                }))
            }))
            .when_some(table.caption, |s, c| {
                s.child(
                    div()
                        .mt(px(8.))
                        .px(px(CELL_PADDING_X))
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child(c),
                )
            })
    }
}
