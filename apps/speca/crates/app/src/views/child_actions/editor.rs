use super::{Destination, Draft, Name, Origin, set};
use crate::{WorkspaceScreen, views::window_layout::open_file};
use components::{Button, Field, Icon, Input, InputSize, Theme};
use gpui::{
    App, Context, Div, FocusHandle, Hsla, SharedString, Stateful, Window, div, prelude::*, px,
};
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edit {
    New(Destination, Name),
    Rename(Name),
}

#[derive(Clone)]
pub(crate) struct Editor {
    pub edit: Edit,
    origin: Origin,
    name: String,
    focus: FocusHandle,
    reveal: Cell<bool>,
}

impl Editor {
    pub(super) fn start(
        edit: Edit,
        origin: Origin,
        g: &mut WorkspaceScreen,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) {
        let name = match edit {
            Edit::New(dest, _) => {
                match origin {
                    Origin::Table => g.session().editor.update(cx, |editor, _| {
                        editor.set_collapsed(dest.parent, dest.field, false);
                    }),
                    Origin::Tree => g.session().sidebar.expand_parent(dest.parent, cx),
                }
                let catalog = &g.sidebar.catalog;
                let schema = catalog.schema(catalog.kind(catalog.key(dest.parent)));
                schema
                    .children
                    .iter()
                    .find(|f| f.name == dest.field && f.named)
                    .map_or_else(String::new, |f| f.name.to_owned())
            }
            Edit::Rename(path) => g.sidebar.catalog.label(path).to_string(),
        };
        let focus = cx.focus_handle().tab_index(0).tab_stop(true);
        let input = focus.clone();
        window.on_next_frame(move |window, cx| input.focus(window, cx));
        set(
            g,
            Some(Draft::Edit(Self {
                edit,
                origin,
                name,
                focus,
                reveal: Cell::new(true),
            })),
            cx,
        );
    }

    pub(in crate::views) fn current(g: &WorkspaceScreen, origin: Origin) -> Option<&Self> {
        match &g.session().child_action {
            Some(Draft::Edit(editor)) if editor.origin == origin => Some(editor),
            _ => None,
        }
    }

    pub(in crate::views) fn take_reveal(&self) -> bool {
        self.reveal.take()
    }

    fn error(&self, g: &WorkspaceScreen) -> Option<Name> {
        let catalog = &g.sidebar.catalog;
        let (parent, except) = match self.edit {
            Edit::New(dest, _) => (dest.parent, None),
            Edit::Rename(path) => (catalog.parent(path)?, Some(path)),
        };
        catalog.name_error(parent, except, self.name.trim())
    }

    fn submit(g: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
        let session = g.session();
        let Some(Draft::Edit(editor)) = &session.child_action else {
            return;
        };
        if editor.error(g).is_some() {
            return;
        }
        let catalog = &g.sidebar.catalog;
        let label = editor.name.trim();
        match editor.edit {
            Edit::New(dest, kind) => {
                if !g.can_edit(catalog.key(dest.parent), cx)
                    || !catalog.child_types(dest).contains(&kind)
                {
                    return;
                }
                let path = session
                    .inspector
                    .update(cx, |model, _| model.create_child(dest, kind, label));
                session.editor.update(cx, |view, _| view.show_brief(path));
                if editor.origin == Origin::Tree {
                    let catalog = session.inspector.read(cx).catalog().clone();
                    session.sidebar.reveal_child(&catalog, path, cx);
                    open_file(g, path, cx);
                }
            }
            Edit::Rename(path) => {
                if !g.can_edit(catalog.key(path), cx) {
                    return;
                }
                session
                    .inspector
                    .update(cx, |model, _| model.rename_child(path, label));
            }
        }
        set(g, None, cx);
    }

    pub(in crate::views) fn render(
        &self,
        g: &WorkspaceScreen,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Stateful<Div> {
        let t = g.theme;
        let (kind, rename) = match self.edit {
            Edit::New(_, kind) => (kind, None),
            Edit::Rename(path) => (
                g.sidebar.catalog.kind(g.sidebar.catalog.key(path)),
                Some(path),
            ),
        };
        let mut field = ChildName::new(
            kind,
            g.sidebar.catalog.icon(kind, t),
            self.name.clone(),
            self.error(g),
            t,
        );
        field.rename = rename;
        field.input = field
            .input
            .focus_handle(&self.focus)
            .on_change(cx.listener(|g, value: &String, _, cx| {
                if let Some(Draft::Edit(editor)) = &mut g.session_mut().child_action {
                    editor.name.clone_from(value);
                    editor.reveal.set(true);
                    cx.notify();
                }
            }))
            .on_submit(cx.listener(|g, _, _, cx| Self::submit(g, cx)));
        field.save = field
            .save
            .on_click(cx.listener(|g, _, _, cx| Self::submit(g, cx)));
        field.cancel = field
            .cancel
            .on_click(cx.listener(|g, _, _, cx| set(g, None, cx)));
        field
            .render(window, cx)
            .capture_key_down(cx.listener(|g, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" {
                    set(g, None, cx);
                    cx.stop_propagation();
                }
            }))
            .on_mouse_down_out(cx.listener(|g, _, _, cx| set(g, None, cx)))
            .on_click(|_, _, cx| cx.stop_propagation())
    }
}

/// A name editor can appear in the file tree or span a child table row.
#[derive(IntoElement)]
pub struct ChildName {
    pub(in crate::views) kind: Name,
    rename: Option<Name>,
    icon: (Icon, Hsla),
    input: Input,
    save: Button,
    cancel: Button,
    empty: bool,
    error: Option<Name>,
    theme: Theme,
}

impl ChildName {
    pub fn new(
        kind: Name,
        icon: (Icon, Hsla),
        name: impl Into<SharedString>,
        error: Option<Name>,
        t: Theme,
    ) -> Self {
        let name = name.into();
        Self {
            kind,
            rename: None,
            icon,
            empty: name.is_empty(),
            error,
            input: Input::new("child-name", name)
                .size(InputSize::Small)
                .placeholder("Name"),
            save: Button::icon_action("apply", "Create", Icon::Check.render(14., t.foreground))
                .disabled(error.is_some()),
            cancel: Button::icon_action(
                "cancel",
                "Cancel",
                Icon::Close.render(14., t.muted_foreground),
            ),
            theme: t,
        }
    }

    fn render(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let t = self.theme;
        let (icon, tint) = self.icon;
        let visible = self.error.filter(|_| !self.empty || self.rename.is_some());
        let selector = self.rename.map_or_else(
            || "child-name".into(),
            |path| format!("rename-child-{path}"),
        );
        let input = self
            .input
            .invalid(visible.is_some())
            .render(t, window, cx)
            .aria_label(format!("{} name", self.kind))
            .min_w_0()
            .flex_1()
            .px_1()
            .debug_selector(move || selector);
        let save = self
            .save
            .aria_label(if self.rename.is_some() {
                "Rename"
            } else {
                "Create"
            })
            .render(t)
            .size(px(20.))
            .debug_selector(|| "save-child-name".into());
        let cancel = self
            .cancel
            .render(t)
            .size(px(20.))
            .debug_selector(|| "cancel-child-name".into());
        div()
            .id("edit-child")
            .flex()
            .flex_col()
            .min_w_0()
            .flex_1()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .child(div().flex_none().mr_1().child(icon.render(14., tint)))
                    .child(input)
                    .child(save)
                    .child(cancel),
            )
            .when_some(visible, |s, error| {
                s.child(Field::error_message(SharedString::from(error), t).aria_label(error))
            })
    }
}

impl RenderOnce for ChildName {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render(window, cx)
    }
}
