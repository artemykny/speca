use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, transparent_black};

use super::destructive_fill;
use crate::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BadgeVariant {
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Default,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        let clear = transparent_black();
        let (bg, fg) = match self.variant {
            BadgeVariant::Default => (theme.primary.opacity(0.1), theme.foreground),
            BadgeVariant::Secondary => (theme.muted, theme.muted_foreground),
            BadgeVariant::Destructive => (destructive_fill(theme), theme.destructive),
            BadgeVariant::Outline | BadgeVariant::Ghost => (clear, theme.foreground),
            BadgeVariant::Link => (clear, theme.ring),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(20.))
            .px(px(8.))
            .rounded(px(Theme::RADIUS_MD))
            .border_1()
            .border_color(if self.variant == BadgeVariant::Outline {
                theme.border
            } else {
                clear
            })
            .text_size(px(12.))
            .line_height(px(16.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .bg(bg)
            .text_color(fg)
            .when(self.variant == BadgeVariant::Ghost, |s| {
                s.hover(|s| {
                    let hover = if theme.dark {
                        theme.muted.opacity(0.5)
                    } else {
                        theme.muted
                    };
                    s.bg(hover).text_color(theme.muted_foreground)
                })
            })
            .when(self.variant == BadgeVariant::Link, |s| {
                s.hover(|s| s.underline())
            })
            .child(self.label)
    }
}
