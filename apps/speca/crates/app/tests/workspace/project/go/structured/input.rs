use super::super::regions::{Kind, Region};
use super::{Code, FONT, HEIGHT, Name, source};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::inspector::{Group::Content, Inspector},
};
use components::{TextInput, UiText};
use gpui::{
    Context, Div, FocusHandle, HighlightStyle, SharedString, Window, combine_highlights, div,
    prelude::*, px,
};
use std::{collections::HashMap, ops::Range};

pub(super) const TYPE_PADDING: f32 = 20.;

struct Draft {
    focus: FocusHandle,
    original: Option<String>,
    invalid: Option<(String, Name)>,
}

type Drafts = HashMap<(Name, usize), gpui::Entity<Draft>>;

pub(super) struct Piece {
    pub view: Div,
    pub lines: usize,
    pub error: Option<Name>,
}

impl Code {
    fn update_text(
        model: &mut Inspector,
        owner: Name,
        kind: Kind,
        index: usize,
        span: Range<usize>,
        value: &str,
    ) -> Result<(), Name> {
        // Go also accepts a bare field or method name as an embedded type.
        // Keep the input alive while its type or signature is being replaced.
        if matches!(kind, Kind::Type | Kind::Signature) && value.trim().is_empty() {
            return Err(if kind == Kind::Type {
                "Enter a Go type"
            } else {
                "Enter a signature"
            });
        }
        if kind == Kind::Member {
            if value.is_empty()
                || value
                    .chars()
                    .enumerate()
                    .any(|(i, c)| c != '_' && !c.is_alphabetic() && !(i > 0 && c.is_numeric()))
            {
                return Err("Enter a Go identifier");
            }
            let collection = super::super::member_field(model.catalog().kind(owner)).unwrap();
            if model
                .value(owner, Content, collection)
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
                .any(|(i, item)| i != index && item["Name"] == value)
            {
                return Err("This name is already in use");
            }
        }
        let file = source::file(owner);
        let mut text = source::source(model, file).to_owned();
        text.replace_range(span, value);
        source::save(model, file, &text)
    }

    pub(super) fn input(
        &self,
        g: &WorkspaceScreen,
        part: &Region,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Piece {
        if matches!(part.kind, Kind::Body | Kind::Imports) {
            self.editor::<true>(g, part, window, cx)
        } else {
            self.editor::<false>(g, part, window, cx)
        }
    }

    fn editor<const MULTI: bool>(
        &self,
        g: &WorkspaceScreen,
        part: &Region,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Piece {
        let t = self.theme;
        let Region {
            kind,
            owner,
            index,
            ref span,
        } = *part;
        let slot = kind.label();
        let id = SharedString::from(format!("go-{slot}-{owner}-{index}"));
        let drafts = g
            .session()
            .editor
            .update(cx, |state, cx| state.view_state::<Drafts>(owner, cx));
        let state = drafts.update(cx, |drafts, cx| {
            drafts
                .entry((slot, index))
                .or_insert_with(|| {
                    cx.new(|cx| Draft {
                        focus: cx.focus_handle().tab_index(0).tab_stop(true),
                        original: None,
                        invalid: None,
                    })
                })
                .clone()
        });
        let focus = if kind == Kind::Member {
            g.session()
                .editor
                .update(cx, |state, cx| state.item_focus(owner, Some(index), cx))
        } else {
            state.read(cx).focus.clone()
        };
        let focused = focus.is_focused(window);
        if !focused && state.read(cx).invalid.is_none() && state.read(cx).original.is_some() {
            state.update(cx, |draft, _| draft.original = None);
        }
        let valid = &self.text[span.clone()];
        let (text, error) = match &state.read(cx).invalid {
            Some((draft, error)) => (draft.clone(), Some(*error)),
            None => (valid.to_string(), None),
        };
        let lines = text.split('\n').count();
        let longest = text
            .split('\n')
            .map(|line| line.chars().count())
            .max()
            .unwrap_or_default();
        let padding = match kind {
            Kind::Type | Kind::Value => TYPE_PADDING,
            _ if MULTI => 14.,
            _ => 3.,
        };
        let width =
            (longest.max(1) as f32 * self.advance + padding).max(if MULTI { 360. } else { 0. });
        let height = HEIGHT * lines as f32;
        let highlights = if error.is_none() {
            let styles = self.highlights(span.clone());
            let symbols = self.layout.links.range(span.clone()).map(|(&start, link)| {
                let color = if link.declaration {
                    t.blue()
                } else {
                    t.foreground.blend(t.blue().opacity(0.7))
                };
                (
                    start - span.start..link.end.min(span.end) - span.start,
                    HighlightStyle {
                        color: Some(color),
                        ..Default::default()
                    },
                )
            });
            combine_highlights(styles, symbols).collect()
        } else {
            source::highlight(&text, t)
        };
        let selector = if kind == Kind::Member {
            format!("go-member-{owner}/{valid}")
        } else {
            id.to_string()
        };
        let range = self.raw_offset(span.start)..self.raw_offset(span.end);
        let change = state.clone();
        let control = TextInput::<MULTI>::new(id, text)
            .bordered(false)
            .focus_handle(&focus)
            .highlights(highlights)
            .on_change(cx.listener(move |g, value: &String, _, cx| {
                let incomplete = change.update(cx, |draft, cx| {
                    g.session().inspector.update(cx, |model, _| {
                        let file = source::file(owner);
                        let original = draft.original.get_or_insert_with(|| {
                            source::source(model, file)[range.clone()].to_owned()
                        });
                        // Keep incomplete Go local to this input. A syntactically valid
                        // prefix of an unfinished edit must not leak into another tab.
                        let result =
                            Self::update_text(model, owner, kind, index, range.clone(), value);
                        if result.is_err()
                            && source::source(model, file)[range.clone()] != *original
                        {
                            let mut restored = source::source(model, file).to_owned();
                            restored.replace_range(range.clone(), original);
                            let _ = source::save(model, file, &restored);
                        }
                        draft.invalid = result.err().map(|message| (value.clone(), message));
                    });
                    draft.invalid.is_some()
                });
                g.session().editor.update(cx, |editor, _| {
                    editor.set_incomplete((owner, Content, slot), index, incomplete)
                });
                cx.notify();
            }))
            .render(t, window, cx)
            .aria_label(format!("{} {slot}", file_name(owner)))
            .debug_selector(move || selector)
            .on_key_down(
                cx.listener(move |g, event: &gpui::KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        state.update(cx, |draft, _| draft.invalid = None);
                        g.session().editor.update(cx, |editor, _| {
                            editor.set_incomplete((owner, Content, slot), index, false)
                        });
                        window.blur(cx);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }),
            )
            .min_h_0()
            .p_0()
            .h(px(height))
            .w(px(width))
            .font_family(FONT)
            .text_size(px(13.))
            .line_height(px(HEIGHT))
            .rounded(px(3.))
            .hover(|s| s.bg(t.selection_fill().opacity(0.42)))
            .when(focused, |s| {
                s.bg(t.selection_fill().opacity(0.36))
                    .shadow(vec![t.focus_ring(0.4)])
            })
            .when(error.is_some(), |s| s.bg(t.destructive.opacity(0.09)));
        let mut view = div()
            .flex_none()
            .relative()
            .w(px(width))
            .h(px(height))
            .when(!MULTI, |s| s.mr(px(-3.)))
            .child(control);

        // A focused region owns the caret and selection. Outside it, references
        // remain ordinary keyboard-accessible links at their source positions.
        if !focused && error.is_none() {
            for (&start, link) in self.layout.links.range(span.clone()) {
                if link.declaration || link.end > span.end {
                    continue;
                }
                let before = &self.text[span.start..start];
                let x = before.rsplit('\n').next().unwrap().chars().count() as f32 * self.advance;
                let y = before.matches('\n').count() as f32 * HEIGHT;
                view = view.child(
                    self.link(start, link, true, cx)
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .occlude(),
                );
            }
        }
        Piece { view, lines, error }
    }
}

pub(super) fn warning(message: Name, t: components::Theme) -> Div {
    div()
        .ml(px(50.))
        .flex_none()
        .meta_text()
        .text_color(t.destructive)
        .debug_selector(|| "go-invalid".into())
        .child(format!("{message}  ·  Esc to discard"))
}
