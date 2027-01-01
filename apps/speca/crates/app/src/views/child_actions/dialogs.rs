use super::{Draft, Name, set};
use crate::{
    WorkspaceScreen,
    models::inspector::children::{Destination, Reference},
    views::window_layout::open_file,
};
use components::{
    AlertDialog, ButtonVariant, Checkbox, Combobox, Dialog, DialogAction, Field, Icon, Item, Label,
    Theme, UiText, control_focus,
};
use gpui::{AnyElement, Context, Div, FontWeight, Window, div, prelude::*, px};

fn stack() -> Div {
    div().flex().flex_col().gap_3()
}

fn muted(text: impl Into<gpui::SharedString>, t: Theme) -> Div {
    div()
        .meta_text()
        .text_color(t.muted_foreground)
        .child(text.into())
}

pub(crate) fn dialog(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let draft = g.session().child_action.as_ref()?;
    let t = g.theme;
    let dialog = match *draft {
        Draft::Edit(_) => return None,
        Draft::Move { path, dest } => move_to(path, dest, g, window, cx),
        Draft::Delete { path, keep } => delete(path, keep, g, cx),
    }
    .on_action(cx.listener(|g, action, _, cx| {
        if *action == DialogAction::Confirm {
            apply(g, cx);
        }
        set(g, None, cx);
    }));
    Some(if matches!(draft, Draft::Delete { .. }) {
        AlertDialog::new(dialog).render(t, window, cx)
    } else {
        dialog.render(t, window, cx)
    })
}

fn move_to(
    path: Name,
    dest: Option<Destination>,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Dialog {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let destinations = catalog.destinations(path);
    let focus = control_focus("destination-focus", window, cx);
    let options = destinations
        .iter()
        .map(|d| format!("{}  ·  {}", catalog.display_path(d.parent), d.field));
    let error = dest.and_then(|d| g.session().inspector.read(cx).move_error(path, d));
    let picker = Combobox::new("destination", options)
        .focus_handle(&focus)
        .placeholder("Choose a parent and collection")
        .selected(dest.and_then(|d| destinations.iter().position(|&p| p == d)))
        .invalid(error.is_some())
        .on_select(cx.listener(move |g, i: &usize, _, cx| {
            set(
                g,
                Some(Draft::Move {
                    path,
                    dest: Some(destinations[*i]),
                }),
                cx,
            );
        }))
        .render(t, window, cx)
        .w_full()
        .aria_label("Move to")
        .when_some(error.clone(), |s, message| s.aria_description(message))
        .debug_selector(|| "child-destination".into());
    let model = g.session().inspector.read(cx);
    let mut body = stack().child(
        Field::new("move-to", Label::new("Move to").for_control(&focus), picker)
            .error(error.clone().unwrap_or_default())
            .render(t),
    );
    if let Some(dest) = dest
        && error.is_none()
    {
        let label = catalog.label(path);
        let target = if dest.parent == "brief.md" {
            label.to_string()
        } else {
            format!("{}/{label}", catalog.display_path(dest.parent))
        };
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Icon::ArrowRight.render(14., t.muted_foreground))
                .child(target),
        );
        if catalog.parent(path) != Some(dest.parent) {
            let new_parent = catalog.key(dest.parent);
            let key = catalog.key(path);
            let mut effects = "The new parent makes this child outdated.".to_owned();
            if model.details(key, true).autonomy == 0
                && model.independent(key) != model.independent(new_parent)
            {
                let setting = if model.independent(new_parent) {
                    "Act independently"
                } else {
                    "Ask first"
                };
                effects.push_str(&format!(" It will inherit “{setting}”."));
            }
            body = body.child(muted(effects, t));
        }
    }
    let links = model.incoming(&catalog.subtree(path));
    if !links.is_empty() {
        body = body
            .child(references(&links, g, cx))
            .child(muted("References will follow the move.", t));
    }
    Dialog::new("move-child", format!("Move “{}”", catalog.label(path)))
        .description(catalog.display_path(path))
        .body(body)
        .cancel("Cancel")
        .confirm("Move")
        .confirm_disabled(dest.is_none() || error.is_some())
}

fn references(links: &[Reference], g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> Div {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    if links.is_empty() {
        return muted("No incoming references.", t);
    }
    let count = links.len();
    let heading = if count == 1 {
        "1 incoming reference".into()
    } else {
        format!("{count} incoming references")
    };
    stack()
        .gap_1()
        .child(div().font_weight(FontWeight::MEDIUM).child(heading))
        .child(
            div()
                .id("incoming")
                .max_h(px(164.))
                .overflow_y_scroll()
                .border_1()
                .border_color(t.border)
                .rounded(px(Theme::RADIUS_SM))
                .p(px(2.))
                .children(links.iter().enumerate().map(|(i, link)| {
                    let owner = catalog.path(link.owner).unwrap_or(link.owner);
                    let mut target = catalog.label(link.target).to_string();
                    if let Some(field) = link.field {
                        target.push('.');
                        target.push_str(field);
                    }
                    let (icon, tint) = catalog.icon(catalog.kind(link.owner), t);
                    let description = match link.source {
                        Some(field) => {
                            format!("{} / {} → {target}", field.group.label(), field.name)
                        }
                        None => format!("References {target}"),
                    };
                    Item::compact(catalog.label(owner), icon, tint)
                        .description(description)
                        .action(Icon::ArrowSquareOut.render(14., t.muted_foreground))
                        .render_selectable(i, false, t)
                        .aria_label(format!("Open {}", catalog.display_path(owner)))
                        .debug_selector(move || format!("incoming-{i}"))
                        .on_click(cx.listener(move |g, _, _, cx| {
                            set(g, None, cx);
                            open_file(g, owner, cx);
                        }))
                })),
        )
}

fn delete(path: Name, keep: bool, g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> Dialog {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let paths = catalog.subtree(path);
    let links = g.session().inspector.read(cx).incoming(&paths);
    let mut body = stack();
    if paths.len() > 1 {
        body = body
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!("{} entities will be deleted", paths.len())),
            )
            .child(
                div()
                    .id("delete-subtree")
                    .max_h(px(110.))
                    .overflow_y_scroll()
                    .children(paths.iter().map(|&p| muted(catalog.display_path(p), t))),
            );
    } else {
        body = body.child(muted(catalog.display_path(path), t));
    }
    body = body.child(references(&links, g, cx));
    if !links.is_empty() {
        let option = Checkbox::new("keep-references", "Keep references unresolved", keep)
            .on_click(cx.listener(move |g, _, _, cx| {
                set(g, Some(Draft::Delete { path, keep: !keep }), cx);
            }))
            .render(t)
            .debug_selector(|| "keep-references".into());
        let note = if keep {
            "Entities with unresolved references will be invalid."
        } else {
            "Speca will remove the listed references."
        };
        body = body.child(
            stack().gap_1().child(option).child(
                muted(note, t)
                    .pl(px(24.))
                    .when(keep, |s| s.text_color(t.destructive)),
            ),
        );
    }
    Dialog::new("delete-child", format!("Delete “{}”?", catalog.label(path)))
        .body(body)
        .cancel("Cancel")
        .confirm("Delete")
        .confirm_variant(ButtonVariant::Destructive)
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
