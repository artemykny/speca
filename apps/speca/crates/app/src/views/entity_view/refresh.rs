mod diff;
mod revisions;
pub use diff::{Mode as ReviewMode, source_diff};
pub(crate) use diff::{mode_switch, open_diff};

use super::{FileState, WorkspaceScreen, column, document, file_name, page_content};
use crate::models::inspector::refresh::{Approval, Conflict, Phase, Refresh, Resolution};
use crate::views::window_layout;
use components::{Button, ButtonSize, ButtonVariant, Icon, Spinner, Textarea, Theme, UiText};
use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, Hsla, Role, ScrollHandle, Stateful, Window,
    div, prelude::*, px, relative,
};

type Name = &'static str;

impl Resolution {
    fn label(self) -> Name {
        match self {
            Self::Disk => "Kept disk version",
            Self::Refresh => "Accepted refresh",
        }
    }
}

impl Refresh {
    fn file_conflict(&self) -> Option<&Conflict> {
        self.conflicts.iter().find(|c| c.file == self.request.name)
    }

    pub(crate) fn completion_label(&self) -> Name {
        if let Some(choice) = self.file_conflict().and_then(|c| c.resolution) {
            return choice.label();
        }
        if !self.conflicts.is_empty() {
            return "Refresh complete";
        }
        match self.approval {
            Approval::Automatic => "Approved automatically",
            Approval::Joint => "Approved together",
            Approval::Individual => "Approved individually",
        }
    }
}

impl Phase {
    pub(crate) fn indicator(self, t: Theme) -> (Name, Icon, Hsla) {
        match self {
            Self::Ready => ("Refresh", Icon::ArrowClockwise, t.muted_foreground),
            Self::Running => ("Refreshing", Icon::ArrowClockwise, t.blue()),
            Self::Review => ("Review refresh", Icon::GitDiff, t.blue()),
            Self::Conflict => ("Conflict", Icon::Warning, t.chart[4]),
            Self::Failed => ("Refresh failed", Icon::XCircle, t.destructive),
            Self::Blocked => ("Approval blocked", Icon::Warning, t.chart[4]),
            Self::Approved => ("Refreshed", Icon::CheckCircle, t.chart[2]),
        }
    }
}

pub(super) fn button(
    g: &WorkspaceScreen,
    name: Name,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let refresh = g.session().inspector.read(cx).refreshes.get(name);
    let phase = refresh.map_or(Phase::Ready, |r| r.phase);
    let (label, icon, tint) = phase.indicator(t);
    Button::new("refresh", label)
        .size(ButtonSize::ExtraSmall)
        .variant(ButtonVariant::Ghost)
        .icon(icon)
        .icon_color(tint)
        .on_click(cx.listener(move |g, _, _, cx| window_layout::open_review(g, name, cx)))
        .render(t)
        .debug_selector(|| "toggle-refresh".into())
        .text_size(px(13.))
        .font_weight(FontWeight::NORMAL)
        .text_color(tint)
        .when_some(refresh.filter(|r| !r.feedback.is_empty()), |s, r| {
            s.child(Icon::ChatCircle.render(13., t.muted_foreground).ml(px(3.)))
                .child(div().meta_text().child(r.feedback.len().to_string()))
        })
}

fn line() -> Div {
    div().flex().min_w_0().items_center().gap(px(6.))
}

pub(crate) fn note(id: impl Into<ElementId>, icon: Icon, color: Hsla, text: &str) -> Stateful<Div> {
    line()
        .id(id)
        .role(Role::Label)
        .aria_label(text.to_owned())
        .items_start()
        .child(div().mt(px(2.)).child(icon.render(14., color)))
        .child(div().min_w_0().flex_1().child(text.to_owned()))
}

pub(crate) fn review(
    g: &WorkspaceScreen,
    path: Name,
    bottom_inset: f32,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let name = g.sidebar.catalog.key(path);
    let id = ("review".into(), path);
    window.with_element_namespace(id.clone(), |window| {
        let t = g.theme;
        let scroll = window
            .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let (pending, state) = g.session().review_file(path, cx);
        let picker = revisions::picker(g, name, &scroll, window, cx);
        let model = g.session().inspector.read(cx);
        let r = &model.refreshes[name];
        let previous = r.selected();
        let paused = previous.is_none()
            && matches!(r.phase, Phase::Review | Phase::Conflict)
            && state.unsaved();
        let problem = if state == FileState::Incomplete {
            Some("Finish editing the invalid field before refreshing.".into())
        } else {
            model.entity_problem(name)
        };
        let file_warning;
        let warning = if previous.is_some() {
            None
        } else if paused && pending != path {
            file_warning = if state == FileState::Incomplete {
                format!(
                    "Finish editing {} before approving the package.",
                    file_name(pending)
                )
            } else {
                format!(
                    "Save {} to check the proposal against your edits.",
                    file_name(pending)
                )
            };
            Some(file_warning.as_str())
        } else if paused && state == FileState::Unsaved {
            Some("Save this file to check the proposal against your edits.")
        } else if r.phase == Phase::Running && r.approval == Approval::Automatic {
            r.request.retry_reason.as_deref()
        } else {
            r.blocked.as_deref().or(problem.as_deref())
        };
        let open = Button::icon_action(
            "open-source",
            format!("Open {}", file_name(path)),
            Icon::ArrowSquareOut.render(16., t.muted_foreground),
        )
        .on_click(cx.listener(move |g, _, _, cx| window_layout::open_file(g, path, cx)))
        .render(t)
        .debug_selector(|| "review-open-entity".into());
        let doc = model.catalog().document(name);
        let report = previous.map_or(&r.report, |v| &v.report);
        let package = report.package().is_some();
        let title = line()
            .when(package, |s| {
                s.child(model.catalog().icon(doc.kind, t).0.render(18., t.blue()))
            })
            .child(
                div()
                    .min_w_0()
                    .text_size(px(if package { 18. } else { 22. }))
                    .line_height(px(30.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(file_name(path)),
            )
            .when(package, |s| {
                s.child(
                    div()
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child(doc.kind),
                )
            })
            .child(open);
        let top = line()
            .flex_wrap()
            .justify_between()
            .gap(px(12.))
            .child(column().gap(px(6.)).child(title).child(header(
                r,
                model.independent(name),
                paused,
                problem.is_some(),
                picker,
                t,
            )))
            .child(
                line()
                    .flex_wrap()
                    .when(paused, |s| {
                        s.child(
                            Button::new("save-file", "Save file")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Small)
                                .disabled(state != FileState::Unsaved)
                                .on_click(cx.listener(move |g, _, _, cx| g.save_file(pending, cx)))
                                .render(t)
                                .debug_selector(|| "save-file".into()),
                        )
                    })
                    .when(previous.is_none(), |s| {
                        s.children(action_button(name, r, paused, problem.is_some(), t, cx))
                    }),
            );
        let summary = if matches!(r.phase, Phase::Ready | Phase::Running) {
            model.details(name, true).outdated_reason
        } else {
            Some(report.summary.clone())
        };
        let mut header = page_content(0.)
            .pt(px(18.))
            .pb(px(10.))
            .gap(px(18.))
            .child(column().gap(px(12.)).child(top).when_some(
                summary.filter(|s| !s.is_empty()),
                |s, text| {
                    s.child(
                        div()
                            .id("summary")
                            .role(Role::Label)
                            .aria_label(text.clone())
                            .text_size(px(14.))
                            .line_height(px(21.))
                            .debug_selector(|| "refresh-summary".into())
                            .child(text),
                    )
                },
            ))
            .when_some(warning, |s, reason| {
                s.child(
                    note("warning", Icon::Warning, t.chart[4], reason)
                        .role(Role::Alert)
                        .p(px(10.))
                        .rounded(px(Theme::RADIUS_LG))
                        .bg(t.chart[4].opacity(0.1))
                        .debug_selector(|| "refresh-warning".into()),
                )
            });
        let draft = matches!(r.phase, Phase::Ready | Phase::Failed | Phase::Blocked)
            .then(|| r.draft.clone());
        let comments = (previous.is_none() && !r.feedback.is_empty()).then(|| comments(r, t));
        let mut content = page_content(bottom_inset);
        if !matches!(r.phase, Phase::Ready | Phase::Running) {
            let comparison = diff::render(g, name, diff::View::Tab(&scroll), window, cx);
            if comparison.side_by_side {
                header = header.max_w(px(1440.));
                content = content.max_w(px(1440.));
            }
            if let Some(toolbar) = comparison.toolbar {
                header = header.gap(px(12.)).pb_0().child(toolbar);
                content = content.pt_0();
            }
            content = content.children(comparison.body);
        }
        content = content.children(comments).when_some(draft, |s, draft| {
            s.child(composer(name, draft, t, window, cx))
        });
        column()
            .id(id.clone())
            .size_full()
            .role(Role::Document)
            .debug_selector(move || format!("review-{path}"))
            .aria_label(format!("Refresh review for {}", file_name(path)))
            .child(column().items_center().px(relative(0.045)).child(header))
            .child(
                document("review-content", t, &scroll)
                    .flex_1()
                    .min_h_0()
                    .debug_selector(|| "review-content".into())
                    .child(content),
            )
            .into_any_element()
    })
}

fn header(
    r: &Refresh,
    independent: bool,
    paused: bool,
    invalid: bool,
    picker: Option<Div>,
    t: Theme,
) -> Div {
    let (status, icon, tint) = if r.selected().is_some() {
        ("Previous revision", Icon::Clock, t.muted_foreground)
    } else {
        r.phase.indicator(t)
    };
    let title = match r.phase {
        _ if r.selected().is_some() => status,
        Phase::Ready if invalid => "Cannot refresh",
        Phase::Ready => "Ready to refresh",
        Phase::Running if r.approval == Approval::Automatic && r.request.retry_reason.is_some() => {
            "Retrying automatically"
        }
        Phase::Review if paused => "Approval paused",
        Phase::Review => "Awaiting approval",
        Phase::Approved if r.approval == Approval::Individual && r.conflicts.is_empty() => {
            "Approved"
        }
        Phase::Approved => r.completion_label(),
        _ => status,
    };
    let detail = match r.phase {
        Phase::Ready if independent => "Act independently".to_owned(),
        Phase::Ready => "Ask first".to_owned(),
        _ => format!("Attempt {}", r.request.attempt),
    };
    line()
        .flex_wrap()
        .when_else(
            r.phase == Phase::Running,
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

fn comments(r: &Refresh, t: Theme) -> Stateful<Div> {
    let included = if r.phase == Phase::Running {
        r.request.feedback.len()
    } else {
        0
    };
    let mut comments = column()
        .id("comments")
        .role(Role::Group)
        .aria_label("Feedback")
        .gap(px(6.))
        .when(matches!(r.phase, Phase::Ready | Phase::Running), |s| {
            s.child(div().font_weight(FontWeight::SEMIBOLD).child("Feedback"))
        });
    for (index, text) in r.feedback.iter().enumerate() {
        if index == included && r.phase != Phase::Ready {
            comments = comments.child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child("For the next refresh"),
            );
        }
        comments = comments.child(
            note(index, Icon::ChatCircle, t.muted_foreground, text)
                .debug_selector(move || format!("refresh-comment-{index}")),
        );
    }
    comments
}

pub(crate) fn inline_diff(
    g: &WorkspaceScreen,
    name: Name,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    column().children(diff::render(g, name, diff::View::Propagation, window, cx).body)
}

pub(crate) fn action_button(
    name: Name,
    r: &Refresh,
    paused: bool,
    invalid: bool,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let (id, label) = match r.phase {
        Phase::Ready => ("start-refresh", "Start refresh"),
        Phase::Conflict => {
            return Some(
                diff::conflicts::actions(t, name, name, r.file_conflict()?.revision, paused, cx)
                    .into_any_element(),
            );
        }
        Phase::Running => return None,
        Phase::Review if r.report.edits.is_empty() => ("approve-refresh", "Approve refresh"),
        Phase::Review => ("approve-refresh", "Approve edits"),
        Phase::Approved => ("start-refresh", "Refresh again"),
        Phase::Failed | Phase::Blocked => ("retry-refresh", "Retry refresh"),
    };
    let button = Button::new(id, label).size(ButtonSize::Small);
    let button = if r.phase == Phase::Review {
        button
            .icon(Icon::CheckRegular)
            .disabled(paused)
            .on_click(cx.listener(move |g, _, _, cx| g.approve_refresh(g.branch, name, false, cx)))
    } else {
        button
            .icon(Icon::ArrowClockwise)
            .variant(if r.phase == Phase::Approved {
                ButtonVariant::Outline
            } else {
                ButtonVariant::Default
            })
            .disabled(invalid)
            .on_click(cx.listener(move |g, _, _, cx| g.start_refresh(g.branch, name, cx)))
    };
    Some(
        button
            .render(t)
            .debug_selector(move || id.into())
            .into_any_element(),
    )
}

fn submit(g: &WorkspaceScreen, name: Name, cx: &mut Context<WorkspaceScreen>) {
    g.session().inspector.update(cx, |model, _| {
        model.refreshes.get_mut(name).unwrap().submit();
    });
    cx.notify();
}

fn composer(
    name: Name,
    draft: String,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    Textarea::new("refresh-feedback", draft)
        .placeholder("What should the Refresher check?")
        .on_change(cx.listener(move |g, value: &String, _, cx| {
            g.session().inspector.update(cx, |model, _| {
                model
                    .refreshes
                    .get_mut(name)
                    .unwrap()
                    .draft
                    .clone_from(value);
            });
            cx.notify();
        }))
        .on_submit(cx.listener(move |g, _, _, cx| submit(g, name, cx)))
        .render(t, window, cx)
        .min_h(px(36.))
        .ui_text()
        .aria_label("Refresh feedback")
        .debug_selector(|| "refresh-feedback".into())
}
