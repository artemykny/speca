use super::{Group, Mode, Name, State, WorkspaceScreen, column, content_diff, line, source_diff};
use crate::{
    entities::SourceSnapshot,
    models::inspector::refresh::{Conflict, Resolution, Version},
    views::propagation::review_toggle,
};
use components::{Button, ButtonSize, ButtonVariant, Icon, Theme, UiText};
use gpui::{Context, Div, Role, Window, prelude::*, px};
use serde_json::Value;

pub(super) fn render(
    g: &WorkspaceScreen,
    name: Name,
    mode: Mode,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let r = &g.session().inspector.read(cx).refreshes[name];
    let attempt = r.request.attempt;
    // The existing review row already names this file and owns its controls.
    if r.file_conflict().is_some() {
        return comparison(g, name, name, mode, window, cx);
    }
    let mut files: Vec<_> = r.report.edited_files().collect();
    if files.is_empty() {
        files.push(r.conflicts[0].file);
    }
    let t = g.theme;
    let mut body = column();
    for file in files {
        let r = &g.session().inspector.read(cx).refreshes[name];
        let conflict = r.conflicts.iter().find(|c| c.file == file);
        let revision = conflict
            .filter(|c| c.resolution.is_none())
            .map(|c| c.revision);
        let pending = revision.is_some();
        let label = match conflict.map(|c| c.resolution) {
            None => "Applied",
            Some(None) => "Conflict",
            Some(Some(choice)) => choice.label(),
        };
        let (icon, tint) = if pending {
            (Icon::Warning, t.chart[4])
        } else {
            (Icon::CheckCircle, t.chart[2])
        };
        let item = window.with_element_namespace(("conflict".into(), file), |window| {
            let expanded = window.use_keyed_state(("open", attempt), cx, move |_, _| pending);
            let open = *expanded.read(cx);
            let toggle = review_toggle(g, file, open, cx)
                .debug_selector(move || format!("conflict-toggle-{file}"))
                .on_click(cx.listener(move |_, _, _, cx| {
                    expanded.update(cx, |open, _| *open = !*open);
                    cx.notify();
                }));
            let status = line()
                .id("status")
                .role(Role::Status)
                .aria_label(label)
                .debug_selector(move || format!("conflict-{label}-{file}"))
                .flex_none()
                .meta_text()
                .text_color(tint)
                .child(icon.render(15., tint))
                .child(label);
            let header = line()
                .flex_wrap()
                .child(line().flex_1().min_w(px(184.)).child(toggle).child(status))
                .when_some(revision.filter(|_| open), |s, revision| {
                    let session = g.session();
                    let paused = session.file_state(file, cx).unsaved()
                        || session.file_state(name, cx).unsaved();
                    s.child(actions(t, name, file, revision, paused, cx))
                });
            column()
                .id(("file-review".into(), file))
                .role(Role::Group)
                .aria_label(file)
                .py(px(5.))
                .border_b_1()
                .border_color(t.border.opacity(0.7))
                .child(header)
                .when(open, |s| {
                    s.child(
                        comparison(g, name, file, mode, window, cx)
                            .ml(px(28.))
                            .mr(px(8.))
                            .pb(px(6.)),
                    )
                })
        });
        body = body.child(item);
    }
    body
}

pub(in super::super) fn actions(
    t: Theme,
    name: Name,
    file: Name,
    revision: usize,
    paused: bool,
    cx: &Context<WorkspaceScreen>,
) -> Div {
    resolution_controls(file, paused, t, |button, choice| {
        button.on_click(
            cx.listener(move |g, _, _, cx| g.resolve_conflict(name, file, revision, choice, cx)),
        )
    })
}

pub(in super::super) fn conflict_actions(file: Name, t: Theme) -> Div {
    resolution_controls(file, false, t, |button, _| button)
}

fn resolution_controls(
    file: Name,
    paused: bool,
    t: Theme,
    bind: impl Fn(Button, Resolution) -> Button,
) -> Div {
    let button = |choice, id: Name, label: Name, icon, tint| {
        let button = Button::new(id, label)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Outline)
            .icon(icon)
            .icon_color(tint)
            .disabled(paused);
        bind(button, choice)
            .render(t)
            .debug_selector(move || format!("{id}-{file}"))
    };
    line()
        .flex_wrap()
        .ml_auto()
        .child(button(
            Resolution::Disk,
            "keep-disk",
            "Keep disk",
            Icon::Minus,
            t.destructive,
        ))
        .child(button(
            Resolution::Refresh,
            "accept-refresh",
            "Accept refresh",
            Icon::Plus,
            t.chart[2],
        ))
}

fn comparison(
    g: &WorkspaceScreen,
    name: Name,
    file: Name,
    mode: Mode,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let state = window.use_keyed_state("fields", cx, |_, _| State::default());
    let model = g.session().inspector.read(cx);
    let r = &model.refreshes[name];
    let conflict = r.conflicts.iter().find(|c| c.file == file);
    let (disk, proposed) = match conflict {
        Some(Conflict {
            disk: Version::Fields(disk),
            proposed: Version::Fields(proposed),
            ..
        }) => {
            let fields = model.catalog().schema(model.catalog().kind(name)).fields;
            let edits: Vec<_> = fields
                .iter()
                .filter(|f| f.group == Group::Content && disk.get(f.name) != proposed.get(f.name))
                .map(|f| (f.name, proposed.get(f.name).unwrap_or(&Value::Null)))
                .collect();
            return content_diff(fields, disk, &edits, &state, mode, g.theme, cx);
        }
        Some(Conflict {
            disk: Version::Source(disk),
            proposed: Version::Source(proposed),
            ..
        }) => (disk.as_deref(), proposed.as_deref()),
        _ => {
            let before = r
                .request
                .files
                .iter()
                .find(|s| s.file == file)
                .map(|s| s.text.as_str());
            let after = r
                .report
                .package()
                .and_then(|p| p.files.iter().find(|f| f.path == file))
                .and_then(|edit| edit.text.as_deref());
            (before, after)
        }
    };
    let Some(view) = model
        .catalog()
        .source_view(file)
        .or_else(|| r.request.catalog.source_view(file))
        .or_else(|| r.report.package()?.catalog.source_view(file))
    else {
        return column();
    };
    let [before, after] = [disk, proposed].map(|text| SourceSnapshot {
        file,
        first_line: 1,
        text: text.unwrap_or_default().into(),
    });
    let attempt = r.request.attempt;
    let revision = conflict.map_or(0, |c| c.revision);
    window.with_element_namespace(("attempt", attempt), |window| {
        window.with_element_namespace(("revision", revision), |window| {
            source_diff(view, mode, &before, &after, g.theme, window, cx)
        })
    })
}
