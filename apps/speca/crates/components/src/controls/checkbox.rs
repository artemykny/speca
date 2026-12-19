use gpui::{
    App, ClickEvent, Div, ElementId, FocusHandle, FontWeight, Role, SharedString, Stateful, Window,
    div, prelude::*, px,
};

use super::{Listener, indicator_outline, interactive};
use crate::{Icon, Theme, UiText};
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
    inverted: bool,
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
            inverted: false,
            disabled: false,
            invalid: false,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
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

    /// Render just the indicator when the field already has a visible label.
    pub fn render_indicator(self, theme: Theme, focus: &FocusHandle) -> Stateful<Div> {
        self.indicator(self.id.clone(), theme, focus)
    }

    fn indicator(&self, id: ElementId, theme: Theme, focus: &FocusHandle) -> Stateful<Div> {
        let listener = self.on_click.clone().filter(|_| !self.disabled);
        let radius = if self.inverted { 4. } else { 5. };
        interactive(id, Role::CheckBox, theme, self.disabled)
            .when(!self.disabled, |s| s.track_focus(focus))
            // The standalone checkbox keeps its contrast when disabled.
            .when(self.disabled, |s| s.opacity(1.))
            .aria_label(self.label.clone())
            .aria_toggled(self.checked.into())
            .justify_center()
            .size(px(16.))
            .rounded(px(radius))
            .bg(theme.background)
            .border_1()
            .border_color(if self.inverted {
                theme.background.blend(theme.input.opacity(0.76))
            } else {
                theme.input
            })
            .map(|s| indicator_outline(s, theme, self.invalid, radius, 1.))
            .when(self.checked, |s| {
                if self.inverted {
                    let ink = theme.foreground.blend(theme.muted_foreground.opacity(0.53));
                    return s.child(Icon::Check.render(12., ink));
                }
                s.bg(theme.primary)
                    .border_color(theme.primary)
                    .child(Icon::Check.render(14., theme.primary_foreground))
            })
            .when(self.inverted && !self.disabled && !self.invalid, |s| {
                s.hover(|s| s.border_color(theme.input))
            })
            .when_some(listener, |s, listener| {
                let area_action = listener.clone();
                let focus = focus.clone();
                s.on_click(move |event, window, cx| listener(event, window, cx))
                    .child(indicator_target(move |event, window, cx| {
                        window.focus(&focus, cx);
                        area_action(event, window, cx);
                    }))
            })
    }

    fn row(self, theme: Theme, focus: FocusHandle) -> Div {
        let square = self.indicator("indicator".into(), theme, &focus);
        let listener = self.on_click.filter(|_| !self.disabled);
        div()
            .flex()
            .items_center()
            .flex_none()
            .ui_text()
            .line_height(px(16.))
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
