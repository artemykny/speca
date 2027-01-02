mod diff;
mod header;
mod revisions;
pub use diff::{
    Comparison, FieldChange, Mode as ReviewMode, proposed_edits, source_changes, source_diff,
};
pub(crate) use diff::{mode_controls, open_diff};

use super::{FileState, WorkspaceScreen, column, document, page_content};
pub use crate::models::inspector::refresh::Phase as ReviewPhase;
use crate::models::inspector::refresh::{Approval, Conflict, Phase, Refresh, Resolution};
use crate::views::window_layout;
use components::{Button, ButtonSize, ButtonVariant, Icon, Theme};
use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, Hsla, Role, ScrollHandle, Stateful, Window,
    div, prelude::*, px, relative,
};
use header::HeaderAction;
pub use header::{ReviewAction, ReviewControls, ReviewHeader};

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
    refresh_button(phase, t)
        .on_click(cx.listener(move |g, _, _, cx| window_layout::open_review(g, name, cx)))
}

pub(super) fn refresh_button(phase: ReviewPhase, t: Theme) -> Stateful<Div> {
    let (label, icon, tint) = phase.indicator(t);
    Button::new("refresh", label)
        .size(ButtonSize::ExtraSmall)
        .variant(ButtonVariant::Ghost)
        .icon(icon)
        .icon_color(tint)
        .render(t)
        .debug_selector(|| "toggle-refresh".into())
        .text_size(px(13.))
        .font_weight(FontWeight::NORMAL)
        .text_color(tint)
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
        let comments = super::comments::button(g, name, window, cx);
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
                    g.sidebar.catalog.label(pending)
                )
            } else {
                format!(
                    "Save {} to check the proposal against your edits.",
                    g.sidebar.catalog.label(pending)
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
        let doc = model.catalog().document(name);
        let report = previous.map_or(&r.report, |v| &v.report);
        let package = report
            .package()
            .map(|_| (doc.kind, model.catalog().icon(doc.kind, t).0));
        let summary = if matches!(r.phase, Phase::Ready | Phase::Running) {
            model.details(name, true).outdated_reason
        } else {
            Some(report.summary.clone())
        };
        let status_title = match r.phase {
            Phase::Ready if problem.is_some() => Some("Cannot refresh"),
            Phase::Running
                if r.approval == Approval::Automatic && r.request.retry_reason.is_some() =>
            {
                Some("Retrying automatically")
            }
            Phase::Review if paused => Some("Approval paused"),
            Phase::Approved if r.approval != Approval::Individual || !r.conflicts.is_empty() => {
                Some(r.completion_label())
            }
            _ => None,
        };
        let detail = match r.phase {
            Phase::Ready if model.independent(name) => "Act independently".to_owned(),
            Phase::Ready => "Ask first".to_owned(),
            _ => format!("Attempt {}", r.request.attempt),
        };
        let header = ReviewHeader {
            package,
            phase: r.phase,
            previous: previous.is_some(),
            status_title,
            detail,
            summary,
            warning,
            save_enabled: paused.then_some(state == FileState::Unsaved),
            controls: ReviewControls {
                comments,
                primary: if previous.is_none() {
                    action_button(name, r, paused, problem.is_some(), t, cx)
                } else {
                    None
                },
            },
        }
        .render_with(
            g.sidebar.catalog.label(path),
            picker,
            t,
            |button, action| {
                button.on_click(cx.listener(move |g, _, _, cx| match action {
                    HeaderAction::Open => window_layout::open_file(g, path, cx),
                    HeaderAction::Save => g.save_file(pending, cx),
                }))
            },
        );
        let preview = r.phase == Phase::Ready || previous.is_none() && r.unchanged();
        let comparison = if matches!(r.phase, Phase::Ready | Phase::Running) {
            Comparison::default()
        } else {
            diff::render(g, name, diff::View::Tab(&scroll), window, cx)
        };
        let preview = if preview {
            let model = g.session().inspector.read(cx);
            let mut fields = super::fields::values(name, model);
            let r = &model.refreshes[name];
            if r.phase != Phase::Ready {
                for (field, value) in &mut fields {
                    if field.group == super::Group::Content {
                        *value = r.request.content.get(field.name).cloned();
                    }
                }
            }
            super::display::group(name, super::Group::Content, &fields, false, g, window, cx)
                .map(IntoElement::into_any_element)
        } else {
            None
        };
        ReviewPage {
            header,
            comparison,
            preview,
        }
        .render(
            path,
            g.sidebar.catalog.label(path),
            bottom_inset,
            Some(&scroll),
            t,
        )
    })
}

/// The summary and comparison controls stay fixed above the scrolling edits.
pub struct ReviewPage {
    pub header: Div,
    pub comparison: Comparison,
    pub preview: Option<AnyElement>,
}

impl ReviewPage {
    pub fn render(
        self,
        path: Name,
        label: impl Into<gpui::SharedString>,
        bottom_inset: f32,
        scroll: Option<&ScrollHandle>,
        t: Theme,
    ) -> AnyElement {
        let Comparison {
            toolbar,
            body,
            side_by_side,
        } = self.comparison;
        let has_toolbar = toolbar.is_some();
        let gap = px(if has_toolbar { 12. } else { 18. });
        let header = page_content(0.)
            .pt(px(18.))
            .pb(px(if has_toolbar { 0. } else { 10. }))
            .gap(gap)
            .when(side_by_side, |s| s.max_w(px(1440.)))
            .child(self.header.gap(gap))
            .children(toolbar);
        let content = page_content(bottom_inset)
            .when(side_by_side, |s| s.max_w(px(1440.)))
            .when(has_toolbar, |s| s.pt_0())
            .children(body)
            .children(self.preview);
        column()
            .id(("review".into(), path))
            .size_full()
            .role(Role::Document)
            .debug_selector(move || format!("review-{path}"))
            .aria_label(format!("Refresh review for {}", label.into()))
            .child(column().items_center().px(relative(0.045)).child(header))
            .child(
                document("review-content", t, scroll)
                    .flex_1()
                    .min_h_0()
                    .debug_selector(|| "review-content".into())
                    .child(content),
            )
            .into_any_element()
    }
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
    let action = match r.phase {
        Phase::Ready => ReviewAction::Start,
        Phase::Conflict => {
            return Some(
                diff::conflicts::actions(t, name, name, r.file_conflict()?.revision, paused, cx)
                    .into_any_element(),
            );
        }
        Phase::Running => return None,
        Phase::Review if r.can_revise() => ReviewAction::Revise,
        Phase::Review if !r.can_approve() => return None,
        Phase::Review if r.report.edits.is_empty() => ReviewAction::ApproveRefresh,
        Phase::Review => ReviewAction::ApproveEdits,
        Phase::Approved => ReviewAction::Again,
        Phase::Failed | Phase::Blocked => ReviewAction::Retry,
    };
    let disabled = match action {
        ReviewAction::Revise => paused || invalid,
        ReviewAction::ApproveRefresh | ReviewAction::ApproveEdits => paused,
        _ => invalid,
    };
    Some(action.render_with(disabled, t, |button| {
        button.on_click(cx.listener(move |g, _, _, cx| match action {
            ReviewAction::Revise => g.request_revision(name, cx),
            ReviewAction::ApproveRefresh | ReviewAction::ApproveEdits => {
                g.approve_refresh(g.branch, name, false, cx)
            }
            _ => g.start_refresh(g.branch, name, cx),
        }))
    }))
}
