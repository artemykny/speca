use super::{Hit, Query, SearchResult, open_sidebar, query};
use crate::{WorkspaceScreen, views::right_sidebar};
use components::{Button, Dialog, Icon, Theme, Tooltip, UiText};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, Pixels, Size, Stateful, Window, div, prelude::*, px,
    relative, size,
};

pub struct SearchDialog {
    pub input: Stateful<Div>,
    pub results: AnyElement,
    pub preview: Option<AnyElement>,
    pub dock: Button,
}

impl SearchDialog {
    pub fn extent(bounds: Size<Pixels>) -> Size<Pixels> {
        size(
            (bounds.width - px(32.)).clamp(px(0.), px(740.)),
            (bounds.height - px(48.)).clamp(px(0.), px(448.)),
        )
    }

    pub fn split(extent: Size<Pixels>) -> bool {
        extent.width >= px(600.)
    }

    pub fn new(
        input: Stateful<Div>,
        results: AnyElement,
        preview: Option<AnyElement>,
        t: Theme,
    ) -> Self {
        Self {
            input,
            results,
            preview,
            dock: Button::icon_action(
                "dock-search",
                "Open in sidebar",
                Icon::ArrowSquareOut.render(16., t.muted_foreground),
            ),
        }
    }

    pub fn dialog(self, t: Theme, window: &mut Window, cx: &mut App) -> Dialog {
        let dock = self
            .dock
            .render(t)
            .size(px(26.))
            .debug_selector(|| "search-in-sidebar".into());
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(52.))
            .pl_2()
            .pr(px(44.))
            .border_b_1()
            .border_color(t.border)
            .child(div().min_w_0().flex_1().child(self.input))
            .child(Tooltip::new("dock-search-tip", dock, "Open in sidebar").render(t, window, cx));
        let content = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(div().flex().flex_1().min_w_0().child(self.results))
            .when_some(self.preview, |s, preview| {
                s.child(
                    div()
                        .w(relative(0.5))
                        .flex_none()
                        .h_full()
                        .bg(t.card)
                        .rounded_br(px(Theme::RADIUS_XL))
                        .border_l_1()
                        .border_color(t.border)
                        .child(preview),
                )
            });
        let body = div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(content)
            .debug_selector(|| "entity-search-popup".into());
        Dialog::new("entity-search", "Search entities").body(body)
    }
}

pub struct SearchPreview {
    pub result: SearchResult,
    pub version: u32,
    pub fields: Vec<(&'static str, String)>,
    pub invalid: Option<String>,
    pub outdated: Option<String>,
}

impl SearchPreview {
    pub fn render(self, text: &str, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        let mut query = Query::default();
        query.set_text(text);
        self.build(&query, t, window, cx)
    }

    fn build(self, query: &Query, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        let SearchResult {
            path,
            label,
            parent,
            kind,
            icon: (icon, tint),
            external,
            ..
        } = self.result;
        let status = if external {
            div()
                .flex()
                .gap_1()
                .items_center()
                .child(Icon::Lock.render(12., t.muted_foreground))
                .child("Read-only")
                .into_any_element()
        } else {
            right_sidebar::freshness(t, self.invalid, self.outdated, window, cx)
        };
        let title = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(query.highlight(parent.replace('/', " / "), t)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon.render(19., tint))
                    .child(
                        div()
                            .min_w_0()
                            .heading_text()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(label),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(kind)
                    .child(format!("@{:04x}", self.version))
                    .child(div().ml_auto().child(status)),
            );
        let body = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .children(self.fields.into_iter().map(|(label, value)| {
                div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .meta_text()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.muted_foreground)
                            .child(label),
                    )
                    .child(
                        div()
                            .ui_text()
                            .child(query.highlight(query.excerpt(&value, 90, 400), t)),
                    )
            }));
        div()
            .id(("preview".into(), path))
            .size_full()
            .overflow_y_scroll()
            .debug_selector(move || format!("search-preview-{path}"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .p(px(18.))
                    .child(title)
                    .child(body),
            )
            .into_any_element()
    }
}

pub(crate) fn render(
    g: &WorkspaceScreen,
    bounds: Size<Pixels>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let search = g.search_popup.as_ref()?;
    let t = g.theme;
    let extent = SearchDialog::extent(bounds);
    let results = search.results(g, cx);
    let selected = results.hits.get(results.index).copied();
    let dialog = window.with_element_namespace("entity-search", |window| {
        let input = results.input(search, true, t, window, cx);
        let list = results.list(search, true, g, window, cx).into_any_element();
        let preview = selected
            .filter(|_| SearchDialog::split(extent))
            .map(|hit| preview(hit, g, cx).build(&search.query, t, window, cx));
        let mut popup = SearchDialog::new(input, list, preview, t);
        popup.dock = popup
            .dock
            .on_click(cx.listener(|g, _, window, cx| open_sidebar(g, window, cx)));
        popup.dialog(t, window, cx)
    });
    Some(
        dialog
            .on_action(cx.listener(|g, _, _, cx| {
                g.search_popup = None;
                cx.notify();
            }))
            .render_popup(extent, t, window, cx),
    )
}

fn preview(hit: Hit, g: &WorkspaceScreen, cx: &App) -> SearchPreview {
    let model = g.session().inspector.read(cx);
    let catalog = &g.sidebar.catalog;
    let key = catalog.key(hit.path);
    let data = model.details(key, true);
    let mut fields = query::fields(model, key).collect::<Vec<_>>();
    fields.sort_by_key(|(field, _)| Some((field.group, field.name)) != hit.field);
    let mut fields = fields
        .into_iter()
        .map(|(field, text)| (field.name, text))
        .collect::<Vec<_>>();
    if data.document.kind == "Entity type" {
        let schema = catalog.schema(key);
        for (label, names) in [
            (
                "Fields",
                schema.fields.iter().map(|f| f.name).collect::<Vec<_>>(),
            ),
            (
                "Collections",
                schema.children.iter().map(|f| f.name).collect(),
            ),
        ] {
            if !names.is_empty() {
                fields.push((label, names.join(", ")));
            }
        }
    }
    let children = catalog
        .children(hit.path)
        .map(|p| catalog.label(p).to_string())
        .collect::<Vec<_>>();
    if !children.is_empty() {
        fields.push(("Children", children.join(", ")));
    }
    SearchPreview {
        result: super::result(g, hit.path, None),
        version: data.document.version,
        fields,
        invalid: model.entity_problem(key),
        outdated: data.outdated_reason,
    }
}
