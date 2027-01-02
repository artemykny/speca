use super::{BRANCH, Host, PAYMENT_PATH, placeholder};
use app::{
    entities::kind_icon,
    views::{
        Activity,
        left_sidebar::{
            self as sidebar, BranchError, BranchList, BranchNotice, CommitFile, CommitFiles,
            CommitForm, History, HistoryEntry, HistoryFile, LocalBranch, MergeBranch, NewBranch,
        },
    },
};
use components::{Icon, Select, Theme};
use gpui::{AnyElement, App, Context, Div, Pixels, Window, container_query, div, prelude::*, px};

fn changes(t: Theme, empty: bool) -> CommitFiles {
    if empty {
        return CommitFiles::default();
    }
    let file = |path, kind, staged, new_file| CommitFile {
        path,
        icon: kind_icon(kind, t),
        staged,
        new_file,
    };
    CommitFiles {
        files: vec![
            file("Product/Checkout", "Feature", true, false),
            file("Product/Cart", "Feature", false, false),
            file("Product/Orders", "Feature", false, false),
            file(PAYMENT_PATH, "Screen", false, true),
        ],
        ..Default::default()
    }
}

pub fn commit_files<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let mut files = changes(t, host.case() == 2);
    if host.case() == 1 {
        files.collapsed.insert((true, "Staged Changes"));
        files.collapsed.insert((false, "Changes"));
    }
    sidebar::navigation(Activity::Commit, files.render(t, window, cx), t)
}

pub fn commit<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let invalid = host.case() == 1;
    let form = CommitForm {
        message: if invalid {
            String::new()
        } else {
            "Allow guest orders".into()
        },
        invalid,
        enabled: true,
        staged: true,
    }
    .render(t, window, cx);
    let files = if host.structure() {
        placeholder("Commit files", Icon::GitDiff, t).h(px(226.))
    } else {
        changes(t, false).render(t, window, cx)
    };
    sidebar::navigation(
        Activity::Commit,
        sidebar::commit_layout(Some(form), files),
        t,
    )
}

fn history_list(open: bool, width: Pixels, t: Theme, window: &mut Window, cx: &mut App) -> Div {
    let entry = |subject: &'static str, byline, hash, file_count| HistoryEntry {
        subject: subject.into(),
        byline,
        short_id: Some(hash),
        file_count,
        selected: false,
        files: None,
    };
    let latest = HistoryEntry {
        selected: open,
        files: open.then(|| {
            vec![
                HistoryFile {
                    path: "Product",
                    icon: (Icon::Folder, t.chart[1]),
                    expanded: Some(true),
                },
                HistoryFile {
                    path: "Product/Checkout",
                    icon: kind_icon("Feature", t),
                    expanded: None,
                },
                HistoryFile {
                    path: "Product/Orders",
                    icon: kind_icon("Feature", t),
                    expanded: None,
                },
            ]
        }),
        ..entry("Allow guest orders", "You · 24 min ago", "85fc1db", 2)
    };
    History {
        branch: BRANCH.into(),
        expanded: true,
        entries: vec![
            entry("Define checkout", "Sam Lee · 12 days ago", "26e871c", 1),
            entry(
                "Add the cart drawer",
                "Maya Chen · 9 days ago",
                "c77ab05",
                2,
            ),
            entry("Validate payment fields", "You · 6 days ago", "41b8e3f", 1),
            entry("Add receipts", "Sam Lee · 3 days ago", "0b15ef3", 2),
            entry("Show cart totals", "Maya Chen · Yesterday", "62de570", 2),
            latest,
        ],
    }
    .render(width, t, window, cx)
}

pub fn history<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let open = host.case() == 1;
    sidebar::navigation(
        Activity::Branches,
        container_query(move |size, window, cx| {
            sidebar::branch_layout(None, history_list(open, size.width, t, window, cx))
        }),
        t,
    )
}

pub fn branches<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let expanded = host.case() == 0;
    let structure = host.structure();
    sidebar::navigation(
        Activity::Branches,
        container_query(move |size, window, cx| {
            let local = BranchList {
                primary_selected: false,
                no_commits: false,
                expanded,
                rows: [
                    BRANCH,
                    "saved-carts",
                    "order-emails",
                    "main",
                    "delivery-estimates",
                ]
                .into_iter()
                .map(|name| {
                    LocalBranch {
                        name: name.into(),
                        current: name == BRANCH,
                        primary: name == "main",
                        active: !matches!(name, "main" | "delivery-estimates"),
                    }
                    .render(size.width, t, window, cx)
                })
                .collect(),
            }
            .render(size.width, t, window, cx);
            let history = if structure {
                placeholder("Commit history", Icon::GitCommit, t).h(px(165.))
            } else {
                history_list(false, size.width, t, window, cx)
            };
            sidebar::branch_layout(Some(local), history)
        }),
        t,
    )
}

pub fn new_branch<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let invalid = host.case() == 1;
    let mut new_branch = NewBranch::new(
        if invalid { "main" } else { "checkout/taxes" },
        [BRANCH, "main"],
        0,
        Some("85fc1db · Allow guest orders".into()),
    );
    new_branch.error = invalid.then_some("This branch already exists.");
    new_branch
        .dialog(t, window, cx)
        .inline()
        .render(t, window, cx)
}

pub fn merge<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let form = MergeBranch {
        name: BRANCH,
        summary: "1 commit to merge. Merging will deactivate “guest-checkout”.".into(),
        dirty: false,
        disabled: false,
    };
    let dialog = if host.case() == 1 {
        form.error("merge-failed", "main", "Wait for the Git lock to clear.", t)
    } else {
        form.choose(
            Select::new("merge-target", ["main", "saved-carts"]).selected(0),
            t,
            window,
            cx,
        )
    };
    dialog.inline().render(t, window, cx)
}

pub fn branch_error<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let error = if host.case() == 1 {
        BranchError::Removal {
            merged_into: Some("main".into()),
            reason: "Close the other app using its worktree.",
        }
    } else {
        BranchError::Activation("Couldn’t restore your changes. They’re still in the stash.")
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(BranchNotice::new(BRANCH, &error).surface(t))
        .into_any_element()
}
