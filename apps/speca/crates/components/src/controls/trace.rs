use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, Role, SharedString, Window, div,
    prelude::*, px,
};

use super::{Listener, interactive};
use crate::{Icon, Spinner, Theme};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TraceStatus {
    #[default]
    Done,
    Running,
    Error,
    Pending,
}

pub(super) fn activity_title(title: Div, running: bool) -> AnyElement {
    if running {
        title
            .with_animation(
                "activity",
                Animation::new(Duration::from_millis(1500))
                    .repeat_synced()
                    .with_max_fps(30.),
                |s, progress| s.opacity(0.75 + 0.25 * (progress * std::f32::consts::TAU).cos()),
            )
            .into_any_element()
    } else {
        title.into_any_element()
    }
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
            .gap_2()
            .when(self.status == TraceStatus::Pending, |s| s.opacity(0.6))
            .when_some(self.icon, |s, icon| {
                if matches!(icon, Icon::Spinner) {
                    s.child(Spinner::new().color(fg).render(theme))
                } else {
                    s.child(icon.render(16., fg).when(highlight, |s| {
                        s.group_hover("trace-toggle", |s| s.text_color(theme.foreground))
                    }))
                }
            })
            .child(activity_title(
                div().min_w_0().truncate().child(self.title.clone()),
                self.status == TraceStatus::Running,
            ))
            .when_some(self.description, |s, text| {
                s.child(
                    div()
                        .flex_none()
                        .text_color(theme.muted_foreground.opacity(0.7))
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
                            .rounded_lg()
                            .max_w_full()
                            .gap_1()
                            .aria_label(self.title)
                            .aria_expanded(expanded)
                            .focus_visible(|s| {
                                s.bg(theme.background).shadow(vec![theme.focus_ring(0.3)])
                            })
                            .when(!error, |s| s.hover(|s| s.text_color(theme.foreground)))
                            .on_click(move |_, window, cx| on_change(&!expanded, window, cx))
                            .child(line)
                            .child(
                                if expanded {
                                    Icon::ChevronDown
                                } else {
                                    Icon::ChevronRight
                                }
                                .render(16., fg)
                                .when(highlight, |s| {
                                    s.group_hover("trace-toggle", |s| {
                                        s.text_color(theme.foreground)
                                    })
                                }),
                            ),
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
                                .line_height(px(22.75))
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
            .gap_2()
            .text_size(px(14.))
            .line_height(px(20.))
            .children(
                self.lines
                    .into_iter()
                    .enumerate()
                    .map(|(index, line)| line.render(index, theme)),
            )
    }
}
