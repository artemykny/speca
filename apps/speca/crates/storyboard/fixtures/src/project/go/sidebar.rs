use super::{Name, source, view::column};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::inspector::{Group, Inspector},
    views::{right_sidebar, window_layout::open_file},
};
use components::{Icon, Item, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

fn implements(model: &Inspector, candidate: Name, interface: Name) -> bool {
    let catalog = model.catalog();
    if catalog.kind(candidate) != "Go struct" {
        return false;
    }
    let package = catalog.parent(source::file(candidate));
    let methods = model
        .value(interface, Group::Content, "Methods")
        .unwrap()
        .as_array()
        .unwrap();
    methods.iter().all(|method| {
        let name = format!(
            "{}.{}",
            file_name(candidate),
            method["Name"].as_str().unwrap()
        );
        catalog.entries.iter().any(|&item| {
            file_name(item) == name
                && catalog.kind(item) == "Go method"
                && catalog.parent(source::file(item)) == package
        })
    })
}

fn section(
    label: Name,
    entries: &[Name],
    g: &WorkspaceScreen,
    cx: &Context<WorkspaceScreen>,
) -> gpui::Stateful<gpui::Div> {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let items = column()
        .when(entries.is_empty(), |s| {
            s.child(
                div()
                    .pl(px(22.))
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child("None"),
            )
        })
        .children(entries.iter().map(|&path| {
            let (icon, tint) = catalog.icon(catalog.kind(catalog.key(path)), t);
            let name = file_name(path);
            let action = if label == "Methods" {
                name.rsplit('.').next().unwrap()
            } else {
                name
            };
            Item::compact(action, icon, tint)
                .action(Icon::ArrowSquareOut.render(12., t.muted_foreground))
                .render_selectable(path, false, t)
                .aria_label(format!("Open {name}"))
                .pl(px(19.))
                .debug_selector(move || format!("go-link-{label}-{path}"))
                .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)))
        }));
    right_sidebar::section(g, label, items, cx)
        .debug_selector(move || format!("go-section-{label}"))
}

pub(super) fn references(model: &Inspector, path: Name, implementations: bool) -> Vec<Name> {
    let catalog = model.catalog();
    model
        .details(path, true)
        .used_by
        .into_iter()
        .filter_map(|(doc, _)| catalog.path(doc.name))
        .filter(|&p| {
            catalog.parent(p) != Some(path) && (!implementations || implements(model, p, path))
        })
        .collect()
}

pub(super) fn render(
    g: &WorkspaceScreen,
    path: Name,
    _: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let catalog = &g.sidebar.catalog;
    let kind = catalog.kind(path);
    let model = g.session().inspector.read(cx);
    let mut groups = Vec::new();
    if matches!(kind, "Go struct" | "Go type") {
        let uses = references(model, path, false);
        let methods = uses
            .iter()
            .copied()
            .filter(|&p| {
                catalog.kind(p) == "Go method"
                    && file_name(p)
                        .split_once('.')
                        .is_some_and(|(receiver, _)| receiver == file_name(path))
            })
            .collect::<Vec<_>>();
        let interfaces = catalog
            .entries
            .iter()
            .copied()
            .filter(|&p| catalog.kind(p) == "Go interface" && implements(model, path, p))
            .collect::<Vec<_>>();
        if !methods.is_empty() {
            groups.push(section("Methods", &methods, g, cx));
        }
        if !interfaces.is_empty() {
            groups.push(section("Implements", &interfaces, g, cx));
        }
    }
    if kind == "Go method" {
        let receiver = model
            .details(path, true)
            .depends_on
            .iter()
            .filter_map(|(doc, _)| catalog.path(doc.name))
            .find(|&p| {
                matches!(catalog.kind(p), "Go struct" | "Go type")
                    && file_name(path)
                        .split_once('.')
                        .is_some_and(|(name, _)| file_name(p) == name)
            });
        if let Some(path) = receiver {
            groups.push(section("Receiver", &[path], g, cx));
        }
    }
    (!groups.is_empty()).then(|| {
        column()
            .gap(px(6.))
            .children(groups)
            .debug_selector(|| "go-sidebar".into())
            .into_any_element()
    })
}
