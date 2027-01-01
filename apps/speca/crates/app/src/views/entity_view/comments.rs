mod document;
mod popover;
pub(crate) use document::document;
pub(crate) use popover::button;

use super::WorkspaceScreen;
use crate::{
    models::inspector::refresh::{Comment, Phase, Selection},
    views::left_sidebar::{meta, stack},
};
use components::{
    Button, ButtonSize, ButtonVariant, Textarea, Theme, UiText,
    selection::{Endpoint, TextRange},
};
use gpui::{
    Bounds, Context, Div, Entity, FocusHandle, FontWeight, Pixels, Role, Stateful, Window, div,
    prelude::*, px,
};

type Name = &'static str;

#[derive(Default)]
struct Picking {
    bounds: Bounds<Pixels>,
    button: Bounds<Pixels>,
    marks: Vec<(usize, Bounds<Pixels>)>,
    hover: Option<(usize, Bounds<Pixels>)>,
    draft: Option<Draft>,
    down: Option<(Endpoint, usize)>,
    range: Option<TextRange>,
}

impl Picking {
    /// Return the popup width and horizontal offset from the button's left edge.
    fn popup_placement(&self, max_width: f32) -> (Pixels, Pixels) {
        let margin = px(8.);
        let available = (self.bounds.size.width - margin * 2.).max(px(0.));
        let width = px(max_width).min(available);
        let left = self.bounds.left() + margin;
        let x = if self.button.center().x < self.bounds.center().x {
            self.button.left()
        } else {
            self.button.right() - width
        };
        let x = x.clamp(left, left + (available - width));
        (width, x - self.button.left())
    }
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

fn available(g: &WorkspaceScreen, name: Name, cx: &Context<WorkspaceScreen>) -> bool {
    if g.standalone()
        || g.refresher.is_none()
        || !g.can_edit(name, cx)
        || g.sidebar.catalog.kind(name) == "Unknown"
    {
        return false;
    }
    let session = g.session();
    let nav = session.navigation.read(cx);
    let model = session.inspector.read(cx);
    if nav.live_propagation() {
        return g.branch != g.sidebar.branches.read(cx).primary
            && model.propagation.current.contains(&name);
    }
    nav.current_file().is_some()
        && (nav.review_path().is_none()
            || model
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
    g: &WorkspaceScreen,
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
