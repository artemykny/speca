use super::{
    Code, Layer, Layers, Name, Peek, body_toggle, column, comment, expand_button, file_header,
    no_matches, overview, row_surface, stats, toolbar,
};
use crate::project::go::{member_field, syntax};
use app::{
    WorkspaceScreen,
    entities::{SourceSnapshot, SourceView, file_name},
    models::inspector::{Group, Inspector},
    views::entity_view::{ReviewMode, plain_text, source_diff},
};
use components::{Checkbox, Icon, Theme, UiText};
use gpui::{Context, Div, Entity, FontWeight, Role, Window, div, prelude::*, px, relative};
use std::{cell::OnceCell, collections::HashMap, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    Added,
    Modified,
    Removed,
    Unchanged,
}

impl Change {
    fn text(self) -> Name {
        match self {
            Self::Added => "Added",
            Self::Modified => "Modified",
            Self::Removed => "Removed",
            Self::Unchanged => "",
        }
    }

    fn fill(self, t: Theme) -> Option<gpui::Hsla> {
        let tint = match self {
            Self::Added => t.chart[2],
            Self::Removed => t.destructive,
            _ => return None,
        };
        Some(tint.opacity(if t.dark { 0.12 } else { 0.075 }))
    }

    pub(super) fn label(self, t: Theme) -> Option<Div> {
        let (icon, color) = match self {
            Self::Added => (Icon::Plus, t.chart[2]),
            Self::Modified => (Icon::Pencil, t.blue()),
            Self::Removed => (Icon::Minus, t.destructive),
            Self::Unchanged => return None,
        };
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.))
                .meta_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(icon.render(13., color))
                .child(self.text()),
        )
    }
}

struct Revision {
    brief: String,
    full: SourceSnapshot,
    signature: Option<SourceSnapshot>,
}

struct Entry {
    path: Name,
    kind: Name,
    before: Option<Revision>,
    after: Option<Revision>,
}

impl Entry {
    fn change(&self, mode: ReviewMode) -> Change {
        if !mode.is_diff() {
            return Change::Unchanged;
        }
        match (&self.before, &self.after) {
            (None, Some(_)) => Change::Added,
            (Some(_), None) => Change::Removed,
            (Some(a), Some(b)) if a.full.text != b.full.text || a.brief != b.brief => {
                Change::Modified
            }
            _ => Change::Unchanged,
        }
    }

    fn visible(&self, mode: ReviewMode, show_unchanged: bool) -> bool {
        match mode {
            ReviewMode::Before => self.before.is_some(),
            ReviewMode::After => self.after.is_some(),
            _ => show_unchanged || self.change(mode) != Change::Unchanged,
        }
    }

    fn modified_members(&self) -> bool {
        member_field(self.kind).is_some()
            && self
                .before
                .as_ref()
                .zip(self.after.as_ref())
                .is_some_and(|(a, b)| a.full.text != b.full.text)
    }

    fn brief(&self, mode: ReviewMode) -> &str {
        let revision = if mode == ReviewMode::Before {
            &self.before
        } else {
            &self.after
        };
        revision
            .as_ref()
            .or(self.before.as_ref())
            .map_or("", |r| &r.brief)
    }

    fn diff(
        &self,
        viewer: &Viewer,
        logic: bool,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Div {
        let empty = SourceSnapshot {
            file: self.path,
            first_line: 1,
            text: String::new(),
        };
        let [before, after] = [&self.before, &self.after].map(|revision| {
            let Some(revision) = revision else {
                return &empty;
            };
            if logic {
                &revision.full
            } else {
                revision.signature.as_ref().unwrap_or(&revision.full)
            }
        });
        window.with_element_namespace(("layer", logic as usize), |window| {
            source_diff(
                viewer.source,
                viewer.mode,
                before,
                after,
                viewer.theme,
                window,
                cx,
            )
        })
    }

    fn row(
        &self,
        viewer: &Viewer,
        state: &Entity<Layers>,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Div {
        let t = viewer.theme;
        let path = self.path;
        let name = file_name(path);
        let level = state.read(cx).level(path);
        let open = level != Layer::Briefs;
        let logic = level == Layer::Logic;
        let change = self.change(viewer.mode);
        let button = expand_button(path, self.kind, state, true, t, cx);
        let brief = div()
            .text_color(t.muted_foreground)
            .line_height(px(18.))
            .py(px(2.))
            .when(open, |s| s.px(px(5.)).meta_text())
            .child(components::selection::text(plain_text(
                self.brief(viewer.mode),
            )));
        let peek = level != state.read(cx).default;
        let row = row_surface(peek, open, t);
        let row = if open {
            let header = comment(button, brief, peek, t)
                .pr(px(10.))
                .children(change.label(t));
            let code = self.detail(viewer, state, logic, window, cx);
            row.pt(px(7.)).child(header).child(code)
        } else {
            let icon = viewer.g.sidebar.catalog.icon(self.kind, t).0;
            row.py(px(5.)).child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(6.))
                    .pr(px(10.))
                    .child(overview(button, icon, name, brief, t))
                    .children(change.label(t)),
            )
        };
        column().child(
            div()
                .id(("entity-row".into(), path))
                .role(Role::Group)
                .aria_label(format!("{} {} {name}", change.text(), self.kind))
                .child(row),
        )
    }

    fn detail(
        &self,
        viewer: &Viewer,
        state: &Entity<Layers>,
        logic: bool,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Div {
        let path = self.path;
        let t = viewer.theme;
        let has_body = self
            .before
            .iter()
            .chain(&self.after)
            .any(|r| r.signature.is_some());
        let before = self.before.as_ref();
        let after = self.after.as_ref();
        let split = viewer.mode == ReviewMode::SideBySide;
        // Use the wrapping line diff for one-sided bodies and narrow signatures.
        let line_diff = before
            .zip(after)
            .map_or(has_body && (logic || split), |(a, b)| {
                if logic {
                    a.full.text != b.full.text
                } else {
                    a.signature.as_ref().unwrap_or(&a.full).text
                        != b.signature.as_ref().unwrap_or(&b.full).text
                }
            });
        let detail = column().debug_selector(move || format!("go-detail-{path}"));
        let fill = self.change(viewer.mode).fill(t);
        if viewer.mode.is_diff()
            && self.modified_members()
            && let (Some(old), Some(new)) = (viewer.before, viewer.after)
        {
            return detail.child(new.compare_members(old, viewer.g, path, split, window, cx));
        }
        // Unchanged signatures, additions, and removals can use the regular
        // read-only package snippet, including descriptions beside members.
        if !line_diff && split {
            let mut split = div().flex().min_w_0();
            for (id, revision, code) in [
                ("before", before, viewer.before),
                ("after", after, viewer.after),
            ] {
                let mut pane = column().flex_1().min_w_0().id(id).overflow_hidden();
                if let (Some(_), Some(code)) = (revision, code) {
                    let toggle = has_body.then(|| body_toggle(path, state, logic, t, cx));
                    let snippet = window.with_element_namespace(id, |window| {
                        code.render(viewer.g, path, Some(Peek { logic, toggle }), window, cx)
                    });
                    pane = pane.when_some(fill, |s, color| s.bg(color)).child(snippet);
                } else {
                    pane = pane.bg(t.muted.opacity(0.55));
                }
                split = split.child(pane);
                if id == "before" {
                    split = split.child(div().flex_none().w_px().bg(t.border));
                }
            }
            return detail.child(split);
        }
        let toggle = has_body.then(|| body_toggle(path, state, logic, t, cx));
        if !viewer.mode.is_diff() || !line_diff {
            let old = viewer.mode == ReviewMode::Before || after.is_none();
            let code = if old { viewer.before } else { viewer.after };
            if let Some(code) = code {
                let snippet = code.render(viewer.g, path, Some(Peek { logic, toggle }), window, cx);
                return detail
                    .when_some(fill, |s, color| s.rounded(px(4.)).bg(color))
                    .child(snippet);
            }
        }
        let code = self.diff(viewer, logic, window, cx);
        detail
            .pb(px(10.))
            .relative()
            .child(code)
            .when_some(toggle, |s, toggle| {
                s.child(
                    toggle
                        .absolute()
                        .top_0()
                        .left(relative(if split && before.is_none() { 0.5 } else { 0. }))
                        .ml(px(27.)),
                )
            })
    }
}

struct File {
    entry: Entry,
    rows: Vec<Entry>,
    before: [OnceCell<Code>; 2],
    after: [OnceCell<Code>; 2],
}

// Capture both revisions once. Line numbers belong to each file, even when an
// insertion in one declaration shifts every declaration after it.
fn revisions(file: Name, text: &str, model: &Inspector) -> Option<Vec<(Name, Revision)>> {
    let mut result = Vec::new();
    let mut offset = 0;
    let mut line = 1;
    let test = file.ends_with("_test.go");
    let paths: HashMap<_, _> = model
        .catalog()
        .children(file)
        .map(|p| (file_name(p), p))
        .collect();
    for decl in syntax::declarations(text, test).ok()? {
        let &path = paths.get(decl.path.as_str())?;
        line += text[offset..decl.range.start].matches('\n').count();
        offset = decl.range.start;
        let brief = decl
            .comment
            .map(|span| syntax::comment_text(text, span))
            .unwrap_or_else(|| intent(model, path));
        let full = SourceSnapshot {
            file,
            first_line: line,
            text: text[decl.range].to_owned(),
        };
        let signature = decl.content["Body"].as_str().and_then(|body| {
            let head = full.text.strip_suffix(body)?;
            Some(SourceSnapshot {
                file,
                first_line: line,
                text: format!("{head}{{ … }}"),
            })
        });
        result.push((
            path,
            Revision {
                brief,
                full,
                signature,
            },
        ));
    }
    Some(result)
}

fn intent(model: &Inspector, path: Name) -> String {
    model
        .value(path, Group::Brief, "Intent")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .into()
}

struct Package {
    files: Vec<File>,
    original: Inspector,
    proposed: Inspector,
}

impl Package {
    fn load(model: &Inspector, name: Name, revision: Option<usize>) -> Self {
        let (request, proposal) = model.package_review(name, revision).unwrap();
        let (before, after) = request.package_models(proposal);
        let mut paths: Vec<_> = request.files.iter().map(|s| s.file).collect();
        for change in &proposal.files {
            if !paths.contains(&change.path) {
                paths.push(change.path);
            }
        }
        let files = paths
            .into_iter()
            .map(|file| {
                let old = request
                    .files
                    .iter()
                    .find(|s| s.file == file)
                    .map(|s| s.text.as_str());
                let new = proposal
                    .files
                    .iter()
                    .find(|f| f.path == file)
                    .map_or(old, |f| f.text.as_deref());
                // Fall back to the file diff when either revision cannot be mapped to
                // declarations. A parse error must not appear as a list of removals.
                let original =
                    old.map_or_else(|| Some(Vec::new()), |s| revisions(file, s, &before));
                let suggested =
                    new.map_or_else(|| Some(Vec::new()), |s| revisions(file, s, &after));
                let (original, suggested) = original.zip(suggested).unwrap_or_default();
                let mut rows: Vec<_> = original
                    .into_iter()
                    .map(|(path, revision)| Entry {
                        path,
                        kind: before.catalog().kind(path),
                        before: Some(revision),
                        after: None,
                    })
                    .collect();
                let indices: HashMap<_, _> =
                    rows.iter().enumerate().map(|(i, r)| (r.path, i)).collect();
                for (path, revision) in suggested {
                    if let Some(&index) = indices.get(path) {
                        rows[index].after = Some(revision);
                    } else {
                        rows.push(Entry {
                            path,
                            kind: after.catalog().kind(path),
                            before: None,
                            after: Some(revision),
                        });
                    }
                }
                let brief = if old.is_some() {
                    intent(&before, file)
                } else {
                    intent(&after, file)
                };
                let revision = |text: &str| Revision {
                    full: SourceSnapshot {
                        file,
                        first_line: 1,
                        text: text.into(),
                    },
                    brief: brief.clone(),
                    signature: None,
                };
                let entry = Entry {
                    path: file,
                    kind: "Go source file",
                    before: old.map(revision),
                    after: new.map(revision),
                };
                File {
                    entry,
                    rows,
                    before: Default::default(),
                    after: Default::default(),
                }
            })
            .collect();
        Self {
            files,
            original: before,
            proposed: after,
        }
    }
}

struct Viewer<'a> {
    g: &'a WorkspaceScreen,
    before: Option<&'a Code>,
    after: Option<&'a Code>,
    source: &'static SourceView,
    mode: ReviewMode,
    theme: Theme,
}

#[derive(Default)]
struct ReviewState {
    proposal: (usize, Option<usize>),
    layers: Option<Entity<Layers>>,
}

pub(in crate::project::go) fn render(
    g: &WorkspaceScreen,
    name: Name,
    revision: Option<usize>,
    mode: ReviewMode,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let package = window
        .use_keyed_state(("revisions", revision.map_or(0, |i| i + 1)), cx, |_, cx| {
            Rc::new(Package::load(
                g.session().inspector.read(cx),
                name,
                revision,
            ))
        })
        .read(cx)
        .clone();
    let request = g
        .session()
        .inspector
        .read(cx)
        .package_review(name, revision)
        .unwrap()
        .0;
    let proposal = (request.attempt, revision);
    let state = g.session().editor.update(cx, |editor, cx| {
        let saved = editor.view_state::<ReviewState>(name, cx);
        saved.update(cx, |review, cx| {
            if review.proposal != proposal {
                review.proposal = proposal;
                review.layers = None;
            }
            review
                .layers
                .get_or_insert_with(|| cx.new(|_| Layers::default()))
                .clone()
        })
    });
    let t = g.theme;
    let source = package
        .proposed
        .catalog()
        .custom_type("Go source file")
        .unwrap()
        .source
        .as_ref()
        .unwrap();
    let show = state.read(cx).show_unchanged;
    let query = state.read(cx).query.trim().to_lowercase();
    let matches = |entry: &Entry| {
        file_name(entry.path).to_lowercase().contains(&query)
            || entry.kind.to_lowercase().contains(&query)
    };
    let groups = package
        .files
        .iter()
        .filter_map(|file| {
            if !file.entry.visible(mode, show) {
                return None;
            }
            let all = query.is_empty() || matches(&file.entry);
            let rows: Vec<_> = file
                .rows
                .iter()
                .filter(|row| row.visible(mode, show) && (all || matches(row)))
                .collect();
            (all || !rows.is_empty()).then_some((file, rows))
        })
        .collect::<Vec<_>>();
    let count = groups.iter().map(|(_, rows)| rows.len()).sum();
    let controls = state.clone();
    let info = div()
        .flex()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap(px(8.))
        .meta_text()
        .text_color(t.muted_foreground)
        .when(mode.is_diff(), |s| {
            s.child(
                Checkbox::new("context", "Show unchanged", show)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        controls.update(cx, |s, _| s.show_unchanged = !show);
                        cx.notify();
                    }))
                    .render(t)
                    .debug_selector(|| "go-review-context".into()),
            )
        })
        .child(div().ml_auto().child(stats(count, groups.len())));
    let mut list = column()
        .pt(px(12.))
        .gap(px(12.))
        .child(toolbar(&state, t, window, cx))
        .child(info);
    if groups.is_empty() {
        return list.child(no_matches(t));
    }
    for (file, rows) in groups {
        let entry = &file.entry;
        let path = entry.path;
        let hidden = if query.is_empty() {
            state.read(cx).hidden.contains(path)
        } else {
            state.read(cx).hidden_matches.contains(path)
        };
        let header = file_header(
            g,
            path,
            hidden,
            &state,
            Some((entry.brief(mode), entry.change(mode))),
            cx,
        );
        let mut group = column().child(header);
        if !hidden {
            let raw = state.read(cx).source.contains(path) || rows.is_empty();
            let expanded = !raw
                && rows
                    .iter()
                    .any(|r| state.read(cx).level(r.path) != Layer::Briefs);
            let mut viewer = Viewer {
                g,
                source,
                mode,
                theme: t,
                before: None,
                after: None,
            };
            if expanded {
                let theme = usize::from(t.dark);
                if matches!(mode, ReviewMode::Before | ReviewMode::SideBySide)
                    || rows
                        .iter()
                        .any(|r| r.after.is_none() || r.modified_members())
                {
                    viewer.before = entry.before.as_ref().map(|r| {
                        file.before[theme].get_or_init(|| {
                            Code::review(&package.original, path, &r.full.text, t, window)
                        })
                    });
                }
                if mode != ReviewMode::Before && rows.iter().any(|r| r.after.is_some()) {
                    viewer.after = entry.after.as_ref().map(|r| {
                        file.after[theme].get_or_init(|| {
                            Code::review(&package.proposed, path, &r.full.text, t, window)
                        })
                    });
                }
            }
            if raw {
                group = group.child(
                    window.with_element_namespace(("source".into(), path), |window| {
                        entry.diff(&viewer, true, window, cx)
                    }),
                );
            } else {
                let mut items = column().pt(px(4.));
                for row in rows {
                    let child = window
                        .with_element_namespace(("peek".into(), row.path), |window| {
                            row.row(&viewer, &state, window, cx)
                        });
                    items = items.child(column().id(("peek".into(), row.path)).child(child));
                }
                group = group.child(items);
            }
        }
        list = list.child(group);
    }
    list
}
