use app::{
    WorkspaceScreen,
    models::repository::{Change, Commit, Repository, RepositoryActions},
};
use gpui::Context;

pub(super) fn populate(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    let branches = g
        .sidebar
        .branches
        .read(cx)
        .local
        .iter()
        .map(|(&id, branch)| (id, branch.name.clone()))
        .collect::<Vec<_>>();
    for (id, name) in branches {
        g.session_for(id).sidebar.repository.update(cx, |repo, _| {
            *repo = repository(&name);
        });
    }
}

fn repository(name: &str) -> Repository {
    let changes = if name == "guest-checkout" {
        vec![
            Change {
                path: "Product/Checkout",
                new_file: false,
                staged: true,
            },
            Change {
                path: "Product/Cart",
                new_file: false,
                staged: false,
            },
            Change {
                path: "Product/Orders",
                new_file: false,
                staged: false,
            },
            Change {
                path: "Design/Payment form",
                new_file: true,
                staged: false,
            },
        ]
    } else {
        Vec::new()
    };
    let sample = |short_id, subject: &str, byline, files| Commit {
        subject: subject.into(),
        byline,
        short_id: Some(short_id),
        files,
    };
    let mut history = vec![
        sample(
            "26e871c",
            "Define checkout",
            "Sam Lee · 12 days ago",
            vec!["Product/Checkout"],
        ),
        sample(
            "c77ab05",
            "Add the cart drawer",
            "Maya Chen · 9 days ago",
            vec!["Product/Cart", "Design/Cart drawer"],
        ),
        sample(
            "41b8e3f",
            "Validate payment fields",
            "You · 6 days ago",
            vec!["Design/Payment form"],
        ),
        sample(
            "0b15ef3",
            "Add receipts",
            "Sam Lee · 3 days ago",
            vec!["Product/Orders", "Design/Receipt"],
        ),
        sample(
            "62de570",
            "Show cart totals",
            "Maya Chen · Yesterday",
            vec!["Product/Cart", "Design/Cart drawer"],
        ),
    ];
    let tip = match name {
        "guest-checkout" => Some((
            "85fc1db",
            "Allow guest orders",
            vec!["Product/Checkout", "Product/Orders"],
        )),
        "order-emails" => Some((
            "29142df",
            "Send order summaries",
            vec!["Product/Emails/Order emails"],
        )),
        "saved-carts" => Some(("f9ba1a0", "Save cart items", vec!["Product/Cart"])),
        "delivery-estimates" => Some((
            "99f72c0",
            "Estimate delivery",
            vec!["Product/Checkout/Delivery options"],
        )),
        _ => None,
    };
    if let Some((hash, subject, files)) = tip {
        history.push(sample(hash, subject, "You · 24 min ago", files));
    }
    Repository {
        changes,
        history,
        actions: Some(RepositoryActions {
            commit,
            merge,
            remove_worktree: |_| Ok(()),
        }),
    }
}

fn new_commit(subject: String, files: Vec<&'static str>) -> Commit {
    Commit {
        subject,
        byline: "You · Just now",
        short_id: None,
        files,
    }
}

fn commit(repo: &mut Repository, message: &str, all: bool) -> Option<usize> {
    let message = message.trim();
    if message.is_empty() {
        return None;
    }
    let files = repo
        .changes
        .iter()
        .filter(|file| all || file.staged)
        .map(|file| file.path)
        .collect::<Vec<_>>();
    if files.is_empty() {
        return None;
    }
    repo.changes.retain(|file| !all && !file.staged);
    repo.history.push(new_commit(message.to_owned(), files));
    Some(repo.history.len() - 1)
}

fn merge(repo: &mut Repository, source: &Repository, subject: String) -> Result<(), &'static str> {
    let mut commits = repo.incoming(source).cloned().collect::<Vec<_>>();
    if commits.is_empty() {
        return Err("This branch already contains all the commits.");
    }
    if !source.history.starts_with(&repo.history) {
        let mut files = commits
            .iter()
            .flat_map(|commit| commit.files.iter().copied())
            .collect::<Vec<_>>();
        files.sort_unstable();
        files.dedup();
        commits.push(new_commit(subject, files));
    }
    repo.history.extend(commits);
    Ok(())
}
