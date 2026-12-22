use std::collections::HashSet;

use super::WorkspaceScreen;
use crate::{
    models::branches::{Branch, Plan},
    views::{agentic_chat::workspace, window_layout},
};
use components::{Icon, Theme, Tree, TreeItem};
use gpui::{Context, Div, Hsla, ScrollHandle, SharedString, Stateful, Window, prelude::*};

#[derive(Default)]
pub(super) struct BranchTree {
    scroll: ScrollHandle,
    selected: Option<SharedString>,
    collapsed: HashSet<usize>,
    closed_refreshes: HashSet<(usize, &'static str)>,
}

impl Plan {
    pub(super) fn row(self, open: usize, t: Theme) -> (&'static str, String, Icon, Hsla) {
        if open == 0 {
            (
                self.name,
                "Ready for review".into(),
                Icon::FileText,
                t.blue(),
            )
        } else {
            (
                self.name,
                if open == 1 {
                    "1 open question".into()
                } else {
                    format!("{open} open questions")
                },
                Icon::ChatCircle,
                t.chart[4],
            )
        }
    }
}

pub(super) fn current(g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> Branch {
    g.sidebar.branches.read(cx).local[&g.branch].clone()
}

pub(super) fn tabs(g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> &'static [&'static str] {
    current(g, cx).tabs
}

enum Update {
    Reply(workspace::Reply),
    Plan(Plan, usize),
    Review(&'static str),
    Completed(&'static str),
}

impl Update {
    fn complete(&self) -> bool {
        match self {
            Self::Reply(reply) => reply.complete,
            Self::Completed(_) => true,
            Self::Plan(..) | Self::Review(_) => false,
        }
    }

    fn pending(&self) -> bool {
        !self.complete() || matches!(self, Self::Reply(reply) if reply.unread)
    }

    fn row(
        self,
        index: usize,
        branch: &str,
        tree: &BranchTree,
        viewing_plan: bool,
        t: Theme,
        cx: &Context<WorkspaceScreen>,
    ) -> TreeItem {
        let (name, status, icon, tint) = match &self {
            Self::Reply(reply) => (
                reply.title.as_str(),
                reply.status.into(),
                Icon::Chat,
                if reply.unread {
                    t.blue()
                } else {
                    t.muted_foreground
                },
            ),
            Self::Plan(plan, open) => {
                let (status, tint) = match open {
                    0 => ("Plan ready".into(), t.blue()),
                    1 => ("1 question".into(), t.chart[4]),
                    _ => (format!("{open} questions"), t.chart[4]),
                };
                (plan.name, status, Icon::Pencil, tint)
            }
            Self::Review(name) => (
                *name,
                "Review refresh".into(),
                Icon::ArrowClockwise,
                t.chart[4],
            ),
            Self::Completed(name) => (*name, "Refreshed".into(), Icon::CheckCircle, t.chart[2]),
        };
        let reply = match &self {
            Self::Reply(reply) => Some(reply.conversation),
            _ => None,
        };
        let id: SharedString = match reply {
            Some(conversation) => format!("reply-{branch}-{conversation}"),
            None => format!("update-{branch}-{name}"),
        }
        .into();
        let selection = id.clone();
        let plan = matches!(self, Self::Plan(..));
        let row = TreeItem::new(id.clone(), name.to_owned(), 1)
            .detail(status)
            .icon(icon, tint)
            .selected(tree.selected.as_ref() == Some(&id) || (plan && viewing_plan))
            .on_activate(cx.listener(move |g, _, _, cx| {
                if plan && !g.standalone() {
                    switch(g, index, cx);
                    window_layout::open_plan(g, cx);
                } else if let Some(conversation) = reply
                    && !g.standalone()
                {
                    switch(g, index, cx);
                    workspace::show_reply(g, conversation, cx);
                } else {
                    g.sidebar.tree.selected = Some(selection.clone());
                    cx.notify();
                }
            }));
        if !self.complete() {
            return row;
        }
        row.on_close(cx.listener(move |g, _, _, cx| {
            if let Some(conversation) = reply
                && !workspace::close_reply(g, index, conversation, cx)
            {
                return;
            }
            let tree = &mut g.sidebar.tree;
            if let Self::Completed(name) = self {
                tree.closed_refreshes.insert((index, name));
            }
            if tree.selected.as_ref() == Some(&id) {
                tree.selected = None;
            }
            cx.notify();
        }))
    }
}

pub(super) fn switch(g: &mut WorkspaceScreen, index: usize, cx: &mut Context<WorkspaceScreen>) {
    if g.sidebar.branches.read(cx).local[&index].active {
        select_workspace(g, index);
    } else {
        g.sidebar.inspecting = Some(index);
    }
    cx.notify();
}

fn select_workspace(g: &mut WorkspaceScreen, index: usize) {
    g.sidebar.inspecting = None;
    g.sidebar.tree.selected = None;
    g.branch = index;
}

pub(super) fn close(g: &mut WorkspaceScreen, index: usize, cx: &mut Context<WorkspaceScreen>) {
    if g.branch == index {
        select_workspace(g, g.sidebar.branches.read(cx).primary);
    }
    window_layout::clear_tabs(g, index, cx);
    g.sidebar.branches.update(cx, |branches, _| {
        let branch = branches.local.get_mut(&index).unwrap();
        branch.active = false;
        branch.tabs = &[];
        branch.plan = None;
        branch.review = &[];
        branch.waiting = &[];
    });
}

pub(super) fn selector(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let branches = g.sidebar.branches.read(cx);
    let mut items = Vec::new();
    let tree = &g.sidebar.tree;
    for (&index, branch) in branches.local.iter().filter(|(_, b)| b.active) {
        let name = &branch.name;
        let selected = index == g.branch;
        let mut updates = Vec::new();
        updates.extend(
            workspace::replies(g, index, cx)
                .into_iter()
                .map(Update::Reply),
        );
        updates.extend(
            branch
                .plan
                .map(|plan| Update::Plan(plan, g.session_for(index).plan.open_questions(plan))),
        );
        updates.extend(branch.review.iter().map(|&(name, _)| Update::Review(name)));
        if let Some((name, _)) = branch.completed
            && !tree.closed_refreshes.contains(&(index, name))
        {
            updates.push(Update::Completed(name));
        }
        let pending = updates.iter().filter(|update| update.pending()).count();

        let expanded = !tree.collapsed.contains(&index);
        let viewing_plan = selected
            && expanded
            && tree.selected.is_none()
            && window_layout::plan_is_current(g, cx);
        let mut row = TreeItem::new(format!("branch-{name}"), name.clone(), 0)
            .icon(
                Icon::Branch,
                if selected {
                    t.blue()
                } else {
                    t.muted_foreground
                },
            )
            .selected(selected && tree.selected.is_none() && !viewing_plan)
            .on_activate(cx.listener(move |g, _, _, cx| switch(g, index, cx)));
        if !updates.is_empty() {
            row = row.branch(
                expanded,
                cx.listener(move |g, _, _, cx| {
                    let tree = &mut g.sidebar.tree;
                    if !tree.collapsed.remove(&index) {
                        tree.collapsed.insert(index);
                    }
                    tree.selected = None;
                    cx.notify();
                }),
            );
            if !expanded && pending > 0 {
                row = row.detail(format!("{pending} pending"));
            }
        }
        items.push(row);
        if expanded {
            items.extend(
                updates
                    .into_iter()
                    .map(|update| update.row(index, name, tree, viewing_plan, t, cx)),
            );
        }
    }
    Tree::new("active-branches", &tree.scroll, items)
        .render(t, window, cx)
        .debug_selector(|| "active-branches".into())
}
