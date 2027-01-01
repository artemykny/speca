mod popup;
mod query;

use super::{
    Activity,
    left_sidebar::SelectFile,
    window_layout::{self, LEFT},
};
use crate::WorkspaceScreen;
use components::{
    Button, ButtonSize, DropdownMenu, DropdownMenuSize, Empty, Icon, Input, InputGroup, InputSize,
    MenuItem, OverlayAlign, OverlaySide, Placement, Theme, Tooltip, UiText,
};
use gpui::{
    App, Context, Div, FocusHandle, FontWeight, KeyDownEvent, Role, ScrollStrategy, Stateful,
    UniformListScrollHandle, Window, div, prelude::*, px, relative, uniform_list,
};
use query::{Hit, Query};
use std::rc::Rc;

pub(crate) use popup::render as popup;

type Name = &'static str;
const SHORTCUT: &str = if cfg!(target_os = "macos") {
    "⌘P"
} else {
    "Ctrl+P"
};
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

    fn results(&self, g: &WorkspaceScreen, select: SelectFile, cx: &App) -> Results {
        let hits = self.query.results(g.session().inspector.read(cx));
        let index = hits
            .iter()
            .position(|hit| Some(hit.path) == self.selected)
            .unwrap_or(0);
        Results {
            hits: hits.into(),
            index,
            select,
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
            search.scroll.scroll_to_item(
                search.results(self, window_layout::open_file, cx).index,
                ScrollStrategy::Nearest,
            );
        }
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
            || self.standalone()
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

pub(super) fn trigger(
    g: &WorkspaceScreen,
    wide: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let button = Button::icon_action(
        "find-entity",
        "Search entities",
        Icon::Search.render(15., t.muted_foreground),
    )
    .on_click(cx.listener(|g, _, _, cx| g.search_entities(None, cx)))
    .render(t)
    .debug_selector(|| "search-entities".into())
    .when(wide, |s| {
        s.w_auto()
            .px_2()
            .gap(px(6.))
            .meta_text()
            .font_weight(FontWeight::NORMAL)
            .text_color(t.muted_foreground)
            .child("Search")
            .child(div().compact_meta_text().child(SHORTCUT))
    });
    Tooltip::new("search-tip", button, format!("Search entities  {SHORTCUT}"))
        .placement(Placement::new(OverlaySide::Bottom))
        .render(t, window, cx)
}

fn branch(g: &WorkspaceScreen, cx: &App) -> Div {
    let name = g.sidebar.branches.read(cx).local[&g.branch].name.clone();
    div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_1()
        .meta_text()
        .text_color(g.theme.muted_foreground)
        .child(Icon::Branch.render(14., g.theme.muted_foreground))
        .child(div().min_w_0().truncate().child(name))
}

pub(super) fn sidebar(
    g: &WorkspaceScreen,
    select: SelectFile,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let search = &g.session().sidebar.search;
    let results = search.results(g, select, cx);
    let t = g.theme;
    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .h(px(32.))
        .px_3()
        .child(
            div()
                .compact_text()
                .font_weight(FontWeight::MEDIUM)
                .child("Search"),
        )
        .child(branch(g, cx));
    div()
        .size_full()
        .flex()
        .flex_col()
        .min_h_0()
        .child(header.flex_none())
        .child(
            div()
                .flex_none()
                .px(px(10.))
                .py_1()
                .child(results.input(search, false, t, window, cx)),
        )
        .child(results.list(search, false, g, window, cx))
}

#[derive(Clone)]
struct Results {
    hits: Rc<[Hit]>,
    index: usize,
    select: SelectFile,
}

fn open(
    g: &mut WorkspaceScreen,
    hit: Hit,
    select: SelectFile,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    let sidebar = g.search_popup.take().is_none();
    if sidebar {
        let search = &mut g.session_mut().sidebar.search;
        search.selected = Some(hit.path);
        search.focus.focus(window, cx);
    } else {
        window.focus(&g.focus, cx);
    }
    if !g.standalone() {
        g.session()
            .sidebar
            .reveal_child(&g.sidebar.catalog, hit.path, cx);
    }
    select(g, hit.path, cx);
    if !g.standalone()
        && let Some(field) = hit.field
    {
        window_layout::reveal_field(g, hit.path, field, cx);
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
        let input = Input::new("entity-query", search.query.text.clone())
            .placeholder(if popup {
                "Search by name, type, path or text…"
            } else {
                "Search entities…"
            })
            .size(if popup {
                InputSize::Default
            } else {
                InputSize::Small
            })
            .focus_handle(&focus)
            .on_change(cx.listener(|g, value: &String, _, cx| {
                let search = g.active_search();
                search.query.set_text(value);
                search.reset_selection();
                cx.notify();
            }));
        let mut group = InputGroup::new("entity-search-field", input)
            .bordered(!popup)
            .inline_start(Icon::Search.render(
                if popup { 19. } else { 14. },
                if focus.is_focused(window) {
                    t.blue()
                } else {
                    t.muted_foreground
                },
            ))
            .editor_style(move |s| {
                s.aria_label("Search entities")
                    .debug_selector(|| "entity-search-input".into())
                    .when(popup, |s| {
                        s.pl(px(10.)).text_size(px(16.)).line_height(px(22.))
                    })
            });
        if !search.query.text.is_empty() {
            group = group.inline_end(
                Button::icon_action(
                    "clear-query",
                    "Clear search",
                    Icon::XCircle.render(15., t.muted_foreground),
                )
                .on_click(cx.listener(|g, _, window, cx| {
                    let search = g.active_search();
                    search.query.set_text("");
                    search.reset_selection();
                    search.focus.focus(window, cx);
                    cx.notify();
                }))
                .render(t)
                .size(px(18.))
                .debug_selector(|| "clear-entity-search".into()),
            );
        }
        group.render(t, window, cx).on_key_down(cx.listener(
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
                            open(g, hit, results.select, window, cx);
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
        let count = self.hits.len();
        let summary = if count == 1 {
            "1 entity".to_owned()
        } else {
            format!("{count} entities")
        };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(34.))
            .flex_none()
            .pl(px(if popup { 16. } else { 12. }))
            .pr(px(6.))
            .gap_1()
            .child(
                div()
                    .id("search-count")
                    .role(Role::Status)
                    .aria_label(summary.clone())
                    .min_w_0()
                    .truncate()
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(summary),
            )
            .child(type_filter(search, g, window, cx));
        let list = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .pb(px(6.))
            .child(header);
        if count == 0 {
            return list.child(
                Empty::new("No matching entities")
                    .compact(true)
                    .description(if search.query.kind.is_some() {
                        "Try another type or change your search."
                    } else {
                        "Try a different name or phrase."
                    })
                    .render(t)
                    .px_3()
                    .flex_1()
                    .debug_selector(|| "no-matching-entities".into()),
            );
        }
        let query = search.query.clone();
        let results = self.clone();
        list.child(
            div()
                .id("results")
                .role(Role::ListBox)
                .aria_label("Matching entities")
                .debug_selector(|| "entity-results".into())
                .flex_1()
                .min_h_0()
                .mx(px(6.))
                .child(
                    uniform_list(
                        "entity-results",
                        count,
                        cx.processor(move |g, range: std::ops::Range<usize>, _, cx| {
                            range
                                .map(|index| results.row(g, index, &query, popup, cx))
                                .collect()
                        }),
                    )
                    .track_scroll(&search.scroll)
                    .size_full(),
                ),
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
        let catalog = &g.sidebar.catalog;
        let name = catalog.key(path);
        let doc = catalog.document(name);
        let label = catalog.label(path);
        let parent = query::location(catalog, path);
        let t = g.theme;
        let (icon, tint) = catalog.icon(doc.kind, t);
        let select = self.select;
        let active = self.index == index;
        let excerpt = hit.field.and_then(|key| {
            query::fields(g.session().inspector.read(cx), name)
                .find(|(f, _)| (f.group, f.name) == key)
                .map(|(_, text)| query.matching_line(&text))
        });
        let detail = excerpt.unwrap_or_else(|| parent.replace('/', " / "));
        div()
            .id(path)
            .role(Role::ListBoxOption)
            .aria_label(label.clone())
            .aria_description(format!("{} in {parent}", doc.kind))
            .aria_selected(active)
            .debug_selector(move || format!("search-result-{path}"))
            .flex()
            .items_start()
            .gap(px(7.))
            .w_full()
            .h(px(44.))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(Theme::RADIUS_MD))
            .cursor_pointer()
            .when_else(
                active,
                |s| s.bg(t.selection_fill()).aria_active_descendant(),
                |s| s.hover(|s| s.bg(t.secondary)),
            )
            .when(popup && !active, |s| {
                s.on_mouse_move(cx.listener(move |g, _, _, cx| {
                    if let Some(search) = &mut g.search_popup {
                        search.selected = Some(path);
                        cx.notify();
                    }
                }))
            })
            .on_click(cx.listener(move |g, _, window, cx| open(g, hit, select, window, cx)))
            .child(div().flex_none().pt(px(2.)).child(icon.render(15., tint)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .compact_text()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(query.highlight(label, t)),
                            )
                            .when(doc.external_source.is_some(), |s| {
                                s.child(Icon::Lock.render(12., t.muted_foreground))
                            })
                            .child(
                                div()
                                    .max_w(relative(0.42))
                                    .truncate()
                                    .compact_meta_text()
                                    .text_color(t.muted_foreground)
                                    .child(query.highlight(doc.kind, t)),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_ellipsis_start()
                            .compact_meta_text()
                            .text_color(t.muted_foreground)
                            .when(hit.field.is_some(), |s| s.text_ellipsis())
                            .child(query.highlight(detail, t)),
                    ),
            )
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
        .collect::<std::collections::BTreeSet<_>>();
    let choices: Vec<_> = std::iter::once(None)
        .chain(kinds.into_iter().map(Some))
        .collect();
    let selected = search.query.kind;
    let label = selected.unwrap_or("All types");
    let trigger = Button::icon_action(
        "filter-trigger",
        format!("Filter by type, {label}"),
        div().truncate().child(label),
    )
    .popup_trigger()
    .size(ButtonSize::IconExtraSmall)
    .render(t)
    .w_auto()
    .px(px(6.))
    .gap_1()
    .meta_text()
    .flex_shrink_1()
    .text_color(if selected.is_some() {
        t.blue()
    } else {
        t.muted_foreground
    })
    .child(Icon::ChevronDown.render(11., t.muted_foreground))
    .debug_selector(|| "search-type-filter".into());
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
        .max_w(relative(0.66))
}
