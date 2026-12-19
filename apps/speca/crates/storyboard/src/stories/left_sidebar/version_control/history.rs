use super::{
    Gallery, Repository, Selection, branches, heading, meta, repository, stack, workspace,
};
use components::{Icon, Tooltip, TreeItem};
use gpui::{
    Context, Div, Entity, FontWeight, Pixels, SharedString, Window, div, prelude::*, px, relative,
};

fn affected_files(
    g: &Gallery,
    id: usize,
    state: &Entity<Repository>,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Div {
    let t = g.theme;
    // Derive the tree from this commit, including paths absent from the workspace.
    let repo = state.read(cx);
    let mut paths = Vec::new();
    for &file in &repo.history[id].files {
        paths.extend(file.match_indices('/').map(|(i, _)| &file[..i]));
        paths.push(file);
    }
    paths.sort_unstable_by(|a, b| a.split('/').cmp(b.split('/')));
    paths.dedup();

    let mut rows = stack().gap_0();
    for (index, &path) in paths.iter().enumerate() {
        let repo = state.read(cx);
        let collapsed = &repo.expanded_commits[&id];
        if collapsed
            .iter()
            .any(|parent| workspace::is_descendant(path, parent))
        {
            continue;
        }
        let parent = paths
            .get(index + 1)
            .is_some_and(|next| workspace::is_descendant(next, path));
        let depth = path.matches('/').count();
        let key: SharedString = format!("history-file-{id}-{path}").into();
        let (icon, tint) = if parent && !workspace::ENTRIES.contains(&path) {
            (Icon::Folder, t.chart[1])
        } else {
            workspace::file_icon(path, t)
        };
        let mut item =
            TreeItem::new(key.clone(), workspace::file_name(path), depth + 1).icon(icon, tint);
        if parent {
            let open = !collapsed.contains(path);
            let repository = state.clone();
            item = item.branch(
                open,
                cx.listener(move |g, _, _, cx| {
                    repository.update(cx, |repo, _| {
                        let collapsed = repo.expanded_commits.get_mut(&id).unwrap();
                        if !collapsed.remove(path) {
                            collapsed.insert(path);
                        }
                    });
                    let action = if open { "Collapsed" } else { "Expanded" };
                    g.story.log(format!("{action} {path}"));
                    cx.notify();
                }),
            );
        }
        let row = item
            .render_row(t)
            .w_full()
            .aria_level(3 + depth)
            .aria_label(path)
            .debug_selector(move || format!("history-file-{id}-{path}"));
        rows = rows.child(Tooltip::new(key, row, path).render(t, window, cx));
    }
    rows
}

pub(super) fn history(
    g: &Gallery,
    source: usize,
    width: Pixels,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Div {
    let t = g.theme;
    let branch = branches::list(g, cx).read(cx).local[&source].name.clone();
    let state = repository(g, source, cx);
    let count = state.read(cx).history.len();
    let expanded = g.story.value_or("History", 1) != 0;
    let inline = width >= px(300.);
    let badge = || {
        meta(branch.clone(), t)
            .debug_selector(|| "history-branch".into())
            .font_weight(FontWeight::NORMAL)
            .flex_none()
            .max_w(relative(if inline { 0.42 } else { 0.50 }))
            .px(px(6.))
            .rounded_full()
            .bg(t.selection_fill())
            .text_color(t.blue())
    };
    let header = heading(
        "History",
        expanded,
        move |g, cx| {
            g.story.set("History", (!expanded).into());
            g.story.log(if expanded {
                "Collapsed History"
            } else {
                "Expanded History"
            });
            cx.notify();
        },
        t,
        cx,
    )
    .debug_selector(|| "group-History".into())
    .when(!inline && width >= px(210.), |s| s.child(badge()))
    .child(
        meta(count.to_string(), t)
            .debug_selector(|| "history-count".into())
            .ml_auto()
            .flex_none()
            .w(px(22.))
            .text_center()
            .font_weight(FontWeight::NORMAL),
    );
    let section = div().flex().flex_col().child(header);
    if !expanded {
        return section;
    }

    let mut rows = stack().gap_0().py_1();
    for id in (0..count).rev() {
        let repo = state.read(cx);
        let entry = &repo.history[id];
        let open = repo.expanded_commits.contains_key(&id);
        let newest = id + 1 == count;
        let mut details = entry.byline.to_owned();
        if let Some(hash) = entry.short_id {
            details = format!("{hash} · {details}");
        }
        if newest {
            details.push_str(&format!("\n{branch}"));
        }
        let description = match entry.files.len() {
            1 => format!("{details}\n1 file changed"),
            n => format!("{details}\n{n} files changed"),
        };
        let tooltip = format!("{}\n{description}", entry.subject);
        let repository = state.clone();
        let row = TreeItem::new(format!("commit-{id}"), entry.subject.clone(), 0)
            .icon(
                Icon::GitCommit,
                if newest { t.blue() } else { t.muted_foreground },
            )
            .selected(repo.selected == Some(Selection::Commit(id)))
            .branch(
                open,
                cx.listener(move |g, _, _, cx| {
                    let subject = repository.update(cx, |repo, _| {
                        repo.selected = Some(Selection::Commit(id));
                        if open {
                            repo.expanded_commits.remove(&id);
                        } else {
                            repo.expanded_commits.entry(id).or_default();
                        }
                        repo.history[id].subject.clone()
                    });
                    let action = if open { "Collapsed" } else { "Expanded" };
                    g.story.log(format!("{action} commit {subject}"));
                    cx.notify();
                }),
            )
            .render_row(t)
            .w_full()
            .aria_level(2)
            .aria_description(description)
            .debug_selector(|| format!("history-{}", entry.subject))
            .font_weight(FontWeight::MEDIUM)
            .when(inline && newest, |s| s.child(badge()))
            .when(inline && !newest, |s| {
                let byline = if width >= px(380.) {
                    entry.byline
                } else {
                    entry
                        .byline
                        .split_once(" · ")
                        .map_or(entry.byline, |(author, _)| author)
                };
                s.child(
                    meta(byline, t)
                        .font_weight(FontWeight::NORMAL)
                        .max_w(relative(0.42)),
                )
            });
        rows = rows.child(Tooltip::new(("commit-details", id), row, tooltip).render(t, window, cx));
        if open {
            rows = rows.child(affected_files(g, id, &state, window, cx));
        }
    }
    section.child(rows)
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn history_uses_contiguous_rows_and_shows_details_on_hover(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, "Branches");
    let mut bottom = None;
    for row in [
        "history-Allow guest orders",
        "history-Show cart totals",
        "history-Add receipts",
    ] {
        let bounds = cx.debug_bounds(row).expect(row);
        assert_eq!(bounds.size.height, px(22.));
        if let Some(previous) = bottom {
            assert_eq!(bounds.top(), previous);
        }
        bottom = Some(bounds.bottom());
    }
    let subject = cx.debug_bounds("history-Allow guest orders").unwrap();
    cx.simulate_mouse_move(subject.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn expanded_commits_keep_their_own_file_trees(cx: &mut gpui::TestAppContext) {
    use crate::stories::left_sidebar::click;

    let (_, cx) = crate::tests::focus_story(cx, "Branches");
    let first = "history-Allow guest orders";
    let second = "history-Show cart totals";
    let folder = "history-file-5-Product";
    let checkout = "history-file-5-Product/Checkout";
    let orders = "history-file-5-Product/Orders";
    let before = cx.debug_bounds(second).unwrap();
    assert!(cx.debug_bounds(folder).is_none());
    click(cx, first);
    let mut label = |id| cx.debug_bounds(id).unwrap().left();
    let subject = label("tree-label-commit-5");
    let product = label("tree-label-history-file-5-Product");
    let file = label("tree-label-history-file-5-Product/Checkout");
    assert_eq!(product - subject, px(8.));
    assert_eq!(file - product, px(8.));
    let mut bottom = cx.debug_bounds(first).unwrap().bottom();
    for row in [folder, checkout, orders, second] {
        let bounds = cx.debug_bounds(row).expect(row);
        assert_eq!(bounds.top(), bottom);
        assert_eq!(bounds.size.height, px(22.));
        bottom = bounds.bottom();
    }
    click(cx, "disclosure-commit-4");
    click(cx, folder);
    assert!(cx.debug_bounds(checkout).is_none());
    assert!(cx.debug_bounds(orders).is_none());
    assert!(cx.debug_bounds("history-file-4-Product/Cart").is_some());
    assert!(
        cx.debug_bounds("history-file-4-Design/Cart drawer")
            .is_some()
    );
    cx.simulate_keystrokes("right");
    assert!(cx.debug_bounds(checkout).is_some());
    click(cx, first);
    assert_eq!(cx.debug_bounds(second), Some(before));
    assert!(cx.debug_bounds("history-file-4-Product/Cart").is_some());
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn inactive_branch_history_has_independent_nested_folders(cx: &mut gpui::TestAppContext) {
    use crate::stories::left_sidebar::click;

    let (_, cx) = crate::tests::focus_story(cx, "Branches");
    let path = "history-file-5-Product/Checkout/Delivery options";
    click(cx, "tree-item-local-delivery-estimates");
    click(cx, "history-Estimate delivery");
    let file = cx.debug_bounds(path).unwrap();
    cx.simulate_mouse_move(file.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
    click(cx, "disclosure-history-file-5-Product/Checkout");
    assert!(cx.debug_bounds(path).is_none());
    click(cx, "tree-item-local-guest-checkout");
    assert!(cx.debug_bounds("history-file-5-Product").is_none());
    click(cx, "tree-item-local-delivery-estimates");
    assert!(cx.debug_bounds(path).is_none());
    click(cx, "history-file-5-Product/Checkout");
    assert!(cx.debug_bounds(path).is_some());
    assert!(cx.debug_bounds("history-file-5-Product/Orders").is_none());
    click(cx, "history-Estimate delivery");
    cx.simulate_keystrokes("right");
    assert!(cx.debug_bounds(path).is_some());
    cx.simulate_keystrokes("left");
    assert!(cx.debug_bounds(path).is_none());
}
