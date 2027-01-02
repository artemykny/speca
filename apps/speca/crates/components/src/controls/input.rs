pub(super) mod editor;
pub mod selection;

use std::ops::Range;

use gpui::{
    App, Bounds, CursorStyle, Div, ElementId, ElementInputHandler, Entity, FocusHandle,
    HighlightStyle, MouseButton, Pixels, Point, Role, ScrollHandle, SharedString, Stateful,
    StyledText, UnderlineStyle, Window, canvas, combine_highlights, div, fill, point, prelude::*,
    px, size,
};

use self::editor::{Editor, Mode};
use super::Listener;
use crate::{Theme, UiText};

pub type Input = TextInput<false>;
type ReplaceListener = dyn Fn(&Range<usize>, &str, &mut Window, &mut App);

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum InputSize {
    Default,
    Small,
}

impl InputSize {
    pub(super) fn height(self) -> f32 {
        match self {
            Self::Default => Theme::CONTROL_HEIGHT,
            Self::Small => Theme::SMALL_CONTROL_HEIGHT,
        }
    }

    pub(super) fn padding(self) -> f32 {
        match self {
            Self::Default => 10.,
            Self::Small => 8.,
        }
    }
}

/// A controlled editor. Supply the updated value on the next render after `on_change`.
pub struct TextInput<const MULTILINE: bool> {
    id: ElementId,
    pub(super) size: InputSize,
    pub(super) value: SharedString,
    placeholder: SharedString,
    pub(super) focus: Option<FocusHandle>,
    pub(super) invalid: bool,
    pub(super) disabled: bool,
    bordered: bool,
    select_on_focus: bool,
    cursor_on_sync: Option<usize>,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    font_family_overrides: Vec<(Range<usize>, SharedString)>,
    on_replace: Option<Box<ReplaceListener>>,
    on_change: Option<Box<Listener<String>>>,
    on_submit: Option<Box<Listener<String>>>,
}

pub(super) fn input_border(
    element: Stateful<Div>,
    theme: Theme,
    invalid: bool,
    focused: bool,
) -> Stateful<Div> {
    field_border(element, theme, invalid, focused, Theme::RADIUS_LG, 3.)
}

pub(super) fn field_border(
    element: Stateful<Div>,
    theme: Theme,
    invalid: bool,
    focused: bool,
    radius: f32,
    width: f32,
) -> Stateful<Div> {
    let element = element.relative().rounded(px(radius)).border_1();
    let (border, ring) = if invalid {
        (
            theme.destructive.opacity(if theme.dark { 0.5 } else { 1. }),
            theme
                .destructive
                .opacity(if theme.dark { 0.4 } else { 0.2 }),
        )
    } else if focused {
        (theme.ring, theme.ring.opacity(0.3))
    } else {
        return element.border_color(theme.input);
    };
    // GPUI spreads shadows without increasing the corner radius. A separate stroke
    // follows the field's outline and keeps transparent controls clear inside.
    element.border_color(border).child(
        div()
            .debug_selector(|| "field-ring".into())
            .absolute()
            .inset(px(-1. - width))
            .rounded(px(radius + width))
            .border(px(width))
            .border_color(ring),
    )
}

impl Input {
    /// Also select the full value when opening an inline editor with a click.
    pub fn select_on_focus(mut self) -> Self {
        self.select_on_focus = true;
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }
}

impl<const MULTILINE: bool> TextInput<MULTILINE> {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: InputSize::Default,
            value: value.into(),
            placeholder: "".into(),
            focus: None,
            invalid: false,
            disabled: false,
            bordered: true,
            select_on_focus: false,
            cursor_on_sync: None,
            highlights: Vec::new(),
            font_family_overrides: Vec::new(),
            on_replace: None,
            on_change: None,
            on_submit: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn focus_handle(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Place the caret at a UTF-8 byte offset only when the supplied value differs
    /// from the editor's text, for example after formatting an edit.
    pub fn cursor_on_sync(mut self, offset: usize) -> Self {
        self.cursor_on_sync = Some(offset);
        self
    }

    /// Style UTF-8 byte ranges in the value.
    pub fn highlights(mut self, highlights: Vec<(Range<usize>, HighlightStyle)>) -> Self {
        self.highlights = highlights;
        self
    }

    /// Set fonts for sorted, non-overlapping UTF-8 byte ranges in the value.
    pub fn font_family_overrides(mut self, overrides: Vec<(Range<usize>, SharedString)>) -> Self {
        self.font_family_overrides = overrides;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Report the replaced UTF-8 byte range in the previous value and the
    /// inserted text before calling `on_change`.
    pub fn on_replace(
        mut self,
        handler: impl Fn(&Range<usize>, &str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_replace = Some(Box::new(handler));
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&String, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    pub fn on_submit(mut self, handler: impl Fn(&String, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Box::new(handler));
        self
    }

    pub(super) fn editor(
        &mut self,
        mode: Mode,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Editor> {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            Editor::new(cx.focus_handle().tab_index(0).tab_stop(true), mode)
        });
        state.update(cx, |edit, _| {
            if let Some(focus) = self.focus.take() {
                edit.focus = focus;
            }
            edit.mode = mode;
            edit.sync(
                &self.value,
                self.cursor_on_sync,
                self.disabled,
                self.select_on_focus,
                window,
            );
            edit.on_replace = self.on_replace.take();
            edit.on_change = self.on_change.take();
            edit.on_submit = self.on_submit.take();
        });
        state
    }

    pub(super) fn frame(&self, state: &Entity<Editor>, cx: &App) -> Stateful<Div> {
        let outer = div()
            .id(self.id.clone())
            .role(if MULTILINE {
                Role::MultilineTextInput
            } else {
                Role::TextInput
            })
            .aria_value(self.value.clone())
            .aria_placeholder(self.placeholder.clone())
            .relative()
            .when_else(
                MULTILINE,
                |s| s.text_size(px(14.)).line_height(px(20.)),
                |s| s.ui_text(),
            );
        if self.disabled {
            return outer.cursor(CursorStyle::OperationNotAllowed).opacity(0.5);
        }
        let state = state.clone();
        outer
            .track_focus(&state.read(cx).focus)
            .cursor_text()
            .on_key_down(move |event, window, cx| {
                state.update(cx, |edit, cx| edit.key_down(event, window, cx));
            })
    }

    pub fn render(mut self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let state = self.editor(
            if MULTILINE { Mode::Multi } else { Mode::Single },
            window,
            cx,
        );
        let edit = state.read(cx);
        let focused = !self.disabled && edit.focus.is_focused(window);
        let selection = edit.selection();
        let cursor = edit.cursor();
        let mut frame = self
            .frame(&state, cx)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .when_else(
                MULTILINE,
                |s| s.min_h(px(64.)).py_2(),
                |s| s.h(px(self.size.height())).justify_center(),
            )
            .when(self.bordered, |s| {
                input_border(
                    s.bg(theme.background).px(px(self.size.padding())),
                    theme,
                    self.invalid,
                    focused,
                )
            });

        let empty = self.value.is_empty();
        let value = if empty { self.placeholder } else { self.value };
        // A trailing zero-width space preserves the last empty line and the end caret.
        let text = StyledText::new(format!("{value}\u{200b}"));
        let overlay = if let Some(marked) = edit.marked() {
            Some((
                marked,
                HighlightStyle {
                    underline: Some(UnderlineStyle {
                        thickness: px(1.),
                        color: None,
                        wavy: false,
                    }),
                    ..Default::default()
                },
            ))
        } else if focused && !selection.is_empty() {
            Some((
                selection.clone(),
                HighlightStyle {
                    background_color: Some(theme.ring.opacity(0.3)),
                    ..Default::default()
                },
            ))
        } else {
            None
        };
        let text =
            if !empty && (!self.highlights.is_empty() || !self.font_family_overrides.is_empty()) {
                let spans = text_spans(self.highlights, &self.font_family_overrides, overlay);
                text.with_highlights(spans)
                    .with_font_family_overrides(self.font_family_overrides)
            } else if let Some(overlay) = overlay {
                text.with_highlights([overlay])
            } else {
                text
            };
        let layout = text.layout().clone();
        let text = if !self.disabled && !empty {
            selection::track(text, Some(state.clone()))
        } else {
            text.into_any_element()
        };
        let scroll = edit.scroll.clone();

        if !self.disabled {
            let press = state.clone();
            let drag = state.clone();
            let release = state.clone();
            let outside = state.clone();
            frame = frame
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    press.update(cx, |edit, cx| {
                        window.focus(&edit.focus, cx);
                        window.request_virtual_keyboard();
                        edit.selecting = true;
                        edit.mouse(
                            event.position,
                            event.modifiers.shift,
                            event.click_count,
                            window,
                            cx,
                        );
                    });
                })
                .on_mouse_move(move |event, window, cx| {
                    if event.pressed_button == Some(MouseButton::Left) && drag.read(cx).selecting {
                        drag.update(cx, |edit, cx| {
                            edit.mouse(event.position, true, 1, window, cx)
                        });
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    release.update(cx, |edit, _| edit.selecting = false)
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                    outside.update(cx, |edit, _| edit.selecting = false)
                });
        }
        let mut content = div()
            .id("text")
            .relative()
            .text_color(if empty {
                theme.muted_foreground
            } else {
                theme.foreground
            })
            .track_scroll(&scroll)
            .when_else(
                MULTILINE,
                |s| s.min_h_0().overflow_y_scroll(),
                |s| s.flex().whitespace_nowrap().overflow_x_scroll(),
            )
            .child(if MULTILINE {
                text
            } else {
                // Preserve the full line width for scrolling, including room for the caret.
                div().flex_none().pr(px(2.)).child(text).into_any_element()
            });
        if !self.disabled {
            content = content.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let reveal = state.update(cx, |edit, _| {
                            edit.layout = Some(layout.clone());
                            focused && std::mem::take(&mut edit.reveal_caret)
                        });
                        let focus = state.read(cx).focus.clone();
                        window.handle_input(&focus, ElementInputHandler::new(bounds, state), cx);
                        if focused && let Some(origin) = layout.position_for_index(cursor) {
                            if selection.is_empty() {
                                window.paint_quad(fill(
                                    Bounds::new(origin, size(px(1.5), layout.line_height())),
                                    theme.foreground,
                                ));
                            }
                            if reveal {
                                reveal_caret(scroll, origin, layout.line_height(), window);
                            }
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );
        }
        frame.child(content)
    }
}

fn text_spans(
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    fonts: &[(Range<usize>, SharedString)],
    overlay: Option<(Range<usize>, HighlightStyle)>,
) -> impl Iterator<Item = (Range<usize>, HighlightStyle)> {
    // GPUI applies font overrides to whole runs. Split at every font and
    // selection boundary, then apply the selection or IME underline last.
    let boundaries = fonts
        .iter()
        .map(|(range, _)| range.clone())
        .chain(overlay.as_ref().map(|(range, _)| range.clone()))
        .map(|range| (range, HighlightStyle::default()));
    combine_highlights(highlights, boundaries).map(move |(range, mut style)| {
        if let Some((active, highlight)) = &overlay
            && active.contains(&range.start)
        {
            style = style.highlight(*highlight);
        }
        (range, style)
    })
}

fn reveal_caret(scroll: ScrollHandle, origin: Point<Pixels>, height: Pixels, window: &Window) {
    let bounds = scroll.bounds();
    let delta = |position: Pixels, start: Pixels, end: Pixels| {
        if position < start {
            start - position
        } else {
            (end - position).min(px(0.))
        }
    };
    let offset = scroll.offset();
    let max = scroll.max_offset();
    let next = point(
        (offset.x + delta(origin.x, bounds.left(), bounds.right() - px(2.))).clamp(-max.x, px(0.)),
        (offset.y + delta(origin.y, bounds.top(), bounds.bottom() - height)).clamp(-max.y, px(0.)),
    );
    if next != offset {
        window.on_next_frame(move |window, _| {
            scroll.set_offset(next);
            window.refresh();
        });
    }
}

#[test]
fn selection_crossing_style_and_font_boundaries_keeps_the_text_runs() {
    let bold = HighlightStyle {
        font_weight: Some(gpui::FontWeight::BOLD),
        background_color: Some(gpui::red()),
        ..Default::default()
    };
    let selected = HighlightStyle {
        background_color: Some(gpui::blue()),
        ..Default::default()
    };
    let spans = text_spans(
        vec![(1..5, bold)],
        &[(3..8, "mono".into())],
        Some((2..6, selected)),
    )
    .collect::<Vec<_>>();
    assert_eq!(
        spans,
        vec![
            (1..2, bold),
            (2..3, bold.highlight(selected)),
            (3..5, bold.highlight(selected)),
            (5..6, selected),
            (6..8, HighlightStyle::default()),
        ]
    );
}
