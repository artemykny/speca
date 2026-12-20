use std::collections::HashSet;

use components::{Theme, Tree, TreeItem};
use gpui::{Context, Div, ScrollHandle, Stateful, Window, prelude::*};

use super::{SelectFile, Sidebar, WorkspaceScreen};
use crate::entities::file_name;

pub(super) fn is_descendant(path: &str, ancestor: &str) -> bool {
    path.trim_end_matches('/')
        .strip_prefix(ancestor.trim_end_matches('/'))
        .is_some_and(|rest| rest.starts_with('/'))
}

fn has_children(entries: &[&str], path: &str) -> bool {
    entries.iter().any(|entry| is_descendant(entry, path))
}

#[derive(Default)]
pub(super) struct Explorer {
    pub(super) collapsed: HashSet<&'static str>,
    scroll: ScrollHandle,
}

impl Explorer {
    fn rows(
        &self,
        entries: &'static [&'static str],
        selected: Option<&str>,
    ) -> impl Iterator<Item = Row> {
        entries
            .iter()
            .copied()
            .filter(|&path| {
                !self
                    .collapsed
                    .iter()
                    .any(|parent| is_descendant(path, parent))
            })
            .map(move |path| {
                let expanded = has_children(entries, path).then(|| !self.collapsed.contains(path));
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
}

fn toggle(
    g: &mut WorkspaceScreen,
    path: &'static str,
    all: bool,
    cx: &mut Context<WorkspaceScreen>,
) {
    let entries = g.sidebar.catalog.entries;
    g.session().sidebar.explorer.update(cx, |state, _| {
        let collapsed = &mut state.collapsed;
        let expand = collapsed.contains(path);
        if all {
            if expand {
                collapsed.clear();
            } else {
                collapsed.extend(
                    entries
                        .iter()
                        .copied()
                        .filter(|entry| has_children(entries, entry)),
                );
            }
        } else if expand {
            collapsed.remove(path);
        } else {
            collapsed.insert(path);
        }
    });
    cx.notify();
}

pub(super) fn tree(
    g: &WorkspaceScreen,
    selected: Option<&str>,
    select: SelectFile,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let explorer = g.session().sidebar.explorer.read(cx);
    let items = explorer
        .rows(g.sidebar.catalog.entries, selected)
        .map(|row| row.item(&g.sidebar, g.theme, select, cx));
    Tree::new("files", &explorer.scroll, items)
        .render(g.theme, window, cx)
        .flex_1()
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
        let depth = path.trim_end_matches('/').matches('/').count();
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
