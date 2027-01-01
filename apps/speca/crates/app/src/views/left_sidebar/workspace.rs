use std::collections::{BTreeMap, HashSet};

use components::{Icon, Theme, Tree, TreeItem};
use gpui::{Context, Div, ScrollHandle, Stateful, Window, prelude::*};

use super::{SelectFile, Sidebar, WorkspaceScreen};
use crate::entities::{Catalog, file_name};

type Name = &'static str;

pub(super) fn is_descendant(path: &str, ancestor: &str) -> bool {
    path.trim_end_matches('/')
        .strip_prefix(ancestor.trim_end_matches('/'))
        .is_some_and(|rest| rest.starts_with('/'))
}

fn has_children(entries: &[&str], path: &str) -> bool {
    entries.iter().any(|entry| is_descendant(entry, path))
}

fn containers(entries: &[&'static str]) -> HashSet<&'static str> {
    entries
        .iter()
        .copied()
        .filter(|path| has_children(entries, path))
        .collect()
}

#[derive(Default)]
pub(super) struct Explorer {
    pub(super) collapsed: HashSet<Name>,
    external_collapsed: HashSet<Name>,
    scroll: ScrollHandle,
    selected: Option<Name>,
}

impl Explorer {
    pub(super) fn new(catalog: &Catalog) -> Self {
        Self {
            external_collapsed: containers(catalog.external_entries()),
            ..Self::default()
        }
    }

    fn reveal(&mut self, catalog: &Catalog, selected: Option<Name>) -> bool {
        if self.selected == selected {
            return false;
        }
        let previous = self.selected;
        self.selected = selected;
        if let Some(path) = selected
            && let Some(source) = catalog.document(path).external_source
        {
            self.external_collapsed.remove(source);
            self.external_collapsed
                .retain(|parent| !is_descendant(path, parent));
            return true;
        }
        previous.is_some_and(|p| catalog.document(p).external_source.is_some())
    }

    fn rows(&self, entries: &[Name], selected: Option<&str>) -> impl Iterator<Item = Row> {
        visible_rows(entries, &self.collapsed, selected)
    }
}

fn visible_rows(
    entries: &[Name],
    collapsed: &HashSet<Name>,
    selected: Option<&str>,
) -> impl Iterator<Item = Row> {
    entries
        .iter()
        .copied()
        .filter(|&path| !collapsed.iter().any(|parent| is_descendant(path, parent)))
        .map(move |path| {
            let expanded = has_children(entries, path).then(|| !collapsed.contains(path));
            let active = selected.is_some_and(|file| {
                file == path || (expanded == Some(false) && is_descendant(file, path))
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
        let (entries, collapsed) = if catalog.document(path).external_source.is_some() {
            (catalog.external_entries(), &mut state.external_collapsed)
        } else {
            (catalog.entries.as_ref(), &mut state.collapsed)
        };
        if all {
            if collapsed.contains(path) {
                collapsed.clear();
            } else {
                *collapsed = containers(entries);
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
    select: SelectFile,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let state = &g.session().sidebar.explorer;
    let reveal = state.update(cx, |explorer, _| explorer.reveal(catalog, selected));
    let explorer = state.read(cx);
    let items = explorer
        .rows(&catalog.entries, selected)
        .map(|row| row.item(&g.sidebar, t, select, cx));
    let mut tree = Tree::new("files", &explorer.scroll, [])
        .section(super::tree_heading("Files", t).mb_1(), items);
    let label = if catalog.external_entries().is_empty() {
        "Files"
    } else {
        let heading = super::tree_heading("External entities", t)
            .mt_1()
            .mb_1()
            .border_t_1()
            .border_color(t.border.opacity(0.65));
        tree = tree.section(heading, external_items(g, explorer, selected, select, cx));
        "Files and external entities"
    };
    if reveal {
        tree.reveal_selected();
    }
    tree.render(t, window, cx)
        .aria_label(label)
        .debug_selector(|| "sidebar-files".into())
        .flex_1()
}

fn external_items(
    g: &WorkspaceScreen,
    explorer: &Explorer,
    selected: Option<Name>,
    select: SelectFile,
    cx: &Context<WorkspaceScreen>,
) -> Vec<TreeItem> {
    let catalog = &g.sidebar.catalog;
    let collapsed = &explorer.external_collapsed;
    let mut groups = BTreeMap::<Name, Vec<Row>>::new();
    for row in visible_rows(catalog.external_entries(), collapsed, selected) {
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
                    .map(|row| row.item(&g.sidebar, g.theme, select, cx)),
            );
        }
    }
    items
}

struct Row {
    path: &'static str,
    expanded: Option<bool>,
    active: bool,
}

impl Row {
    fn item(
        self,
        sidebar: &Sidebar,
        t: Theme,
        select: SelectFile,
        cx: &Context<WorkspaceScreen>,
    ) -> TreeItem {
        let Self {
            path,
            expanded,
            active,
        } = self;
        let folder = path.ends_with('/');
        let depth = if sidebar.catalog.document(path).external_source.is_some() {
            1 + std::iter::successors(sidebar.catalog.parent(path), |&p| sidebar.catalog.parent(p))
                .count()
        } else {
            path.trim_end_matches('/').matches('/').count()
        };
        let (icon, tint) = sidebar.file_icon(path, t);
        let mut item = TreeItem::new(path, file_name(path), depth)
            .selected(active)
            .icon(icon, if active && !folder { t.blue() } else { tint });
        if let Some(open) = expanded {
            item = item.branch(
                open,
                cx.listener(move |g, modifiers: &gpui::Modifiers, _, cx| {
                    toggle(g, path, modifiers.alt, cx);
                }),
            );
        }
        if folder {
            return item;
        }
        item.text_color(t.foreground.blend(t.muted_foreground.opacity(0.2)))
            .on_activate(cx.listener(move |g, modifiers: &gpui::Modifiers, _, cx| {
                if expanded.is_some() && modifiers.alt {
                    toggle(g, path, true, cx);
                } else {
                    select(g, path, cx);
                }
            }))
    }
}

#[cfg(test)]
mod tests;
