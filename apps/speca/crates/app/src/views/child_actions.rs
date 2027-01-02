mod dialogs;
mod editor;

use crate::{WorkspaceScreen, models::inspector::children::Destination};
use components::{
    Button, DropdownMenu, DropdownMenuSize, Icon, MenuItem, OverlayAlign, OverlaySide, Placement,
    Theme, TreeItem,
};
pub(crate) use dialogs::dialog;
pub use dialogs::{ChildDialog, IncomingReference};
pub use editor::ChildName;
pub(super) use editor::{Edit, Editor};
use gpui::{Context, Div, SharedString, Stateful, Window, prelude::*, px};

type Name = &'static str;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    Table,
    Tree,
}

#[derive(Clone)]
pub(crate) enum Draft {
    Edit(Editor),
    Move {
        path: Name,
        dest: Option<Destination>,
    },
    Delete {
        path: Name,
        keep: bool,
    },
}

fn set(g: &mut WorkspaceScreen, draft: Option<Draft>, cx: &mut Context<WorkspaceScreen>) {
    g.session_mut().child_action = draft;
    cx.notify();
}

const RENAME: usize = 0;
const MOVE: usize = 1;
const DELETE: usize = 2;
const CREATE: usize = 3;

fn create_items(choices: &[(Destination, Name)], g: &WorkspaceScreen) -> Vec<MenuItem> {
    let catalog = &g.sidebar.catalog;
    choices
        .iter()
        .enumerate()
        .map(|(i, &(dest, kind))| {
            let title = if catalog.child_types(dest).len() == 1 {
                dest.field
            } else {
                kind
            };
            MenuItem::new(CREATE + i, title).icon(catalog.icon(kind, g.theme).0)
        })
        .collect()
}

pub(super) fn add_trigger(title: Name, t: Theme) -> Button {
    Button::icon_action(
        "new-child",
        format!("Add child to {title}"),
        Icon::Plus.render(15., t.muted_foreground),
    )
}

pub(super) fn add_button(
    dest: Destination,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<Stateful<Div>> {
    let catalog = &g.sidebar.catalog;
    if !g.can_edit(catalog.key(dest.parent), cx) {
        return None;
    }
    let kinds = catalog.child_types(dest);
    let button = add_trigger(dest.field, g.theme);
    let button = match kinds.as_slice() {
        [] => return None,
        &[kind] => button
            .on_click(cx.listener(move |g, _, window, cx| {
                Editor::start(Edit::New(dest, kind), Origin::Table, g, window, cx);
            }))
            .render(g.theme)
            .size(px(22.)),
        _ => {
            let choices: Vec<_> = kinds.into_iter().map(|kind| (dest, kind)).collect();
            let trigger = button.popup_trigger().render(g.theme).size(px(22.));
            DropdownMenu::new(
                ("add-child".into(), dest.field),
                trigger,
                create_items(&choices, g),
            )
            .size(DropdownMenuSize::Small)
            .on_select(cx.listener(move |g, id: &usize, window, cx| {
                let (dest, kind) = choices[*id - CREATE];
                Editor::start(Edit::New(dest, kind), Origin::Table, g, window, cx);
            }))
            .render(g.theme, window, cx)
        }
    };
    Some(button.debug_selector(move || format!("add-child-{}", dest.field)))
}

fn actions(
    path: Name,
    origin: Origin,
    g: &WorkspaceScreen,
    cx: &Context<WorkspaceScreen>,
) -> Vec<MenuItem> {
    let catalog = &g.sidebar.catalog;
    if !g.can_edit(catalog.key(path), cx) {
        return vec![];
    }
    let mut items = Vec::new();
    if origin == Origin::Tree {
        let choices = create_choices(path, g);
        match choices.len() {
            0 => (),
            1 => items.push(MenuItem::new(CREATE, "New child").icon(Icon::Plus)),
            _ => items
                .push(MenuItem::submenu("New child", create_items(&choices, g)).icon(Icon::Plus)),
        }
    }
    if catalog.editable_child(path) {
        items.push(MenuItem::new(RENAME, "Rename").icon(Icon::Pencil));
        items.push(MenuItem::new(MOVE, "Move…").icon(Icon::ArrowRight));
        items.push(MenuItem::separator());
        items.push(
            MenuItem::new(DELETE, "Delete…")
                .destructive(true)
                .icon(Icon::Minus),
        );
    }
    items
}

fn create_choices(path: Name, g: &WorkspaceScreen) -> Vec<(Destination, Name)> {
    let catalog = &g.sidebar.catalog;
    catalog
        .collections(path)
        .flat_map(|dest| {
            catalog
                .child_types(dest)
                .into_iter()
                .map(move |kind| (dest, kind))
        })
        .collect()
}

fn choose(
    path: Name,
    origin: Origin,
    id: usize,
    g: &mut WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    if !g.can_edit(g.sidebar.catalog.key(path), cx) {
        return;
    }
    match id {
        RENAME => Editor::start(Edit::Rename(path), origin, g, window, cx),
        MOVE => set(g, Some(Draft::Move { path, dest: None }), cx),
        DELETE => set(g, Some(Draft::Delete { path, keep: false }), cx),
        _ => {
            if let Some(&(dest, kind)) = create_choices(path, g).get(id - CREATE) {
                Editor::start(Edit::New(dest, kind), origin, g, window, cx);
            }
        }
    }
}

pub(super) fn tree_item(
    item: TreeItem,
    path: Name,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> TreeItem {
    if let Some(editor) = Editor::current(g, Origin::Tree)
        && editor.edit == Edit::Rename(path)
    {
        return item.editor(editor.render(g, window, cx));
    }
    let items = actions(path, Origin::Tree, g, cx);
    if items.is_empty() {
        return item;
    }
    item.context_menu(
        items,
        cx.listener(move |g, id: &usize, window, cx| {
            choose(path, Origin::Tree, *id, g, window, cx);
        }),
    )
}

pub(super) fn row_trigger(path: Name, label: &SharedString, t: Theme) -> Stateful<Div> {
    Button::icon_action(
        "actions",
        format!("Actions for {label}"),
        Icon::More.render(16., t.muted_foreground),
    )
    .popup_trigger()
    .render(t)
    .size(px(22.))
    .debug_selector(move || format!("child-actions-{path}"))
}

pub(super) fn row_menu(
    path: Name,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<Stateful<Div>> {
    let items = actions(path, Origin::Table, g, cx);
    if items.is_empty() {
        return None;
    }
    let t = g.theme;
    let trigger = row_trigger(path, &g.sidebar.catalog.label(path), t);
    Some(
        DropdownMenu::new(("child-actions".into(), path), trigger, items)
            .size(DropdownMenuSize::Small)
            .placement(Placement {
                align: OverlayAlign::End,
                ..Placement::new(OverlaySide::Bottom)
            })
            .on_select(cx.listener(move |g, id: &usize, window, cx| {
                choose(path, Origin::Table, *id, g, window, cx)
            }))
            .render(t, window, cx)
            .on_click(|_, _, cx| cx.stop_propagation()),
    )
}
