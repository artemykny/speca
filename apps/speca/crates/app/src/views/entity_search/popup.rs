use super::{Hit, Query, open_sidebar, query, window_layout};
use crate::{WorkspaceScreen, views::right_sidebar};
use components::{Button, Dialog, Icon, Theme, Tooltip, UiText};
use gpui::{
    AnyElement, Context, FontWeight, Pixels, Size, Window, div, prelude::*, px, relative, size,
};

pub(crate) fn render(
    g: &WorkspaceScreen,
    bounds: Size<Pixels>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let search = g.search_popup.as_ref()?;
    let t = g.theme;
    let extent = size(
        (bounds.width - px(32.)).clamp(px(0.), px(740.)),
        (bounds.height - px(48.)).clamp(px(0.), px(448.)),
    );
    let split = extent.width >= px(600.);
    let results = search.results(g, window_layout::open_file, cx);
    let selected = results.hits.get(results.index).copied();
    let popup = window.with_element_namespace("entity-search", |window| {
        let dock = Button::icon_action(
            "dock-search",
            "Open in sidebar",
            Icon::ArrowSquareOut.render(16., t.muted_foreground),
        )
        .on_click(cx.listener(|g, _, window, cx| open_sidebar(g, window, cx)))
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
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(results.input(search, true, t, window, cx)),
            )
            .child(Tooltip::new("dock-search-tip", dock, "Open in sidebar").render(t, window, cx));
        let content = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(results.list(search, true, g, window, cx))
            .when_some(selected.filter(|_| split), |s, hit| {
                s.child(preview(hit, &search.query, g, window, cx))
            });
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(content)
            .debug_selector(|| "entity-search-popup".into())
    });
    Some(
        Dialog::new("entity-search", "Search entities")
            .body(popup)
            .on_action(cx.listener(|g, _, _, cx| {
                g.search_popup = None;
                cx.notify();
            }))
            .render_popup(extent, t, window, cx),
    )
}

fn preview(
    hit: Hit,
    query: &Query,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let t = g.theme;
    let model = g.session().inspector.read(cx);
    let catalog = &g.sidebar.catalog;
    let path = hit.path;
    let key = catalog.key(path);
    let data = model.details(key, true);
    let mut fields = query::fields(model, key).collect::<Vec<_>>();
    let doc = data.document;
    let (icon, tint) = catalog.icon(doc.kind, t);
    let status = if doc.external_source.is_some() {
        div()
            .flex()
            .gap_1()
            .items_center()
            .child(Icon::Lock.render(12., t.muted_foreground))
            .child("Read-only")
            .into_any_element()
    } else {
        right_sidebar::freshness(
            g,
            model.entity_problem(key),
            data.outdated_reason,
            window,
            cx,
        )
    };
    let title = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .meta_text()
                .text_color(t.muted_foreground)
                .child(query.highlight(query::location(catalog, path).replace('/', " / "), t)),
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
                        .child(catalog.label(path)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .meta_text()
                .text_color(t.muted_foreground)
                .child(doc.kind)
                .child(format!("@{:04x}", doc.version))
                .child(div().ml_auto().child(status)),
        );
    fields.sort_by_key(|(field, _)| Some((field.group, field.name)) != hit.field);
    let section = |label, value: String| {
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
    };
    let mut body = div().flex().flex_col().gap(px(14.)).children(
        fields
            .into_iter()
            .map(|(field, text)| section(field.name, text)),
    );
    if doc.kind == "Entity type" {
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
                body = body.child(section(label, names.join(", ")));
            }
        }
    }
    let children = catalog
        .children(path)
        .map(|p| catalog.label(p).to_string())
        .collect::<Vec<_>>();
    if !children.is_empty() {
        body = body.child(section("Children", children.join(", ")));
    }
    div()
        .id(("preview".into(), path))
        .w(relative(0.5))
        .flex_none()
        .h_full()
        .bg(t.card)
        .rounded_br(px(Theme::RADIUS_XL))
        .border_l_1()
        .border_color(t.border)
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
}
