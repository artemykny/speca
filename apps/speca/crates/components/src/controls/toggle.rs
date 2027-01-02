use super::{Listener, indicator_outline, interactive};
use crate::{Icon, Theme, UiText};
use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

#[derive(Clone, Copy, Default, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
    /// A labeled option with an optional leading icon on a shared background.
    Segmented,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum ToggleSize {
    #[strum(serialize = "Extra small")]
    ExtraSmall,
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
        let segmented = self.variant == ToggleVariant::Segmented;
        let labeled = self.icon.is_none() || segmented;
        let height = px(match self.size {
            ToggleSize::ExtraSmall => 26.,
            ToggleSize::Small => Theme::SMALL_CONTROL_HEIGHT,
            ToggleSize::Default => Theme::CONTROL_HEIGHT,
            ToggleSize::Large => 36.,
        } - if segmented { 4. } else { 0. });
        let radius = if segmented {
            Theme::RADIUS_MD
        } else {
            Theme::RADIUS_LG
        };
        let icon_color = if self.pressed {
            t.foreground
        } else {
            t.muted_foreground
        };
        interactive(self.id, Role::Button, t, self.disabled)
            .aria_label(self.label.clone())
            .debug_selector(|| format!("toggle-{}", self.label))
            .aria_toggled(self.pressed.into())
            .h(height)
            .min_w(height)
            .when(labeled, |s| s.px(px(10.)))
            .rounded(px(radius))
            .justify_center()
            .ui_text()
            .font_weight(FontWeight::MEDIUM)
            .when(segmented, |s| s.meta_text().px(px(8.)).gap(px(5.)))
            .when(self.size == ToggleSize::ExtraSmall, |s| {
                s.compact_meta_text().px(px(3.))
            })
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
                indicator_outline(s, t, false, radius, border)
            })
            .when(self.pressed, |s| {
                if segmented {
                    s.bg(if t.dark { t.accent } else { t.background })
                        .shadow(vec![t.surface_ring()])
                } else {
                    s.bg(t.accent)
                }
            })
            .when(!self.disabled, |s| {
                s.when(!self.pressed, |s| s.hover(|s| s.bg(t.secondary)))
                    .when_some(self.on_click, |s, h| s.on_click(h))
            })
            .when_some(self.icon, |s, i| s.child(i.render(16., icon_color)))
            .when(labeled, |s| {
                let color = if segmented { icon_color } else { t.foreground };
                s.child(div().text_color(color).child(self.label))
            })
    }
}
