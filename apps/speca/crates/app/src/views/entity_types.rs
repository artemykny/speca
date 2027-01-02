mod definition;
mod editor;
mod packages;
mod review;
mod source;

use crate::{
    WorkspaceScreen,
    models::{
        fields::Kind,
        inspector::types::{Definition, Package, Source, Update, symbol},
    },
    views::window_layout::open_file,
};
use components::{
    Button, ButtonSize, ButtonVariant, Dialog, DialogAction, Field, Icon, Input, Label, Theme,
    UiText, control_focus,
};
pub(super) use definition::definition;
pub use definition::{TypeDefinition, TypeMembers};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*,
};
pub(super) use packages::packages;
pub use packages::{PackageGroup, PackageList, PackageStatus, PackageType};
pub use review::{PackageUpdate, UpdateBlocker, UpdateReport};
pub use source::{PackageOffer, PackageSource};
use std::rc::Rc;

type Name = &'static str;
type Cx<'a> = Context<'a, WorkspaceScreen>;

// Bind a control to a view action without giving the view a workspace session.
type Handler<A> = Rc<dyn Fn(&A, &mut Window, &mut App)>;

fn trigger<A: 'static, E>(
    handler: &Option<Handler<A>>,
    action: A,
) -> impl Fn(&E, &mut Window, &mut App) + use<A, E> {
    let handler = handler.clone();
    move |_, window, cx| {
        if let Some(handler) = &handler {
            handler(&action, window, cx);
        }
    }
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) dialog: Option<Draft>,
    reviewing: Option<Name>,
    keep: bool,
    notice: Option<Notice>,
}

struct Notice {
    target: Name,
    message: String,
}

pub(crate) enum Draft {
    Create {
        existing: Option<Name>,
        package: String,
        ty: String,
    },
    Install(source::Install),
    Member(editor::Editor),
    Confirm {
        target: Name,
        title: String,
        action: Name,
        update: Update,
    },
}

fn show(g: &mut WorkspaceScreen, dialog: Draft, cx: &mut Cx) {
    let state = &mut g.session_mut().type_editor;
    state.dialog = Some(dialog);
    state.keep = false;
    cx.notify();
}

fn close(g: &mut WorkspaceScreen, cx: &mut Cx) {
    g.session_mut().type_editor.dialog = None;
    cx.notify();
}

fn row() -> Div {
    div().flex().min_w_0().items_center().gap_2()
}

fn column() -> Div {
    div().flex().flex_col().min_w_0().flex_none()
}

fn muted(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .meta_text()
        .text_color(t.muted_foreground)
        .child(text.into())
}

fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .heading_text()
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

fn kind_icon(kind: Kind) -> Icon {
    match kind {
        Kind::Text => Icon::Type,
        Kind::Markdown => Icon::FileText,
        Kind::Choice(_) => Icon::Checkbox,
        Kind::Number => Icon::ChartBar,
        Kind::Boolean => Icon::Toggle,
        Kind::Entity(_) => Icon::Tag,
        Kind::Array(_) => Icon::Rows,
        Kind::Map(_) => Icon::Table,
    }
}

fn action(id: Name, label: impl Into<SharedString>, icon: Icon) -> Button {
    Button::new(id, label)
        .icon(icon)
        .size(ButtonSize::ExtraSmall)
        .variant(ButtonVariant::Ghost)
}

fn count(n: usize) -> String {
    if n == 1 {
        "1 entity".into()
    } else {
        format!("{n} entities")
    }
}

fn affected(n: usize) -> Stateful<Div> {
    let label = format!("Affects {}", count(n));
    div()
        .id("type-impact")
        .role(Role::Status)
        .aria_label(label.clone())
        .font_weight(FontWeight::MEDIUM)
        .child(label)
}

fn input(
    id: Name,
    label: Name,
    value: &str,
    change: impl Fn(&mut Draft, &String) + 'static,
    t: Theme,
    window: &mut Window,
    cx: &mut Cx,
) -> Stateful<Div> {
    let control =
        Input::new(id, value.to_owned()).on_change(cx.listener(move |g, value: &String, _, cx| {
            if let Some(draft) = &mut g.session_mut().type_editor.dialog {
                change(draft, value);
                cx.notify();
            }
        }));
    input_field(id, label, control, t, window, cx)
}

fn input_field(
    id: Name,
    label: Name,
    control: Input,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let focus = control_focus(("focus".into(), id), window, cx);
    let control = control
        .focus_handle(&focus)
        .render(t, window, cx)
        .aria_label(label)
        .w_full()
        .debug_selector(move || id.into());
    Field::new(
        ("field".into(), id),
        Label::new(label).for_control(&focus),
        control,
    )
    .render(t)
}

fn notice(path: Name, g: &WorkspaceScreen, cx: &Cx) -> Option<Div> {
    let result = g.session().type_editor.notice.as_ref()?;
    if result.target != path {
        return None;
    }
    let t = g.theme;
    let message = row()
        .py_1()
        .child(Icon::CheckCircle.render(15., t.chart[2]))
        .child(
            div()
                .id("type-result")
                .role(Role::Status)
                .aria_label(result.message.clone())
                .flex_1()
                .min_w_0()
                .child(result.message.clone())
                .debug_selector(|| "type-result".into()),
        )
        .child(
            Button::icon_action(
                "dismiss-result",
                "Dismiss",
                Icon::Close.render(14., t.muted_foreground),
            )
            .on_click(cx.listener(|g, _, _, cx| {
                g.session_mut().type_editor.notice = None;
                cx.notify();
            }))
            .render(t),
        );
    Some(message)
}

fn apply(g: &mut WorkspaceScreen, update: Update, target: Name, message: String, cx: &mut Cx) {
    let previous = &g.sidebar.catalog;
    if !g.can_edit(previous.key(previous.library.root), cx) {
        return;
    }
    let session = g.session();
    let review = session.inspector.read(cx).review(&update);
    let keep = session.type_editor.keep;
    if review::incomplete(g, &review, cx)
        || !session
            .inspector
            .update(cx, |model, _| model.apply_types(update, keep))
    {
        return;
    }
    let catalog = session.inspector.read(cx).catalog().clone();
    session
        .navigation
        .update(cx, |nav, _| nav.close_removed(previous, &catalog));
    session.editor.update(cx, |editor, _| {
        editor.reload_types(&catalog, &review.changed_types)
    });
    let message = if target == previous.library.root && review.affected_count() > 0 {
        format!("{message} {} affected.", count(review.affected_count()))
    } else {
        message
    };
    let state = &mut g.session_mut().type_editor;
    *state = State {
        notice: Some(Notice { target, message }),
        ..State::default()
    };
    let path = catalog.path(target).unwrap_or(target);
    g.session().sidebar.reveal_child(&catalog, path, cx);
    open_file(g, path, cx);
}

fn submit(g: &mut WorkspaceScreen, cx: &mut Cx) {
    let Some(draft) = g.session_mut().type_editor.dialog.take() else {
        return;
    };
    let library = &g.sidebar.catalog.library;
    match draft {
        Draft::Create {
            existing,
            package,
            ty,
        } => {
            let name = symbol(&ty);
            let mut package = existing
                .and_then(|id| library.package(id))
                .cloned()
                .unwrap_or_else(|| Package {
                    name: symbol(&package),
                    source: Source::Local,
                    types: vec![],
                });
            package.types.push(Definition {
                name,
                ..Definition::default()
            });
            let message = format!("{name} is available in {}.", package.name);
            apply(g, Update::local(package), name, message, cx);
        }
        Draft::Install(form) => {
            if let Some(release) = form.selected(g) {
                let name = release.package.name;
                g.review_package(name, cx);
            }
        }
        Draft::Member(editor) => editor.submit(g, cx),
        Draft::Confirm { target, update, .. } => {
            apply(g, update, target, "Changes applied.".into(), cx);
        }
    }
}

pub(crate) fn dialog(g: &WorkspaceScreen, window: &mut Window, cx: &mut Cx) -> Option<AnyElement> {
    let state = &g.session().type_editor;
    let dialog = match state.dialog.as_ref()? {
        Draft::Create {
            existing,
            package,
            ty,
        } => packages::create(*existing, package, ty, g, window, cx),
        Draft::Install(form) => form.dialog(g, window, cx),
        Draft::Member(editor) => editor.dialog(g, window, cx),
        Draft::Confirm {
            title,
            action,
            update,
            ..
        } => {
            let review = g.session().inspector.read(cx).review(update);
            Dialog::new("confirm-type", title.clone())
                .body(review::report(&review, g, cx))
                .cancel("Cancel")
                .confirm(*action)
                .confirm_variant(if review.destructive {
                    ButtonVariant::Destructive
                } else {
                    ButtonVariant::Default
                })
                .confirm_disabled(!review.blockers.is_empty() || review::incomplete(g, &review, cx))
        }
    };
    Some(
        dialog
            .on_action(cx.listener(|g, action, _, cx| {
                if *action == DialogAction::Confirm {
                    submit(g, cx);
                } else {
                    close(g, cx);
                }
            }))
            .render(g.theme, window, cx),
    )
}
