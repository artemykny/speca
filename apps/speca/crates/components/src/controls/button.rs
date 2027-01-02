use std::time::Duration;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ClipboardItem, Div, ElementId, FontWeight, Hsla, Role,
    SharedString, Stateful, Task, Window, div, prelude::*, px, relative, transparent_black,
};

use super::{Listener, button_group::joined, destructive_fill, interactive};
use crate::{Icon, Orientation, Theme, UiText};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantArray, strum::VariantNames)]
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

enum ButtonIcon {
    Glyph(Icon),
    Action(AnyElement),
}

pub struct Button {
    id: ElementId,
    label: SharedString,
    aria_label: Option<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<ButtonIcon>,
    icon_color: Option<Hsla>,
    hover_bg: Option<Hsla>,
    expanded: Option<bool>,
    popup: bool,
    wrap: bool,
    disabled: bool,
    on_click: Option<Box<Listener<ClickEvent>>>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            aria_label: None,
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            icon: None,
            icon_color: None,
            hover_bg: None,
            expanded: None,
            popup: false,
            wrap: false,
            disabled: false,
            on_click: None,
        }
    }

    /// Copies text and briefly shows a checkmark for this button's ID.
    pub fn copy(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        source: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let id = id.into();
        let source = source.into();
        let timer = window.use_keyed_state(id.clone(), cx, |_, _| None::<Task<()>>);
        let (label, icon) = if timer.read(cx).is_some() {
            ("Copied".into(), Icon::CheckRegular)
        } else {
            (label.into(), Icon::Copy)
        };
        Self::new(id, label)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconExtraSmall)
            .icon(icon)
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(source.to_string()));
                timer.update(cx, |timer, cx| {
                    *timer = Some(cx.spawn(async move |timer, cx| {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        _ = timer.update(cx, |timer, cx| {
                            *timer = None;
                            cx.notify();
                        });
                    }));
                    cx.notify();
                });
            })
    }

    /// A flat toolbar action. The icon keeps its own size and color independently
    /// of the hit target, which can be resized on the rendered button.
    pub fn icon_action(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl IntoElement,
    ) -> Self {
        Self {
            icon: Some(ButtonIcon::Action(icon.into_any_element())),
            ..Self::new(id, label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSmall)
        }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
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
        self.icon = Some(ButtonIcon::Glyph(icon));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon_color(mut self, color: Hsla) -> Self {
        self.icon_color = Some(color);
        self
    }

    pub fn hover_bg(mut self, color: Hsla) -> Self {
        self.hover_bg = Some(color);
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Popup triggers keep their full size while the pointer is down.
    pub fn popup_trigger(mut self) -> Self {
        self.popup = true;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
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
        self.render_in_group(theme, None)
    }

    pub(super) fn render_in_group(
        self,
        theme: Theme,
        group: Option<(Orientation, bool, bool)>,
    ) -> Stateful<Div> {
        let (height, padding, icon_padding) = match self.size {
            ButtonSize::ExtraSmall | ButtonSize::IconExtraSmall => (24., 8., 6.),
            ButtonSize::Small | ButtonSize::IconSmall => (Theme::SMALL_CONTROL_HEIGHT, 10., 8.),
            ButtonSize::Default | ButtonSize::Icon => (Theme::CONTROL_HEIGHT, 12., 10.),
            ButtonSize::Large | ButtonSize::IconLarge => (36., 16., 12.),
        };
        let xs = matches!(
            self.size,
            ButtonSize::ExtraSmall | ButtonSize::IconExtraSmall
        );
        let icon_only = self.size.is_icon() && self.icon.is_some();
        let flat = self.variant == ButtonVariant::Ghost
            && matches!(self.icon, Some(ButtonIcon::Action(_)));
        let clear = transparent_black();
        let (bg, fg, hover) = match self.variant {
            ButtonVariant::Default => (
                theme.primary,
                theme.primary_foreground,
                theme.primary.opacity(0.88),
            ),
            ButtonVariant::Secondary => {
                (theme.secondary, theme.foreground, theme.secondary_hover())
            }
            ButtonVariant::Outline | ButtonVariant::Ghost => (
                if self.expanded == Some(true) {
                    theme.muted
                } else {
                    clear
                },
                theme.foreground,
                theme.muted,
            ),
            ButtonVariant::Destructive => (
                destructive_fill(theme),
                theme.destructive,
                theme
                    .destructive
                    .opacity(if theme.dark { 0.3 } else { 0.2 }),
            ),
            ButtonVariant::Link => (clear, theme.ring, clear),
        };

        let filled = matches!(
            self.variant,
            ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Destructive
        );
        // GPUI applies opacity to each layer separately. Fade the fill and label
        // independently so the translucent background does not dim the label twice.
        let fg = if self.disabled && filled {
            theme.background.blend(fg.opacity(0.5))
        } else {
            fg
        };
        let outline = self.variant == ButtonVariant::Outline;
        // Contract only the painted surface. Changing the button's dimensions
        // during a press would move adjacent controls and the hit target.
        let surface = || {
            div()
                .id("surface")
                .absolute()
                .inset_0()
                .rounded(px(Theme::RADIUS_LG))
                .bg(if self.disabled && filled {
                    bg.opacity(0.5)
                } else {
                    bg
                })
                .when(outline, |s| {
                    s.m(px(-1.)).border_1().border_color(theme.border)
                })
                .when_some(group, |s, (orientation, first, last)| {
                    joined(s, orientation, first, last).when(outline && !first, |s| {
                        match orientation {
                            Orientation::Horizontal => s.ml_0(),
                            Orientation::Vertical => s.mt_0(),
                        }
                    })
                })
                .when(!self.disabled, |s| {
                    s.group_hover("button", |s| s.bg(self.hover_bg.unwrap_or(hover)))
                })
                .when(!self.disabled && !self.popup, |s| {
                    s.group_active("button", |s| s.inset(relative(0.01)))
                })
        };
        interactive(self.id, Role::Button, theme, self.disabled)
            .group("button")
            .relative()
            .aria_label(self.aria_label.unwrap_or_else(|| self.label.clone()))
            .when_some(self.expanded, |s, expanded| s.aria_expanded(expanded))
            .h(px(height))
            .when_else(
                icon_only,
                |s| {
                    if matches!(group, Some((Orientation::Vertical, ..))) {
                        s.min_w(px(height))
                    } else {
                        s.w(px(height))
                    }
                },
                |s| {
                    s.pr(px(padding)).pl(px(if self.icon.is_some() {
                        icon_padding
                    } else {
                        padding
                    }))
                },
            )
            .gap(px(if height < Theme::CONTROL_HEIGHT {
                4.
            } else {
                6.
            }))
            .rounded(px(Theme::RADIUS_LG))
            .justify_center()
            .border_1()
            .border_color(clear)
            .when_else(xs, |s| s.meta_text(), |s| s.ui_text())
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg)
            .when_else(
                self.wrap,
                |s| s.whitespace_normal().h_auto().min_w_0(),
                |s| s.whitespace_nowrap(),
            )
            .when(self.disabled && filled, |s| s.opacity(1.))
            .when(outline || self.variant == ButtonVariant::Ghost, |s| {
                s.bg(if flat { bg } else { clear })
            })
            .when(!flat && self.variant != ButtonVariant::Link, |s| {
                s.child(surface())
            })
            .when(!self.disabled, |s| {
                s.focus_visible(|s| {
                    if flat {
                        return s.shadow(vec![theme.focus_ring(0.5)]);
                    }
                    if group.is_some() && outline {
                        // Neighbouring controls would cover an outer ring.
                        return s.shadow(vec![theme.focus_ring(1.).inset()]);
                    }
                    // Separate the outline from the button, including transparent variants.
                    let s = s.shadow(vec![
                        theme.focus_ring(1.).spread_radius(px(4.)),
                        BoxShadow::new(px(0.), px(0.), theme.background).spread_radius(px(2.)),
                    ]);
                    if self.variant == ButtonVariant::Destructive {
                        s.border_color(theme.destructive.opacity(0.4))
                    } else {
                        s
                    }
                })
                .hover(|s| match self.variant {
                    ButtonVariant::Ghost if flat => s.bg(self.hover_bg.unwrap_or(theme.secondary)),
                    ButtonVariant::Link if self.wrap => s.underline(),
                    ButtonVariant::Outline | ButtonVariant::Ghost => s.text_color(theme.foreground),
                    _ => s,
                })
                .when_some(self.on_click, |s, listener| s.on_click(listener))
            })
            .when_some(self.icon, |s, icon| match icon {
                ButtonIcon::Action(element) => s.child(element),
                ButtonIcon::Glyph(icon) => s.child(
                    icon.render(if xs { 12. } else { 16. }, self.icon_color.unwrap_or(fg))
                        .when(!self.disabled && self.icon_color.is_some(), |s| {
                            s.group_hover("button", |s| s.text_color(fg))
                        }),
                ),
            })
            .when(!icon_only, |s| {
                if self.wrap {
                    s.child(div().flex_1().min_w_0().child(self.label))
                } else if self.variant == ButtonVariant::Link && !self.disabled {
                    // Offset the underline four pixels from the Geist baseline.
                    s.child(
                        div().relative().child(self.label).child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .h_px()
                                .group_hover("button", |s| s.bg(fg)),
                        ),
                    )
                } else {
                    s.child(self.label)
                }
            })
    }
}
