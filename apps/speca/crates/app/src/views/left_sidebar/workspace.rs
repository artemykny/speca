use std::collections::{BTreeMap, HashSet};

use components::{Icon, Theme, Tree, TreeItem};
use gpui::{App, Context, Div, Hsla, ScrollHandle, SharedString, Stateful, Window, prelude::*};

use super::{Sidebar, WorkspaceScreen};
use crate::views::window_layout::open_file;
use crate::{
    entities::Catalog,
    models::inspector::types::Source,
    views::child_actions::{self, Edit, Editor, Origin},
};

type Name = &'static str;

pub(super) fn is_descendant(path: &str, ancestor: &str) -> bool {
    path.trim_end_matches('/')
        .strip_prefix(ancestor.trim_end_matches('/'))
        .is_some_and(|rest| rest.starts_with('/'))
}

fn containers(catalog: &Catalog, entries: &[Name]) -> HashSet<Name> {
    entries
        .iter()
        .copied()
        .flat_map(|p| catalog.ancestors(p))
        .collect()
}

#[derive(Default)]
pub(super) struct Explorer {
    pub(super) collapsed: HashSet<Name>,
    collapsed_packages: HashSet<Name>,
    external_collapsed: HashSet<Name>,
    scroll: ScrollHandle,
    selected: Option<Name>,
    pub(super) reveal_selection: bool,
}

impl Explorer {
    pub(super) fn new(catalog: &Catalog) -> Self {
        Self {
            collapsed_packages: catalog
                .library
                .packages
                .iter()
                .filter(|p| p.source == Source::Plugin)
                .map(|p| p.name)
                .collect(),
            external_collapsed: containers(catalog, catalog.external_entries()),
            ..Self::default()
        }
    }

    fn reveal(&mut self, catalog: &Catalog, selected: Option<Name>) -> bool {
        let reveal = std::mem::take(&mut self.reveal_selection);
        if !reveal && self.selected == selected {
            return false;
        }
        let previous = self.selected;
        self.selected = selected;
        if let Some(path) = selected
            && let Some(package) = catalog.library.owner(catalog.key(path))
        {
            self.collapsed_packages.remove(package.name);
            self.collapsed.remove(catalog.library.root);
            return true;
        }
        if let Some(path) = selected
            && let Some(source) = catalog.document(path).external_source
        {
            self.external_collapsed.remove(source);
            self.external_collapsed
                .retain(|parent| !is_descendant(path, parent));
            return true;
        }
        reveal || previous.is_some_and(|p| catalog.document(p).external_source.is_some())
    }

    fn expand_all(&mut self, catalog: &Catalog, open: bool) {
        if open {
            self.collapsed.clear();
            self.collapsed_packages.clear();
        } else {
            self.collapsed = containers(catalog, &catalog.entries);
            self.collapsed_packages = catalog.library.packages.iter().map(|p| p.name).collect();
        }
    }

    fn rows(&self, catalog: &Catalog, selected: Option<Name>) -> impl Iterator<Item = Row> {
        visible_rows(catalog, &catalog.entries, &self.collapsed, selected).filter(|row| {
            // Package groups come from the library, independent of the files' stable paths.
            let key = catalog.key(row.path);
            match catalog.kind(key) {
                "Entity type" => catalog.library.owner(key).is_none(),
                "Entity type package" => catalog.library.package(key).is_none(),
                _ => true,
            }
        })
    }
}

fn visible_rows(
    catalog: &Catalog,
    entries: &[Name],
    collapsed: &HashSet<Name>,
    selected: Option<Name>,
) -> impl Iterator<Item = Row> {
    entries
        .iter()
        .copied()
        .filter(|&path| !catalog.ancestors(path).any(|p| collapsed.contains(p)))
        .map(move |path| {
            let expanded = (path != "brief.md" && catalog.children(path).next().is_some())
                .then(|| !collapsed.contains(path));
            let active = selected.is_some_and(|p| {
                p == path || (expanded == Some(false) && catalog.ancestors(p).any(|a| a == path))
            });
            Row {
                path,
                expanded,
                active,
            }
        })
}

fn toggle(g: &mut WorkspaceScreen, path: Name, all: bool, cx: &mut Context<WorkspaceScreen>) {
    let catalog = &g.sidebar.catalog;
    g.session().sidebar.explorer.update(cx, |state, _| {
        let external = catalog.document(path).external_source.is_some();
        if all && !external {
            state.expand_all(catalog, state.collapsed.contains(path));
            return;
        }
        let collapsed = if external {
            &mut state.external_collapsed
        } else {
            &mut state.collapsed
        };
        if all {
            if collapsed.contains(path) {
                collapsed.clear();
            } else {
                *collapsed = containers(catalog, catalog.external_entries());
            }
        } else if !collapsed.remove(path) {
            collapsed.insert(path);
        }
    });
    cx.notify();
}

pub(super) fn tree(
    g: &WorkspaceScreen,
    selected: Option<Name>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let state = &g.session().sidebar.explorer;
    let reveal = state.update(cx, |explorer, _| explorer.reveal(catalog, selected));
    let mut rows = state.read(cx).rows(catalog, selected).collect::<Vec<_>>();
    let mut adding = None;
    if let Some(editor) = Editor::current(g, Origin::Tree)
        && let Edit::New(dest, kind) = editor.edit
        && let Some(parent) = rows.iter_mut().find(|row| row.path == dest.parent)
    {
        let depth = if dest.parent == "brief.md" {
            0
        } else {
            parent.expanded = Some(true);
            catalog.ancestors(dest.parent).count() + 1
        };
        let index = rows
            .iter()
            .rposition(|row| {
                row.path == dest.parent || catalog.ancestors(row.path).any(|p| p == dest.parent)
            })
            .unwrap()
            + 1;
        let item = TreeItem::new("new-child", format!("New {kind}"), depth)
            .editor(editor.render(g, window, cx));
        adding = Some((index, item, editor.take_reveal()));
    }
    let mut items = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        let path = row.path;
        let packages = path == catalog.library.root && row.expanded == Some(true);
        let item = row.item(&g.sidebar, t, cx);
        items.push(child_actions::tree_item(item, path, g, window, cx));
        if packages {
            items.extend(package_items(g, state.read(cx), selected, cx));
        }
        if let Some((_, item, reveal_editor)) = adding.take_if(|(at, ..)| *at == index + 1) {
            if reveal_editor {
                state.read(cx).scroll.scroll_to_item(items.len());
            }
            items.push(item);
        }
    }
    let explorer = state.read(cx);
    let external =
        (!catalog.external_entries().is_empty()).then(|| external_items(g, explorer, selected, cx));
    file_tree(
        items,
        external,
        &explorer.scroll.clone(),
        reveal,
        t,
        window,
        cx,
    )
}

pub fn file_tree(
    items: Vec<TreeItem>,
    external: Option<Vec<TreeItem>>,
    scroll: &ScrollHandle,
    reveal: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let mut tree =
        Tree::new("files", scroll, []).section(super::tree_heading("Files", t).mb_1(), items);
    let label = if let Some(external) = external {
        let heading = super::tree_heading("External entities", t)
            .mt_1()
            .mb_1()
            .border_t_1()
            .border_color(t.border.opacity(0.65));
        tree = tree.section(heading, external);
        "Files and external entities"
    } else {
        "Files"
    };
    if reveal {
        tree.reveal_selected();
    }
    tree.render(t, window, cx)
        .aria_label(label)
        .debug_selector(|| "sidebar-files".into())
        .flex_1()
}

fn package_items(
    g: &WorkspaceScreen,
    explorer: &Explorer,
    selected: Option<Name>,
    cx: &Context<WorkspaceScreen>,
) -> Vec<TreeItem> {
    let catalog = &g.sidebar.catalog;
    let t = g.theme;
    let depth = catalog.ancestors(catalog.library.root).count() + 1;
    let mut items = Vec::new();
    for package in &catalog.library.packages {
        let name = package.name;
        let open = !explorer.collapsed_packages.contains(name);
        let active = selected.is_some_and(|p| {
            let key = catalog.key(p);
            (!open && package.definition(key).is_some())
                || (catalog.kind(key) == "Entity type package" && key == name)
        });
        items.push(
            TreeItem::new(format!("type-package-{name}"), name, depth)
                .icon(Icon::Layers, t.chart[3])
                .detail(package.origin())
                .selected(active)
                .branch(
                    open,
                    cx.listener(move |g, modifiers: &gpui::Modifiers, _, cx| {
                        g.session().sidebar.explorer.update(cx, |state, _| {
                            if modifiers.alt {
                                state.expand_all(&g.sidebar.catalog, !open);
                            } else if open {
                                state.collapsed_packages.insert(name);
                            } else {
                                state.collapsed_packages.remove(name);
                            }
                        });
                        cx.notify();
                    }),
                ),
        );
        if open {
            items.extend(package.types.iter().filter_map(|ty| {
                let path = catalog.path(ty.name)?;
                let (icon, tint) = g.sidebar.file_icon(path, t);
                Some(
                    TreeItem::new(path, ty.name, depth + 1)
                        .icon(icon, tint)
                        .selected(selected == Some(path))
                        .on_activate(cx.listener(move |g, _, _, cx| open_file(g, path, cx))),
                )
            }));
        }
    }
    items
}

fn external_items(
    g: &WorkspaceScreen,
    explorer: &Explorer,
    selected: Option<Name>,
    cx: &Context<WorkspaceScreen>,
) -> Vec<TreeItem> {
    let catalog = &g.sidebar.catalog;
    let collapsed = &explorer.external_collapsed;
    let mut groups = BTreeMap::<Name, Vec<Row>>::new();
    for row in visible_rows(catalog, catalog.external_entries(), collapsed, selected) {
        let source = catalog.document(row.path).external_source.unwrap();
        groups.entry(source).or_default().push(row);
    }
    let mut items = Vec::new();
    for (source, rows) in groups {
        let open = !collapsed.contains(source);
        items.push(
            TreeItem::new(source, source, 0)
                .icon(Icon::Lock, g.theme.muted_foreground)
                .selected(!open && rows.iter().any(|row| row.active))
                .branch(
                    open,
                    cx.listener(move |g, _, _, cx| {
                        g.session().sidebar.explorer.update(cx, |state, _| {
                            if open {
                                state.external_collapsed.insert(source);
                            } else {
                                state.external_collapsed.remove(source);
                            }
                        });
                        cx.notify();
                    }),
                ),
        );
        if open {
            items.extend(
                rows.into_iter()
                    .map(|row| row.item(&g.sidebar, g.theme, cx)),
            );
        }
    }
    items
}

pub struct FileEntry {
    pub path: &'static str,
    pub label: SharedString,
    pub depth: usize,
    pub icon: (Icon, Hsla),
    pub selected: bool,
    pub disclosure_only: bool,
}

impl FileEntry {
    pub fn item(self, t: Theme) -> TreeItem {
        let (icon, tint) = self.icon;
        let item = TreeItem::new(self.path, self.label, self.depth)
            .selected(self.selected)
            .icon(
                icon,
                if self.selected && !matches!(icon, Icon::Folder) {
                    t.blue()
                } else {
                    tint
                },
            );
        if self.disclosure_only {
            item
        } else {
            item.text_color(t.foreground.blend(t.muted_foreground.opacity(0.2)))
        }
    }
}

struct Row {
    path: &'static str,
    expanded: Option<bool>,
    active: bool,
}

impl Row {
    fn item(self, sidebar: &Sidebar, t: Theme, cx: &Context<WorkspaceScreen>) -> TreeItem {
        let Self {
            path,
            expanded,
            active,
        } = self;
        let folder =
            path.ends_with('/') || sidebar.catalog.kind(sidebar.catalog.key(path)) == "Folder";
        let depth = sidebar.catalog.ancestors(path).count()
            + usize::from(sidebar.catalog.document(path).external_source.is_some());
        let disclosure_only = folder && expanded.is_some() && path != sidebar.catalog.library.root;
        let mut item = FileEntry {
            path,
            label: sidebar.catalog.label(path),
            depth,
            icon: sidebar.file_icon(path, t),
            selected: active,
            disclosure_only,
        }
        .item(t);
        if let Some(open) = expanded {
            item = item.branch(
                open,
                cx.listener(move |g, modifiers: &gpui::Modifiers, _, cx| {
                    toggle(g, path, modifiers.alt, cx);
                }),
            );
        }
        if disclosure_only {
            return item;
        }
        item.on_activate(cx.listener(move |g, modifiers: &gpui::Modifiers, _, cx| {
            if expanded.is_some() && modifiers.alt {
                toggle(g, path, true, cx);
            } else {
                open_file(g, path, cx);
            }
        }))
    }
}

#[cfg(test)]
mod tests;
