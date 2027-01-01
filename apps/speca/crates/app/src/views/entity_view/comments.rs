mod document;
pub(crate) use document::document;

use super::WorkspaceScreen;
use crate::{
    models::inspector::refresh::{Comment, Phase, Selection},
    views::{
        left_sidebar::{group_heading, meta, stack},
        window_layout,
    },
};
use components::{
    Button, ButtonSize, ButtonVariant, Icon, Textarea, Theme, UiText,
    selection::{Endpoint, TextRange},
};
use gpui::{
    Bounds, Context, Div, Entity, FocusHandle, FontWeight, Pixels, Role, ScrollHandle, Stateful,
    Window, div, prelude::*, px, relative,
};

type Name = &'static str;
const COMMENTS: &str = "Comments";

#[derive(Default)]
struct Picking {
    bounds: Bounds<Pixels>,
    marks: Vec<(usize, Bounds<Pixels>)>,
    hover: Option<(usize, Bounds<Pixels>)>,
    draft: Option<Draft>,
    down: Option<(Endpoint, usize)>,
    range: Option<TextRange>,
}

#[derive(Clone)]
struct Draft {
    focus: FocusHandle,
    editing: Option<usize>,
    text: String,
    selection: Option<Selection>,
}

fn picking(g: &WorkspaceScreen, name: Name, cx: &mut Context<WorkspaceScreen>) -> Entity<Picking> {
    g.session()
        .editor
        .update(cx, |editor, cx| editor.view_state(name, cx))
}

pub(crate) fn available(g: &WorkspaceScreen, name: Name, cx: &Context<WorkspaceScreen>) -> bool {
    if g.standalone()
        || g.refresher.is_none()
        || !g.can_edit(name, cx)
        || g.sidebar.catalog.kind(name) == "Unknown"
    {
        return false;
    }
    let nav = g.session().navigation.read(cx);
    nav.current_file().is_some()
        && (nav.review_path().is_none()
            || g.session()
                .inspector
                .read(cx)
                .refreshes
                .get(name)
                .is_none_or(|r| r.selected().is_none()))
}

#[derive(Clone)]
enum Target {
    New(Option<Selection>),
    Edit(usize),
}

fn begin(
    g: &WorkspaceScreen,
    name: Name,
    target: Target,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    let (editing, selection, text) = match target {
        Target::New(selection) => (None, selection, String::new()),
        Target::Edit(id) => {
            let Some(entry) = g
                .session()
                .inspector
                .read(cx)
                .refreshes
                .get(name)
                .and_then(|r| r.feedback.iter().find(|entry| entry.id == id))
            else {
                return;
            };
            (
                Some(id),
                entry.comment.selection.clone(),
                entry.comment.text.clone(),
            )
        }
    };
    let focus = cx.focus_handle().tab_index(0).tab_stop(true);
    window.focus(&focus, cx);
    picking(g, name, cx).update(cx, |s, _| {
        if selection.is_none() || editing.is_some() {
            s.range = None;
        }
        s.hover = None;
        s.down = None;
        s.draft = Some(Draft {
            focus,
            editing,
            text,
            selection,
        });
    });
    cx.notify();
}

fn tint(t: Theme) -> gpui::Hsla {
    gpui::rgb(if t.dark { 0xf6c84f } else { 0xe7ad0f }).into()
}

fn excerpt(selection: &Selection, t: Theme) -> Div {
    let mut label = selection.field.clone();
    if let Some(n) = selection.revision {
        if !label.is_empty() {
            label.push_str(" · ");
        }
        label.push_str(&format!("Revision {n}"));
    }
    stack()
        .gap(px(2.))
        .pl(px(8.))
        .border_l_2()
        .border_color(tint(t).opacity(0.7))
        .when(!label.is_empty(), |s| {
            s.child(
                meta(label.clone(), t)
                    .id("anchor")
                    .role(Role::Label)
                    .aria_label(label)
                    .font_weight(FontWeight::MEDIUM),
            )
        })
        .child(
            div()
                .id("excerpt")
                .role(Role::Label)
                .aria_label(selection.quote.clone())
                .debug_selector(|| "comment-excerpt".into())
                .text_color(t.muted_foreground)
                .meta_text()
                .line_clamp(3)
                .child(selection.quote.clone()),
        )
}

fn finish(
    g: &mut WorkspaceScreen,
    name: Name,
    save: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    let draft = picking(g, name, cx).update(cx, |s, _| {
        s.range = None;
        s.draft.take()
    });
    let Some(draft) = draft else { return };
    if draft.focus.is_focused(window) {
        window.blur(cx);
    }
    if save && !draft.text.trim().is_empty() {
        g.session().inspector.update(cx, |model, _| {
            let comment = Comment {
                selection: draft.selection,
                text: draft.text,
            };
            if let Some(id) = draft.editing {
                model.edit_comment(name, id, comment);
            } else {
                model.add_comment(name, comment);
            }
        });
        g.set_expanded(COMMENTS, true);
        window_layout::show_inspector(g);
    }
    cx.notify();
}

fn composer(
    g: &WorkspaceScreen,
    name: Name,
    draft: &Draft,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let input = Textarea::new("refresh-feedback", draft.text.clone())
        .focus_handle(&draft.focus)
        .placeholder("Comment for the Refresher…")
        .on_change(cx.listener(move |g, value: &String, _, cx| {
            picking(g, name, cx).update(cx, |s, _| {
                if let Some(draft) = s.draft.as_mut() {
                    draft.text.clone_from(value);
                }
            });
            cx.notify();
        }))
        .on_submit(cx.listener(move |g, value: &String, window, cx| {
            if !value.trim().is_empty() {
                finish(g, name, true, window, cx);
            }
        }));
    let field = input
        .render(t, window, cx)
        .min_h(px(64.))
        .max_h(px(156.))
        .ui_text()
        .aria_label("Comment for the Refresher")
        .debug_selector(|| "refresh-feedback".into())
        .on_key_down(
            cx.listener(move |g, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    finish(g, name, false, window, cx);
                    cx.stop_propagation();
                }
            }),
        );
    let cancel = Button::new("cancel-comment", "Cancel")
        .size(ButtonSize::ExtraSmall)
        .variant(ButtonVariant::Ghost)
        .on_click(cx.listener(move |g, _, window, cx| finish(g, name, false, window, cx)))
        .render(t)
        .debug_selector(|| "cancel-comment".into());
    let (action, label) = if draft.editing.is_some() {
        ("save-comment", "Save changes")
    } else {
        ("add-comment", "Add comment")
    };
    let add = Button::new(action, label)
        .size(ButtonSize::ExtraSmall)
        .disabled(draft.text.trim().is_empty())
        .on_click(cx.listener(move |g, _, window, cx| finish(g, name, true, window, cx)))
        .render(t)
        .debug_selector(move || action.into());
    stack()
        .id("comment-popup")
        .role(Role::Dialog)
        .aria_label(if draft.editing.is_some() {
            "Edit comment"
        } else {
            "Add comment"
        })
        .debug_selector(|| "comment-popup".into())
        .occlude()
        .bg(t.popover)
        .text_color(t.foreground)
        .border_1()
        .border_color(t.border)
        .rounded(px(Theme::RADIUS_XL))
        .shadow(t.popup_shadows())
        .gap(px(10.))
        .p(px(12.))
        .on_mouse_down_out(cx.listener(move |g, _, window, cx| finish(g, name, false, window, cx)))
        .when_some(draft.selection.as_ref(), |s, anchor| {
            s.child(excerpt(anchor, t))
        })
        .child(field)
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(4.))
                .when_some(draft.editing, |s, id| {
                    s.child(
                        div().flex_1().child(
                            Button::new("remove-comment", "Remove")
                                .size(ButtonSize::ExtraSmall)
                                .variant(ButtonVariant::Ghost)
                                .on_click(cx.listener(move |g, _, window, cx| {
                                    finish(g, name, false, window, cx);
                                    remove(g, name, id, cx);
                                }))
                                .render(t)
                                .text_color(t.destructive)
                                .debug_selector(|| "remove-comment".into()),
                        ),
                    )
                })
                .child(cancel)
                .child(add),
        )
}

fn remove(g: &WorkspaceScreen, name: Name, id: usize, cx: &mut Context<WorkspaceScreen>) {
    picking(g, name, cx).update(cx, |s, _| s.hover = None);
    g.session()
        .inspector
        .update(cx, |model, _| model.remove_comment(name, id));
    cx.notify();
}

pub(crate) fn sidebar(
    g: &WorkspaceScreen,
    name: Name,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let r = g.session().inspector.read(cx).refreshes.get(name);
    let comments = r.map_or(&[][..], |r| r.feedback.as_slice());
    let count = if comments.is_empty() {
        String::new()
    } else {
        comments.len().to_string()
    };
    let expanded = g.expanded(COMMENTS, true);
    let header = div()
        .flex()
        .items_center()
        .child(group_heading(g, COMMENTS, count, expanded, cx).flex_1())
        .child(
            Button::icon_action(
                "new-comment",
                "Comment on entity",
                Icon::Plus.render(14., t.muted_foreground),
            )
            .size(ButtonSize::IconExtraSmall)
            .on_click(
                cx.listener(move |g, _, window, cx| begin(g, name, Target::New(None), window, cx)),
            )
            .render(t)
            .debug_selector(|| "new-comment".into()),
        );
    let section = stack()
        .id(COMMENTS)
        .role(Role::Group)
        .aria_label(COMMENTS)
        .debug_selector(|| "sidebar-comments".into())
        .max_h(relative(0.52))
        .border_t_1()
        .border_color(t.border)
        .px(px(6.))
        .pt(px(5.))
        .pb(px(8.))
        .child(header.flex_none());
    if !expanded {
        return section;
    }
    if comments.is_empty() {
        return section.child(meta("Select text to comment.", t).pl(px(24.)).pb(px(3.)));
    }
    let running = r.is_some_and(|r| r.phase == Phase::Running);
    let mut list = stack();
    for (i, entry) in comments.iter().enumerate() {
        let id = entry.id;
        let comment = &entry.comment;
        let actions =
            div()
                .flex()
                .flex_none()
                .child(
                    Button::icon_action(
                        "edit",
                        "Edit comment",
                        Icon::Pencil.render(13., t.muted_foreground),
                    )
                    .size(ButtonSize::IconExtraSmall)
                    .on_click(cx.listener(move |g, _, window, cx| {
                        begin(g, name, Target::Edit(id), window, cx)
                    }))
                    .render(t)
                    .debug_selector(move || format!("edit-comment-{i}")),
                )
                .child(
                    Button::icon_action(
                        "remove",
                        "Remove comment",
                        Icon::Close.render(13., t.muted_foreground),
                    )
                    .size(ButtonSize::IconExtraSmall)
                    .on_click(cx.listener(move |g, _, _, cx| remove(g, name, id, cx)))
                    .render(t)
                    .debug_selector(move || format!("remove-comment-{i}")),
                );
        let message = div()
            .id("message")
            .role(Role::Label)
            .aria_label(comment.text.clone())
            .debug_selector(move || format!("refresh-comment-{i}"))
            .ui_text()
            .child(comment.text.clone());
        let row = stack()
            .id(("comment", id))
            .role(Role::Group)
            .gap(px(5.))
            .mx(px(6.))
            .py(px(8.))
            .when(i != 0, |s| s.border_t_1().border_color(t.border))
            .when(running && entry.sent_as.is_none(), |s| {
                s.child(meta("For the next refresh", t))
            });
        let head = div().flex().gap(px(4.)).items_start();
        let row = if let Some(selection) = &comment.selection {
            row.child(head.child(excerpt(selection, t).flex_1()).child(actions))
                .child(message)
        } else {
            row.child(head.child(message.flex_1().min_w_0()).child(actions))
        };
        list = list.child(row);
    }
    let end = comments.len();
    let scroll = window
        .use_keyed_state("comment-scroll", cx, |_, _| (ScrollHandle::new(), 0))
        .update(cx, |(handle, previous), _| {
            if end != *previous {
                handle.scroll_to_bottom();
                *previous = end;
            }
            handle.clone()
        });
    section.child(
        div()
            .id("comment-list")
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(list),
    )
}
