mod actions;
mod commit;
mod history;
mod local_branches;

pub use actions::MergeBranch;
pub(super) use actions::Pending;
pub(super) use commit::commit_panel;
pub use commit::{CommitFile, CommitFiles, CommitForm, commit_layout};
pub use history::{History, HistoryEntry, HistoryFile};
pub use local_branches::{BranchList, BranchNotice, LocalBranch, NewBranch, branch_layout};
pub(super) use local_branches::{Draft, branch_panel};

use std::collections::{HashMap, HashSet};

use super::{PANEL_INSET, WorkspaceScreen, branches, meta, stack};
use components::{Theme, TreeItem};
use gpui::{Div, FontWeight, Stateful, Window, prelude::*, px};

#[derive(Default)]
pub(super) struct State {
    message: String,
    missing_message: bool,
    collapsed: HashSet<(bool, &'static str)>,
    // Each open commit owns the paths collapsed in its file tree.
    expanded_commits: HashMap<usize, HashSet<&'static str>>,
    selected: Option<Selection>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    File(&'static str),
    Commit(usize),
}

fn heading(
    label: &'static str,
    expanded: bool,
    toggle: impl Fn(&gpui::Modifiers, &mut Window, &mut gpui::App) + 'static,
    t: Theme,
) -> Stateful<Div> {
    TreeItem::new(label, label, 0)
        .branch(expanded, toggle)
        .render_row(t)
        .h(px(25.))
        .pr_1()
        .font_weight(FontWeight::MEDIUM)
}
