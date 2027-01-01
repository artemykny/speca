mod branches;
mod version_control;
mod workspace;

use crate::{
    WorkspaceScreen,
    entities::Catalog,
    models::{
        branches::Branches,
        inspector::{
            propagation::Stage,
            refresh::{Phase, Refresh},
        },
        repository::Repository,
    },
    views::{entity_search, propagation, window_layout},
};
use components::{Collapsible, Icon, Item, Theme, Tooltip, TreeItem, UiText};
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, FontWeight, Role, SharedString, Stateful,
    Window, div, prelude::*, px, relative,
};

pub(super) const CHILD_PADDING: f32 = 14.;
const PANEL_INSET: f32 = 6.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Activity {
    #[default]
    Workspace,
    Search,
    Changes,
    Commit,
    Branches,
}

impl Activity {
    pub const ALL: [Self; 5] = [
        Self::Workspace,
        Self::Search,
        Self::Changes,
        Self::Commit,
        Self::Branches,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Workspace => "Workspace",
            Self::Search => "Search",
            Self::Changes => "Changes",
            Self::Commit => "Commit",
            Self::Branches => "Branches",
        }
    }

    pub const fn icon(self) -> Icon {
        match self {
            Self::Workspace => Icon::Folder,
            Self::Search => Icon::Search,
            Self::Changes => Icon::GitDiff,
            Self::Commit => Icon::CheckCircle,
            Self::Branches => Icon::Branch,
        }
    }
}

pub struct Sidebar {
    pub branches: Entity<Branches>,
    tree: branches::BranchTree,
    pending: Option<version_control::Pending>,
    draft: Option<version_control::Draft>,
    pub catalog: Catalog,
}

impl Sidebar {
    pub fn new(branches: Branches, catalog: Catalog, cx: &mut App) -> Self {
        Self {
            branches: cx.new(|_| branches),
            tree: branches::BranchTree::default(),
            pending: None,
            draft: None,
            catalog,
        }
    }

    pub fn branches(&self, cx: &App) -> Vec<(usize, &'static [&'static str])> {
        self.branches
            .read(cx)
            .local
            .iter()
            .map(|(&id, branch)| (id, branch.tabs))
            .collect()
    }

    fn file_icon(&self, path: &'static str, theme: Theme) -> (Icon, gpui::Hsla) {
        if path.ends_with('/') || self.catalog.kind(self.catalog.key(path)) == "Folder" {
            return (Icon::Folder, theme.chart[1]);
        }
        let key = self.catalog.key(path);
        if self.catalog.path(key) == Some(path) {
            let kind = self.catalog.kind(key);
            match kind {
                "Feature" | "Screen" => return self.catalog.icon(kind, theme),
                "Entity type" => return (Icon::Type, theme.chart[2]),
                _ if self.catalog.custom_type(kind).is_some() => {
                    return self.catalog.icon(kind, theme);
                }
                _ => {}
            }
        }
        (Icon::FileText, theme.muted_foreground)
    }
}

pub struct BranchSidebar {
    pub repository: Entity<Repository>,
    pub(crate) search: entity_search::Search,
    focus: FocusHandle,
    version_control: version_control::State,
    selections: [Option<&'static str>; Activity::ALL.len()],
    explorer: Entity<workspace::Explorer>,
}

impl BranchSidebar {
    pub(crate) fn expand_parent(&self, parent: &'static str, cx: &mut App) {
        self.explorer.update(cx, |state, _| {
            state.collapsed.remove(parent);
        });
    }

    pub(crate) fn reveal_child(&self, catalog: &Catalog, path: &'static str, cx: &mut App) {
        self.explorer.update(cx, |state, _| {
            state.reveal_selection = true;
            for parent in catalog.ancestors(path) {
                state.collapsed.remove(parent);
            }
        });
    }

    pub(crate) fn new(catalog: &Catalog, cx: &mut App) -> Self {
        Self {
            repository: cx.new(|_| Repository::default()),
            search: entity_search::Search::new(cx),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            version_control: version_control::State::default(),
            selections: [None; Activity::ALL.len()],
            explorer: cx.new(|_| workspace::Explorer::new(catalog)),
        }
    }

    pub fn selection(&self, activity: Activity) -> Option<&'static str> {
        self.selections[activity as usize]
    }

    pub fn set_collapsed_folders(
        &self,
        paths: impl IntoIterator<Item = &'static str>,
        cx: &mut App,
    ) {
        self.explorer.update(cx, |explorer, _| {
            explorer.collapsed = paths.into_iter().collect();
        });
    }
}

pub(crate) type SelectFile = fn(&mut WorkspaceScreen, &'static str, &mut Context<WorkspaceScreen>);

fn select(g: &mut WorkspaceScreen, item: &'static str, cx: &mut Context<WorkspaceScreen>) {
    let index = g.activity as usize;
    g.session_mut().sidebar.selections[index] = Some(item);
    cx.notify();
}

pub fn render(
    g: &WorkspaceScreen,
    activity: Activity,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let selected = g
        .session()
        .sidebar
        .selection(activity)
        .or_else(|| branches::tabs(g, cx).first().copied());
    panel(g, activity, selected, select, window, cx)
}

pub(crate) fn panel(
    g: &WorkspaceScreen,
    activity: Activity,
    file: Option<&'static str>,
    on_select: SelectFile,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let name = activity.name();
    let panel = div()
        .id(name)
        .role(Role::Navigation)
        .aria_label(name)
        .debug_selector(|| "sidebar-navigation".into())
        .size_full()
        .flex()
        .flex_col()
        .bg(t.sidebar)
        .text_color(t.foreground);
    let panel = match activity {
        Activity::Workspace => {
            let branches = branches::selector(g, window, cx);
            let files = workspace::tree(g, file, on_select, window, cx);
            panel
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_h_0()
                        .child(tree_heading("Active branches", t))
                        .child(branches.aria_label("Active branches"))
                        .flex_none()
                        .max_h(relative(0.48))
                        .border_b_1()
                        .border_color(t.border.opacity(0.65)),
                )
                .child(files)
        }
        Activity::Search => panel.child(entity_search::sidebar(g, on_select, window, cx)),
        Activity::Branches => {
            let root = cx.entity();
            panel.child(gpui::container_query(move |size, window, cx| {
                root.update(cx, |g, cx| {
                    version_control::branch_panel(g, size.width, window, cx)
                })
            }))
        }
        Activity::Changes => changes(
            panel,
            g,
            g.session().sidebar.selection(activity),
            window,
            cx,
        ),
        Activity::Commit => scrollable(panel, version_control::commit_panel(g, window, cx)),
    };
    div()
        .size_full()
        .debug_selector(move || format!("sidebar-{name}"))
        .child(panel)
        .into_any_element()
}

fn scrollable(panel: Stateful<Div>, body: Div) -> Stateful<Div> {
    panel
        .compact_text()
        .overflow_y_scroll()
        .px(px(PANEL_INSET))
        .py(px(5.))
        .child(body)
}

fn tree_heading(label: &'static str, t: Theme) -> Stateful<Div> {
    div()
        .id(label)
        .role(Role::Heading)
        .aria_level(2)
        .aria_label(label)
        .debug_selector(move || format!("heading-{label}"))
        .flex_none()
        .px(px(12.))
        .pt(px(6.))
        .meta_text()
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .child(label)
}

pub(super) fn stack() -> Div {
    div().flex().flex_col().flex_none().min_w_0().gap(px(1.))
}

pub(super) fn meta(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .min_w_0()
        .truncate()
        .compact_meta_text()
        .text_color(t.muted_foreground)
        .child(text.into())
}

struct ChangeGroup {
    label: SharedString,
    summary: SharedString,
    initially_open: bool,
    iteration: Option<usize>,
    rows: Vec<Tooltip>,
}

fn section(
    g: &WorkspaceScreen,
    group: ChangeGroup,
    live_iteration: Option<usize>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let ChangeGroup {
        label,
        summary,
        initially_open,
        iteration,
        rows,
    } = group;
    let expanded = g.expanded(&label, initially_open);
    let heading = if let Some(number) = iteration.filter(|_| !g.standalone()) {
        let t = g.theme;
        let nav = g.session().navigation.read(cx);
        let target = (Some(number) != live_iteration).then_some(number);
        let selected = nav.showing_propagation() && nav.selected_iteration() == target;
        let key = label.clone();
        let selector = label.clone();
        TreeItem::new(label.clone(), label.clone(), 0)
            .branch(
                expanded,
                cx.listener(move |g, _, _, cx| {
                    g.set_expanded(&key, !expanded);
                    cx.notify();
                }),
            )
            .on_activate(
                cx.listener(move |g, _, _, cx| window_layout::open_iteration(g, target, cx)),
            )
            .selected(selected)
            .full_row_highlight()
            .text_color(t.muted_foreground)
            .render_row(t)
            .debug_selector(move || format!("group-{selector}"))
            .h(px(25.))
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .aria_description(summary.clone())
            .child(
                meta(summary, t)
                    .flex_1()
                    .text_right()
                    .text_size(px(11.))
                    .font_weight(FontWeight::NORMAL),
            )
    } else {
        group_heading(g, label.clone(), summary, expanded, cx)
    };
    stack()
        .id(label.clone())
        .role(Role::Group)
        .aria_label(label)
        .child(heading)
        .when(expanded, |s| {
            s.child(stack().children(rows.into_iter().map(|row| row.render(g.theme, window, cx))))
        })
}

pub(super) fn group_heading(
    g: &WorkspaceScreen,
    label: impl Into<SharedString>,
    summary: impl Into<SharedString>,
    expanded: bool,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let label = label.into();
    let key = label.clone();
    Collapsible::new(label.clone(), label.clone(), expanded)
        .on_change(cx.listener(move |g, open: &bool, _, cx| {
            g.set_expanded(&key, *open);
            cx.notify();
        }))
        .render_compact_trigger(t)
        .debug_selector(move || format!("group-{label}"))
        .h(px(25.))
        .gap(px(4.))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .child(
            meta(summary, t)
                .flex_1()
                .text_right()
                .text_size(px(11.))
                .font_weight(FontWeight::NORMAL),
        )
}

fn changes(
    panel: Stateful<Div>,
    g: &WorkspaceScreen,
    selected: Option<&str>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let branch = branches::current(g, cx);
    let session = g.session();
    let model = session.inspector.read(cx);
    let run = &model.propagation;
    let nav = session.navigation.read(cx);
    let live = !g.standalone()
        && g.refresher.is_some()
        && (run.iteration > 0
            || branch.review.is_empty() && branch.completed.is_none() && branch.waiting.is_empty());
    let refreshes: Vec<_> = model
        .refreshes
        .iter()
        .filter(|&(&name, r)| r.phase != Phase::Ready && !run.contains(name))
        .collect();
    let selected = if g.standalone() {
        selected.or_else(|| branch.review.first().map(|&(name, _)| name))
    } else {
        nav.current_file().map(|path| model.catalog().key(path))
    };
    let file = |name, status: SharedString, detail: SharedString, icon, color| {
        let item = Item::compact(model.catalog().label(name), icon, color).action(
            meta(status.clone(), t)
                .id("change-status")
                .role(Role::Label)
                .aria_label(status)
                .debug_selector(move || format!("change-status-{name}")),
        );
        let trigger = choice(name, item, selected, t, cx)
            .aria_description(detail.clone())
            .pl(px(CHILD_PADDING));
        Tooltip::new(name, trigger, detail)
    };
    let mut groups = Vec::new();
    if !refreshes.is_empty() {
        let rows = refreshes
            .into_iter()
            .map(|(&name, r)| {
                let (status, icon, tint) = r.phase.indicator(t);
                let detail = r.blocked.as_deref().unwrap_or(&r.report.summary);
                file(
                    name,
                    status.into(),
                    if detail.is_empty() { status } else { detail }
                        .to_owned()
                        .into(),
                    icon,
                    tint,
                )
            })
            .collect();
        groups.push(ChangeGroup {
            label: "Refreshes".into(),
            summary: "".into(),
            initially_open: true,
            iteration: None,
            rows,
        });
    }

    // The sample branch and running refreshes share the same iteration list.
    let mut iterations = std::collections::BTreeMap::<usize, Vec<Tooltip>>::new();
    let mut waiting = Vec::new();
    let completed = |name, detail| {
        file(
            name,
            "Updated".into(),
            detail,
            Icon::CheckCircle,
            t.chart[2],
        )
    };
    let updated = |name, detail| file(name, "Updated".into(), detail, Icon::GitDiff, t.blue());
    let result = |name, r: &Refresh| {
        let detail = if r.phase == Phase::Approved {
            format!("{} · {}", r.completion_label(), r.report.summary).into()
        } else {
            r.report.summary.clone().into()
        };
        if r.unchanged() {
            file(
                name,
                propagation::NO_CHANGES.into(),
                detail,
                Icon::CheckRegular,
                t.muted_foreground,
            )
        } else if r.phase == Phase::Approved && !r.conflicts.is_empty() {
            file(
                name,
                r.completion_label().into(),
                r.report.summary.clone().into(),
                Icon::CheckCircle,
                t.chart[2],
            )
        } else if r.phase == Phase::Approved {
            completed(name, detail)
        } else {
            updated(name, detail)
        }
    };
    let blocked = |name, dependency: &str| {
        file(
            name,
            format!("← {dependency}").into(),
            format!("Waiting for {dependency}").into(),
            Icon::Clock,
            t.chart[4],
        )
    };
    let mut current = 2;
    let mut summary = "Awaiting approval";
    let mut ready = false;
    if live {
        let plan = session.propagation_plan(cx);
        ready = !plan.ready.is_empty();
        current = run.iteration;
        for &(number, name) in &run.completed {
            if let Some(r) = model
                .refreshes
                .get(name)
                .filter(|r| r.phase == Phase::Approved)
            {
                iterations.entry(number).or_default().push(result(name, r));
            }
        }
        let preview = !run.active() && run.current.is_empty();
        if preview {
            current += 1;
            summary = "Ready";
        } else if run.stage == Stage::Refreshing {
            summary = "Refreshing";
        } else if run
            .current
            .iter()
            .any(|&name| model.refresh_phase(name) == Some(Phase::Conflict))
        {
            summary = "Resolve conflicts";
        }
        for &name in &run.current {
            let Some(r) = model.refreshes.get(name) else {
                continue;
            };
            let row = if r.phase == Phase::Review {
                result(name, r)
            } else {
                let (status, icon, tint) = r.phase.indicator(t);
                let detail = r.blocked.clone().unwrap_or_else(|| status.into());
                file(name, status.into(), detail.into(), icon, tint)
            };
            iterations.entry(current).or_default().push(row);
        }
        for item in plan.ready {
            let row = file(
                item.name,
                "Ready".into(),
                item.reason.into(),
                Icon::CheckCircle,
                t.chart[2],
            );
            if preview {
                iterations.entry(current).or_default().push(row);
            } else {
                waiting.push(row);
            }
        }
        for item in plan.waiting {
            let dependencies = item
                .blockers
                .into_iter()
                .map(|name| model.catalog().label(name).to_string())
                .collect::<Vec<_>>()
                .join(", ");
            waiting.push(blocked(item.name, &dependencies));
        }
        for item in plan.invalid {
            waiting.push(file(
                item.name,
                "Invalid".into(),
                item.reason.into(),
                Icon::Warning,
                t.chart[4],
            ));
        }
    } else {
        let pending =
            |(name, _): &(&'static str, &'static str)| model.refresh_phase(name).is_none();
        if let Some((name, detail)) = branch.completed.filter(pending) {
            iterations
                .entry(1)
                .or_default()
                .push(completed(name, detail.into()));
        }
        for (name, detail) in branch.review.iter().copied().filter(pending) {
            iterations
                .entry(current)
                .or_default()
                .push(updated(name, detail.into()));
        }
        if iterations.contains_key(&current) {
            waiting.extend(
                branch
                    .waiting
                    .iter()
                    .copied()
                    .filter(pending)
                    .map(|(name, dependency)| blocked(name, dependency)),
            );
        }
    }
    let latest = iterations.keys().next_back().copied();
    let live_iteration = (live && (!run.current.is_empty() || !run.active())).then_some(current);
    for (number, rows) in iterations {
        let status = if number == current && (!live || Some(number) == live_iteration) {
            summary
        } else {
            "Complete"
        };
        groups.push(ChangeGroup {
            label: format!("Iteration {number}").into(),
            summary: status.into(),
            initially_open: Some(number) == latest,
            iteration: Some(number),
            rows,
        });
    }
    if !waiting.is_empty() {
        groups.push(ChangeGroup {
            label: "Waiting to refresh".into(),
            summary: waiting.len().to_string().into(),
            initially_open: true,
            iteration: None,
            rows: waiting,
        });
    }
    let list = stack()
        .gap(px(8.))
        .when(groups.is_empty(), |s| {
            s.child(meta("No changes to review", t).p_2())
        })
        .children(
            groups
                .into_iter()
                .map(|group| section(g, group, live_iteration, window, cx)),
        );
    panel
        .when(live, |panel| {
            panel.child(
                div()
                    .flex_none()
                    .px(px(PANEL_INSET))
                    .py(px(4.))
                    .border_b_1()
                    .border_color(t.border)
                    .child(propagation::sidebar_action(g, ready, window, cx)),
            )
        })
        .child(scrollable(
            div().id("changes-list").flex_1().min_h_0(),
            list,
        ))
}

fn choice(
    name: &'static str,
    item: Item,
    selected: Option<&str>,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    item.render_selectable(name, selected == Some(name), t)
        .debug_selector(move || format!("select-{name}"))
        .on_click(cx.listener(move |g, _, _, cx| {
            select(g, name, cx);
            if g.standalone() {
                return;
            }
            let model = g.session().inspector.read(cx);
            if model.refresh_phase(name).is_some() && !model.propagation.contains(name) {
                window_layout::open_review(g, name, cx);
            } else if let Some(path) = model.catalog().path(name) {
                window_layout::open_file(g, path, cx);
            }
        }))
}
