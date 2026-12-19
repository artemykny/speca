use super::{Listener, checkbox::indicator_target, input::field_border};
use crate::{Theme, UiText};
use gpui::{
    App, Div, ElementId, FocusHandle, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};
use std::rc::Rc;

pub struct RadioGroup {
    id: ElementId,
    labels: Vec<SharedString>,
    selected: usize,
    disabled: bool,
    invalid: bool,
    rtl: bool,
    on_select: Option<Rc<Listener<usize>>>,
}

#[derive(IntoElement)]
struct RadioRows(RadioGroup, Theme);

impl RenderOnce for RadioRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Move the same tab stop between circles as arrow keys change the selection.
        let focus = window.use_state(cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true));
        let focus = focus.read(cx).clone();
        let focused = focus.is_focused(window) && window.last_input_was_keyboard();
        self.0.rows(self.1, focus, focused)
    }
}

impl RadioGroup {
    pub fn new(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            labels: labels.into_iter().map(Into::into).collect(),
            selected,
            rtl: false,
            disabled: false,
            invalid: false,
            on_select: None,
        }
    }

    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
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

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .role(Role::RadioGroup)
            .child(RadioRows(self, theme))
    }

    fn rows(self, theme: Theme, focus: FocusHandle, focused: bool) -> Div {
        let count = self.labels.len();
        let current = self.selected.min(count.saturating_sub(1));
        let enabled = !self.disabled && count > 0;
        div()
            .flex()
            .flex_col()
            .gap_3()
            .when(enabled, |s| {
                let on_select = self.on_select.clone();
                s.on_key_down(move |event, window, cx| {
                    let forward = (current + 1) % count;
                    let back = (current + count - 1) % count;
                    let index = match event.keystroke.key.as_str() {
                        "down" => forward,
                        "up" => back,
                        "right" => {
                            if self.rtl {
                                back
                            } else {
                                forward
                            }
                        }
                        "left" => {
                            if self.rtl {
                                forward
                            } else {
                                back
                            }
                        }
                        "space" | "enter" => current,
                        _ => return,
                    };
                    if let Some(handler) = &on_select {
                        handler(&index, window, cx);
                    }
                    cx.stop_propagation();
                })
            })
            .children(self.labels.into_iter().enumerate().map(|(index, label)| {
                let checked = self.selected == index;
                let focus_visible = enabled && index == current && focused;
                let focus = focus.clone();
                let circle = div()
                    .id("radio")
                    .role(Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(checked.into())
                    .when(checked, |s| s.aria_active_descendant())
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(16.))
                    .when(!enabled, |s| s.opacity(0.5))
                    .when(enabled && index == current, |s| s.track_focus(&focus))
                    .bg(if checked {
                        theme.primary
                    } else {
                        theme.background
                    })
                    .when(checked, |s| {
                        s.child(
                            div()
                                .size(px(if theme.dark { 10. } else { 8. }))
                                .rounded_full()
                                .bg(theme.primary_foreground),
                        )
                    });
                let circle = field_border(circle, theme, self.invalid, focus_visible, 8., 3.)
                    .when(checked && !focus_visible && !self.invalid, |s| {
                        s.border_color(theme.primary)
                    })
                    .when_some(self.on_select.clone().filter(|_| enabled), |s, handler| {
                        let focus = focus.clone();
                        s.child(indicator_target(move |_, window, cx| {
                            window.focus(&focus, cx);
                            handler(&index, window, cx);
                        }))
                    });
                div()
                    .id(index)
                    .flex()
                    .items_center()
                    .gap_2()
                    .ui_text()
                    .line_height(px(16.))
                    .text_color(theme.foreground)
                    .font_weight(FontWeight::MEDIUM)
                    .when(self.rtl, |s| s.flex_row_reverse())
                    .when(enabled, |s| {
                        s.cursor_pointer()
                            .when_some(self.on_select.clone(), |s, handler| {
                                s.on_click(move |_, window, cx| {
                                    window.focus(&focus, cx);
                                    handler(&index, window, cx);
                                })
                            })
                    })
                    .child(circle)
                    .child(label)
            }))
    }
}
