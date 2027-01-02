mod document;
mod popover;
pub(crate) use document::document;
pub(crate) use popover::button;
pub use popover::list;
pub(super) use popover::trigger;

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
    App, Bounds, Context, Div, Entity, FocusHandle, FontWeight, Pixels, Role, Stateful, Window,
    div, prelude::*, px,
};

type Name = &'static str;
const EDITOR_WIDTH: f32 = 320.;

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
    if g.refresher.is_none() || !g.can_edit(name, cx) || g.sidebar.catalog.kind(name) == "Unknown" {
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
    let input = comment_input(&draft.text)
        .focus_handle(&draft.focus)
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
    let field = comment_field(input, t, window, cx).on_key_down(cx.listener(
        move |g, event: &gpui::KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                finish(g, name, false, window, cx);
                cx.stop_propagation();
            }
        },
    ));
    comment_form(
        field,
        &draft.text,
        draft.selection.as_ref(),
        draft.editing.is_some(),
        t,
        |button, action| {
            let editing = draft.editing;
            button.on_click(cx.listener(move |g, _, window, cx| {
                finish(g, name, matches!(action, FormAction::Save), window, cx);
                if let (FormAction::Remove, Some(id)) = (action, editing) {
                    remove(g, name, id, cx);
                }
            }))
        },
    )
    .on_mouse_down_out(cx.listener(move |g, _, window, cx| finish(g, name, false, window, cx)))
}

pub fn editor(
    comment: &Comment,
    editing: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let field = comment_field(comment_input(&comment.text), t, window, cx);
    comment_form(
        field,
        &comment.text,
        comment.selection.as_ref(),
        editing,
        t,
        |button, _| button,
    )
    .w(px(EDITOR_WIDTH))
    .max_w_full()
}

fn comment_input(text: &str) -> Textarea {
    Textarea::new("refresh-feedback", text.to_owned()).placeholder("Comment for the Refresher…")
}

fn comment_field(input: Textarea, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    input
        .render(t, window, cx)
        .min_h(px(64.))
        .max_h(px(156.))
        .ui_text()
        .aria_label("Comment for the Refresher")
        .debug_selector(|| "refresh-feedback".into())
}

#[derive(Clone, Copy)]
enum FormAction {
    Cancel,
    Save,
    Remove,
}

fn comment_form(
    field: Stateful<Div>,
    text: &str,
    selection: Option<&Selection>,
    editing: bool,
    t: Theme,
    bind: impl Fn(Button, FormAction) -> Button,
) -> Stateful<Div> {
    let secondary = |id: Name, label: Name, action| {
        let button = Button::new(id, label)
            .size(ButtonSize::ExtraSmall)
            .variant(ButtonVariant::Ghost);
        bind(button, action)
            .render(t)
            .debug_selector(move || id.into())
    };
    let (action, label) = if editing {
        ("save-comment", "Save changes")
    } else {
        ("add-comment", "Add comment")
    };
    let submit = Button::new(action, label)
        .size(ButtonSize::ExtraSmall)
        .disabled(text.trim().is_empty());
    let add = bind(submit, FormAction::Save)
        .render(t)
        .debug_selector(move || action.into());
    stack()
        .id("comment-popup")
        .role(Role::Dialog)
        .aria_label(if editing {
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
        .when_some(selection, |s, anchor| s.child(excerpt(anchor, t)))
        .child(field)
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(4.))
                .when(editing, |s| {
                    s.child(
                        div().flex_1().child(
                            secondary("remove-comment", "Remove", FormAction::Remove)
                                .text_color(t.destructive),
                        ),
                    )
                })
                .child(secondary("cancel-comment", "Cancel", FormAction::Cancel))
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
