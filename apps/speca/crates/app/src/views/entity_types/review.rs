use super::{
    Cx, Handler, Name, affected, apply, close, column, heading, muted, open_file, row, trigger,
};
use crate::{
    WorkspaceScreen,
    models::inspector::types::{Release, Review, Source},
};
use components::{Button, ButtonSize, ButtonVariant, Checkbox, Field, Icon, Theme, UiText};
use gpui::{Div, FontWeight, Role, SharedString, div, prelude::*, px};
use std::rc::Rc;

impl WorkspaceScreen {
    pub fn review_package(&mut self, package: Name, cx: &mut Cx) {
        let root = self.sidebar.catalog.library.root;
        let state = &mut self.session_mut().type_editor;
        state.reviewing = Some(package);
        state.keep = false;
        self.session()
            .editor
            .update(cx, |editor, _| editor.scroll_to_top(root));
        open_file(self, root, cx);
    }
}

pub(super) fn incomplete(g: &WorkspaceScreen, review: &Review, cx: &Cx) -> bool {
    let model = g.session().inspector.read(cx);
    let editor = g.session().editor.read(cx);
    review.changed_types.iter().any(|&ty| {
        model
            .instances(ty)
            .any(|path| editor.file_incomplete(model.catalog(), model.catalog().key(path)))
    })
}

pub struct UpdateBlocker {
    pub reason: SharedString,
    pub target: Option<(Name, SharedString)>,
}

#[derive(Default)]
pub struct UpdateReport {
    pub blockers: Vec<UpdateBlocker>,
    pub changes: Vec<SharedString>,
    pub affected: usize,
    pub references: usize,
    pub invalid: bool,
    pub unfinished: bool,
    pub keep_references: Option<bool>,
}

enum ReportAction {
    Open(Name),
    KeepReferences(bool),
}

pub(super) fn report(review: &Review, g: &WorkspaceScreen, cx: &Cx) -> Div {
    let report = UpdateReport {
        blockers: review
            .blockers
            .iter()
            .map(|item| UpdateBlocker {
                reason: item.reason.clone().into(),
                target: item.path.map(|path| (path, g.sidebar.catalog.label(path))),
            })
            .collect(),
        changes: review.changes.iter().cloned().map(Into::into).collect(),
        affected: review.affected_count(),
        references: review.references,
        invalid: review.invalid,
        unfinished: incomplete(g, review, cx),
        keep_references: review
            .removes_references()
            .then_some(g.session().type_editor.keep),
    };
    let on_action = cx.listener(|g, action: &ReportAction, _, cx| match *action {
        ReportAction::Open(path) => {
            close(g, cx);
            open_file(g, path, cx);
        }
        ReportAction::KeepReferences(keep) => {
            g.session_mut().type_editor.keep = keep;
            cx.notify();
        }
    });
    report.render_with(g.theme, Some(Rc::new(on_action)))
}

impl UpdateReport {
    pub fn render(self, t: Theme) -> Div {
        self.render_with(t, None)
    }

    fn blockers(&self, t: Theme, on_action: &Option<Handler<ReportAction>>) -> Div {
        column()
            .gap_1()
            .children(self.blockers.iter().enumerate().map(|(i, item)| {
                let Some((path, label)) = &item.target else {
                    return div()
                        .id(("blocker", i))
                        .child(Field::error_message(item.reason.clone(), t));
                };
                let path = *path;
                row()
                    .id(("blocker", i))
                    .role(Role::Button)
                    .tab_index(0)
                    .cursor_pointer()
                    .aria_label(format!("Open {label}"))
                    .aria_description(item.reason.clone())
                    .debug_selector(move || format!("Blockers-{path}"))
                    .py_1()
                    .px(px(6.))
                    .mx(px(-6.))
                    .rounded_md()
                    .hover(|s| s.bg(t.muted))
                    .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
                    .child(Icon::Tag.render(14., t.chart[3]))
                    .child(div().flex_1().child(item.reason.clone()))
                    .child(Icon::ArrowSquareOut.render(14., t.muted_foreground))
                    .on_click(trigger(on_action, ReportAction::Open(path)))
            }))
    }

    fn render_with(self, t: Theme, on_action: Option<Handler<ReportAction>>) -> Div {
        let blocked = !self.blockers.is_empty() || self.unfinished;
        column()
            .gap_3()
            .when(blocked, |s| {
                s.child(
                    row()
                        .text_color(t.destructive)
                        .debug_selector(|| "update-blocked".into())
                        .child(Icon::Warning.render(16., t.destructive))
                        .child("Changes blocked. Nothing will be applied."),
                )
            })
            .when(self.unfinished, |s| {
                s.child(Field::error_message(
                    "Finish editing incomplete values before applying these changes.",
                    t,
                ))
            })
            .when(!self.blockers.is_empty(), |s| {
                s.child(self.blockers(t, &on_action))
            })
            .when(!self.changes.is_empty(), |s| {
                s.child(
                    column()
                        .gap_1()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Proposed changes"),
                        )
                        .children(self.changes.iter().map(|message| {
                            row()
                                .child(Icon::GitDiff.render(14., t.muted_foreground))
                                .child(div().flex_1().child(message.clone()))
                        })),
                )
            })
            .when(self.affected > 0, |s| {
                s.child(
                    column()
                        .gap_1()
                        .child(affected(self.affected))
                        .when(self.references > 0, |s| {
                            let refs = match self.references {
                                1 => "1 field reference".into(),
                                n => format!("{n} field references"),
                            };
                            s.child(muted(format!("{refs} affected."), t))
                        })
                        .when(self.invalid, |s| {
                            s.child(
                                row()
                                    .meta_text()
                                    .child(Icon::Warning.render(14., t.chart[4]))
                                    .child("Unset or invalid values will need attention."),
                            )
                        }),
                )
            })
            .when_some(self.keep_references.filter(|_| !blocked), |s, keep| {
                s.child(
                    column()
                        .gap_1()
                        .child(
                            Checkbox::new(
                                "keep-field-links",
                                "Keep references to deleted fields",
                                keep,
                            )
                            .on_click(trigger(&on_action, ReportAction::KeepReferences(!keep)))
                            .render(t)
                            .self_start()
                            .debug_selector(|| "keep-field-links".into()),
                        )
                        .child(muted(
                            if keep {
                                "Unresolved references will make their owners invalid."
                            } else {
                                "References to deleted fields will be removed."
                            },
                            t,
                        )),
                )
            })
    }
}

/// A package revision and its actions, with a slot for the impact report.
pub struct PackageUpdate {
    pub name: Name,
    pub repository: Name,
    pub path: Name,
    pub current: Option<Name>,
    pub revision: Name,
    pub blocked: bool,
}

enum UpdateAction {
    Cancel,
    Confirm,
}

pub(super) fn package(release: &Release, g: &WorkspaceScreen, cx: &Cx) -> Div {
    let catalog = &g.sidebar.catalog;
    let library = &catalog.library;
    let update = library.install(release);
    let review = g.session().inspector.read(cx).review(&update);
    let name = release.package.name;
    let Source::Git {
        repository,
        path,
        revision,
    } = release.package.source
    else {
        unreachable!()
    };
    let (current, message) = match library.package(name).map(|p| p.source) {
        Some(Source::Git { revision: old, .. }) => (
            Some(old),
            format!("Updated {name} from {old} to {revision}."),
        ),
        _ => (None, format!("Installed {name} at {revision}.")),
    };
    let root = library.root;
    let blocked = !review.blockers.is_empty()
        || incomplete(g, &review, cx)
        || update.packages.is_empty()
        || !g.can_edit(catalog.key(root), cx);
    let on_action = cx.listener(move |g, action: &UpdateAction, _, cx| match action {
        UpdateAction::Cancel => {
            g.session_mut().type_editor.reviewing = None;
            cx.notify();
        }
        UpdateAction::Confirm => apply(g, update.clone(), root, message.clone(), cx),
    });
    PackageUpdate {
        name,
        repository,
        path,
        current,
        revision,
        blocked,
    }
    .render_with(report(&review, g, cx), g.theme, Some(Rc::new(on_action)))
}

impl PackageUpdate {
    pub fn render(self, report: impl IntoElement, t: Theme) -> Div {
        self.render_with(report, t, None)
    }

    fn render_with(
        self,
        report: impl IntoElement,
        t: Theme,
        on_action: Option<Handler<UpdateAction>>,
    ) -> Div {
        let Self {
            name,
            repository,
            path,
            current,
            revision,
            blocked,
        } = self;
        let (title, action, versions) = match current {
            Some(old) => (
                format!("Update {name}"),
                "Apply update",
                format!("{old} → {revision} (HEAD)"),
            ),
            None => (
                format!("Install {name}"),
                "Install package",
                format!("{revision} (HEAD)"),
            ),
        };
        let cancel = Button::new("cancel-update", "Cancel")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_click(trigger(&on_action, UpdateAction::Cancel))
            .render(t)
            .debug_selector(|| "cancel-update".into());
        let confirm = Button::new("apply-update", action)
            .size(ButtonSize::Small)
            .disabled(blocked)
            .on_click(trigger(&on_action, UpdateAction::Confirm))
            .render(t)
            .debug_selector(|| "apply-update".into());
        column()
            .gap(px(16.))
            .child(
                row()
                    .flex_wrap()
                    .child(heading(title).mr_auto())
                    .child(cancel)
                    .child(confirm),
            )
            .child(
                column()
                    .gap_1()
                    .child(muted(format!("{repository} / {path}"), t))
                    .child(
                        row()
                            .meta_text()
                            .child(Icon::GitCommit.render(14., t.muted_foreground))
                            .child(versions),
                    ),
            )
            .child(report)
    }
}
