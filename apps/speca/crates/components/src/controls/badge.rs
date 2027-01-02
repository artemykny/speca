use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, transparent_black};

use super::destructive_fill;
use crate::{Theme, UiText};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum BadgeVariant {
    Default,
    Secondary,
    Accent,
    Destructive,
    Outline,
    Ghost,
    Link,
}

pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    wrap: bool,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Default,
            wrap: false,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        let clear = transparent_black();
        let (bg, fg) = match self.variant {
            BadgeVariant::Default => (theme.primary.opacity(0.1), theme.foreground),
            BadgeVariant::Secondary => (theme.secondary, theme.muted_foreground),
            BadgeVariant::Accent => (theme.blue().opacity(0.11), theme.blue()),
            BadgeVariant::Destructive => (destructive_fill(theme), theme.destructive),
            BadgeVariant::Outline | BadgeVariant::Ghost => (clear, theme.foreground),
            BadgeVariant::Link => (clear, theme.ring),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .px(px(5.))
            .rounded(px(Theme::RADIUS_SM))
            .border_1()
            .border_color(if self.variant == BadgeVariant::Outline {
                theme.border
            } else {
                clear
            })
            .meta_text()
            .font_weight(FontWeight::MEDIUM)
            .when_else(
                self.wrap,
                |s| s.whitespace_normal().flex_shrink_1(),
                |s| s.whitespace_nowrap().h(px(20.)),
            )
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
            .child(super::selection::text(self.label))
    }
}
