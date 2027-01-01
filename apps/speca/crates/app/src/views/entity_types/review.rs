use super::{Cx, Name, affected, apply, close, column, heading, muted, open_file, row};
use crate::{
    WorkspaceScreen,
    models::inspector::types::{Release, Review, Source},
};
use components::{Button, ButtonSize, ButtonVariant, Checkbox, Field, Icon, UiText};
use gpui::{Div, FontWeight, Role, div, prelude::*, px};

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

fn blockers(review: &Review, g: &WorkspaceScreen, cx: &Cx) -> Div {
    let t = g.theme;
    column()
        .gap_1()
        .children(review.blockers.iter().enumerate().map(|(i, item)| {
            let Some(path) = item.path else {
                return div()
                    .id(("blocker", i))
                    .child(Field::error_message(item.reason.clone(), t));
            };
            row()
                .id(("blocker", i))
                .role(Role::Button)
                .tab_index(0)
                .cursor_pointer()
                .aria_label(format!("Open {}", g.sidebar.catalog.label(path)))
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
                .on_click(cx.listener(move |g, _, _, cx| {
                    close(g, cx);
                    open_file(g, path, cx);
                }))
        }))
}

pub(super) fn report(review: &Review, g: &WorkspaceScreen, cx: &Cx) -> Div {
    let t = g.theme;
    let keep = g.session().type_editor.keep;
    let unfinished = incomplete(g, review, cx);
    let blocked = !review.blockers.is_empty() || unfinished;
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
        .when(unfinished, |s| {
            s.child(Field::error_message(
                "Finish editing incomplete values before applying these changes.",
                t,
            ))
        })
        .when(!review.blockers.is_empty(), |s| {
            s.child(blockers(review, g, cx))
        })
        .when(!review.changes.is_empty(), |s| {
            s.child(
                column()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Proposed changes"),
                    )
                    .children(review.changes.iter().map(|message| {
                        row()
                            .child(Icon::GitDiff.render(14., t.muted_foreground))
                            .child(div().flex_1().child(message.clone()))
                    })),
            )
        })
        .when(review.affected_count() > 0, |s| {
            s.child(
                column()
                    .gap_1()
                    .child(affected(review.affected_count()))
                    .when(review.references > 0, |s| {
                        let refs = match review.references {
                            1 => "1 field reference".into(),
                            n => format!("{n} field references"),
                        };
                        s.child(muted(format!("{refs} affected."), t))
                    })
                    .when(review.invalid, |s| {
                        s.child(
                            row()
                                .meta_text()
                                .child(Icon::Warning.render(14., t.chart[4]))
                                .child("Unset or invalid values will need attention."),
                        )
                    }),
            )
        })
        .when(review.removes_references() && !blocked, |s| {
            s.child(
                column()
                    .gap_1()
                    .child(
                        Checkbox::new(
                            "keep-field-links",
                            "Keep references to deleted fields",
                            keep,
                        )
                        .on_click(cx.listener(move |g, _, _, cx| {
                            g.session_mut().type_editor.keep = !keep;
                            cx.notify();
                        }))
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

pub(super) fn package(release: &Release, g: &WorkspaceScreen, cx: &Cx) -> Div {
    let t = g.theme;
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
    let (title, action, versions, message) = match library.package(name).map(|p| p.source) {
        Some(Source::Git { revision: old, .. }) => (
            format!("Update {name}"),
            "Apply update",
            format!("{old} → {revision} (HEAD)"),
            format!("Updated {name} from {old} to {revision}."),
        ),
        _ => (
            format!("Install {name}"),
            "Install package",
            format!("{revision} (HEAD)"),
            format!("Installed {name} at {revision}."),
        ),
    };
    let root = library.root;
    let blocked = !review.blockers.is_empty()
        || incomplete(g, &review, cx)
        || update.packages.is_empty()
        || !g.can_edit(catalog.key(root), cx);
    let cancel = Button::new("cancel-update", "Cancel")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small)
        .on_click(cx.listener(|g, _, _, cx| {
            g.session_mut().type_editor.reviewing = None;
            cx.notify();
        }))
        .render(t)
        .debug_selector(|| "cancel-update".into());
    let confirm = Button::new("apply-update", action)
        .size(ButtonSize::Small)
        .disabled(blocked)
        .on_click(
            cx.listener(move |g, _, _, cx| apply(g, update.clone(), root, message.clone(), cx)),
        )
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
        .child(report(&review, g, cx))
}
