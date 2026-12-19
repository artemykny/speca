use super::{Listener, indicator_outline, interactive};
use crate::{Icon, Theme, UiText};
use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ToggleSize {
    Small,
    #[default]
    Default,
    Large,
}

pub struct Toggle {
    id: ElementId,
    label: SharedString,
    pub(super) pressed: bool,
    pub(super) disabled: bool,
    icon: Option<Icon>,
    size: ToggleSize,
    variant: ToggleVariant,
    on_click: Option<Box<Listener<ClickEvent>>>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, pressed: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            pressed,
            disabled: false,
            icon: None,
            size: ToggleSize::Default,
            variant: ToggleVariant::Default,
            on_click: None,
        }
    }

    pub fn icon(mut self, value: Icon) -> Self {
        self.icon = Some(value);
        self
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    pub fn variant(mut self, value: ToggleVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn size(mut self, value: ToggleSize) -> Self {
        self.size = value;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let height = px(match self.size {
            ToggleSize::Small => Theme::SMALL_CONTROL_HEIGHT,
            ToggleSize::Default => Theme::CONTROL_HEIGHT,
            ToggleSize::Large => 36.,
        });
        let icon_color = if self.pressed {
            t.foreground
        } else {
            t.muted_foreground
        };
        interactive(self.id, Role::Button, t, self.disabled)
            .aria_label(self.label.clone())
            .aria_toggled(self.pressed.into())
            .h(height)
            .min_w(height)
            .when(self.icon.is_none(), |s| s.px(px(10.)))
            .rounded(px(Theme::RADIUS_LG))
            .justify_center()
            .ui_text()
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .when(self.variant == ToggleVariant::Outline, |s| {
                s.border_1().border_color(t.border)
            })
            .map(|s| {
                let border = if self.variant == ToggleVariant::Outline {
                    1.
                } else {
                    0.
                };
                indicator_outline(s, t, false, Theme::RADIUS_LG, border)
            })
            .when(self.pressed, |s| s.bg(t.accent))
            .when(!self.disabled, |s| {
                s.when(!self.pressed, |s| s.hover(|s| s.bg(t.secondary)))
                    .when_some(self.on_click, |s, h| s.on_click(h))
            })
            .when_some(self.icon, |s, i| s.child(i.render(16., icon_color)))
            .when(self.icon.is_none(), |s| {
                s.child(div().text_color(t.foreground).child(self.label))
            })
    }
}
