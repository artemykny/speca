mod presentation;

pub use presentation::{ACTIVITY_BAR_WIDTH, Resize, TabBar, WindowLayout, activity_bar};
use presentation::{Action, Actions};

use super::{Activity, entity_search};
use crate::WorkspaceScreen;
use crate::entities::Catalog;
use crate::models::inspector::Group;
use components::Icon;
use gpui::{AnyElement, Context, SharedString, Window};
use std::{collections::HashMap, rc::Rc};

pub const LEFT: &str = "Left sidebar";
pub const RIGHT: &str = "Right sidebar";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    File(&'static str),
    Review(&'static str),
    // The live tab follows progress. A numbered tab stays on the selected iteration.
    Propagation(Option<usize>),
    Result {
        id: usize,
        source: &'static str,
        title: &'static str,
    },
    Untitled(usize),
    Agent,
}

impl Tab {
    fn name(self, catalog: &Catalog) -> SharedString {
        match self {
            Self::File(path) => catalog.label(path),
            Self::Review(path) => format!("Review · {}", catalog.label(path)).into(),
            Self::Propagation(None) => "Propagation".into(),
            Self::Propagation(Some(number)) => format!("Iteration {number}").into(),
            Self::Result { id, title, .. } => format!("{title} #{id}").into(),
            Self::Untitled(id) => format!("Untitled {id}").into(),
            Self::Agent => "Agent".into(),
        }
    }
}

type RenderResult =
    dyn Fn(&WorkspaceScreen, usize, &mut Window, &mut Context<WorkspaceScreen>) -> AnyElement;

struct ResultPage {
    render: Rc<RenderResult>,
    scroll: gpui::ScrollHandle,
}

#[derive(Default)]
pub struct Navigation {
    tabs: Vec<Tab>,
    history: Vec<Tab>,
    position: usize,
    next_id: usize,
    next_result: usize,
    results: HashMap<usize, ResultPage>,
}

impl Navigation {
    pub fn new(paths: &[&'static str]) -> Self {
        Self {
            tabs: paths.iter().copied().map(Tab::File).collect(),
            history: paths.first().copied().map(Tab::File).into_iter().collect(),
            ..Self::default()
        }
    }

    fn current(&self) -> Option<Tab> {
        self.history.get(self.position).copied()
    }

    pub(crate) fn current_file(&self) -> Option<&'static str> {
        match self.current()? {
            Tab::File(path) | Tab::Review(path) => Some(path),
            _ => None,
        }
    }

    fn selection(&self) -> Option<Tab> {
        // The agent keeps the workspace selection and inspector in context.
        match self.current()? {
            Tab::Agent => self.history[..self.position]
                .iter()
                .rev()
                .copied()
                .find(|tab| !matches!(tab, Tab::Agent | Tab::Untitled(_))),
            tab => Some(tab),
        }
    }

    fn path(&self) -> Option<&'static str> {
        match self.selection()? {
            Tab::File(path) | Tab::Review(path) | Tab::Result { source: path, .. } => Some(path),
            Tab::Untitled(_) | Tab::Agent | Tab::Propagation(_) => None,
        }
    }

    pub fn review_path(&self) -> Option<&'static str> {
        match self.selection()? {
            Tab::Review(path) => Some(path),
            _ => None,
        }
    }

    pub(crate) fn showing_propagation(&self) -> bool {
        matches!(self.current(), Some(Tab::Propagation(_)))
    }

    pub(crate) fn live_propagation(&self) -> bool {
        self.current() == Some(Tab::Propagation(None))
    }

    pub(crate) fn selected_iteration(&self) -> Option<usize> {
        match self.current()? {
            Tab::Propagation(number) => number,
            _ => None,
        }
    }

    fn visit(&mut self, tab: Tab) {
        if !self.tabs.contains(&tab) {
            if let Tab::Review(path) = tab
                && let Some(index) = self.tabs.iter().position(|&id| id == Tab::File(path))
            {
                self.tabs.insert(index + 1, tab);
            } else {
                self.tabs.push(tab);
            }
        }
        if self.current() != Some(tab) {
            self.history.truncate(self.position + 1);
            self.position = self.history.len();
            self.history.push(tab);
        }
    }

    fn add(&mut self) {
        self.next_id += 1;
        self.visit(Tab::Untitled(self.next_id));
    }

    pub(crate) fn close_removed(&mut self, previous: &Catalog, current: &Catalog) {
        for index in (0..self.tabs.len()).rev() {
            let path = match self.tabs[index] {
                Tab::File(path) | Tab::Review(path) | Tab::Result { source: path, .. } => path,
                Tab::Untitled(_) | Tab::Agent | Tab::Propagation(_) => continue,
            };
            let key = previous.key(path);
            if previous.path(key) == Some(path) && current.path(key).is_none() {
                self.close(index);
            }
        }
    }

    fn close(&mut self, index: usize) {
        let id = self.tabs.remove(index);
        if let Tab::Result { id, .. } = id {
            self.results.remove(&id);
        }
        // Closing a temporary view returns to the previous visit.
        let restore_visit = matches!(
            id,
            Tab::Agent | Tab::Review(_) | Tab::Propagation(_) | Tab::Result { .. }
        ) && self.history.len() > 1;
        if self.current() == Some(id)
            && !restore_visit
            && let Some(&next) = self.tabs.get(index).or_else(|| self.tabs.last())
        {
            self.visit(next);
        }
        // Removing a tab can leave two visits to the same tab next to each other.
        let mut history = Vec::new();
        for (i, &entry) in self.history.iter().enumerate() {
            if entry != id && history.last() != Some(&entry) {
                history.push(entry);
            }
            if i == self.position {
                self.position = history.len().saturating_sub(1);
            }
        }
        self.history = history;
    }
}

fn navigate(
    g: &WorkspaceScreen,
    cx: &mut Context<WorkspaceScreen>,
    change: impl FnOnce(&mut Navigation),
) {
    g.session().navigation.update(cx, |nav, _| change(nav));
    cx.notify();
}

pub(super) fn clear_tabs(g: &WorkspaceScreen, branch: usize, cx: &mut Context<WorkspaceScreen>) {
    g.session_for(branch)
        .navigation
        .update(cx, |nav, _| *nav = Navigation::default());
    cx.notify();
}

pub fn active_path(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) -> Option<&'static str> {
    g.session().navigation.read(cx).path()
}

pub fn open_review(g: &WorkspaceScreen, name: &'static str, cx: &mut Context<WorkspaceScreen>) {
    let path = g.sidebar.catalog.path(name).unwrap_or(name);
    g.session().inspector.update(cx, |model, _| {
        model.refreshes.entry(name).or_default();
    });
    navigate(g, cx, |nav| nav.visit(Tab::Review(path)));
}

pub fn open_propagation(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    open_iteration(g, None, cx);
}

pub(super) fn open_iteration(
    g: &WorkspaceScreen,
    number: Option<usize>,
    cx: &mut Context<WorkspaceScreen>,
) {
    navigate(g, cx, |nav| nav.visit(Tab::Propagation(number)));
}

/// Each launch owns a page. Its source remains selected in the tree and inspector.
pub fn open_result(
    g: &WorkspaceScreen,
    source: &'static str,
    title: &'static str,
    render: impl Fn(&WorkspaceScreen, usize, &mut Window, &mut Context<WorkspaceScreen>) -> AnyElement
    + 'static,
    cx: &mut Context<WorkspaceScreen>,
) {
    navigate(g, cx, move |nav| {
        nav.next_result += 1;
        let id = nav.next_result;
        nav.results.insert(
            id,
            ResultPage {
                render: Rc::new(render),
                scroll: gpui::ScrollHandle::new(),
            },
        );
        nav.visit(Tab::Result { id, source, title });
    });
}

pub(super) fn result_page(
    g: &WorkspaceScreen,
    path: &'static str,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<(usize, gpui::ScrollHandle, AnyElement)> {
    let nav = g.session().navigation.read(cx);
    let Tab::Result { id, source, .. } = nav.current()? else {
        return None;
    };
    if source != path {
        return None;
    }
    let page = &nav.results[&id];
    let scroll = page.scroll.clone();
    let render = page.render.clone();
    let content = window.with_element_namespace(("result", id), |window| render(g, id, window, cx));
    Some((id, scroll, content))
}

pub(super) fn agent_is_tab(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) -> bool {
    g.session().navigation.read(cx).tabs.contains(&Tab::Agent)
}

pub(super) fn agent_is_current(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) -> bool {
    g.session().navigation.read(cx).current() == Some(Tab::Agent)
}

pub(super) fn open_agent(g: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    navigate(g, cx, |nav| nav.visit(Tab::Agent));
}

pub(super) fn dock_agent(g: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    navigate(g, cx, |nav| {
        if let Some(index) = nav.tabs.iter().position(|tab| *tab == Tab::Agent) {
            nav.close(index);
        }
    });
}

pub fn open_file(g: &mut WorkspaceScreen, path: &'static str, cx: &mut Context<WorkspaceScreen>) {
    navigate(g, cx, |nav| {
        let untitled = nav.current().filter(|tab| matches!(tab, Tab::Untitled(_)));
        nav.visit(Tab::File(path));
        if let Some(index) = untitled.and_then(|tab| nav.tabs.iter().position(|&item| item == tab))
        {
            nav.close(index);
        }
    });
}

pub(super) fn open_dependency(
    g: &mut WorkspaceScreen,
    owner: &'static str,
    target: &'static str,
    cx: &mut Context<WorkspaceScreen>,
) {
    let path = g.sidebar.catalog.path(target).unwrap_or(target);
    open_file(g, path, cx);
    if let Some(field) = g.sidebar.catalog.reference_field(owner, target) {
        reveal_field(g, path, (Group::Content, field), cx);
    }
}

pub(super) fn reveal_field(
    g: &WorkspaceScreen,
    path: &'static str,
    field: (Group, &'static str),
    cx: &mut Context<WorkspaceScreen>,
) {
    let inset = super::agentic_chat::workspace::mode(g, cx).inset(g, cx);
    g.session().editor.update(cx, |editor, cx| {
        editor.reveal_field(path, g.sidebar.catalog.key(path), field, inset, cx);
    });
}

pub(super) fn set_panel(g: &mut WorkspaceScreen, label: &'static str, open: bool, compact: bool) {
    g.set_expanded(label, open);
    if compact {
        g.set_expanded(if label == RIGHT { LEFT } else { RIGHT }, false);
    }
}

fn handle_action(
    g: &mut WorkspaceScreen,
    action: &Action,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    match *action {
        Action::Activity(activity, open) => {
            if activity == Activity::Search && open {
                entity_search::open_sidebar(g, window, cx);
                return;
            }
            g.activity = activity;
            set_panel(g, LEFT, open, g.compact);
            cx.notify();
        }
        Action::Panel(label, open) => {
            set_panel(g, label, open, g.compact);
            cx.notify();
        }
        Action::Back => navigate(g, cx, |nav| nav.position = nav.position.saturating_sub(1)),
        Action::Forward => navigate(g, cx, |nav| {
            if nav.position + 1 < nav.history.len() {
                nav.position += 1;
            }
        }),
        Action::AddTab => navigate(g, cx, Navigation::add),
        Action::SelectTab(index) => navigate(g, cx, |nav| nav.visit(nav.tabs[index])),
        Action::CloseTab(index) => navigate(g, cx, |nav| nav.close(index)),
    }
}

fn tab_bar(g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> TabBar {
    let nav = g.session().navigation.read(cx);
    let catalog = &g.sidebar.catalog;
    let branch = &g.sidebar.branches.read(cx).local[&g.branch];
    let entries = nav
        .tabs
        .iter()
        .map(|&id| {
            let icon = match id {
                Tab::File(path)
                    if path.ends_with('/') || catalog.kind(catalog.key(path)) == "Folder" =>
                {
                    Icon::Folder
                }
                Tab::File(path) => catalog
                    .custom_type(catalog.kind(catalog.key(path)))
                    .map_or(Icon::FileText, |ty| ty.icon),
                Tab::Agent => Icon::Chat,
                Tab::Review(_) => Icon::GitDiff,
                Tab::Propagation(_) => Icon::Branch,
                Tab::Result { .. } => Icon::Table,
                _ => Icon::FileText,
            };
            let name = id.name(catalog);
            let label = if let Tab::File(path) = id
                && nav
                    .tabs
                    .iter()
                    .any(|&other| other != id && other.name(catalog) == name)
                && let Some(parent) = catalog.parent(path)
            {
                format!("{} / {name}", catalog.label(parent)).into()
            } else {
                name
            };
            let unsaved =
                matches!(id, Tab::File(path) if g.session().file_state(path, cx).unsaved());
            (label, icon, unsaved)
        })
        .collect();
    TabBar {
        entries,
        selected: nav.tabs.iter().position(|&id| Some(id) == nav.current()),
        read_only_branch: (!branch.active).then(|| branch.name.clone()),
    }
}

pub(crate) enum Page {
    Entity(&'static str),
    Review(&'static str),
    Propagation,
    Empty(SharedString),
    Agent,
}

pub(crate) fn active_page(g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> Page {
    let current = g.session().navigation.read(cx).current();
    match current {
        Some(Tab::File(path) | Tab::Result { source: path, .. }) => Page::Entity(path),
        Some(Tab::Review(path)) => Page::Review(path),
        Some(Tab::Propagation(_)) => Page::Propagation,
        Some(Tab::Agent) => Page::Agent,
        Some(Tab::Untitled(_)) | None => Page::Empty(
            current
                .map(|tab| tab.name(&g.sidebar.catalog))
                .unwrap_or_else(|| "No open tabs".into()),
        ),
    }
}

pub(crate) fn workspace(
    g: &WorkspaceScreen,
    document: AnyElement,
    cx: &Context<WorkspaceScreen>,
) -> WindowLayout {
    let pages = g.session().navigation.read(cx);
    let mut layout = WindowLayout::new(document, tab_bar(g, cx));
    layout.left_width = g.left_width;
    layout.right_width = g.right_width;
    layout.supports_inspector = !pages.showing_propagation();
    layout.can_go_back = pages.position > 0;
    layout.can_go_forward = pages.position + 1 < pages.history.len();
    layout.actions = Actions::new(cx.listener(handle_action));
    layout
}

#[cfg(test)]
mod tests;
