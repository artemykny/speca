mod display;
mod popup;
mod query;

use super::{
    Activity,
    window_layout::{self, LEFT},
};
use crate::WorkspaceScreen;
use components::{
    DropdownMenu, DropdownMenuSize, MenuItem, OverlayAlign, OverlaySide, Placement, Theme,
};
use gpui::{
    App, Context, Div, FocusHandle, KeyDownEvent, ScrollStrategy, Stateful,
    UniformListScrollHandle, Window, prelude::*,
};
use query::{Hit, Query};
use std::rc::Rc;

pub use display::{SearchResult, SearchResults};
pub(crate) use popup::render as popup;
pub use popup::{SearchDialog, SearchPreview};

type Name = &'static str;
pub(super) const SIDEBAR_HINT: &str = if cfg!(target_os = "macos") {
    "Search in sidebar  ⇧⌘F"
} else {
    "Search in sidebar  Ctrl+Shift+F"
};

pub(crate) struct Search {
    query: Query,
    selected: Option<Name>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
}

impl Search {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            query: Query::default(),
            selected: None,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            scroll: UniformListScrollHandle::new(),
        }
    }

    fn reset_selection(&mut self) {
        self.selected = None;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }

    fn results(&self, g: &WorkspaceScreen, cx: &App) -> Results {
        let hits = self.query.results(g.session().inspector.read(cx));
        let index = hits
            .iter()
            .position(|hit| Some(hit.path) == self.selected)
            .unwrap_or(0);
        Results {
            hits: hits.into(),
            index,
        }
    }
}

impl WorkspaceScreen {
    fn active_search(&mut self) -> &mut Search {
        match self.search_popup {
            Some(ref mut search) => search,
            None => &mut self.session_mut().sidebar.search,
        }
    }

    /// The popup can explore a different query without overwriting a docked search on cancel.
    pub fn search_entities(&mut self, query: Option<&str>, cx: &mut Context<Self>) {
        let mut search = Search::new(cx);
        if let Some(text) = query {
            search.query.set_text(text);
        } else if self.activity == Activity::Search && self.expanded(LEFT, true) {
            let sidebar = &self.session().sidebar.search;
            search.query = sidebar.query.clone();
            search.selected = sidebar.selected;
            search
                .scroll
                .scroll_to_item(search.results(self, cx).index, ScrollStrategy::Nearest);
        }
        self.search_popup = Some(search);
        cx.notify();
    }

    pub(super) fn search_by_type(&mut self, kind: Name, cx: &mut Context<Self>) {
        let mut search = Search::new(cx);
        search.query.kind = Some(kind);
        self.search_popup = Some(search);
        cx.notify();
    }

    pub fn search_shortcut(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = &event.keystroke;
        let command = if cfg!(target_os = "macos") {
            key.modifiers.platform
        } else {
            key.modifiers.control
        };
        if !command
            || key.modifiers.alt
            || (self.search_popup.is_none()
                && window
                    .context_stack()
                    .iter()
                    .any(|context| context.contains("Dialog")))
        {
            return false;
        }
        match (key.key.as_str(), key.modifiers.shift) {
            ("p", false) => {
                if let Some(search) = &self.search_popup {
                    search.focus.focus(window, cx);
                } else {
                    self.search_entities(None, cx);
                }
            }
            ("f", true) => open_sidebar(self, window, cx),
            _ => return false,
        }
        cx.stop_propagation();
        window.prevent_default();
        true
    }
}

pub(super) fn open_sidebar(
    g: &mut WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    if let Some(search) = g.search_popup.take() {
        g.session_mut().sidebar.search = search;
    }
    g.activity = Activity::Search;
    window_layout::set_panel(g, LEFT, true, g.compact);
    g.session().sidebar.search.focus.focus(window, cx);
    cx.notify();
}

pub(super) fn sidebar(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let search = &g.session().sidebar.search;
    let results = search.results(g, cx);
    let t = g.theme;
    let branch = g.sidebar.branches.read(cx).local[&g.branch].name.clone();
    display::sidebar(
        branch,
        results.input(search, false, t, window, cx),
        results.list(search, false, g, window, cx),
        t,
    )
}

#[derive(Clone)]
struct Results {
    hits: Rc<[Hit]>,
    index: usize,
}

fn open(g: &mut WorkspaceScreen, hit: Hit, window: &mut Window, cx: &mut Context<WorkspaceScreen>) {
    let sidebar = g.search_popup.take().is_none();
    if sidebar {
        let search = &mut g.session_mut().sidebar.search;
        search.selected = Some(hit.path);
        search.focus.focus(window, cx);
    } else {
        window.focus(&g.focus, cx);
    }
    g.session()
        .sidebar
        .reveal_child(&g.sidebar.catalog, hit.path, cx);
    window_layout::open_file(g, hit.path, cx);
    if let Some(field) = hit.field {
        window_layout::reveal_field(g, hit.path, field, cx);
    }
}

fn result(g: &WorkspaceScreen, path: Name, excerpt: Option<String>) -> SearchResult {
    let catalog = &g.sidebar.catalog;
    let doc = catalog.document(catalog.key(path));
    SearchResult {
        path,
        label: catalog.label(path),
        parent: query::location(catalog, path),
        kind: doc.kind,
        icon: catalog.icon(doc.kind, g.theme),
        external: doc.external_source.is_some(),
        excerpt,
    }
}

impl Results {
    fn input(
        &self,
        search: &Search,
        popup: bool,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Stateful<Div> {
        let results = self.clone();
        let focus = search.focus.clone();
        let mut field = display::SearchField::new(&search.query.text, &focus, popup, t);
        field.input = field
            .input
            .on_change(cx.listener(|g, value: &String, _, cx| {
                let search = g.active_search();
                search.query.set_text(value);
                search.reset_selection();
                cx.notify();
            }));
        field.clear = field.clear.map(|button| {
            button.on_click(cx.listener(|g, _, window, cx| {
                let search = g.active_search();
                search.query.set_text("");
                search.reset_selection();
                search.focus.focus(window, cx);
                cx.notify();
            }))
        });
        field.render(t, window, cx).on_key_down(cx.listener(
            move |g, event: &KeyDownEvent, window, cx| {
                if !focus.is_focused(window) || event.keystroke.modifiers.modified() {
                    return;
                }
                let count = results.hits.len();
                match event.keystroke.key.as_str() {
                    "up" | "down" if count > 0 => {
                        let delta = if event.keystroke.key == "up" {
                            count - 1
                        } else {
                            1
                        };
                        let index = (results.index + delta) % count;
                        let search = g.active_search();
                        search.selected = Some(results.hits[index].path);
                        search.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
                        cx.notify();
                    }
                    "enter" => {
                        if let Some(&hit) = results.hits.get(results.index) {
                            open(g, hit, window, cx);
                        }
                    }
                    "escape" if !popup => window.focus(&g.focus, cx),
                    _ => return,
                }
                window.prevent_default();
                cx.stop_propagation();
            },
        ))
    }

    fn list(
        &self,
        search: &Search,
        popup: bool,
        g: &WorkspaceScreen,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Div {
        let t = g.theme;
        let query = search.query.clone();
        let results = self.clone();
        display::list(
            self.hits.len(),
            search.query.kind.is_some(),
            popup,
            type_filter(search, g, window, cx),
            &search.scroll,
            t,
            cx.processor(move |g, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|index| results.row(g, index, &query, popup, cx))
                    .collect()
            }),
        )
    }

    fn row(
        &self,
        g: &WorkspaceScreen,
        index: usize,
        query: &Query,
        popup: bool,
        cx: &Context<WorkspaceScreen>,
    ) -> Stateful<Div> {
        let hit = self.hits[index];
        let path = hit.path;
        let name = g.sidebar.catalog.key(path);
        let active = self.index == index;
        let excerpt = hit.field.and_then(|key| {
            query::fields(g.session().inspector.read(cx), name)
                .find(|(f, _)| (f.group, f.name) == key)
                .map(|(_, text)| query.matching_line(&text))
        });
        result(g, path, excerpt)
            .render(active, query, g.theme)
            .when(popup && !active, |s| {
                s.on_mouse_move(cx.listener(move |g, _, _, cx| {
                    if let Some(search) = &mut g.search_popup {
                        search.selected = Some(path);
                        cx.notify();
                    }
                }))
            })
            .on_click(cx.listener(move |g, _, window, cx| open(g, hit, window, cx)))
    }
}

fn type_filter(
    search: &Search,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let kinds = query::entries(catalog)
        .map(|p| catalog.kind(catalog.key(p)))
        .chain(search.query.kind)
        .collect::<std::collections::BTreeSet<_>>();
    let choices: Vec<_> = std::iter::once(None)
        .chain(kinds.into_iter().map(Some))
        .collect();
    let selected = search.query.kind;
    let trigger = display::filter_trigger(selected, t);
    let items = choices
        .iter()
        .enumerate()
        .map(|(i, &kind)| MenuItem::new(i, kind.unwrap_or("All types")).radio(kind == selected));
    DropdownMenu::new("entity-types", trigger, items)
        .size(DropdownMenuSize::Small)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .on_select(cx.listener(move |g, index: &usize, window, cx| {
            let search = g.active_search();
            search.query.kind = choices[*index];
            search.reset_selection();
            search.focus.focus(window, cx);
            cx.notify();
        }))
        .render(t, window, cx)
}
