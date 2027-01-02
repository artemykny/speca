use gpui::{
    App, BoxShadow, ClickEvent, Div, ElementId, Role, Stateful, Window, div, prelude::*, px,
    transparent_black,
};

use super::{Listener, checkbox::indicator_target, indicator_outline, interactive};
use crate::Theme;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum SwitchSize {
    Default,
    Small,
}

pub struct Switch {
    id: ElementId,
    checked: bool,
    size: SwitchSize,
    disabled: bool,
    invalid: bool,
    on_click: Option<Rc<Listener<ClickEvent>>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            size: SwitchSize::Default,
            disabled: false,
            invalid: false,
            on_click: None,
        }
    }

    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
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

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        let (width, height) = match self.size {
            SwitchSize::Default => (32., 20.),
            SwitchSize::Small => (24., 16.),
        };
        let thumb = match (theme.dark, self.checked) {
            (false, _) => theme.background,
            (true, true) => theme.primary_foreground,
            (true, false) => theme.foreground,
        };
        // Composite the track and thumb separately so a disabled thumb stays opaque.
        let opacity = if self.disabled { 0.5 } else { 1. };
        let thumb = theme.background.blend(thumb.opacity(opacity));
        let track = if self.checked {
            theme.primary
        } else {
            theme.input.opacity(0.9)
        };
        let track = track.opacity(opacity);
        interactive(self.id, Role::Switch, theme, self.disabled)
            .opacity(1.)
            .aria_toggled(self.checked.into())
            .w(px(width))
            .h(px(height))
            .rounded_full()
            .border_2()
            .border_color(transparent_black())
            .bg(track)
            .when(self.checked, |s| s.justify_end().border_color(track))
            .map(|s| indicator_outline(s, theme, self.invalid, height / 2., 2.))
            .when(!self.disabled, |s| {
                s.when_some(self.on_click, |s, listener| {
                    let area_action = listener.clone();
                    s.on_click(move |event, window, cx| listener(event, window, cx))
                        .child(indicator_target(move |event, window, cx| {
                            area_action(event, window, cx)
                        }))
                })
            })
            .child(
                div()
                    .size(px(height - 4.))
                    .rounded_full()
                    .bg(thumb)
                    .shadow(vec![
                        BoxShadow::new(px(0.), px(1.), gpui::black().opacity(0.1 * opacity))
                            .blur_radius(px(1.5)),
                        BoxShadow::new(px(0.), px(1.), gpui::black().opacity(0.1 * opacity))
                            .blur_radius(px(1.))
                            .spread_radius(px(-1.)),
                    ]),
            )
    }
}
