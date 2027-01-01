use super::{Activity, entity_search};
use crate::WorkspaceScreen;
use crate::entities::Catalog;
use crate::models::inspector::Group;
use components::{Button, Icon, OverlaySide, Placement, Resizable, Tabs, Theme, Tooltip, UiText};
use gpui::{
    AnyElement, Context, Div, Pixels, Role, SharedString, Size, Stateful, Transformation, Window,
    container_query, div, prelude::*, px, radians, rgb,
};
use std::{collections::HashMap, rc::Rc};

const MIN_LEFT: f32 = 184.;
const MIN_RIGHT: f32 = 220.;
const MIN_WORKSPACE: f32 = 320.;
pub const ACTIVITY_BAR_WIDTH: f32 = 36.;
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

fn column() -> Div {
    div().size_full().flex().flex_col()
}

fn header(t: Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(38.))
        .px(px(8.))
        .pt(px(1.))
        .border_b_1()
        .border_color(t.border.opacity(0.6))
}

pub(super) fn set_panel(g: &mut WorkspaceScreen, label: &'static str, open: bool, compact: bool) {
    g.set_expanded(label, open);
    if compact {
        g.set_expanded(if label == RIGHT { LEFT } else { RIGHT }, false);
    }
}

fn activity_bar(
    selected: Option<Activity>,
    compact: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> impl IntoElement {
    div()
        .id("activity-bar")
        .debug_selector(|| "layout-activity-bar".into())
        .role(Role::Navigation)
        .aria_label("Activity bar")
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .w(px(ACTIVITY_BAR_WIDTH))
        .pt(px(5.))
        .gap(px(5.))
        .border_r_1()
        .border_color(t.border.opacity(0.6))
        .children(Activity::ALL.into_iter().map(|activity| {
            let name = activity.name();
            let icon = activity.icon();
            let active = selected == Some(activity);
            let color = if active {
                t.foreground
            } else {
                t.muted_foreground
            };
            let item = Button::icon_action(name, name, icon.render(16., color))
                .on_click(cx.listener(move |g, _, window, cx| {
                    if activity == Activity::Search && !active && !g.standalone() {
                        entity_search::open_sidebar(g, window, cx);
                        return;
                    }
                    g.activity = activity;
                    set_panel(g, LEFT, !active, compact);
                    cx.notify();
                }))
                .render(t)
                .debug_selector(move || format!("activity-{name}"))
                .aria_expanded(active)
                .size(px(26.))
                .when(active, |s| s.bg(t.accent));
            let hint = if activity == Activity::Search {
                entity_search::SIDEBAR_HINT
            } else {
                name
            };
            Tooltip::new(name, item, hint)
                .placement(Placement::new(OverlaySide::Right))
                .render(t, window, cx)
        }))
}

fn panel_toggle(
    label: &'static str,
    open: bool,
    compact: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let button = Button::icon_action(label, label, panel_icon(label, 16., t))
        .on_click(cx.listener(move |g, _, _, cx| {
            set_panel(g, label, !open, compact);
            cx.notify();
        }))
        .render(t)
        .debug_selector(move || format!("toggle-{label}"))
        .aria_expanded(open);
    let verb = if open { "Hide" } else { "Show" };
    let panel = label.to_lowercase();
    Tooltip::new(label, button, format!("{verb} {panel}"))
        .placement(Placement::new(OverlaySide::Bottom))
        .render(t, window, cx)
}

// The macOS window buttons sit one point above the toolbar icons.
fn window_controls(
    toggle: Stateful<Div>,
    nav: &Navigation,
    collapsed: bool,
    narrow: bool,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Div {
    let mut controls = div()
        .flex()
        .flex_none()
        .items_center()
        .when(cfg!(target_os = "macos") && !narrow, |s| {
            s.child(
                div()
                    .debug_selector(|| "window-buttons".into())
                    .flex()
                    .flex_none()
                    .ml(px(8.))
                    .mr(px(14.))
                    .mb(px(2.))
                    .gap(px(9.))
                    .children(
                        [0xff6058, 0xffbd44, 0x28c840]
                            .map(|color| div().size(px(14.)).rounded_full().bg(rgb(color))),
                    ),
            )
        })
        .child(toggle)
        .when(!collapsed, |s| s.flex_1().child(div().flex_1()));
    if !narrow {
        for (name, icon, destination) in [
            ("Back", Icon::ChevronLeft, nav.position.checked_sub(1)),
            (
                "Forward",
                Icon::ChevronRight,
                (nav.position + 1 < nav.history.len()).then_some(nav.position + 1),
            ),
        ] {
            let arrow = Button::icon_action(name, name, icon.render(14., t.muted_foreground))
                .disabled(destination.is_none());
            controls = controls.child(if let Some(index) = destination {
                arrow
                    .on_click(cx.listener(move |g, _, _, cx| {
                        navigate(g, cx, |nav| nav.position = index);
                    }))
                    .render(t)
                    .debug_selector(move || name.into())
            } else {
                arrow.render(t).opacity(0.35)
            });
        }
    }
    controls
}

fn tab_strip(
    tabs: &[Tab],
    current: Option<Tab>,
    available: f32,
    allow_new: bool,
    g: &WorkspaceScreen,
    cx: &Context<WorkspaceScreen>,
) -> Div {
    const ADD_SPACE: f32 = 36.;
    const GAP: f32 = 3.;
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let add = Button::icon_action(
        "new-tab",
        "New tab",
        Icon::Plus.render(16., t.muted_foreground),
    )
    .on_click(cx.listener(|g, _, _, cx| navigate(g, cx, Navigation::add)))
    .render(t)
    .debug_selector(|| "new-tab".into())
    .rounded_full();
    div()
        .flex()
        .h_full()
        .items_center()
        .min_w_0()
        .gap(px(GAP))
        .debug_selector(|| "layout-tabs".into())
        .when_some(
            tabs.iter().position(|&id| Some(id) == current),
            |s, selected| {
                let documents = tabs.iter().map(|&id| {
                    let icon = match id {
                        Tab::File(path)
                            if path.ends_with('/')
                                || catalog.kind(catalog.key(path)) == "Folder" =>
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
                        && tabs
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
                });
                s.child(
                    Tabs::documents(
                        "documents",
                        documents,
                        selected,
                        if allow_new {
                            available - ADD_SPACE - GAP
                        } else {
                            available
                        },
                        cx.listener(|g, index: &usize, _, cx| {
                            navigate(g, cx, |nav| nav.close(*index))
                        }),
                    )
                    .on_select(cx.listener(|g, index: &usize, _, cx| {
                        navigate(g, cx, |nav| nav.visit(nav.tabs[*index]))
                    }))
                    .render(t)
                    .aria_label("Open tabs"),
                )
            },
        )
        .when(allow_new, |s| s.child(add))
}

fn document_tabs(
    nav: &Navigation,
    allow_new: bool,
    cx: &Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let root = cx.entity();
    let current = nav.current();
    let tabs = nav.tabs.clone();
    container_query(move |size, _, cx| {
        root.update(cx, |g, cx| {
            tab_strip(&tabs, current, size.width.into(), allow_new, g, cx)
        })
    })
    .flex_1()
    .min_w_0()
}

fn branch_status(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<Stateful<Div>> {
    let branch = &g.sidebar.branches.read(cx).local[&g.branch];
    if branch.active {
        return None;
    }
    let t = g.theme;
    let status = div()
        .id("branch-status")
        .debug_selector(|| "branch-inspection".into())
        .role(Role::Status)
        .aria_label(format!("{} · Read-only", branch.name))
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.))
        .child(Icon::Lock.render(15., t.muted_foreground));
    Some(
        Tooltip::new("branch-status-tip", status, "This branch is read-only.")
            .placement(Placement::new(OverlaySide::Bottom))
            .render(t, window, cx)
            .flex_none(),
    )
}

/// Keep linked entities reachable when the panel is shown without the workspace chrome.
pub fn entity_tabs(g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> Option<Div> {
    let nav = g.session().navigation.read(cx);
    (nav.tabs.len() > 1 || matches!(nav.current(), Some(Tab::Result { .. })))
        .then(|| header(g.theme).child(document_tabs(nav, false, cx)))
}

pub fn panel_icon(label: &str, size: f32, t: Theme) -> gpui::Svg {
    Icon::PanelLeft
        .render(size, t.muted_foreground)
        .when(label == RIGHT, |s| {
            s.with_transformation(Transformation::rotate(radians(std::f32::consts::PI)))
        })
}

fn sidebar(label: &'static str, header: Div, content: impl IntoElement) -> Div {
    column()
        .debug_selector(move || format!("pane-{label}"))
        .child(header)
        .child(content)
}

pub enum Pane {
    Left {
        activity: Activity,
        path: Option<&'static str>,
    },
    Center(Page),
    Right(Option<&'static str>),
}

pub enum Page {
    Entity(&'static str),
    Review(&'static str),
    Propagation,
    Empty(SharedString),
    Agent,
}

// Position floating windows relative to the document, above all three panes.
type RenderOverlay = fn(
    &WorkspaceScreen,
    Size<Pixels>,
    std::ops::Range<Pixels>,
    &mut Context<WorkspaceScreen>,
) -> Option<AnyElement>;

type RenderPane =
    fn(&WorkspaceScreen, Pane, &mut Window, &mut Context<WorkspaceScreen>) -> AnyElement;

pub fn render_with(
    left_width: Option<f32>,
    render_pane: RenderPane,
    overlay: Option<RenderOverlay>,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let root = cx.entity();
    container_query(move |size, window, cx| {
        root.update(cx, |g, cx| {
            g.compact = size.width < px(MIN_LEFT + MIN_WORKSPACE + MIN_RIGHT);
            let (body, document) =
                layout(g, size.width.into(), left_width, render_pane, window, cx);
            body.relative()
                .children(overlay.and_then(|render| render(g, size, document, cx)))
                .children(entity_search::popup(g, size, window, cx))
        })
    })
    .into_any_element()
}

fn layout(
    g: &WorkspaceScreen,
    width: f32,
    left_width: Option<f32>,
    render_pane: RenderPane,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> (Div, std::ops::Range<Pixels>) {
    let t = g.theme;
    let compact = g.compact;
    let left_open = g.expanded(LEFT, true);
    let propagation = g.session().navigation.read(cx).showing_propagation();
    let right_open = !propagation && g.expanded(RIGHT, true) && !(compact && left_open);
    let center_min = if compact { 256. } else { MIN_WORKSPACE };
    let left = if left_open {
        let limit = width - center_min - if right_open { MIN_RIGHT } else { 0. };
        let initial = left_width.unwrap_or_else(|| (width * 0.2).round().min(232.));
        g.left_width.unwrap_or(initial).max(MIN_LEFT).min(limit)
    } else {
        0.
    };
    let remaining = width - left;
    let right = if right_open {
        let initial = (width * 0.26).round().min(432.);
        g.right_width
            .unwrap_or(initial)
            .max(MIN_RIGHT)
            .min(remaining - center_min)
    } else {
        0.
    };
    let center = remaining - right;
    let left_toggle = panel_toggle(LEFT, left_open, compact, t, window, cx);
    let right_toggle = panel_toggle(RIGHT, right_open, compact, t, window, cx);
    let pages = g.session().navigation.read(cx);
    let current = pages.current();
    let controls = window_controls(
        left_toggle,
        pages,
        !left_open,
        center < 380. && !left_open,
        t,
        cx,
    );
    let mut title = header(t).gap(px(6.));
    let path = pages.path();
    let page = match current {
        Some(Tab::File(path) | Tab::Result { source: path, .. }) => Page::Entity(path),
        Some(Tab::Review(path)) => Page::Review(path),
        Some(Tab::Propagation(_)) => Page::Propagation,
        Some(Tab::Agent) => Page::Agent,
        Some(Tab::Untitled(_)) | None => Page::Empty(
            current
                .map(|tab| tab.name(&g.sidebar.catalog))
                .unwrap_or_else(|| "No open tabs".into()),
        ),
    };
    let document = render_pane(g, Pane::Center(page), window, cx);
    // Keep the bar under the window controls whichever pane holds them.
    let activity = left_open.then_some(g.activity);
    let with_bar = div()
        .flex()
        .flex_1()
        .min_h_0()
        .child(activity_bar(activity, compact, t, window, cx));
    let (left_panel, document) = if let Some(activity) = activity {
        let panel = with_bar.child(render_pane(g, Pane::Left { activity, path }, window, cx));
        (
            Some(sidebar(LEFT, header(t).child(controls), panel)),
            document,
        )
    } else {
        title = title.child(controls);
        (None, with_bar.child(document).into_any_element())
    };
    title = title
        .child(document_tabs(g.session().navigation.read(cx), true, cx))
        .children(branch_status(g, window, cx));
    let search = (!g.standalone()).then(|| entity_search::trigger(g, right_open, window, cx));
    let right_panel = if right_open {
        Some(sidebar(
            RIGHT,
            header(t)
                .justify_end()
                .gap(px(6.))
                .children(search)
                .child(right_toggle),
            render_pane(g, Pane::Right(path), window, cx),
        ))
    } else {
        title = title.children(search);
        if !propagation {
            title = title.child(right_toggle);
        }
        None
    };
    let mut body = column().child(title).child(document).into_any_element();
    let rule = Theme {
        border: t.border.opacity(0.6),
        ..t
    };
    if let Some(panel) = right_panel {
        body = Resizable::new("right-split", 1. - right / remaining, body, panel)
            .minimums(center_min / remaining, MIN_RIGHT / remaining)
            .on_resize(cx.listener(move |g, fraction: &f32, _, cx| {
                g.right_width = Some(((1. - fraction) * remaining).round());
                cx.notify();
            }))
            .render(rule, window, cx)
            .size_full()
            .into_any_element();
    }
    if let Some(panel) = left_panel {
        body = Resizable::new("left-split", left / width, panel, body)
            .minimums(MIN_LEFT / width, (center_min + right) / width)
            .on_resize(cx.listener(move |g, fraction: &f32, _, cx| {
                g.left_width = Some((fraction * width).round());
                cx.notify();
            }))
            .render(rule, window, cx)
            .size_full()
            .into_any_element();
    }
    let start = if left_open { left } else { ACTIVITY_BAR_WIDTH };
    (
        column()
            .bg(t.background)
            .text_color(t.foreground)
            .ui_text()
            .child(body),
        px(start)..px(width - right),
    )
}

#[cfg(test)]
mod tests;
