use std::collections::HashSet;

use super::{Gallery, WORKSPACE};
use crate::stories::agentic_chat::workspace;
use components::{Icon, Theme, Tree, TreeItem};
use gpui::{
    Context, Div, Hsla, ScrollHandle, SharedString, Stateful, Window, prelude::*, relative,
};

const SAVED_CARTS: usize = 1;

#[derive(Default)]
struct BranchTree {
    scroll: ScrollHandle,
    selected: Option<SharedString>,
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

pub(super) struct Branch {
    name: &'static str,
    tabs: &'static [&'static str],
    pub(super) plan: Option<Plan>,
    pub(super) review: &'static [Refresh],
    pub(super) completed: Option<Refresh>,
}

// Only branches with an active worktree participate in the workspace switcher.
pub(super) const ACTIVE: &[Branch] = &[
    Branch {
        name: "guest-checkout",
        tabs: &["Design/Payment form", "Product/Checkout", "Design/Receipt"],
        plan: Some(Plan::Ready("Guest checkout")),
        review: &[
            ("Payment form", "Guest payment fields"),
            ("Cart drawer", "Guest checkout link"),
        ],
        completed: Some(("Checkout", "Guest orders approved")),
    },
    Branch {
        name: "saved-carts",
        tabs: &["Product/Cart", "Design/Cart drawer"],
        plan: Some(Plan::Questions("Save a cart", 2)),
        review: &[],
        completed: None,
    },
    Branch {
        name: "order-emails",
        tabs: &["Product/Emails/Order emails", "Product/Orders"],
        plan: None,
        review: &[],
        completed: Some(("Order emails", "Added the order summary")),
    },
];

pub(super) fn current(g: &Gallery) -> &'static Branch {
    &ACTIVE[g.story.scope()]
}

pub(in crate::stories) fn tabs(g: &Gallery) -> &'static [&'static str] {
    current(g).tabs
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

    fn row(self, index: usize, tree: &BranchTree, t: Theme, cx: &Context<Gallery>) -> TreeItem {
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
        let branch = ACTIVE[index].name;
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

fn switch(g: &mut Gallery, index: usize, cx: &mut Context<Gallery>) {
    g.story
        .state_in::<BranchTree>(0, cx)
        .update(cx, |tree, _| tree.selected = None);
    g.story.set_scope(index);
    g.story.log(format!("Selected {}", current(g).name));
    cx.notify();
}

pub(super) fn selector(
    g: &Gallery,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let t = g.theme;
    workspace::seed_reply(g, SAVED_CARTS, cx);
    // Keep the branch list in place while the workspace beneath it changes.
    let state = g.story.state_in::<BranchTree>(0, cx);
    let tree = state.read(cx);
    let mut items = Vec::new();
    for (index, branch) in ACTIVE.iter().enumerate() {
        let name = branch.name;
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

        let expanded = g.story.value_or(name, 1) != 0;
        let mut row = TreeItem::new(format!("branch-{name}"), name, 0)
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
                    g.story.set(name, (!expanded).into());
                    g.story
                        .state_in::<BranchTree>(0, cx)
                        .update(cx, |tree, _| tree.selected = None);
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
                    .map(|update| update.row(index, tree, t, cx)),
            );
        }
    }
    Tree::new("active-branches", &tree.scroll, items)
        .render(t, window, cx)
        .debug_selector(|| "active-branches".into())
        .aria_label("Active branches")
        .flex_none()
        .max_h(relative(0.48))
        .border_b_1()
        .border_color(t.border.opacity(0.65))
}
