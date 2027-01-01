mod code;
mod payment;

use crate::{project::go, sidebar};
use app::{
    WorkspaceScreen,
    models::inspector::{
        Group::Content,
        Inspector,
        refresh::{Check, Comment, Edit, Outcome, Report, Request, Selection},
    },
    views::window_layout,
};
use gpui::{App, Context, Task};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scenario {
    Comments,
    Feedback,
    Edits,
    MergeRecovery,
    Code,
    Package,
    Conflict,
    NoEdits,
    Failed,
    Blocked,
    Automatic,
}

const PAYMENT: &str = "Payment form";
const SIGN_IN: &str = "Requires sign-in";
const ACTION: &str = "Primary action";

pub(crate) fn init(g: &WorkspaceScreen, scenario: Scenario, cx: &mut Context<WorkspaceScreen>) {
    // These runs are independent of the sample propagation in Shop design.
    g.sidebar.branches.update(cx, |branches, _| {
        let branch = branches.local.get_mut(&g.branch).unwrap();
        branch.review = &[];
        branch.completed = None;
        branch.waiting = &[];
    });
    if matches!(
        scenario,
        Scenario::Code | Scenario::Package | Scenario::Conflict
    ) {
        let (target, feedback) = if scenario == Scenario::Conflict {
            (
                go::CHECKOUT,
                "Check order details on retries and test three attempts.",
            )
        } else if scenario == Scenario::Package {
            (
                go::CHECKOUT,
                "Return a typed error for conflicting retries and test both email and total changes.",
            )
        } else {
            (
                go::PLACE_ORDER,
                "Check the order details on retries and stop before charging cancelled requests.",
            )
        };
        g.session().navigation.update(cx, |nav, _| {
            *nav = window_layout::Navigation::new(if target == go::CHECKOUT {
                &[go::CHECKOUT, go::SERVICE, go::SERVICE_TEST]
            } else {
                &[go::PLACE_ORDER, go::SERVICE, go::CHECKOUT]
            });
        });
        sidebar::focus_checkout(g, cx);
        g.session().inspector.update(cx, |model, _| {
            model.add_feedback(target, feedback);
            if scenario == Scenario::Conflict {
                code::conflict(model);
                return;
            }
            let request = model.begin_refresh(target).unwrap();
            let outcome = check(request, false);
            model.finish_refresh(target, outcome);
        });
        window_layout::open_review(g, target, cx);
        return;
    }
    g.session().inspector.update(cx, |model, _| {
        if scenario == Scenario::MergeRecovery {
            model.add_feedback("Receipt", "Check the guest receipt.");
            model.begin_refresh("Receipt").unwrap();
            model.finish_refresh(
                "Receipt",
                Outcome::Failure {
                    report: Report {
                        summary: "The test runner failed to start.".into(),
                        ..Report::default()
                    },
                    addressed: Vec::new(),
                },
            );
        }
        if matches!(scenario, Scenario::Comments | Scenario::Feedback) {
            for (field, quote, text) in [
                ("Body", "saved card", "Let guests pay without signing in."),
                (
                    ACTION,
                    "Pay now",
                    "Use “Place order” for the payment button.",
                ),
            ] {
                let value = model
                    .value(PAYMENT, Content, field)
                    .unwrap()
                    .as_str()
                    .unwrap();
                let offset = app::views::entity_view::plain_text(value)
                    .find(quote)
                    .unwrap();
                model.add_comment(
                    PAYMENT,
                    Comment {
                        text: text.into(),
                        selection: Some(Selection {
                            field: field.into(),
                            quote: quote.into(),
                            offset,
                            revision: None,
                        }),
                    },
                );
            }
            return;
        }
        if scenario == Scenario::NoEdits {
            model.change(PAYMENT, Content, SIGN_IN, false.into());
            model.save(PAYMENT);
        }
        if scenario == Scenario::Edits {
            model.change(PAYMENT, Content, "Body", payment::BEFORE.into());
            model.add(PAYMENT, model.catalog().document("Orders"));
            model.save(PAYMENT);
            model.add_feedback(PAYMENT, "Use Cart instead of Orders for the payment total.");
        }
        if matches!(scenario, Scenario::Blocked | Scenario::Automatic) {
            model.add_feedback(
                PAYMENT,
                "Add Receipt as a dependency to check the handoff after payment.",
            );
            if scenario == Scenario::Automatic {
                model.set_autonomy(PAYMENT, 2);
                return;
            }
        } else {
            model.add_feedback(PAYMENT, "Let guests pay without signing in.");
            if scenario == Scenario::Edits {
                model.add_feedback(PAYMENT, "Use “Place order” for the payment button.");
            }
            model.add_feedback(PAYMENT, "Run the guest checkout test.");
        }
        let request = model.begin_refresh(PAYMENT).unwrap();
        let outcome = check(request, scenario == Scenario::Failed);
        model.finish_refresh(PAYMENT, outcome);
        if scenario == Scenario::Blocked {
            model.approve_refresh(PAYMENT, false);
        }
    });
    if scenario != Scenario::Comments {
        window_layout::open_review(g, PAYMENT, cx);
    }
}

pub(crate) fn run(_: &Inspector, request: &Request, cx: &App) -> Task<Outcome> {
    let outcome = check(request, false);
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(2)).await;
        outcome
    })
}

pub(crate) fn current_iteration(request: &Request) -> Outcome {
    let result = check(request, false);
    if request.name != PAYMENT {
        return result;
    }
    let Outcome::Success(latest) = result else {
        return result;
    };
    let body = request.content["Body"].as_str().unwrap();
    let earlier = [
        ("Continue as guest", "below the order summary"),
        ("Pay as guest", "below the order summary"),
        ("Continue to payment", "above the payment options"),
        ("Continue", "beside the payment options"),
        ("Review order", "at the top of the form"),
        ("Confirm order", "above the billing address"),
        ("Submit order", "next to the payment button"),
        ("Pay securely", "above the card fields for guests"),
        ("Confirm payment", "above the card fields for guests"),
    ]
    .into_iter()
    .map(|(label, position)| Report {
        summary: format!("Show the total {position}. Label the button “{label}”."),
        edits: vec![
            Edit::Content(
                "Body",
                body.replace("alongside the saved card", position).into(),
            ),
            Edit::Content(ACTION, label.into()),
            Edit::Content(SIGN_IN, false.into()),
        ],
        ..Report::default()
    })
    .collect();
    Outcome::Revised { earlier, latest }
}

pub(crate) fn check(request: &Request, test_failure: bool) -> Outcome {
    let label = request.feedback.iter().rev().find_map(button_label);
    let mut report = request.previous_proposal.clone().unwrap_or_default();
    if request.name == "Payment rules"
        && let Some(label) = label
        && let Some(body) = request.content.get("Body").and_then(|v| v.as_str())
    {
        report.summary = format!("Use “{label}” in the payment instructions.");
        report
            .edits
            .retain(|edit| !matches!(edit, Edit::Content("Body", _)));
        let updated = body.replace("Pay now", label);
        if updated != body {
            report.edits.push(Edit::Content("Body", updated.into()));
        }
    } else if request.previous_proposal.is_some() {
        if let Some(label) = label.filter(|_| request.name == PAYMENT) {
            report
                .edits
                .retain(|edit| !matches!(edit, Edit::Content(ACTION, _)));
            if request.content.get(ACTION).and_then(|v| v.as_str()) != Some(label) {
                report.edits.push(Edit::Content(ACTION, label.into()));
            }
            report.summary = format!("Rename the payment button to “{label}”.");
        } else {
            report.summary =
                "Checked the comments against the proposal. No further edits needed.".into();
        }
    } else if request.name == go::CHECKOUT {
        return code::package(request);
    } else if let Some(source) = &request.source {
        if let Some((updated, summary)) = code::proposal(request.name, &source.text) {
            report.edits.push(Edit::Source(updated));
            report.summary = summary.into();
        } else {
            report.summary = "No source changes needed.".into();
        }
    } else if request.name == "Delivery area" {
        report.summary = "Pickup is already available outside the delivery area.".into();
    } else if request.name == PAYMENT
        && request
            .dependencies
            .iter()
            .any(|(name, _)| *name == "Checkout")
    {
        let needs_sign_in = request.content.get(SIGN_IN).and_then(|v| v.as_bool()) == Some(true);
        let mut changes = Vec::new();
        if needs_sign_in {
            changes.push("Allow guest payments.".to_string());
            if let Some(body) = request.content.get("Body").and_then(|v| v.as_str())
                && body.contains("alongside the saved card")
            {
                let updated = if body == payment::BEFORE {
                    payment::AFTER.to_owned()
                } else {
                    body.replacen(
                        "alongside the saved card",
                        "above the card fields for guests",
                        1,
                    )
                };
                report.edits.push(Edit::Content("Body", updated.into()));
            }
        }
        report.checks.push(Check::Passed(
            "Sign-in matches Checkout’s guest access rule.".into(),
        ));
        if test_failure {
            if needs_sign_in {
                report.edits.push(Edit::Content(SIGN_IN, false.into()));
            }
            report.summary =
                "The test runner failed to start. Guest payment changes are still pending.".into();
            report
                .checks
                .push(Check::Unfinished("Guest checkout test did not run.".into()));
            return Outcome::Failure {
                report,
                addressed: vec![0],
            };
        }

        // Two feedback examples drive the editable checkout preview.
        if let Some(label) = label
            && request.content.get(ACTION).and_then(|v| v.as_str()) != Some(label)
        {
            changes.push(format!("Rename the button to “{label}”."));
            report.edits.push(Edit::Content(ACTION, label.into()));
        }
        if needs_sign_in {
            report.edits.push(Edit::Content(SIGN_IN, false.into()));
        }
        if request
            .feedback
            .iter()
            .any(|comment| comment.text.contains("Cart instead of Orders"))
        {
            if request
                .dependencies
                .iter()
                .any(|(name, _)| *name == "Orders")
            {
                report.edits.push(Edit::RemoveDependency("Orders"));
            }
            if !request.dependencies.iter().any(|(name, _)| *name == "Cart") {
                report.edits.push(Edit::AddDependency("Cart"));
            }
            changes.push("Use the cart total.".into());
        }
        if request.feedback.iter().any(|comment| {
            let text = comment.text.to_lowercase();
            text.contains("receipt") && text.contains("dependency")
        }) {
            changes.push("Link the confirmation step to Receipt.".into());
            report.edits.push(Edit::AddDependency("Receipt"));
        }
        report.summary = if changes.is_empty() {
            "The form already lets guests pay without signing in.".into()
        } else {
            changes.join(" ")
        };
        report
            .checks
            .push(Check::Passed("Guest checkout test passed.".into()));
    } else {
        report.summary = "The current entity satisfies its brief and dependencies.".into();
        report
            .checks
            .push(Check::Passed("All required fields are valid.".into()));
        if !request.dependencies.is_empty() {
            report
                .checks
                .push(Check::Passed("All dependency references resolve.".into()));
        }
    }
    checked(report, request)
}

fn checked(mut report: Report, request: &Request) -> Outcome {
    report
        .checks
        .retain(|check| !matches!(check, Check::Passed(text) if text.ends_with(" addressed.")));
    if !request.feedback.is_empty() {
        let message = match request.feedback.len() {
            1 => "1 comment addressed.".into(),
            count => format!("{count} comments addressed."),
        };
        report.checks.push(Check::Passed(message));
    }
    Outcome::Success(report)
}

fn button_label(comment: &Comment) -> Option<&str> {
    let text = comment.text.to_lowercase();
    if !text.contains("button")
        && !text.contains("primary action")
        && !comment
            .selection
            .as_ref()
            .is_some_and(|s| s.field == ACTION)
    {
        return None;
    }
    let (_, rest) = comment.text.split_once(['“', '"'])?;
    let (label, _) = rest.split_once(['”', '"'])?;
    (!label.trim().is_empty()).then_some(label.trim())
}
