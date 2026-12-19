use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, FontFeatures, HighlightStyle, Hsla,
    Role, SharedString, StyledText, Window, div, prelude::*, px, white,
};
use unicode_segmentation::UnicodeSegmentation;

use super::{Listener, interactive};
use crate::{Icon, Spinner, Theme, UiText};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TraceStatus {
    #[default]
    Done,
    Running,
    Error,
    Pending,
}

pub(super) fn activity_title(
    title: SharedString,
    running: bool,
    theme: Theme,
    color: Hsla,
) -> AnyElement {
    if !running {
        return title.into_any_element();
    }
    // Sample the moving highlight per grapheme so multi-codepoint glyphs stay intact.
    let glyphs: Vec<_> = title
        .grapheme_indices(true)
        .map(|(i, glyph)| i..i + glyph.len())
        .collect();
    StyledText::new(title)
        .with_animation(
            "activity",
            Animation::new(Duration::from_secs(2))
                .repeat_synced()
                .with_max_fps(30.),
            move |text, progress| {
                // The web gradient extends 3ch + 40px on either side of the highlight.
                let spread = 9.;
                let center = progress * (glyphs.len() as f32 + 2. * spread) - spread;
                text.with_highlights(glyphs.iter().enumerate().filter_map(|(i, range)| {
                    let strength = 1. - ((i as f32 + 0.5 - center) / spread).abs();
                    (strength > 0.).then(|| {
                        let style = if theme.dark {
                            HighlightStyle {
                                color: Some(color.blend(white().opacity(strength))),
                                ..Default::default()
                            }
                        } else {
                            HighlightStyle {
                                fade_out: Some(0.8 * strength),
                                ..Default::default()
                            }
                        };
                        (range.clone(), style)
                    })
                }))
            },
        )
        .into_any_element()
}

pub struct TraceLine {
    title: SharedString,
    icon: Option<Icon>,
    description: Option<SharedString>,
    status: TraceStatus,
    details: Option<TraceDetails>,
}

struct TraceDetails {
    expanded: bool,
    content: AnyElement,
    on_change: Box<Listener<bool>>,
}

impl TraceLine {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            description: None,
            status: TraceStatus::Done,
            details: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = status;
        self
    }

    pub fn collapsible(
        mut self,
        expanded: bool,
        content: impl IntoElement,
        on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.details = Some(TraceDetails {
            expanded,
            content: content.into_any_element(),
            on_change: Box::new(on_change),
        });
        self
    }

    fn render(self, index: usize, theme: Theme) -> impl IntoElement {
        let error = self.status == TraceStatus::Error;
        let fg = if error {
            theme.destructive
        } else {
            theme.muted_foreground
        };
        let highlight = self.details.is_some() && !error;
        let line = div()
            .flex()
            .min_w_0()
            .max_w_full()
            .items_center()
            .min_h(px(24.))
            .gap(px(6.))
            .when(self.status == TraceStatus::Pending, |s| s.opacity(0.85))
            .when_some(self.icon, |s, icon| {
                if matches!(icon, Icon::Spinner) {
                    s.child(Spinner::new().color(fg).render(theme))
                } else {
                    s.child(icon.render(16., fg).when(highlight, |s| {
                        s.group_hover("trace-toggle", |s| s.text_color(theme.foreground))
                    }))
                }
            })
            .child(div().min_w_0().truncate().child(activity_title(
                self.title.clone(),
                self.status == TraceStatus::Running,
                theme,
                fg,
            )))
            .when_some(self.description, |s, text| {
                s.child(
                    div()
                        .flex_none()
                        .font_features(FontFeatures(vec![("tnum".into(), 1)].into()))
                        .meta_text()
                        .text_color(theme.muted_foreground)
                        .child(text),
                )
            });
        div()
            .id(index)
            .flex()
            .flex_col()
            .items_start()
            .min_w_0()
            .text_color(fg)
            .map(|s| match self.details {
                None => s.child(line),
                Some(TraceDetails {
                    expanded,
                    content,
                    on_change,
                }) => s
                    .child(
                        interactive("toggle".into(), Role::Button, theme, false)
                            .group("trace-toggle")
                            .rounded(px(Theme::RADIUS_SM))
                            .max_w_full()
                            .gap_1()
                            .aria_label(self.title)
                            .aria_expanded(expanded)
                            .focus_visible(|s| {
                                s.bg(theme.background).shadow(vec![theme.focus_ring(0.3)])
                            })
                            .when(!error, |s| s.hover(|s| s.text_color(theme.foreground)))
                            .on_click(move |_, window, cx| on_change(&!expanded, window, cx))
                            .child(
                                if expanded {
                                    Icon::ChevronDown
                                } else {
                                    Icon::ChevronRight
                                }
                                .render(14., fg)
                                .when(highlight, |s| {
                                    s.group_hover("trace-toggle", |s| {
                                        s.text_color(theme.foreground)
                                    })
                                }),
                            )
                            .child(line),
                    )
                    .when(expanded, |s| {
                        s.child(
                            div()
                                .self_stretch()
                                .mt_2()
                                .mb_1()
                                .ml(px(7.))
                                .pl_4()
                                .pr_1()
                                .min_w_0()
                                .border_l_1()
                                .border_color(theme.border)
                                .text_color(theme.muted_foreground)
                                .ui_text()
                                .child(content),
                        )
                    }),
            })
    }
}

pub struct Trace {
    id: ElementId,
    lines: Vec<TraceLine>,
}

impl Trace {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            lines: Vec::new(),
        }
    }

    pub fn line(mut self, line: TraceLine) -> Self {
        self.lines.push(line);
        self
    }

    pub fn lines(mut self, lines: impl IntoIterator<Item = TraceLine>) -> Self {
        self.lines.extend(lines);
        self
    }

    pub fn render(self, theme: Theme) -> gpui::Stateful<Div> {
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap_1()
            .ui_text()
            .children(
                self.lines
                    .into_iter()
                    .enumerate()
                    .map(|(index, line)| line.render(index, theme)),
            )
    }
}
