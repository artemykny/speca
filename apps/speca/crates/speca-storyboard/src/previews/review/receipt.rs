use super::{Host, PAYMENT, change};
use crate::previews::right_sidebar::PAYMENT_VERSION;
use app::{
    entities::kind_icon,
    models::fields::Kind,
    views::{
        entity_view::refresh::{
            FieldChange, ReviewAction, ReviewMode, ReviewPhase, proposed_edits,
        },
        propagation::{Approval, ChangeRow, ChangedInput, Expansion, Iteration, ReadyRow},
    },
};
use gpui::{AnyElement, Context, Window, prelude::*};

const RECEIPT: &str = "Receipt";

pub(crate) enum Stage {
    Ready,
    Running,
    Review,
    Done,
}

pub fn show<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    stage: Stage,
) -> AnyElement {
    let t = host.theme();
    let (phase, status, mode) = match stage {
        Stage::Ready => (ReviewPhase::Ready, "Ready", None),
        Stage::Running => (ReviewPhase::Running, "Refreshing", None),
        Stage::Review => (
            ReviewPhase::Review,
            "Awaiting approval",
            Some(ReviewMode::Inline),
        ),
        Stage::Done => (ReviewPhase::Approved, "Complete", Some(ReviewMode::After)),
    };
    let review = phase == ReviewPhase::Review;
    let row = if phase == ReviewPhase::Ready {
        ReadyRow {
            name: RECEIPT,
            label: RECEIPT.into(),
            icon: kind_icon("Screen", t),
            reason: "Payment form now allows guests, but Receipt still expects an account.".into(),
            sources: vec![ChangedInput {
                name: PAYMENT,
                label: PAYMENT.into(),
                from: PAYMENT_VERSION,
                to: PAYMENT_VERSION + 1,
                external: false,
            }],
        }
        .render(t)
        .into_any_element()
    } else {
        let details = mode.map(|mode| {
            proposed_edits(
                &[FieldChange {
                    field: "Body",
                    kind: Kind::Markdown,
                    before: &"Email the receipt to the account address.".into(),
                    after: &"Email the receipt to the account address. For guests, use the email address entered at checkout.".into(),
                }],
                mode,
                t,
                window,
                cx,
            )
        });
        ChangeRow {
            phase,
            completion: (phase == ReviewPhase::Approved).then_some("Approved individually"),
            ..change(RECEIPT, review.then_some(ReviewAction::ApproveEdits), t)
        }
        .render(details, t, window, cx)
    };
    Iteration {
        heading: "Iteration 1".into(),
        status: Some(status),
        mode,
        expansion: mode.map(|_| Expansion::Expanded),
        approval: review.then_some(Approval {
            unchanged: false,
            disabled: false,
        }),
        approval_error: None,
    }
    .render([row], t)
}
