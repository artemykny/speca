use std::rc::Rc;

use super::super::workspace;
use super::{Selection, WorkspaceScreen, heading, meta, stack};
use components::{Icon, Theme, Tooltip, TreeItem};
use gpui::{
    App, Context, Div, FontWeight, Hsla, Pixels, SharedString, Window, div, prelude::*, px,
    relative,
};

pub struct History {
    pub branch: SharedString,
    pub expanded: bool,
    pub entries: Vec<HistoryEntry>,
}

pub struct HistoryEntry {
    pub subject: SharedString,
    pub byline: &'static str,
    pub short_id: Option<&'static str>,
    pub file_count: usize,
    pub selected: bool,
    pub files: Option<Vec<HistoryFile>>,
}

pub struct HistoryFile {
    pub path: &'static str,
    pub icon: (Icon, Hsla),
    pub expanded: Option<bool>,
}

enum Action {
    Toggle,
    Commit(usize, bool),
    Folder(usize, &'static str),
}

type Listener = Rc<dyn Fn(&Action, &mut Window, &mut App)>;

fn affected_files(g: &WorkspaceScreen, source: usize, id: usize, cx: &App) -> Vec<HistoryFile> {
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

    let mut rows = Vec::new();
    let collapsed = &sidebar.version_control.expanded_commits[&id];
    for (index, &path) in paths.iter().enumerate() {
        if collapsed
            .iter()
            .any(|parent| workspace::is_descendant(path, parent))
        {
            continue;
        }
        let parent = paths
            .get(index + 1)
            .is_some_and(|next| workspace::is_descendant(next, path));
        let icon = if parent && !g.sidebar.catalog.entries.contains(&path) {
            (Icon::Folder, t.chart[1])
        } else {
            g.sidebar.file_icon(path, t)
        };
        rows.push(HistoryFile {
            path,
            icon,
            expanded: parent.then(|| !collapsed.contains(path)),
        });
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
    let sidebar = &g.session_for(source).sidebar;
    let state = &sidebar.version_control;
    let expanded = g.expanded("History", true);
    let entries = sidebar
        .repository
        .read(cx)
        .history
        .iter()
        .enumerate()
        .map(|(id, entry)| HistoryEntry {
            subject: entry.subject.clone().into(),
            byline: entry.byline,
            short_id: entry.short_id,
            file_count: entry.files.len(),
            selected: state.selected == Some(Selection::Commit(id)),
            files: (expanded && state.expanded_commits.contains_key(&id))
                .then(|| affected_files(g, source, id, cx)),
        })
        .collect();
    let view = History {
        branch: g.sidebar.branches.read(cx).local[&source].name.clone(),
        entries,
        expanded,
    };
    let handler = cx.listener(move |g, event: &Action, _, cx| {
        let state = &mut g.session_for_mut(source).sidebar.version_control;
        match *event {
            Action::Toggle => g.set_expanded("History", !expanded),
            Action::Commit(id, open) => {
                state.selected = Some(Selection::Commit(id));
                if open {
                    state.expanded_commits.entry(id).or_default();
                } else {
                    state.expanded_commits.remove(&id);
                }
            }
            Action::Folder(id, path) => {
                let collapsed = state.expanded_commits.get_mut(&id).unwrap();
                if !collapsed.remove(path) {
                    collapsed.insert(path);
                }
            }
        }
        cx.notify();
    });
    view.build(Some(Rc::new(handler)), width, g.theme, window, cx)
}

fn files(
    rows: Vec<HistoryFile>,
    id: usize,
    action: Option<Listener>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    stack().gap_0().children(rows.into_iter().map(|file| {
        let path = file.path;
        let depth = path.matches('/').count();
        let key: SharedString = format!("history-file-{id}-{path}").into();
        let mut item = TreeItem::new(key.clone(), crate::entities::file_name(path), depth + 1)
            .icon(file.icon.0, file.icon.1);
        if let Some(open) = file.expanded {
            let handler = action.clone();
            item = item.branch(open, move |_, w, cx| {
                if let Some(action) = &handler {
                    action(&Action::Folder(id, path), w, cx)
                }
            });
        }
        let row = item
            .render_row(t)
            .w_full()
            .aria_level(3 + depth)
            .aria_label(path)
            .debug_selector(move || format!("history-file-{id}-{path}"));
        Tooltip::new(key, row, path).render(t, window, cx)
    }))
}

impl History {
    pub fn render(self, width: Pixels, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        self.build(None, width, t, window, cx)
    }

    fn build(
        self,
        action: Option<Listener>,
        width: Pixels,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let branch = self.branch;
        let count = self.entries.len();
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
        let toggle = action.clone();
        let header = heading(
            "History",
            self.expanded,
            move |_, w, cx| {
                if let Some(handler) = &toggle {
                    handler(&Action::Toggle, w, cx)
                }
            },
            t,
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
        let section = div()
            .debug_selector(|| "commit-history".into())
            .flex()
            .flex_col()
            .child(header);
        if !self.expanded {
            return section;
        }
        let mut rows = stack().gap_0().py_1();
        for (id, entry) in self.entries.into_iter().enumerate().rev() {
            let open = entry.files.is_some();
            let newest = id + 1 == count;
            let mut details = entry.byline.to_owned();
            if let Some(hash) = entry.short_id {
                details = format!("{hash} · {details}");
            }
            if newest {
                details.push_str(&format!("\n{branch}"));
            }
            let description = match entry.file_count {
                1 => format!("{details}\n1 file changed"),
                n => format!("{details}\n{n} files changed"),
            };
            let tooltip = format!("{}\n{description}", entry.subject);
            let toggle = action.clone();
            let row = TreeItem::new(format!("commit-{id}"), entry.subject.clone(), 0)
                .icon(
                    Icon::GitCommit,
                    if newest { t.blue() } else { t.muted_foreground },
                )
                .selected(entry.selected)
                .branch(open, move |_, w, cx| {
                    if let Some(handler) = &toggle {
                        handler(&Action::Commit(id, !open), w, cx)
                    }
                })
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
            rows = rows
                .child(Tooltip::new(("commit-details", id), row, tooltip).render(t, window, cx));
            if let Some(affected) = entry.files {
                rows = rows.child(files(affected, id, action.clone(), t, window, cx));
            }
        }
        section.child(rows)
    }
}
