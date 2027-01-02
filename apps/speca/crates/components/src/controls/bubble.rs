use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, ElementId, Role, Window, div, prelude::*, px,
    relative, transparent_black,
};

use super::{Listener, destructive_fill};
use crate::{Theme, UiText};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum BubbleVariant {
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum MessageAlign {
    #[default]
    Start,
    End,
}

pub struct BubbleReactions {
    content: AnyElement,
    align: MessageAlign,
    top: bool,
}

impl BubbleReactions {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
            align: MessageAlign::End,
            top: false,
        }
    }

    pub fn align(mut self, align: MessageAlign) -> Self {
        self.align = align;
        self
    }

    pub fn top(mut self, top: bool) -> Self {
        self.top = top;
        self
    }

    fn render(self, theme: Theme) -> Div {
        div()
            .absolute()
            .when_else(self.top, |s| s.top(px(-18.)), |s| s.bottom(px(-18.)))
            .when_else(
                self.align == MessageAlign::End,
                |s| s.right_3(),
                |s| s.left_3(),
            )
            .flex()
            .items_center()
            .justify_center()
            .gap_1()
            .rounded_full()
            .bg(theme.muted)
            .shadow(vec![
                BoxShadow::new(px(0.), px(0.), theme.card).spread_radius(px(3.)),
            ])
            .px(px(6.))
            .py(px(2.))
            .ui_text()
            .text_color(theme.foreground)
            .child(self.content)
    }
}

pub struct Bubble {
    content: AnyElement,
    variant: BubbleVariant,
    align: MessageAlign,
    max_width: Option<f32>,
    reactions: Option<BubbleReactions>,
    trigger: Option<(ElementId, Box<Listener<ClickEvent>>)>,
}

impl Bubble {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
            variant: BubbleVariant::Default,
            align: MessageAlign::Start,
            max_width: None,
            reactions: None,
            trigger: None,
        }
    }

    pub fn group() -> Div {
        div().flex().flex_col().min_w_0().gap_2()
    }

    pub fn variant(mut self, variant: BubbleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn max_width_fraction(mut self, fraction: f32) -> Self {
        self.max_width = Some(fraction.clamp(0., 1.));
        self
    }

    pub(super) fn is_ghost(&self) -> bool {
        self.variant == BubbleVariant::Ghost
    }

    pub fn align(mut self, align: MessageAlign) -> Self {
        self.align = align;
        self
    }

    pub fn reactions(mut self, reactions: BubbleReactions) -> Self {
        self.reactions = Some(reactions);
        self
    }

    pub fn on_click(
        mut self,
        id: impl Into<ElementId>,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.trigger = Some((id.into(), Box::new(listener)));
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        let ghost = self.is_ghost();
        let (bg, hover, fg) = match self.variant {
            BubbleVariant::Default => (
                theme.primary,
                theme.primary.opacity(0.8),
                theme.primary_foreground,
            ),
            BubbleVariant::Secondary => {
                (theme.secondary, theme.secondary_hover(), theme.foreground)
            }
            BubbleVariant::Muted => (theme.muted, theme.secondary, theme.foreground),
            BubbleVariant::Tinted => (
                theme.background.blend(theme.selection_fill()),
                theme.background.blend(theme.pressed_fill()),
                theme.foreground,
            ),
            BubbleVariant::Outline => (
                theme.background,
                if theme.dark {
                    theme.input.opacity(0.3)
                } else {
                    theme.muted
                },
                theme.foreground,
            ),
            BubbleVariant::Ghost => (
                transparent_black(),
                theme.muted.opacity(if theme.dark { 0.5 } else { 1. }),
                theme.foreground,
            ),
            BubbleVariant::Destructive => (
                destructive_fill(theme),
                theme
                    .destructive
                    .opacity(if theme.dark { 0.3 } else { 0.2 }),
                theme.destructive,
            ),
        };
        let content = div()
            .min_w_0()
            .max_w_full()
            .overflow_hidden()
            .bg(bg)
            .text_color(fg)
            .text_size(px(14.))
            .line_height(px(22.75))
            .border_1()
            .border_color(if self.variant == BubbleVariant::Outline {
                theme.border
            } else {
                transparent_black()
            })
            .when(!ghost, |s| s.px_3().py_2().rounded(px(Theme::RADIUS_XL)))
            .child(self.content);
        let content = if let Some((id, listener)) = self.trigger {
            content
                .id(id)
                .role(Role::Button)
                .tab_index(0)
                .cursor_pointer()
                .focus_visible(|s| {
                    s.bg(theme.background.blend(bg))
                        .border_color(theme.ring)
                        .shadow(vec![theme.focus_ring(0.3)])
                })
                .hover(|s| s.bg(hover))
                .on_click(listener)
                .into_any_element()
        } else {
            content.into_any_element()
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .max_w(relative(self.max_width.unwrap_or(if ghost {
                1.
            } else {
                0.8
            })))
            .when_else(
                self.align == MessageAlign::End,
                |s| s.self_end(),
                |s| s.self_start(),
            )
            .child(content)
            .when_some(self.reactions, |s, reactions| {
                s.child(reactions.render(theme))
            })
    }
}
