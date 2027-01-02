use super::super::window_layout;
use super::{BRANCH, Host, PAYMENT_PATH, placeholder};
use app::{
    entities::kind_icon,
    views::{
        Activity,
        left_sidebar::{
            self as sidebar, BranchError, BranchList, BranchNotice, CommitFile, CommitFiles,
            CommitForm, History, HistoryEntry, HistoryFile, LocalBranch, MergeBranch, NewBranch,
        },
        window_layout::{TabBar, WindowLayout},
    },
};
use components::{ContextMenu, DropdownMenuSize, Icon, MenuItem, Select, Theme};
use gpui::{AnyElement, App, Context, Div, Window, container_query, deferred, div, prelude::*, px};

const SUBJECT: &str = "Allow guest orders";
const GUEST_SUBJECT: &str = "Allow guest checkout";
const GUEST_FILES: [&str; 2] = [PAYMENT_PATH, "Design/Receipt"];
const RESTORE_FAILED: BranchError =
    BranchError::Activation("Couldn’t restore your changes. They’re still in the stash.");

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
    let files = if host.structure() {
        placeholder("Commit files", Icon::GitDiff, t).h(px(226.))
    } else {
        changes(t, false).render(t, window, cx)
    };
    let invalid = host.case() == 1;
    let form = CommitForm {
        message: if invalid {
            String::new()
        } else {
            SUBJECT.into()
        },
        invalid,
        enabled: true,
        staged: true,
    }
    .render(t, window, cx);
    commit_panel(files, Some(form), t)
}

fn commit_panel(files: Div, form: Option<Div>, t: Theme) -> AnyElement {
    sidebar::navigation(Activity::Commit, sidebar::commit_layout(form, files), t)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CommitStep {
    Unstaged,
    Staged,
    Invalid,
    Ready,
    Clean,
}

pub fn commit_step<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    step: CommitStep,
) -> AnyElement {
    let t = host.theme();
    let mut files = CommitFiles::default();
    let form = (step != CommitStep::Clean).then(|| {
        let staged = step != CommitStep::Unstaged;
        files.files.extend(GUEST_FILES.map(|path| CommitFile {
            path,
            icon: kind_icon("Screen", t),
            staged,
            new_file: false,
        }));
        CommitForm {
            message: if step == CommitStep::Ready {
                GUEST_SUBJECT.into()
            } else {
                String::new()
            },
            invalid: step == CommitStep::Invalid,
            enabled: true,
            staged,
        }
        .render(t, window, cx)
    });
    commit_panel(files.render(t, window, cx), form, t)
}

fn entry(
    subject: &'static str,
    byline: &'static str,
    hash: &'static str,
    file_count: usize,
) -> HistoryEntry {
    HistoryEntry {
        subject: subject.into(),
        byline,
        short_id: Some(hash),
        file_count,
        selected: false,
        files: None,
    }
}

fn guest_history() -> History {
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
        ],
    }
}

fn history_list(open: bool, t: Theme) -> History {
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
        ..entry(SUBJECT, "You · 24 min ago", "85fc1db", 2)
    };
    let mut history = guest_history();
    history.entries.extend([
        entry("Add receipts", "Sam Lee · 3 days ago", "0b15ef3", 2),
        entry("Show cart totals", "Maya Chen · Yesterday", "62de570", 2),
        latest,
    ]);
    history
}

pub fn history<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let open = host.case() == 1;
    sidebar::navigation(
        Activity::Branches,
        container_query(move |size, window, cx| {
            sidebar::branch_layout(
                None,
                history_list(open, t).render(size.width, t, window, cx),
            )
        }),
        t,
    )
}

pub fn branches<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let history = (!host.structure()).then(|| history_list(false, t));
    branch_panel(host.case() == 0, history, None, t)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Inspect,
    Menu,
    Failed,
    Active,
}

impl Activation {
    fn popup(self, t: Theme, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let panel = match self {
            Self::Menu => ContextMenu::new(
                "branch-menu",
                div().id("branch-trigger"),
                [
                    MenuItem::new(0, "Activate"),
                    MenuItem::new(1, "Merge into…"),
                    MenuItem::separator(),
                    MenuItem::new(2, "Delete…").destructive(true),
                ],
            )
            .size(DropdownMenuSize::Small)
            .pinned(true)
            .render(t, window, cx)
            .into_any_element(),
            Self::Failed => BranchNotice::new(BRANCH, &RESTORE_FAILED)
                .surface(t)
                .into_any_element(),
            Self::Inspect | Self::Active => return None,
        };
        Some(deferred(div().absolute().left_2().top(px(24.)).child(panel)).into_any_element())
    }
}

pub fn activation<H: Host>(
    host: &H,
    _: &mut Window,
    _: &mut Context<H>,
    state: Activation,
) -> AnyElement {
    branch_panel(true, Some(guest_history()), Some(state), host.theme())
}

fn branch_panel(
    expanded: bool,
    history: Option<History>,
    activation: Option<Activation>,
    t: Theme,
) -> AnyElement {
    let merged = history.as_ref().is_some_and(|h| h.branch == "main");
    let current = if merged { "main" } else { BRANCH };
    let names: &[&str] = if activation.is_some() {
        &[BRANCH, "main"]
    } else {
        &[
            BRANCH,
            "saved-carts",
            "order-emails",
            "main",
            "delivery-estimates",
        ]
    };
    sidebar::navigation(
        Activity::Branches,
        container_query(move |size, window, cx| {
            let local = BranchList {
                primary_selected: merged,
                no_commits: false,
                expanded,
                rows: names
                    .iter()
                    .map(|&name| {
                        LocalBranch {
                            name: name.into(),
                            current: name == current,
                            primary: name == "main",
                            active: match name {
                                BRANCH => {
                                    !merged && activation.is_none_or(|s| s == Activation::Active)
                                }
                                "main" | "delivery-estimates" => false,
                                _ => true,
                            },
                        }
                        .render(size.width, t, window, cx)
                        .when_some(activation.filter(|_| name == BRANCH), |row, state| {
                            row.relative().children(state.popup(t, window, cx))
                        })
                    })
                    .collect(),
            }
            .render(size.width, t, window, cx);
            let history = if let Some(history) = history {
                history.render(size.width, t, window, cx)
            } else {
                placeholder("Commit history", Icon::GitCommit, t).h(px(165.))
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
    merge_dialog(host.case() == 1, host.theme(), window, cx)
}

fn merge_dialog(failed: bool, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    let form = MergeBranch {
        name: BRANCH,
        summary: "1 commit to merge. Merging will deactivate “guest-checkout”.".into(),
        dirty: false,
        disabled: false,
    };
    let dialog = if failed {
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MergeStep {
    History,
    Choose,
    Failed,
    Merged,
}

fn merge_history(merged: bool, t: Theme) -> History {
    let mut history = guest_history();
    let files = (!merged).then(|| {
        let mut files = vec![HistoryFile {
            path: "Design",
            icon: (Icon::Folder, t.chart[1]),
            expanded: Some(true),
        }];
        files.extend(GUEST_FILES.map(|path| HistoryFile {
            path,
            icon: kind_icon("Screen", t),
            expanded: None,
        }));
        files
    });
    history.entries.push(HistoryEntry {
        selected: !merged,
        files,
        ..entry(
            GUEST_SUBJECT,
            "You · Just now",
            "14f6bc2",
            GUEST_FILES.len(),
        )
    });
    if merged {
        history.branch = "main".into();
        history.entries.push(HistoryEntry {
            subject: format!("Merge {BRANCH} into main").into(),
            byline: "You · Just now",
            short_id: Some("26ac080"),
            file_count: GUEST_FILES.len(),
            selected: true,
            files: None,
        });
    }
    history
}

pub fn merge_step<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    step: MergeStep,
) -> AnyElement {
    let t = host.theme();
    let document = placeholder("Document", Icon::FileText, t)
        .size_full()
        .into_any_element();
    let mut layout = WindowLayout::new(document, TabBar::default());
    let history = merge_history(step == MergeStep::Merged, t);
    layout.sidebar = Some((
        Activity::Branches,
        branch_panel(true, Some(history), None, t),
    ));
    div()
        .relative()
        .size_full()
        .child(window_layout::preview(host, layout, cx))
        .when(matches!(step, MergeStep::Choose | MergeStep::Failed), |s| {
            s.child(merge_dialog(step == MergeStep::Failed, t, window, cx))
        })
        .into_any_element()
}

pub fn branch_error<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let error = if host.case() == 1 {
        BranchError::Removal {
            merged_into: Some("main".into()),
            reason: "Close the other app using its worktree.",
        }
    } else {
        RESTORE_FAILED
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(BranchNotice::new(BRANCH, &error).surface(t))
        .into_any_element()
}
