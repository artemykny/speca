use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window, prelude::*,
    px, transparent_black,
};

use super::{Listener, destructive_fill, interactive};
use crate::{Icon, Theme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Default,
    Secondary,
    Outline,
    Ghost,
    Destructive,
    Link,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Default,
    ExtraSmall,
    Small,
    Large,
    Icon,
    IconExtraSmall,
    IconSmall,
    IconLarge,
}

impl ButtonSize {
    pub fn is_icon(self) -> bool {
        matches!(
            self,
            Self::Icon | Self::IconExtraSmall | Self::IconSmall | Self::IconLarge
        )
    }
}

pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<Icon>,
    disabled: bool,
    on_click: Option<Box<Listener<ClickEvent>>>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            icon: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        let (height, padding, icon_padding) = match self.size {
            ButtonSize::ExtraSmall | ButtonSize::IconExtraSmall => (24., 10., 8.),
            ButtonSize::Small | ButtonSize::IconSmall => (28., 12., 8.),
            ButtonSize::Default | ButtonSize::Icon => (36., 16., 10.),
            ButtonSize::Large | ButtonSize::IconLarge => (44., 20., 12.),
        };
        let xs = matches!(
            self.size,
            ButtonSize::ExtraSmall | ButtonSize::IconExtraSmall
        );
        let icon_only = self.size.is_icon() && self.icon.is_some();
        let clear = transparent_black();
        let (bg, fg, hover) = match self.variant {
            ButtonVariant::Default => (
                theme.primary,
                theme.primary_foreground,
                theme.primary.opacity(0.88),
            ),
            ButtonVariant::Secondary => (
                theme.secondary,
                theme.foreground,
                theme.secondary.blend(theme.foreground.opacity(0.05)),
            ),
            ButtonVariant::Outline | ButtonVariant::Ghost => (clear, theme.foreground, theme.muted),
            ButtonVariant::Destructive => (
                destructive_fill(theme),
                theme.destructive,
                theme
                    .destructive
                    .opacity(if theme.dark { 0.3 } else { 0.2 }),
            ),
            ButtonVariant::Link => (clear, theme.ring, clear),
        };

        interactive(self.id, Role::Button, theme, self.disabled)
            .aria_label(self.label.clone())
            .h(px(height))
            .when_else(
                icon_only,
                |s| s.w(px(height)),
                |s| {
                    s.pr(px(padding)).pl(px(if self.icon.is_some() {
                        icon_padding
                    } else {
                        padding
                    }))
                },
            )
            .gap(px(if height < 36. { 4. } else { 8. }))
            .rounded_full()
            .justify_center()
            .bg(bg)
            .border_1()
            .border_color(if self.variant == ButtonVariant::Outline {
                theme.border
            } else {
                clear
            })
            .text_size(px(if xs { 12. } else { 14. }))
            .line_height(px(if xs { 16. } else { 20. }))
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg)
            .whitespace_nowrap()
            .when(!self.disabled, |s| {
                s.hover(|s| {
                    if self.variant == ButtonVariant::Link {
                        s.underline()
                    } else {
                        s.bg(hover)
                    }
                })
                .when_some(self.on_click, |s, listener| s.on_click(listener))
            })
            .when_some(self.icon, |s, icon| {
                s.child(icon.render(if xs { 12. } else { 16. }, fg))
            })
            .when(!icon_only, |s| s.child(self.label))
    }
}
