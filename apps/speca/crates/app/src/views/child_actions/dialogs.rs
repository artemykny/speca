mod view;

use super::{Draft, set};
use crate::{WorkspaceScreen, views::window_layout::open_file};
use components::DialogAction;
use gpui::{AnyElement, Context, Window};
use std::rc::Rc;
use view::Action;
pub use view::{ChildDialog, IncomingReference};

pub(crate) fn dialog(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let draft = g.session().child_action.as_ref()?;
    let path = match *draft {
        Draft::Edit(_) => return None,
        Draft::Move { path, .. } | Draft::Delete { path, .. } => path,
    };
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let model = g.session().inspector.read(cx);
    let paths = catalog.subtree(path);
    let label = catalog.label(path);
    let mut owners = Vec::new();
    let references = model
        .incoming(&paths)
        .into_iter()
        .map(|link| {
            let owner = catalog.path(link.owner).unwrap_or(link.owner);
            owners.push(owner);
            let mut target = catalog.label(link.target).to_string();
            if let Some(field) = link.field {
                target.push('.');
                target.push_str(field);
            }
            let description = match link.source {
                Some(field) => format!("{} / {} → {target}", field.group.label(), field.name),
                None => format!("References {target}"),
            };
            IncomingReference {
                label: catalog.label(owner),
                path: catalog.display_path(owner),
                icon: catalog.icon(catalog.kind(link.owner), t),
                description,
            }
        })
        .collect();
    let mut destinations = Vec::new();
    let view = match *draft {
        Draft::Edit(_) => unreachable!(),
        Draft::Move { dest, .. } => {
            destinations = catalog.destinations(path);
            let error = dest.and_then(|d| model.move_error(path, d));
            let mut effect = None;
            let target = dest.filter(|_| error.is_none()).map(|dest| {
                if catalog.parent(path) != Some(dest.parent) {
                    let new_parent = catalog.key(dest.parent);
                    let key = catalog.key(path);
                    let mut note = "The new parent makes this child outdated.".to_owned();
                    if model.details(key, true).autonomy == 0
                        && model.independent(key) != model.independent(new_parent)
                    {
                        let setting = if model.independent(new_parent) {
                            "Act independently"
                        } else {
                            "Ask first"
                        };
                        note.push_str(&format!(" It will inherit “{setting}”."));
                    }
                    effect = Some(note);
                }
                if dest.parent == "brief.md" {
                    label.to_string()
                } else {
                    format!("{}/{label}", catalog.display_path(dest.parent))
                }
            });
            ChildDialog::Move {
                label,
                source: catalog.display_path(path),
                destinations: destinations
                    .iter()
                    .map(|d| format!("{}  ·  {}", catalog.display_path(d.parent), d.field))
                    .collect(),
                selected: dest.and_then(|d| destinations.iter().position(|&p| p == d)),
                error,
                target,
                effect,
                references,
            }
        }
        Draft::Delete { keep, .. } => ChildDialog::Delete {
            label,
            paths: paths.into_iter().map(|p| catalog.display_path(p)).collect(),
            keep,
            references,
        },
    };
    let listener = cx.listener(move |g, action: &Action, _, cx| match *action {
        Action::Select(i) => set(
            g,
            Some(Draft::Move {
                path,
                dest: Some(destinations[i]),
            }),
            cx,
        ),
        Action::Open(i) => {
            set(g, None, cx);
            open_file(g, owners[i], cx);
        }
        Action::Keep(keep) => set(g, Some(Draft::Delete { path, keep }), cx),
        Action::Finish(action) => {
            if action == DialogAction::Confirm {
                apply(g, cx);
            }
            set(g, None, cx);
        }
    });
    Some(view.render(t, Some(Rc::new(listener)), window, cx))
}

fn apply(g: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    let Some(draft) = g.session().child_action.clone() else {
        return;
    };
    let session = g.session();
    let previous = &g.sidebar.catalog;
    match draft {
        Draft::Move {
            path,
            dest: Some(dest),
        } if g.can_edit(previous.key(path), cx) => {
            if !session
                .inspector
                .update(cx, |model, _| model.move_child(path, dest))
            {
                return;
            }
            session.editor.update(cx, |editor, _| {
                editor.set_collapsed(dest.parent, dest.field, false)
            });
            let catalog = session.inspector.read(cx).catalog().clone();
            session.sidebar.reveal_child(&catalog, path, cx);
            open_file(g, path, cx);
        }
        Draft::Delete { path, keep }
            if g.can_edit(previous.key(path), cx) && previous.editable_child(path) =>
        {
            session
                .inspector
                .update(cx, |model, _| model.delete_child(path, keep));
            let catalog = session.inspector.read(cx).catalog().clone();
            session
                .navigation
                .update(cx, |nav, _| nav.close_removed(previous, &catalog));
            session
                .editor
                .update(cx, |editor, _| editor.after_delete(&catalog));
            g.session_mut()
                .refresh_tasks
                .retain(|name, _| catalog.path(name).is_some());
        }
        _ => (),
    }
}
