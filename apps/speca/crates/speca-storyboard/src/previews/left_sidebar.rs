mod version_control;

pub use version_control::{
    Activation, CommitStep, MergeStep, activation, branch_error, branches, commit, commit_files,
    commit_step, history, merge, merge_step, new_branch,
};

use super::{
    Host,
    entity_view::{PAYMENT, PAYMENT_FEATURE, PAYMENT_PATH},
    placeholder,
};
use app::{
    entities::{file_name, kind_icon},
    views::{
        Activity,
        left_sidebar::{self as sidebar, ChangeGroup, ChangeRow, FileEntry},
        propagation,
    },
};
use components::{Icon, Theme, TreeItem};
use gpui::{AnyElement, App, Context, ScrollHandle, Window, prelude::*, px};

pub(super) const BRANCH: &str = "guest-checkout";

fn scroll(id: &'static str, window: &mut Window, cx: &mut App) -> ScrollHandle {
    window
        .use_keyed_state(id, cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone()
}

fn active_list(collapsed: bool, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    let current = sidebar::active_item(BRANCH, true, t).branch(!collapsed, |_, _, _| {});
    let mut items = if collapsed {
        vec![current.detail("2 pending")]
    } else {
        vec![
            current,
            sidebar::update_item(BRANCH, PAYMENT, false, t),
            sidebar::update_item(BRANCH, "Cart drawer", false, t),
            sidebar::update_item(BRANCH, PAYMENT_FEATURE, true, t),
        ]
    };
    items.push(
        sidebar::active_item("saved-carts", false, t)
            .branch(false, |_, _, _| {})
            .detail("1 pending"),
    );
    items.push(sidebar::active_item("order-emails", false, t));
    sidebar::active_branches(items, &scroll("branch-scroll", window, cx), t, window, cx)
        .into_any_element()
}

pub fn active_branches<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    sidebar::navigation(
        Activity::Workspace,
        active_list(host.case() == 1, t, window, cx),
        t,
    )
}

fn file_list(collapsed: bool, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    let folder = |path, open, selected| {
        FileEntry {
            path,
            label: file_name(path).into(),
            depth: 0,
            icon: (Icon::Folder, t.chart[1]),
            selected,
            disclosure_only: true,
        }
        .item(t)
        .branch(open, |_, _, _| {})
    };
    let file = |path, kind, selected| {
        FileEntry {
            path,
            label: file_name(path).into(),
            depth: 1,
            icon: kind_icon(kind, t),
            selected,
            disclosure_only: false,
        }
        .item(t)
    };
    let mut items = vec![folder("Product/", !collapsed, false)];
    if !collapsed {
        items.extend([
            file("Product/Cart", "Feature", false),
            file("Product/Checkout", "Feature", false).branch(false, |_, _, _| {}),
            file("Product/Orders", "Feature", false),
        ]);
    }
    items.push(folder("Design/", !collapsed, collapsed));
    if !collapsed {
        items.extend([
            file("Design/Cart drawer", "Screen", false),
            file(PAYMENT_PATH, "Screen", true).branch(false, |_, _, _| {}),
            file("Design/Receipt", "Screen", false),
        ]);
    }
    items.extend([
        folder("Entity types/", false, false),
        FileEntry {
            path: "brief.md",
            label: "brief.md".into(),
            depth: 0,
            icon: kind_icon("Brief", t),
            selected: false,
            disclosure_only: false,
        }
        .item(t),
    ]);
    let external = TreeItem::new("go", "Go 1.22 source code", 0)
        .icon(Icon::Lock, t.muted_foreground)
        .branch(false, |_, _, _| {});
    sidebar::file_tree(
        items,
        Some(vec![external]),
        &scroll("file-scroll", window, cx),
        false,
        t,
        window,
        cx,
    )
    .into_any_element()
}

pub fn files<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    sidebar::navigation(
        Activity::Workspace,
        file_list(host.case() == 1, t, window, cx),
        t,
    )
}

pub fn workspace_panel(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    sidebar::workspace_panel(
        active_list(false, t, window, cx),
        file_list(false, t, window, cx),
        t,
    )
}

pub fn workspace<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    if host.structure() {
        sidebar::workspace_panel(
            placeholder("Branch list", Icon::Branch, t).h(px(140.)),
            placeholder("File tree", Icon::Folder, t).flex_1(),
            t,
        )
    } else {
        workspace_panel(t, window, cx)
    }
}

fn iterations(review: bool, t: Theme) -> Vec<ChangeGroup> {
    let row = |name: &'static str, status: &'static str, detail: &'static str, icon, selected| {
        ChangeRow {
            name,
            label: name.into(),
            status: status.into(),
            detail: detail.into(),
            icon,
            selected,
        }
    };
    vec![
        ChangeGroup {
            label: "Iteration 1".into(),
            summary: "Complete".into(),
            expanded: false,
            iteration: Some(1),
            selected: false,
            rows: vec![row(
                PAYMENT_FEATURE,
                "Updated",
                "Guest orders approved",
                (Icon::CheckCircle, t.chart[2]),
                false,
            )],
        },
        ChangeGroup {
            label: "Iteration 2".into(),
            summary: "Awaiting approval".into(),
            expanded: true,
            iteration: Some(2),
            selected: !review,
            rows: vec![
                row(
                    PAYMENT,
                    "Updated",
                    "Guest payment fields",
                    (Icon::GitDiff, t.blue()),
                    review,
                ),
                row(
                    "Cart drawer",
                    "Updated",
                    "Guest checkout link",
                    (Icon::GitDiff, t.blue()),
                    false,
                ),
            ],
        },
        ChangeGroup {
            label: "Waiting to refresh".into(),
            summary: "2".into(),
            expanded: true,
            iteration: None,
            selected: false,
            rows: vec![
                row(
                    "Receipt",
                    "← Payment form",
                    "Waiting for Payment form",
                    (Icon::Clock, t.chart[4]),
                    false,
                ),
                row(
                    "Order emails",
                    "← Receipt",
                    "Waiting for Receipt",
                    (Icon::Clock, t.chart[4]),
                    false,
                ),
            ],
        },
    ]
}

fn changes_view(
    groups: Vec<ChangeGroup>,
    structure: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let populated = !groups.is_empty();
    let toolbar = if structure {
        placeholder("Propagation action", Icon::Branch, t).h(px(Theme::SMALL_CONTROL_HEIGHT))
    } else {
        propagation::action(t, populated, false, populated)
    };
    sidebar::changes_panel(groups, Some(toolbar.into_any_element()), t, window, cx)
}

pub fn changes_panel(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    changes_view(iterations(false, t), false, t, window, cx)
}

pub fn review_panel(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    changes_view(iterations(true, t), false, t, window, cx)
}

pub fn changes<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let groups = if host.case() == 1 {
        Vec::new()
    } else {
        iterations(false, t)
    };
    changes_view(groups, host.structure(), t, window, cx)
}
