pub mod receipt;

use super::{
    Host,
    entity_view::{
        GUEST_INTENT, PAYMENT, PAYMENT_ACTION, PAYMENT_BODY, PAYMENT_PATH, payment_content,
    },
    placeholder, source,
};
use app::{
    entities::{SourceSnapshot, kind_icon},
    models::{
        fields::Kind,
        inspector::refresh::{Comment, Selection},
    },
    views::{
        entity_view::{
            comments, page,
            refresh::{
                self, Comparison, FieldChange, ReviewAction, ReviewControls, ReviewHeader,
                ReviewMode, ReviewPage, ReviewPhase,
            },
        },
        propagation::{self, Approval, ChangeRow, Expansion, Iteration},
    },
};
use components::{Icon, Theme};
use gpui::{AnyElement, App, Context, Div, Window, div, prelude::*, px};
use serde_json::Value;

pub(super) const PROPOSED_ACTION: &str = "Pay as guest";
pub(super) const REVISED_ACTION: &str = "Place order";
const SUMMARY: &str = "Guests can pay without signing in. Verified the order total, card payment and receipt address against the brief.";
pub(super) const PROPOSED_BODY: &str = "Show the **order total** above the card fields for guests. Let shoppers use a different card without replacing their default.\n\n- Use the delivery address for billing by default.\n- Keep the address if payment fails.\n- Open the receipt after a successful payment.\n- Email the receipt to the address entered at checkout.";

fn payment_edits(mode: ReviewMode, t: Theme, window: &mut Window, cx: &mut App) -> Div {
    payment_proposal(PROPOSED_ACTION, mode, t, window, cx)
}

fn payment_proposal(
    action: &str,
    mode: ReviewMode,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    refresh::proposed_edits(
        &[
            FieldChange {
                field: "Body",
                kind: Kind::Markdown,
                before: &Value::from(PAYMENT_BODY),
                after: &Value::from(PROPOSED_BODY),
            },
            FieldChange {
                field: "Primary action",
                kind: Kind::Text,
                before: &Value::from(PAYMENT_ACTION),
                after: &Value::from(action),
            },
            FieldChange {
                field: "Requires sign-in",
                kind: Kind::Boolean,
                before: &Value::Bool(true),
                after: &Value::Bool(false),
            },
        ],
        mode,
        t,
        window,
        cx,
    )
}

pub fn edits<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let content = match host.case() {
        1 => payment_edits(ReviewMode::SideBySide, t, window, cx),
        2 => payment_edits(ReviewMode::After, t, window, cx),
        3 => refresh::proposed_edits(&[], ReviewMode::Inline, t, window, cx),
        _ => payment_edits(ReviewMode::Inline, t, window, cx),
    };
    page("proposed-edits", content, t).into_any_element()
}

pub fn code<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let mode = if host.case() == 1 {
        ReviewMode::SideBySide
    } else {
        ReviewMode::Inline
    };
    let snapshot = |body: &[&str]| SourceSnapshot {
        file: "internal/checkout/service.go",
        first_line: source::SOURCE.len(),
        text: [[source::PLACE_ORDER].as_slice(), body].concat().join("\n"),
    };
    let before = snapshot(&[
        "    if cents < 0 {",
        "        return ErrNegativeTotal",
        "    }",
        "    return s.gateway.Charge(ctx, cents)",
        "}",
    ]);
    let after = snapshot(&source::BODY);
    let content = refresh::source_changes(source::highlight, mode, &before, &after, t, window, cx);
    page("source-changes", content, t).into_any_element()
}

fn payment_header(phase: ReviewPhase, t: Theme) -> ReviewHeader<'static> {
    use ReviewPhase::*;
    let controls = |action| ReviewControls::new(PAYMENT, Some(0), action, t);
    let (summary, controls, warning) = match phase {
        Ready | Running => (
            "Checkout now lets guests pay without an account.",
            controls((phase == Ready).then_some(ReviewAction::Start)),
            None,
        ),
        Failed => (
            "The payment form could not be refreshed because the agent stopped responding.",
            controls(Some(ReviewAction::Retry)),
            None,
        ),
        Blocked => (
            SUMMARY,
            controls(Some(ReviewAction::Retry)),
            Some(
                "Checkout changed after this proposal was prepared. Refresh with the latest version.",
            ),
        ),
        Conflict => (
            SUMMARY,
            ReviewControls::conflict(PAYMENT, Some(0), t),
            Some("The payment form changed on disk. Choose which version to keep."),
        ),
        Approved => (SUMMARY, controls(Some(ReviewAction::Again)), None),
        Review => (SUMMARY, controls(Some(ReviewAction::ApproveEdits)), None),
    };
    ReviewHeader {
        phase,
        detail: if phase == Ready {
            "Ask first"
        } else {
            "Attempt 1"
        }
        .into(),
        summary: Some(summary.into()),
        warning,
        controls,
        ..Default::default()
    }
}

pub fn header<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    use ReviewPhase::*;
    let t = host.theme();
    let phase = [Review, Running, Failed, Blocked, Conflict, Approved][host.case()];
    page(
        "review-heading",
        payment_header(phase, t).render(PAYMENT, t),
        t,
    )
    .into_any_element()
}

pub fn review<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    document(host.structure(), host.theme(), window, cx)
}

pub fn review_panel(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    document(false, t, window, cx)
}

fn document(structure: bool, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    let (header, body) = if structure {
        (
            placeholder("Review header", Icon::Rows, t).h(px(108.)),
            placeholder("Proposed edits", Icon::GitDiff, t).h(px(298.)),
        )
    } else {
        (
            payment_header(ReviewPhase::Review, t).render(PAYMENT, t),
            payment_edits(ReviewMode::Inline, t, window, cx),
        )
    };
    review_page(
        header,
        Comparison::new(ReviewMode::Inline, body, t),
        None,
        t,
    )
}

fn review_page(
    header: Div,
    comparison: Comparison,
    preview: Option<AnyElement>,
    t: Theme,
) -> AnyElement {
    ReviewPage {
        header,
        comparison,
        preview,
    }
    .render(PAYMENT_PATH, PAYMENT, 0., None, t)
}

pub fn failed<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let header = payment_header(ReviewPhase::Failed, t);
    review_page(header.render(PAYMENT, t), Comparison::default(), None, t)
}

pub fn unchanged<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    approved: bool,
) -> AnyElement {
    let t = host.theme();
    let phase = if approved {
        ReviewPhase::Approved
    } else {
        ReviewPhase::Review
    };
    let mut header = payment_header(phase, t);
    header.summary = Some(
        "Guests use a separate form. Verified that this screen still requires sign-in for saved cards.".into(),
    );
    if phase == ReviewPhase::Review {
        header.controls =
            ReviewControls::new(PAYMENT, Some(0), Some(ReviewAction::ApproveRefresh), t);
    }
    let no_edits = refresh::proposed_edits(&[], ReviewMode::Inline, t, window, cx);
    let preview = div()
        .flex()
        .flex_col()
        .gap_3()
        .child(no_edits)
        .child(payment_content(t, window, cx));
    review_page(
        header.render(PAYMENT, t),
        Comparison::default(),
        Some(preview.into_any_element()),
        t,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GuestReview {
    Ready,
    AutomaticReady,
    Running,
    Proposed,
    Blocked,
    Feedback,
    Comments,
    Revised,
    Accepted,
    Approved,
    Automatic,
}

pub(crate) fn guest_review<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    stage: GuestReview,
) -> AnyElement {
    use GuestReview::*;
    let t = host.theme();
    let phase = match stage {
        Ready | AutomaticReady => ReviewPhase::Ready,
        Running => ReviewPhase::Running,
        Proposed | Feedback | Comments | Revised => ReviewPhase::Review,
        Blocked => ReviewPhase::Blocked,
        Accepted | Approved | Automatic => ReviewPhase::Approved,
    };
    let mut header = payment_header(phase, t);
    match stage {
        Ready | AutomaticReady => {
            header.summary = Some(if stage == AutomaticReady {
                header.detail = "Act independently".into();
                format!(
                    "{GUEST_INTENT} Speca will apply the edits automatically if validation passes and there are no conflicts."
                )
            } else {
                GUEST_INTENT.into()
            });
            return review_page(
                header.render(PAYMENT, t),
                Comparison::default(),
                Some(payment_content(t, window, cx)),
                t,
            );
        }
        Running => {
            header.summary = Some(
                "Checking guest payments and the receipt address against the updated brief.".into(),
            );
            return review_page(header.render(PAYMENT, t), Comparison::default(), None, t);
        }
        Blocked => {
            header.summary = Some(
                "The proposed edits passed the guest payment checks. No changes were applied."
                    .into(),
            );
            header.warning = Some(
                "The proposed link to Receipt would create a cycle. Receipt already depends on Payment form. Retry without the link.",
            );
        }
        Automatic => header.status_title = Some("Approved automatically"),
        _ => {}
    }

    let action = if matches!(stage, Revised | Approved) {
        header.detail = "Revision 2 of 2".into();
        header.summary = Some(format!(
            "Changed the button to “{REVISED_ACTION}”. {SUMMARY}"
        ));
        REVISED_ACTION
    } else {
        PROPOSED_ACTION
    };
    let mode = if phase == ReviewPhase::Approved {
        ReviewMode::After
    } else {
        ReviewMode::Inline
    };
    let body = if matches!(stage, Feedback | Comments) {
        let notes = [action_comment(format!(
            "Use “{REVISED_ACTION}” to match the final checkout step."
        ))];
        let controls =
            ReviewControls::new(PAYMENT, Some(notes.len()), Some(ReviewAction::Revise), t);
        header.controls = if stage == Comments {
            controls.with_open_comments(PAYMENT, &notes, t, window)
        } else {
            controls
        };
        comments::highlighted(&notes, t, || payment_proposal(action, mode, t, window, cx))
    } else {
        payment_proposal(action, mode, t, window, cx)
    };
    review_page(
        header.render(PAYMENT, t),
        Comparison::new(mode, body, t),
        None,
        t,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConflictStep {
    Draft,
    Saved,
    Kept,
    Accepted,
    Outdated,
    Running,
    Verified,
}

pub(crate) fn conflict<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    step: ConflictStep,
) -> AnyElement {
    use ConflictStep::*;
    let t = host.theme();
    let mut header = payment_header(
        match step {
            Draft => ReviewPhase::Review,
            Saved | Outdated => ReviewPhase::Conflict,
            Kept | Accepted | Verified => ReviewPhase::Approved,
            Running => ReviewPhase::Running,
        },
        t,
    );
    header.detail = "Act independently".into();
    header.summary = Some(format!(
        "The agent proposed “{PROPOSED_ACTION}” for the payment button."
    ));
    let mode = match step {
        Draft => {
            header.status_title = Some("Approval paused");
            header.save_enabled = Some(true);
            header.controls = ReviewControls::new(PAYMENT, Some(0), None, t);
            header.warning = Some(
                "Your draft says “Place order”. Save the file to compare it with the proposal.",
            );
            ReviewMode::Inline
        }
        Saved | Outdated => {
            header.warning = Some(if step == Saved {
                "You saved “Place order”. Choose which label to keep."
            } else {
                "Checkout changed during review. If you keep your saved label, Speca will refresh the form against the new requirements."
            });
            ReviewMode::SideBySide
        }
        Kept => {
            header.status_title = Some("Kept disk version");
            header.summary = Some(
                "Your saved label is unchanged. The brief and dependencies are current, so no further refresh is needed.".into(),
            );
            ReviewMode::Before
        }
        Accepted => {
            header.status_title = Some("Accepted refresh");
            header.summary = Some(format!(
                "Replaced “{REVISED_ACTION}” with “{PROPOSED_ACTION}” in the saved form."
            ));
            ReviewMode::After
        }
        Running => {
            header.detail = "Attempt 2".into();
            header.summary = Some(format!(
                "Kept “{REVISED_ACTION}”. Checking your saved form against the updated Checkout requirements."
            ));
            return review_page(header.render(PAYMENT, t), Comparison::default(), None, t);
        }
        Verified => {
            header.detail = "Attempt 2".into();
            header.status_title = Some("Approved automatically");
            header.summary = Some(format!(
                "Verified that “{REVISED_ACTION}” meets the updated Checkout requirements. Your saved form is current."
            ));
            let no_edits = refresh::proposed_edits(&[], ReviewMode::Inline, t, window, cx);
            return review_page(
                header.render(PAYMENT, t),
                Comparison::default(),
                Some(no_edits.into_any_element()),
                t,
            );
        }
    };
    let before = if step == Draft {
        PAYMENT_ACTION
    } else {
        REVISED_ACTION
    };
    let edits = refresh::proposed_edits(
        &[FieldChange {
            field: "Primary action",
            kind: Kind::Text,
            before: &Value::from(before),
            after: &Value::from(PROPOSED_ACTION),
        }],
        mode,
        t,
        window,
        cx,
    );
    review_page(
        header.render(PAYMENT, t),
        Comparison::new(mode, edits, t),
        None,
        t,
    )
}

pub fn change_row<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let row = payment_row(host.case() == 1, host.structure(), t, window, cx);
    div()
        .id("change-preview")
        .size_full()
        .overflow_y_scroll()
        .child(row)
        .into_any_element()
}

fn change(name: &'static str, primary: Option<ReviewAction>, t: Theme) -> ChangeRow {
    ChangeRow {
        name,
        label: name.into(),
        icon: kind_icon("Screen", t),
        phase: ReviewPhase::Review,
        completion: None,
        finished: false,
        unchanged: false,
        controls: ReviewControls::new(name, Some(0), primary, t),
    }
}

fn payment_row(
    unchanged: bool,
    structure: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let details = match (structure, unchanged) {
        (true, false) => placeholder("Proposed edits", Icon::GitDiff, t).h(px(298.)),
        (true, true) => placeholder("Summary", Icon::FileText, t).h(px(44.)),
        (false, true) => propagation::summary(
            "The payment form already supports guest checkout.".into(),
            t,
        ),
        (false, false) => payment_edits(ReviewMode::Inline, t, window, cx),
    };
    let primary = if unchanged {
        ReviewAction::ApproveRefresh
    } else {
        ReviewAction::ApproveEdits
    };
    ChangeRow {
        unchanged,
        ..change(PAYMENT, Some(primary), t)
    }
    .render(Some(details), t, window, cx)
}

pub fn propagation<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    iteration(host.structure(), host.case() == 1, host.theme(), window, cx)
}

pub fn changes_panel(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    iteration(false, false, t, window, cx)
}

fn iteration(
    structure: bool,
    error: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let rows = if structure {
        vec![
            placeholder("Changes", Icon::Rows, t)
                .h(px(378.))
                .into_any_element(),
        ]
    } else {
        vec![
            window.with_element_namespace(("change".into(), PAYMENT), |window| {
                payment_row(false, false, t, window, cx)
            }),
            window.with_element_namespace(("change".into(), "Cart drawer"), |window| {
                change("Cart drawer", None, t).render(None, t, window, cx)
            }),
        ]
    };
    Iteration {
        heading: "Iteration 2".into(),
        status: Some("Awaiting approval"),
        mode: Some(ReviewMode::Inline),
        expansion: Some(Expansion::Mixed),
        approval: Some(Approval {
            unchanged: false,
            disabled: false,
        }),
        approval_error: error.then(|| {
            "Payment form changed on disk. Review the latest edits before approving.".into()
        }),
    }
    .render(rows, t)
}

fn action_comment(text: String) -> Comment {
    Comment {
        text,
        selection: Some(Selection {
            field: "Primary action".into(),
            quote: PROPOSED_ACTION.into(),
            offset: 0,
            revision: Some(1),
        }),
    }
}

pub fn comments<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let note =
        action_comment("Keep the button label consistent with the final checkout step.".into());
    let content = match host.case() {
        1 => comments::editor(
            &Comment {
                text: String::new(),
                selection: None,
            },
            false,
            t,
            window,
            cx,
        )
        .into_any_element(),
        2 => comments::editor(&note, true, t, window, cx).into_any_element(),
        _ => comments::list(
            PAYMENT,
            &[
                note,
                Comment {
                    text: "Keep the delivery address if payment fails.".into(),
                    selection: None,
                },
            ],
            t,
            window,
        )
        .into_any_element(),
    };
    div()
        .id("comments-preview")
        .size_full()
        .overflow_y_scroll()
        .child(
            div()
                .min_h_full()
                .flex()
                .items_center()
                .justify_center()
                .p(px(12.))
                .child(content),
        )
        .into_any_element()
}
