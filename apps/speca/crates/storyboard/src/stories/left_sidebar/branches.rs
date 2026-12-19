use std::collections::{BTreeMap, HashSet};

use super::{Gallery, WORKSPACE};
use crate::stories::{agentic_chat::workspace, window_layout};
use components::{Icon, Theme, Tree, TreeItem};
use gpui::{Context, Div, Entity, Hsla, ScrollHandle, SharedString, Stateful, Window, prelude::*};

const SAVED_CARTS: usize = 1;
pub(super) const MAIN: usize = 3;

#[derive(Default)]
struct BranchTree {
    scroll: ScrollHandle,
    selected: Option<SharedString>,
    collapsed: HashSet<usize>,
    closed_refreshes: HashSet<(usize, &'static str)>,
}

#[derive(Clone, Copy)]
pub(super) enum Plan {
    Questions(&'static str, usize),
    Ready(&'static str),
}

impl Plan {
    pub(super) fn row(self, t: Theme) -> (&'static str, String, Icon, Hsla) {
        match self {
            Self::Questions(name, n) => (
                name,
                format!("{n} open questions"),
                Icon::ChatCircle,
                t.chart[4],
            ),
            Self::Ready(name) => (name, "Ready for review".into(), Icon::FileText, t.blue()),
        }
    }
}

type Refresh = (&'static str, &'static str);

#[derive(Clone, Default)]
pub(super) struct Branch {
    pub(super) name: SharedString,
    pub(super) active: bool,
    tabs: &'static [&'static str],
    pub(super) plan: Option<Plan>,
    pub(super) review: &'static [Refresh],
    pub(super) completed: Option<Refresh>,
}

impl Branch {
    pub(super) fn new(name: impl Into<SharedString>, active: bool) -> Self {
        Self {
            name: name.into(),
            active,
            ..Self::default()
        }
    }
}

// Never reuse a scope. Tabs, conversations and commits are keyed by this ID.
pub(super) struct Branches {
    pub(super) local: BTreeMap<usize, Branch>,
    next_id: usize,
    pub(super) inspecting: Option<usize>,
}

impl Branches {
    pub(super) fn add(&mut self, branch: Branch) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.local.insert(id, branch);
        id
    }
}

impl Default for Branches {
    fn default() -> Self {
        let samples = [
            Branch {
                tabs: &["Design/Payment form", "Product/Checkout", "Design/Receipt"],
                plan: Some(Plan::Ready("Guest checkout")),
                review: &[
                    ("Payment form", "Guest payment fields"),
                    ("Cart drawer", "Guest checkout link"),
                ],
                completed: Some(("Checkout", "Guest orders approved")),
                ..Branch::new("guest-checkout", true)
            },
            Branch {
                tabs: &["Product/Cart", "Design/Cart drawer"],
                plan: Some(Plan::Questions("Save a cart", 2)),
                ..Branch::new("saved-carts", true)
            },
            Branch {
                tabs: &["Product/Emails/Order emails", "Product/Orders"],
                completed: Some(("Order emails", "Added the order summary")),
                ..Branch::new("order-emails", true)
            },
            Branch::new("main", false),
            Branch::new("delivery-estimates", false),
        ];
        Self {
            next_id: samples.len(),
            local: samples.into_iter().enumerate().collect(),
            inspecting: None,
        }
    }
}

pub(super) fn list(g: &Gallery, cx: &mut Context<Gallery>) -> Entity<Branches> {
    g.story.state_in::<Branches>(0, cx)
}

pub(super) fn current(g: &Gallery, cx: &mut Context<Gallery>) -> Branch {
    list(g, cx).read(cx).local[&g.story.scope()].clone()
}

pub(in crate::stories) fn tabs(g: &Gallery, cx: &mut Context<Gallery>) -> &'static [&'static str] {
    current(g, cx).tabs
}

enum Update {
    Reply(workspace::Reply),
    Plan(Plan),
    Review(&'static str),
    Completed(&'static str),
}

impl Update {
    fn complete(&self) -> bool {
        match self {
            Self::Reply(reply) => reply.complete,
            Self::Completed(_) => true,
            Self::Plan(_) | Self::Review(_) => false,
        }
    }

    fn pending(&self) -> bool {
        !self.complete() || matches!(self, Self::Reply(reply) if reply.unread)
    }

    fn row(
        self,
        index: usize,
        branch: SharedString,
        tree: &BranchTree,
        t: Theme,
        cx: &Context<Gallery>,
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
            Self::Plan(Plan::Questions(name, n)) => {
                (*name, format!("{n} questions"), Icon::Pencil, t.chart[4])
            }
            Self::Plan(Plan::Ready(name)) => (*name, "Plan ready".into(), Icon::Pencil, t.blue()),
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
        let row = TreeItem::new(id.clone(), name.to_owned(), 1)
            .detail(status)
            .icon(icon, tint)
            .selected(tree.selected.as_ref() == Some(&id))
            .on_activate(cx.listener(move |g, _, _, cx| {
                if let Some(conversation) = reply
                    && g.story.definition.name != WORKSPACE.name
                {
                    switch(g, index, cx);
                    workspace::show_reply(g, conversation, cx);
                } else {
                    g.story.state_in::<BranchTree>(0, cx).update(cx, |tree, _| {
                        tree.selected = Some(selection.clone());
                    });
                    cx.notify();
                }
            }));
        if !self.complete() {
            return row;
        }
        let title = name.to_owned();
        row.on_close(cx.listener(move |g, _, _, cx| {
            if let Some(conversation) = reply
                && !workspace::close_reply(g, index, conversation, cx)
            {
                return;
            }
            g.story.state_in::<BranchTree>(0, cx).update(cx, |tree, _| {
                if let Self::Completed(name) = self {
                    tree.closed_refreshes.insert((index, name));
                }
                if tree.selected.as_ref() == Some(&id) {
                    tree.selected = None;
                }
            });
            g.story.log(format!("Closed {title} on {branch}"));
            cx.notify();
        }))
    }
}

pub(super) fn switch(g: &mut Gallery, index: usize, cx: &mut Context<Gallery>) {
    let branches = list(g, cx);
    let branch = &branches.read(cx).local[&index];
    if !branch.active {
        let name = branch.name.clone();
        branches.update(cx, |branches, _| branches.inspecting = Some(index));
        g.story.log(format!("Inspecting {name}"));
    } else {
        g.story.log(format!("Selected {}", branch.name));
        select_workspace(g, index, cx);
    }
    cx.notify();
}

fn select_workspace(g: &mut Gallery, index: usize, cx: &mut Context<Gallery>) {
    list(g, cx).update(cx, |branches, _| branches.inspecting = None);
    g.story
        .state_in::<BranchTree>(0, cx)
        .update(cx, |tree, _| tree.selected = None);
    g.story.set_scope(index);
}

pub(super) fn close(g: &mut Gallery, index: usize, cx: &mut Context<Gallery>) {
    if g.story.scope() == index {
        select_workspace(g, MAIN, cx);
    }
    window_layout::clear_tabs(g, index, cx);
    list(g, cx).update(cx, |branches, _| {
        let branch = branches.local.get_mut(&index).unwrap();
        branch.active = false;
        branch.tabs = &[];
        branch.plan = None;
        branch.review = &[];
    });
}

pub(super) fn selector(
    g: &Gallery,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let t = g.theme;
    // Keep the branch list in place while the workspace beneath it changes.
    let state = g.story.state_in::<BranchTree>(0, cx);
    let branches = list(g, cx);
    let mut items = Vec::new();
    if branches.read(cx).local.contains_key(&SAVED_CARTS) {
        workspace::seed_reply(g, SAVED_CARTS, cx);
    }
    let tree = state.read(cx);
    for (&index, branch) in branches.read(cx).local.iter().filter(|(_, b)| b.active) {
        let name = &branch.name;
        let selected = index == g.story.scope();
        let mut updates = Vec::new();
        updates.extend(
            workspace::replies(g, index, cx)
                .into_iter()
                .map(Update::Reply),
        );
        updates.extend(branch.plan.map(Update::Plan));
        updates.extend(branch.review.iter().map(|&(name, _)| Update::Review(name)));
        if let Some((name, _)) = branch.completed
            && !tree.closed_refreshes.contains(&(index, name))
        {
            updates.push(Update::Completed(name));
        }
        let pending = updates.iter().filter(|update| update.pending()).count();

        let expanded = !tree.collapsed.contains(&index);
        let mut row = TreeItem::new(format!("branch-{name}"), name.clone(), 0)
            .icon(
                Icon::Branch,
                if selected {
                    t.blue()
                } else {
                    t.muted_foreground
                },
            )
            .selected(selected && tree.selected.is_none())
            .on_activate(cx.listener(move |g, _, _, cx| switch(g, index, cx)));
        if !updates.is_empty() {
            row = row.branch(
                expanded,
                cx.listener(move |g, _, _, cx| {
                    g.story.state_in::<BranchTree>(0, cx).update(cx, |tree, _| {
                        if !tree.collapsed.remove(&index) {
                            tree.collapsed.insert(index);
                        }
                        tree.selected = None;
                    });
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
                    .map(|update| update.row(index, name.clone(), tree, t, cx)),
            );
        }
    }
    Tree::new("active-branches", &tree.scroll, items)
        .render(t, window, cx)
        .debug_selector(|| "active-branches".into())
}
