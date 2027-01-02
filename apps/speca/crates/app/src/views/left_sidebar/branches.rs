use std::collections::HashSet;

use super::WorkspaceScreen;
use crate::{
    models::{branches::Branch, inspector::refresh::Phase},
    views::{agentic_chat::workspace, window_layout},
};
use components::{Icon, Theme, Tree, TreeItem};
use gpui::{App, Context, Div, ScrollHandle, SharedString, Stateful, Window, prelude::*};

#[derive(Default)]
pub(super) struct BranchTree {
    scroll: ScrollHandle,
    selected: Option<SharedString>,
    collapsed: HashSet<usize>,
    closed_refreshes: HashSet<(usize, &'static str)>,
}

pub(super) fn current(g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> Branch {
    g.sidebar.branches.read(cx).local[&g.branch].clone()
}

enum Update {
    Reply(workspace::Reply),
    Refresh(&'static str, Phase),
    Review(&'static str),
    Completed(&'static str),
}

impl Update {
    fn complete(&self) -> bool {
        match self {
            Self::Reply(reply) => reply.complete,
            Self::Refresh(_, phase) => *phase == Phase::Approved,
            Self::Completed(_) => true,
            Self::Review(_) => false,
        }
    }

    fn pending(&self) -> bool {
        !self.complete() || matches!(self, Self::Reply(reply) if reply.unread)
    }

    fn item(&self, branch: &str, t: Theme) -> (SharedString, TreeItem) {
        let (name, status, icon, tint) = match self {
            Self::Reply(reply) => (
                reply.title.as_str(),
                reply.status,
                Icon::Chat,
                if reply.unread {
                    t.blue()
                } else {
                    t.muted_foreground
                },
            ),
            Self::Review(name) => (*name, "Review refresh", Icon::ArrowClockwise, t.chart[4]),
            Self::Refresh(name, phase) => {
                let (status, icon, tint) = phase.indicator(t);
                (*name, status, icon, tint)
            }
            Self::Completed(name) => (*name, "Refreshed", Icon::CheckCircle, t.chart[2]),
        };
        let id: SharedString = match self {
            Self::Reply(reply) => format!("reply-{branch}-{}", reply.conversation),
            _ => format!("update-{branch}-{name}"),
        }
        .into();
        let label = match self {
            Self::Refresh(name, _) => crate::entities::file_name(name),
            _ => name,
        };
        let item = TreeItem::new(id.clone(), label.to_owned(), 1)
            .detail(status)
            .icon(icon, tint);
        (id, item)
    }

    fn row(
        self,
        index: usize,
        branch: &str,
        tree: &BranchTree,
        t: Theme,
        cx: &Context<WorkspaceScreen>,
    ) -> TreeItem {
        let (id, item) = self.item(branch, t);
        let selection = id.clone();
        let (reply, live) = match &self {
            Self::Reply(reply) => (Some(reply.conversation), None),
            Self::Refresh(name, _) => (None, Some(*name)),
            _ => (None, None),
        };
        let row = item
            .selected(tree.selected.as_ref() == Some(&id))
            .on_activate(cx.listener(move |g, _, _, cx| {
                if let Some(conversation) = reply {
                    switch(g, index, cx);
                    workspace::show_reply(g, conversation, cx);
                } else if let Some(name) = live {
                    switch(g, index, cx);
                    window_layout::open_review(g, name, cx);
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
            if let Self::Refresh(name, _) = self {
                g.session_for(index).inspector.update(cx, |model, _| {
                    model.refreshes.get_mut(name).unwrap().dismissed = true;
                });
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
    g.sidebar.tree.selected = None;
    g.branch = index;
    cx.notify();
}

pub(super) fn can_activate(g: &WorkspaceScreen, index: usize, cx: &App) -> bool {
    let branches = g.sidebar.branches.read(cx);
    let repo = g.session_for(index).sidebar.repository.read(cx);
    index != branches.primary && !branches.local[&index].active && !repo.history.is_empty()
}

pub(super) fn activate(g: &mut WorkspaceScreen, index: usize, cx: &mut Context<WorkspaceScreen>) {
    if !can_activate(g, index, cx) {
        return;
    }
    g.sidebar.branches.update(cx, |branches, _| {
        let branch = branches.local.get_mut(&index).unwrap();
        branch.error = None;
        branch.active = true;
    });
    switch(g, index, cx);
}

pub(super) fn close(
    g: &mut WorkspaceScreen,
    index: usize,
    cx: &mut Context<WorkspaceScreen>,
) -> Result<(), &'static str> {
    let sidebar = &mut g.session_for_mut(index).sidebar;
    sidebar
        .repository
        .update(cx, |repo, _| repo.remove_worktree())?;
    sidebar.version_control = Default::default();
    if g.branch == index {
        switch(g, g.sidebar.branches.read(cx).primary, cx);
    }
    window_layout::clear_tabs(g, index, cx);
    g.session_for_mut(index).type_editor = Default::default();
    let session = g.session_for(index);
    session
        .editor
        .update(cx, |state, _| *state = Default::default());
    session
        .inspector
        .update(cx, |model, _| model.discard_edits());
    g.sidebar.branches.update(cx, |branches, _| {
        let branch = branches.local.get_mut(&index).unwrap();
        branch.active = false;
        branch.error = None;
        branch.tabs = &[];
        branch.review = &[];
        branch.waiting = &[];
    });
    Ok(())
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
        let model = g.session_for(index).inspector.read(cx);
        for (&name, refresh) in &model.refreshes {
            if !refresh.dismissed && refresh.phase != Phase::Ready {
                updates.push(Update::Refresh(name, refresh.phase));
            }
        }
        updates.extend(
            branch
                .review
                .iter()
                .filter(|(name, _)| model.refresh_phase(name).is_none())
                .map(|&(name, _)| Update::Review(name)),
        );
        if let Some((name, _)) = branch.completed
            && model.refresh_phase(name).is_none()
            && !tree.closed_refreshes.contains(&(index, name))
        {
            updates.push(Update::Completed(name));
        }
        let pending = updates.iter().filter(|update| update.pending()).count();

        let expanded = !tree.collapsed.contains(&index);
        let mut row = active_item(name.clone(), selected, t)
            .selected(selected && tree.selected.is_none())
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
                    .map(|update| update.row(index, name, tree, t, cx)),
            );
        }
    }
    active_branches(items, &tree.scroll, t, window, cx)
}

pub fn active_item(name: impl Into<SharedString>, current: bool, t: Theme) -> TreeItem {
    let name = name.into();
    TreeItem::new(format!("branch-{name}"), name, 0)
        .icon(
            Icon::Branch,
            if current {
                t.blue()
            } else {
                t.muted_foreground
            },
        )
        .selected(current)
}

pub fn update_item(branch: &str, name: &'static str, complete: bool, t: Theme) -> TreeItem {
    let update = if complete {
        Update::Completed(name)
    } else {
        Update::Review(name)
    };
    let (_, item) = update.item(branch, t);
    if complete {
        item.on_close(|_, _, _| {})
    } else {
        item
    }
}

pub fn active_branches(
    items: Vec<TreeItem>,
    scroll: &ScrollHandle,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    Tree::new("active-branches", scroll, items)
        .render(t, window, cx)
        .aria_label("Active branches")
        .debug_selector(|| "active-branches".into())
}
