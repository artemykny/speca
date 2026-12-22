use super::{MODULE, Name, source};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::inspector::{Group, Inspector},
    views::{entity_view, window_layout::open_file},
};
use components::{Icon, Item, UiText};
use gpui::{AnyElement, Context, Div, FontWeight, Window, div, prelude::*, px};

pub(super) fn column() -> Div {
    div().flex().flex_col().min_w_0().flex_none()
}

fn text(model: &Inspector, path: Name, field: Name) -> &str {
    model
        .value(path, Group::Content, field)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
}

fn packages(
    entries: &[Name],
    g: &WorkspaceScreen,
    cx: &Context<WorkspaceScreen>,
) -> gpui::Stateful<Div> {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let title = "Packages";
    let model = g.session().inspector.read(cx);
    column()
        .gap(px(4.))
        .id(title)
        .debug_selector(move || format!("go-section-{title}"))
        .border_t_1()
        .border_color(t.border.opacity(0.75))
        .pt(px(12.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .pb(px(3.))
                .child(title),
        )
        .when(entries.is_empty(), |s| {
            s.child(div().text_color(t.muted_foreground).child("None"))
        })
        .children(entries.iter().map(|&path| {
            let key = catalog.key(path);
            let kind = catalog.kind(key);
            let (icon, tint) = catalog.icon(kind, t);
            let name = &path[MODULE.len() + 1..];
            Item::compact(name, icon, tint)
                .description(text(model, key, "Documentation").to_owned())
                .action(Icon::ChevronRight.render(13., t.muted_foreground))
                .render_selectable(path, false, t)
                .debug_selector(move || format!("go-link-{title}-{path}"))
                .aria_label(format!("Open {name}"))
                .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)))
        }))
}

pub(super) fn render(
    g: &WorkspaceScreen,
    path: Name,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let kind = catalog.kind(path);
    let ty = catalog.custom_type(kind).unwrap();
    let model = g.session().inspector.read(cx);
    let title = match kind {
        "Go package" => text(model, path, "Name"),
        "Go module" => text(model, path, "Module path"),
        _ => file_name(path),
    };
    let toolbar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(ty.icon.render(18., t.blue()))
        .child(
            div()
                .heading_text()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_owned()),
        )
        .child(div().meta_text().text_color(t.muted_foreground).child(kind))
        .when(kind == "Go module", |s| {
            s.child(
                div()
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(format!("Go {}", text(model, path, "Go version"))),
            )
        });
    let mut body = column().gap(px(14.)).child(toolbar);
    match kind {
        "Go module" => {
            let field = *ty
                .schema
                .fields
                .iter()
                .find(|f| f.name == "Dependencies")
                .unwrap();
            let empty = model
                .value(path, Group::Content, field.name)
                .and_then(|v| v.as_array())
                .is_none_or(Vec::is_empty);
            let packages = catalog
                .entries
                .iter()
                .copied()
                .filter(|&p| p.starts_with(path) && catalog.kind(catalog.key(p)) == "Go package")
                .collect::<Vec<_>>();
            body = body
                .child(
                    column()
                        .border_t_1()
                        .border_color(t.border.opacity(0.75))
                        .pt(px(12.))
                        .gap(px(5.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(field.name))
                        .when(empty, |s| {
                            s.child(
                                div()
                                    .meta_text()
                                    .text_color(t.muted_foreground)
                                    .child("Standard library only"),
                            )
                        })
                        .child(entity_view::field_input(g, path, field, window, cx)),
                )
                .child(self::packages(&packages, g, cx));
        }
        "Go package" => {
            let files = catalog.members(path, "Files").collect::<Vec<_>>();
            body = body
                .child(div().child(text(model, path, "Documentation").to_owned()))
                .child(super::layers::render(g, path, &files, window, cx));
        }
        _ => {
            let code = super::structured::Code::load(g, source::file(path), window, cx);
            body = body.child(code.render(g, path, None, window, cx));
        }
    }
    body.into_any_element()
}
