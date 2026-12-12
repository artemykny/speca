use crate::Theme;
use gpui::{Div, FocusHandle, FontWeight, MouseButton, SharedString, div, prelude::*, px};

pub struct Label {
    text: SharedString,
    focus: Option<FocusHandle>,
    disabled: bool,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            focus: None,
            disabled: false,
        }
    }

    pub fn for_control(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(px(14.))
            .line_height(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .when_else(
                self.disabled,
                |s| s.opacity(0.5),
                |s| {
                    s.when_some(self.focus, |s, focus| {
                        s.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.focus(&focus, cx);
                            window.prevent_default();
                        })
                    })
                },
            )
            .child(self.text)
    }
}
