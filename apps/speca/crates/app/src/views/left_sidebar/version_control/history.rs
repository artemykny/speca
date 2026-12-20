use super::super::workspace;
use super::{Selection, WorkspaceScreen, heading, meta, stack};
use components::{Icon, Tooltip, TreeItem};
use gpui::{Context, Div, FontWeight, Pixels, SharedString, Window, div, prelude::*, px, relative};

fn affected_files(
    g: &WorkspaceScreen,
    source: usize,
    id: usize,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    // Derive the tree from this commit, including paths absent from the workspace.
    let sidebar = &g.session_for(source).sidebar;
    let repo = sidebar.repository.read(cx);
    let mut paths = Vec::new();
    for &file in &repo.history[id].files {
        paths.extend(file.match_indices('/').map(|(i, _)| &file[..i]));
        paths.push(file);
    }
    paths.sort_unstable_by(|a, b| a.split('/').cmp(b.split('/')));
    paths.dedup();

    let mut rows = stack().gap_0();
    for (index, &path) in paths.iter().enumerate() {
        let collapsed = &sidebar.version_control.expanded_commits[&id];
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
        let (icon, tint) = if parent && !g.sidebar.catalog.entries.contains(&path) {
            (Icon::Folder, t.chart[1])
        } else {
            g.sidebar.file_icon(path, t)
        };
        let mut item = TreeItem::new(key.clone(), crate::entities::file_name(path), depth + 1)
            .icon(icon, tint);
        if parent {
            let open = !collapsed.contains(path);
            item = item.branch(
                open,
                cx.listener(move |g, _, _, cx| {
                    let state = &mut g.session_for_mut(source).sidebar.version_control;
                    let collapsed = state.expanded_commits.get_mut(&id).unwrap();
                    if !collapsed.remove(path) {
                        collapsed.insert(path);
                    }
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
    g: &WorkspaceScreen,
    source: usize,
    width: Pixels,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let branch = g.sidebar.branches.read(cx).local[&source].name.clone();
    let sidebar = &g.session_for(source).sidebar;
    let state = &sidebar.version_control;
    let count = sidebar.repository.read(cx).history.len();
    let expanded = g.expanded("History", true);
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
            g.set_expanded("History", !expanded);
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
        let repo = sidebar.repository.read(cx);
        let entry = &repo.history[id];
        let open = state.expanded_commits.contains_key(&id);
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
        let row = TreeItem::new(format!("commit-{id}"), entry.subject.clone(), 0)
            .icon(
                Icon::GitCommit,
                if newest { t.blue() } else { t.muted_foreground },
            )
            .selected(state.selected == Some(Selection::Commit(id)))
            .branch(
                open,
                cx.listener(move |g, _, _, cx| {
                    let state = &mut g.session_for_mut(source).sidebar.version_control;
                    state.selected = Some(Selection::Commit(id));
                    if open {
                        state.expanded_commits.remove(&id);
                    } else {
                        state.expanded_commits.entry(id).or_default();
                    }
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
            rows = rows.child(affected_files(g, source, id, window, cx));
        }
    }
    section.child(rows)
}
