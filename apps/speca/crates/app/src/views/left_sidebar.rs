mod branches;
mod version_control;
mod workspace;

use crate::{
    WorkspaceScreen,
    entities::Catalog,
    models::{branches::Branches, repository::Repository},
};
use components::{Collapsible, Icon, Item, Theme, Tooltip, UiText};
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
    Plan,
    Changes,
    Commit,
    Branches,
}

impl Activity {
    pub const ALL: [Self; 5] = [
        Self::Workspace,
        Self::Plan,
        Self::Changes,
        Self::Commit,
        Self::Branches,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Workspace => "Workspace",
            Self::Plan => "Plan",
            Self::Changes => "Changes",
            Self::Commit => "Commit",
            Self::Branches => "Branches",
        }
    }

    pub const fn icon(self) -> Icon {
        match self {
            Self::Workspace => Icon::Folder,
            Self::Plan => Icon::Pencil,
            Self::Changes => Icon::GitDiff,
            Self::Commit => Icon::CheckCircle,
            Self::Branches => Icon::Branch,
        }
    }
}

pub struct Sidebar {
    pub branches: Entity<Branches>,
    tree: branches::BranchTree,
    inspecting: Option<usize>,
    pending: Option<version_control::Pending>,
    draft: Option<version_control::Draft>,
    pub catalog: Catalog,
    plan_drafts: &'static [(&'static str, &'static str)],
    archived_plans: &'static [(&'static str, &'static str)],
}

impl Sidebar {
    pub fn new(branches: Branches, catalog: Catalog, cx: &mut App) -> Self {
        Self {
            branches: cx.new(|_| branches),
            tree: branches::BranchTree::default(),
            inspecting: None,
            pending: None,
            draft: None,
            catalog,
            plan_drafts: &[],
            archived_plans: &[],
        }
    }

    pub fn with_plans(
        mut self,
        drafts: &'static [(&'static str, &'static str)],
        archived: &'static [(&'static str, &'static str)],
    ) -> Self {
        self.plan_drafts = drafts;
        self.archived_plans = archived;
        self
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
        if path.ends_with('/') {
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
    focus: FocusHandle,
    version_control: version_control::State,
    selections: [Option<&'static str>; Activity::ALL.len()],
    explorer: Entity<workspace::Explorer>,
}

impl BranchSidebar {
    pub(crate) fn new(catalog: &Catalog, cx: &mut App) -> Self {
        Self {
            repository: cx.new(|_| Repository::default()),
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
    if g.activity == Activity::Plan
        && !g.standalone()
        && branches::current(g, cx)
            .plan
            .is_some_and(|plan| plan.name == item)
    {
        super::window_layout::open_plan(g, cx);
    }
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
    let scrollable = |panel: Stateful<Div>, body: Div| {
        panel
            .compact_text()
            .overflow_y_scroll()
            .px(px(PANEL_INSET))
            .py(px(5.))
            .child(body)
    };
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
        Activity::Branches => {
            let root = cx.entity();
            panel.child(gpui::container_query(move |size, window, cx| {
                root.update(cx, |g, cx| {
                    version_control::branch_panel(g, size.width, window, cx)
                })
            }))
        }
        Activity::Plan => scrollable(panel, plans(g, g.session().sidebar.selection(activity), cx)),
        Activity::Changes => scrollable(
            panel,
            changes(g, g.session().sidebar.selection(activity), window, cx),
        ),
        Activity::Commit => scrollable(panel, version_control::commit_panel(g, window, cx)),
    };
    div()
        .size_full()
        .debug_selector(move || format!("sidebar-{name}"))
        .child(panel)
        .into_any_element()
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

fn section(
    g: &WorkspaceScreen,
    label: &'static str,
    summary: impl Into<SharedString>,
    initially_open: bool,
    body: impl IntoElement,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let expanded = g.expanded(label, initially_open);
    stack()
        .id(label)
        .role(Role::Group)
        .aria_label(label)
        .child(group_heading(g, label, summary, expanded, cx))
        .when(expanded, |s| s.child(body))
}

pub(super) fn group_heading(
    g: &WorkspaceScreen,
    label: &'static str,
    summary: impl Into<SharedString>,
    expanded: bool,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    Collapsible::new(label, label, expanded)
        .on_change(cx.listener(move |g, open: &bool, _, cx| {
            g.set_expanded(label, *open);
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

fn plans(g: &WorkspaceScreen, selected: Option<&str>, cx: &mut Context<WorkspaceScreen>) -> Div {
    let local = &g.sidebar.branches.read(cx).local;
    let selected = selected.or_else(|| local[&g.branch].plan.map(|plan| plan.name));
    let t = g.theme;
    let item = |name: &'static str, detail: String, icon: Icon, color| {
        choice(
            name,
            Item::compact(name, icon, color).description(detail),
            selected,
            t,
            cx,
        )
        .pl(px(CHILD_PADDING))
    };
    let active = local
        .iter()
        .filter(|&(&id, _)| g.standalone() || id == g.branch)
        .filter_map(|(&id, branch)| branch.plan.map(|plan| (id, plan)))
        .map(|(id, plan)| {
            let (name, detail, icon, color) =
                plan.row(g.session_for(id).plan.open_questions(plan), t);
            item(name, detail, icon, color)
        })
        .collect::<Vec<_>>();
    let drafts = g.sidebar.plan_drafts;
    let archived = g.sidebar.archived_plans;
    let draft_rows = stack().children(
        drafts
            .iter()
            .map(|&(name, detail)| item(name, detail.into(), Icon::Pencil, t.muted_foreground)),
    );
    let archived_rows = stack().children(archived.iter().map(|&(name, date)| {
        let item = Item::compact(name, Icon::CheckCircle, t.chart[2]).action(meta(date, t));
        choice(name, item, selected, t, cx)
            .pl(px(CHILD_PADDING))
            .h(px(26.))
            .aria_description(date)
    }));
    stack()
        .gap(px(8.))
        .child(
            choice(
                "New plan",
                Item::compact("New plan", Icon::Plus, t.blue()),
                selected,
                t,
                cx,
            )
            .h(px(26.))
            .aria_description("Start a plan"),
        )
        .when(!active.is_empty(), |s| {
            s.child(section(
                g,
                "Needs input",
                active.len().to_string(),
                true,
                stack().children(active),
                cx,
            ))
        })
        .when(!drafts.is_empty(), |s| {
            s.child(section(
                g,
                "Drafts",
                drafts.len().to_string(),
                true,
                draft_rows,
                cx,
            ))
        })
        .when(!archived.is_empty(), |s| {
            s.child(section(
                g,
                "Archived",
                archived.len().to_string(),
                true,
                archived_rows,
                cx,
            ))
        })
}

fn changes(
    g: &WorkspaceScreen,
    selected: Option<&str>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let branch = branches::current(g, cx);
    let selected = selected.or_else(|| branch.review.first().map(|&(name, _)| name));
    let mut file =
        |name: &'static str, status: SharedString, detail: SharedString, icon: Icon, color| {
            let item = Item::compact(name, icon, color).action(meta(status, t));
            let trigger = choice(name, item, selected, t, cx)
                .aria_description(detail.clone())
                .pl(px(CHILD_PADDING));
            Tooltip::new(name, trigger, detail).render(t, window, cx)
        };
    let complete = branch.completed.map(|(name, detail)| {
        file(
            name,
            "Updated".into(),
            detail.into(),
            Icon::CheckCircle,
            t.chart[2],
        )
    });
    let current = stack().children(branch.review.iter().map(|&(name, detail)| {
        file(
            name,
            "Updated".into(),
            detail.into(),
            Icon::GitDiff,
            t.blue(),
        )
    }));
    let waiting = stack().children(branch.waiting.iter().map(|&(name, dependency)| {
        file(
            name,
            format!("← {dependency}").into(),
            format!("Waiting for {dependency}").into(),
            Icon::Clock,
            t.chart[4],
        )
    }));
    let body = stack().gap(px(8.)).when_some(complete, |s, completed| {
        s.child(section(
            g,
            "Iteration 1",
            "Complete",
            branch.review.is_empty(),
            completed,
            cx,
        ))
    });
    if branch.review.is_empty() {
        return body.when(branch.completed.is_none(), |s| {
            s.child(meta("No changes to review", t).p_2())
        });
    }
    body.child(section(
        g,
        "Iteration 2",
        "Awaiting approval",
        true,
        current,
        cx,
    ))
    .when(!branch.waiting.is_empty(), |s| {
        s.child(section(
            g,
            "Waiting to refresh",
            branch.waiting.len().to_string(),
            true,
            waiting,
            cx,
        ))
    })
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
        .on_click(cx.listener(move |g, _, _, cx| select(g, name, cx)))
}
