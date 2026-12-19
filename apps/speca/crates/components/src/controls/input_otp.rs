use gpui::{
    App, Div, ElementId, ElementInputHandler, FocusHandle, MouseButton, Stateful, Window, canvas,
    div, prelude::*, px,
};

use super::input::{Input, editor::Mode};
use crate::{Icon, Theme};

pub struct InputOtp {
    input: Input,
    groups: Vec<usize>,
}

impl InputOtp {
    pub fn new(id: impl Into<ElementId>, digits: &str) -> Self {
        Self {
            input: Input::new(
                id,
                digits
                    .chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>(),
            ),
            groups: vec![3, 3],
        }
    }

    pub fn groups(mut self, lengths: &[usize]) -> Self {
        self.groups = lengths.iter().copied().filter(|n| *n > 0).collect();
        self
    }

    pub fn focus_handle(mut self, focus: &FocusHandle) -> Self {
        self.input = self.input.focus_handle(focus);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.input = self.input.disabled(disabled);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.input = self.input.invalid(invalid);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&String, &mut Window, &mut App) + 'static) -> Self {
        self.input = self.input.on_change(handler);
        self
    }

    pub fn render(mut self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let limit = self.groups.iter().sum();
        self.input.value = self
            .input
            .value
            .chars()
            .take(limit)
            .collect::<String>()
            .into();
        let state = self.input.editor(Mode::Digits(limit), window, cx);
        let edit = state.read(cx);
        let focus = edit.focus.clone();
        let selection = edit.selection();
        let active = edit.cursor().min(limit.saturating_sub(1));
        let focused = !self.input.disabled && focus.is_focused(window);
        let filled = self.input.value.len();
        let invalid_ring = theme
            .destructive
            .opacity(if theme.dark { 0.4 } else { 0.2 });
        let mut row = self
            .input
            .frame(&state, cx)
            .flex()
            .items_center()
            .text_color(theme.foreground);
        let mut index = 0;
        for (i, length) in self.groups.into_iter().enumerate() {
            if i > 0 {
                row = row.child(Icon::Minus.render(16., theme.foreground));
            }
            let mut group = div()
                .relative()
                .flex_none()
                .w(px(Theme::CONTROL_HEIGHT * length as f32))
                .h(px(Theme::CONTROL_HEIGHT))
                .when(self.input.invalid, |s| {
                    s.child(
                        div()
                            .absolute()
                            .inset(px(-3.))
                            .rounded(px(Theme::RADIUS_LG + 3.))
                            .border(px(3.))
                            .border_color(invalid_ring),
                    )
                });
            let mut highlights = Vec::new();
            for slot in 0..length {
                let current = index;
                let digit = self.input.value.as_bytes().get(current).copied();
                let selected = focused && selection.contains(&current);
                let caret = focused && selection.is_empty() && active == current;
                let tile = div()
                    .absolute()
                    .left(px(Theme::CONTROL_HEIGHT * slot as f32))
                    .top_0()
                    .size(px(Theme::CONTROL_HEIGHT))
                    .when(slot == 0, |s| s.rounded_l(px(Theme::RADIUS_LG)))
                    .when(slot + 1 == length, |s| s.rounded_r(px(Theme::RADIUS_LG)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme.background)
                    .border_1()
                    .when(slot > 0, |s| s.border_l_0())
                    .border_color(if self.input.invalid {
                        theme.destructive
                    } else if caret || selected {
                        theme.ring
                    } else {
                        theme.input
                    })
                    .when_some(digit, |s, n| s.child(char::from(n).to_string()))
                    .when(caret && digit.is_none(), |s| {
                        s.child(div().h(px(16.)).w_px().bg(theme.foreground))
                    })
                    .when(!self.input.disabled, |s| {
                        let state = state.clone();
                        s.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            state.update(cx, |edit, cx| {
                                window.focus(&edit.focus, cx);
                                // Keep an incomplete code ready for the next digit.
                                let slot = if filled < limit { filled } else { current };
                                edit.select_slot(slot, window, cx);
                            });
                        })
                    });
                if caret || selected {
                    // Draw above adjacent slots so the entire focus ring is visible.
                    let radius = px(Theme::RADIUS_LG + 3.);
                    let color = if self.input.invalid {
                        invalid_ring
                    } else {
                        theme.ring.opacity(0.3)
                    };
                    highlights.push(tile);
                    highlights.push(
                        div()
                            .absolute()
                            .left(px(Theme::CONTROL_HEIGHT * slot as f32 - 3.))
                            .top(px(-3.))
                            .size(px(Theme::CONTROL_HEIGHT + 6.))
                            .border(px(3.))
                            .border_color(color)
                            .when(slot == 0, |s| s.rounded_l(radius))
                            .when(slot + 1 == length, |s| s.rounded_r(radius)),
                    );
                } else {
                    group = group.child(tile);
                }
                index += 1;
            }
            row = row.child(group.children(highlights));
        }
        row.when(!self.input.disabled, |s| {
            s.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        window.handle_input(&focus, ElementInputHandler::new(bounds, state), cx);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
        })
    }
}
