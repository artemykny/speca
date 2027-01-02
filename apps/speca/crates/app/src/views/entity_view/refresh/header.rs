use super::{Name, ReviewPhase, column, diff, line, note};
use crate::{models::inspector::refresh::Comment, views::entity_view::comments};
use components::{Button, ButtonSize, ButtonVariant, Icon, Spinner, Theme, UiText};
use gpui::{AnyElement, Div, FontWeight, Role, SharedString, Window, div, prelude::*, px};

#[derive(Clone, Copy)]
pub(super) enum HeaderAction {
    Open,
    Save,
}

#[derive(Clone, Copy)]
pub enum ReviewAction {
    Start,
    Revise,
    ApproveRefresh,
    ApproveEdits,
    Again,
    Retry,
}

#[derive(Default)]
pub struct ReviewControls {
    pub(crate) comments: Option<Div>,
    pub(crate) primary: Option<AnyElement>,
}

impl ReviewControls {
    pub fn new(name: Name, count: Option<usize>, action: Option<ReviewAction>, t: Theme) -> Self {
        Self {
            comments: count.map(|count| comments::trigger(name, count, t)),
            primary: action.map(|action| action.render_with(false, t, |button| button)),
        }
    }

    pub fn conflict(name: Name, count: Option<usize>, t: Theme) -> Self {
        Self {
            primary: Some(diff::conflicts::conflict_actions(name, t).into_any_element()),
            ..Self::new(name, count, None, t)
        }
    }

    pub fn with_open_comments(
        mut self,
        name: Name,
        notes: &[Comment],
        t: Theme,
        window: &Window,
    ) -> Self {
        self.comments = Some(comments::open_trigger(name, notes, t, window));
        self
    }
}

impl ReviewAction {
    pub(super) fn render_with(
        self,
        disabled: bool,
        t: Theme,
        bind: impl FnOnce(Button) -> Button,
    ) -> AnyElement {
        let (id, label) = match self {
            Self::Start => ("start-refresh", "Start refresh"),
            Self::Revise => ("request-revisions", "Request revisions"),
            Self::ApproveRefresh => ("approve-refresh", "Approve refresh"),
            Self::ApproveEdits => ("approve-refresh", "Approve edits"),
            Self::Again => ("start-refresh", "Refresh again"),
            Self::Retry => ("retry-refresh", "Retry refresh"),
        };
        let icon = match self {
            Self::ApproveRefresh | Self::ApproveEdits => Icon::CheckRegular,
            _ => Icon::ArrowClockwise,
        };
        let variant = match self {
            Self::Again => ButtonVariant::Outline,
            _ => ButtonVariant::Default,
        };
        let button = Button::new(id, label)
            .size(ButtonSize::Small)
            .icon(icon)
            .variant(variant)
            .disabled(disabled);
        bind(button)
            .render(t)
            .debug_selector(move || id.into())
            .into_any_element()
    }
}

#[derive(Default)]
pub struct ReviewHeader<'a> {
    pub package: Option<(Name, Icon)>,
    pub phase: ReviewPhase,
    pub previous: bool,
    pub status_title: Option<Name>,
    pub detail: String,
    pub summary: Option<String>,
    pub warning: Option<&'a str>,
    pub save_enabled: Option<bool>,
    pub controls: ReviewControls,
}

impl ReviewHeader<'_> {
    pub fn render(self, label: impl Into<SharedString>, t: Theme) -> Div {
        self.render_with(label.into(), None, t, |button, _| button)
    }

    pub(super) fn render_with(
        self,
        label: SharedString,
        picker: Option<Div>,
        t: Theme,
        bind: impl Fn(Button, HeaderAction) -> Button,
    ) -> Div {
        let open = Button::icon_action(
            "open-source",
            format!("Open {label}"),
            Icon::ArrowSquareOut.render(16., t.muted_foreground),
        );
        let open = bind(open, HeaderAction::Open)
            .render(t)
            .debug_selector(|| "review-open-entity".into());
        let title = line()
            .when_some(self.package, |s, (_, icon)| {
                s.child(icon.render(18., t.blue()))
            })
            .child(
                div()
                    .min_w_0()
                    .text_size(px(if self.package.is_some() { 18. } else { 22. }))
                    .line_height(px(30.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label),
            )
            .when_some(self.package, |s, (kind, _)| {
                s.child(div().meta_text().text_color(t.muted_foreground).child(kind))
            })
            .child(open);
        let status = status_line(
            self.phase,
            self.previous,
            self.status_title,
            self.detail,
            picker,
            t,
        );
        let top = line()
            .flex_wrap()
            .justify_between()
            .gap(px(12.))
            .child(column().gap(px(6.)).child(title).child(status))
            .child(
                line()
                    .flex_wrap()
                    .children(self.controls.comments)
                    .when_some(self.save_enabled, |s, enabled| {
                        let save = Button::new("save-file", "Save file")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Small)
                            .disabled(!enabled);
                        s.child(
                            bind(save, HeaderAction::Save)
                                .render(t)
                                .debug_selector(|| "save-file".into()),
                        )
                    })
                    .children(self.controls.primary),
            );
        column()
            .gap(px(18.))
            .debug_selector(|| "review-header".into())
            .child(column().gap(px(12.)).child(top).when_some(
                self.summary.filter(|s| !s.is_empty()),
                |s, text| {
                    s.child(
                        div()
                            .id("summary")
                            .role(Role::Label)
                            .aria_label(text.clone())
                            .text_size(px(14.))
                            .line_height(px(21.))
                            .debug_selector(|| "refresh-summary".into())
                            .child(components::selection::field("Summary", || {
                                components::selection::text(text)
                            })),
                    )
                },
            ))
            .when_some(self.warning, |s, reason| {
                s.child(
                    note("warning", Icon::Warning, t.chart[4], reason)
                        .role(Role::Alert)
                        .p(px(10.))
                        .rounded(px(Theme::RADIUS_LG))
                        .bg(t.chart[4].opacity(0.1))
                        .debug_selector(|| "refresh-warning".into()),
                )
            })
    }
}

fn status_line(
    phase: ReviewPhase,
    previous: bool,
    title: Option<Name>,
    detail: String,
    picker: Option<Div>,
    t: Theme,
) -> Div {
    let (title, icon, tint) = if previous {
        ("Previous revision", Icon::Clock, t.muted_foreground)
    } else {
        let (label, icon, tint) = phase.indicator(t);
        let title = title.unwrap_or(match phase {
            ReviewPhase::Ready => "Ready to refresh",
            ReviewPhase::Review => "Awaiting approval",
            ReviewPhase::Approved => "Approved",
            _ => label,
        });
        (title, icon, tint)
    };
    line()
        .flex_wrap()
        .when_else(
            phase == ReviewPhase::Running,
            |s| s.child(Spinner::new().size(15.).color(tint).render(t)),
            |s| s.child(icon.render(16., tint)),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .aria_label(title)
                .when(picker.is_none(), |s| s.aria_description(detail.clone()))
                .debug_selector(move || format!("refresh-{title}"))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .when_else(
            picker.is_some(),
            |s| s.children(picker),
            |s| {
                s.child(
                    div()
                        .ml(px(4.))
                        .pl(px(10.))
                        .border_l_1()
                        .border_color(t.border)
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child(detail),
                )
            },
        )
}
