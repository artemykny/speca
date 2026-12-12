use gpui::{
    App, ClickEvent, Div, ElementId, FocusHandle, FontWeight, Role, SharedString, Stateful, Window,
    div, prelude::*, px,
};

use super::{Listener, indicator_outline, interactive};
use crate::{Icon, Theme};
use std::rc::Rc;

// Match the transparent ::after hit area without changing the layout of a row.
pub(super) fn indicator_target(
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id("indicator-target")
        .absolute()
        .left(px(-12.))
        .right(px(-12.))
        .top(px(-8.))
        .bottom(px(-8.))
        .cursor_pointer()
        .on_click(move |event, window, cx| {
            handler(event, window, cx);
            // The label and the extended target can overlap.
            cx.stop_propagation();
        })
}

pub struct Checkbox {
    id: ElementId,
    label: SharedString,
    label_gap: f32,
    checked: bool,
    disabled: bool,
    invalid: bool,
    on_click: Option<Rc<Listener<ClickEvent>>>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            label_gap: 8.,
            checked,
            disabled: false,
            invalid: false,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label_gap(mut self, pixels: f32) -> Self {
        self.label_gap = pixels.max(0.);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .flex_none()
            .child(CheckboxRow(self, theme))
    }

    fn row(self, theme: Theme, focus: FocusHandle) -> Div {
        let listener = self.on_click.filter(|_| !self.disabled);
        let square = interactive("indicator".into(), Role::CheckBox, theme, self.disabled)
            .when(!self.disabled, |s| s.track_focus(&focus))
            // The standalone checkbox keeps its contrast when disabled.
            .when(self.disabled, |s| s.opacity(1.))
            .aria_label(self.label.clone())
            .aria_toggled(self.checked.into())
            .justify_center()
            .size(px(16.))
            .rounded(px(5.))
            .bg(theme.background)
            .border_1()
            .border_color(theme.input)
            .map(|s| indicator_outline(s, theme, self.invalid, 5., 1.))
            .when(self.checked, |s| {
                s.bg(theme.primary)
                    .border_color(theme.primary)
                    .child(Icon::Check.render(14., theme.primary_foreground))
            })
            .when_some(listener.clone(), |s, listener| {
                let area_action = listener.clone();
                let focus = focus.clone();
                s.on_click(move |event, window, cx| listener(event, window, cx))
                    .child(indicator_target(move |event, window, cx| {
                        window.focus(&focus, cx);
                        area_action(event, window, cx);
                    }))
            });

        div()
            .flex()
            .items_center()
            .flex_none()
            .text_size(px(14.))
            .line_height(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .child(square)
            .when(!self.label.is_empty(), |s| {
                s.child(
                    div()
                        .id("label")
                        .pl(px(self.label_gap))
                        .child(self.label)
                        .when_some(listener, |s, listener| {
                            s.cursor_pointer().on_click(move |event, window, cx| {
                                window.focus(&focus, cx);
                                listener(event, window, cx);
                                cx.stop_propagation();
                            })
                        }),
                )
            })
    }
}

#[derive(IntoElement)]
struct CheckboxRow(Checkbox, Theme);

impl RenderOnce for CheckboxRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window.use_state(cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true));
        self.0.row(self.1, focus.read(cx).clone())
    }
}
