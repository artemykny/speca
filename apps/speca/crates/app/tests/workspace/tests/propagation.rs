use super::{click, open};
use crate::{project::go, setup::Fixture};
use app::{
    WorkspaceScreen,
    entities::Catalog,
    models::inspector::{
        Document,
        Group::Content,
        Inspector,
        refresh::{Edit, Outcome, Report},
    },
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use std::time::Duration;

const ACTION: &str = "propagation-action";
const APPROVE_ALL: &str = "approve-all-changes";

fn preview(
    cx: &mut TestAppContext,
    external: bool,
) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (screen, cx) = open(cx, Fixture::Propagation { external });
    cx.simulate_resize(size(px(1220.), px(840.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    (screen, cx)
}

fn finish(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
}

fn stop_from_menu(cx: &mut VisualTestContext) {
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(!labels(cx).contains("Stop propagation"));
    click(cx, "propagation-options");
    assert!(labels(cx).contains("Stop propagation"));
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("propagation-options").is_none());
    assert!(cx.debug_bounds("dialog-panel").is_none());
}

fn cancel(cx: &mut VisualTestContext) {
    stop_from_menu(cx);
    assert!(cx.debug_bounds("propagation-stage-Canceled").is_some());
    assert!(cx.debug_bounds(APPROVE_ALL).is_none());
    assert!(cx.debug_bounds(ACTION).is_some());
}

#[gpui::test]
fn preview_uses_the_changes_sidebar_and_links_to_the_saved_input(cx: &mut TestAppContext) {
    let (_screen, cx) = preview(cx, false);
    let sidebar = cx.debug_bounds("sidebar-Changes").unwrap();
    let main = cx.debug_bounds("propagation-page").unwrap();
    assert!(cx.debug_bounds("review-mode").is_none());
    assert!(cx.debug_bounds("expand-all").is_none());
    assert!(cx.debug_bounds("collapse-all").is_none());
    assert!(sidebar.contains(&cx.debug_bounds(ACTION).unwrap().center()));
    assert!(cx.debug_bounds("propagation-options").is_none());
    for id in [
        "select-Checkout",
        "select-Payment form",
        "select-Receipt",
        "select-Cart drawer",
    ] {
        let row = cx.debug_bounds(id).expect(id);
        assert!(sidebar.contains(&row.center()), "{id}");
        assert_eq!(row.size.height, px(22.));
    }
    for id in [
        "propagation-ready-Checkout",
        "propagation-ready-Code/shop/internal/cart",
        "propagation-source-Checkout-Cart",
    ] {
        assert!(
            main.contains(&cx.debug_bounds(id).expect(id).center()),
            "{id}"
        );
    }
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Waiting for Payment form"));
    assert!(labels.contains("Waiting for Checkout"));
    assert!(cx.debug_bounds("propagation-ready-Cart drawer").is_none());
    click(cx, "propagation-source-Checkout-Cart");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    click(cx, "select-Payment form");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    click(cx, "select-Checkout");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, "group-Iteration 1");
    assert!(cx.debug_bounds("propagation-page").is_some());
    click(cx, "select-Cart drawer");
    assert!(cx.debug_bounds("editor-Status").is_some());
    click(cx, "Back");
    assert!(cx.debug_bounds("propagation-page").is_some());
}

#[gpui::test]
fn cancel_during_refresh_stops_the_iteration_and_preserves_input(cx: &mut TestAppContext) {
    let (screen, cx) = preview(cx, false);
    click(cx, "select-Checkout");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, ACTION);
    assert!(cx.debug_bounds("propagation-stage-Refreshing").is_some());
    assert!(cx.debug_bounds("propagation-unchanged-Checkout").is_none());
    assert!(cx.debug_bounds("expand-all").is_none());
    cancel(cx);
    finish(cx);
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(model.refresh_result("Checkout").is_none());
        assert!(
            model
                .saved_value("Cart", Content, "Summary")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("discounts before")
        );
        assert!(model.details("Checkout", true).outdated_reason.is_some());
    });
    assert!(cx.debug_bounds("propagation-ready-Checkout").is_some());
}

#[gpui::test]
fn spinner_opens_the_running_iteration_without_interrupting_it(cx: &mut TestAppContext) {
    let (_screen, cx) = preview(cx, false);
    click(cx, ACTION);
    click(cx, "select-Checkout");
    let open = cx.debug_bounds("propagation-open").unwrap();
    let icon = gpui::point(open.left() + px(15.), open.center().y);
    cx.simulate_mouse_move(icon, None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_none());
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Propagating"));
    assert!(!labels.contains("Pause propagation"));
    assert!(!labels.contains("Stop propagation"));
    cx.simulate_click(icon, gpui::Modifiers::none());
    assert!(cx.debug_bounds("propagation-stage-Refreshing").is_some());
    finish(cx);
    assert!(cx.debug_bounds("propagation-result-Payment form").is_some());
    finish(cx);
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(!labels.contains("Propagating"));
}

#[gpui::test]
fn automatic_iteration_waits_for_the_file_choice_then_continues(cx: &mut TestAppContext) {
    let (screen, cx) = preview(cx, false);
    click(cx, ACTION);
    finish(cx);
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            model.set_autonomy("Payment form", 2);
            model.change(
                "Payment form",
                Content,
                "Primary action",
                "Pay by card".into(),
            );
            model.save("Payment form");
        });
        cx.notify();
    });
    finish(cx);
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    assert!(cx.debug_bounds("approve-iteration").is_none());
    assert!(cx.debug_bounds(APPROVE_ALL).is_none());
    assert!(cx.debug_bounds("refresh-diff-Primary action").is_some());
    assert!(cx.debug_bounds("conflict-toggle-Payment form").is_none());
    let toggle = cx.debug_bounds("propagation-toggle-Payment form").unwrap();
    let choice = cx.debug_bounds("keep-disk-Payment form").unwrap();
    assert!((toggle.center().y - choice.center().y).abs() < px(2.));
    click(cx, "toggle-Before");
    let before = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(before.contains("Primary action · Pay by card"));
    click(cx, "toggle-After");
    let after = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(!after.contains("Primary action · Pay by card"));
    click(cx, "toggle-Inline");
    click(cx, "accept-refresh-Payment form");
    assert!(cx.debug_bounds("propagation-stage-Refreshing").is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model
                .saved_value("Payment form", Content, "Requires sign-in")
                .unwrap(),
            false
        );
        assert_ne!(
            model
                .saved_value("Payment form", Content, "Primary action")
                .unwrap(),
            "Pay by card"
        );
    });
}

#[gpui::test]
fn next_iteration_waits_for_dependencies_and_cancel_keeps_reviews(cx: &mut TestAppContext) {
    let (screen, cx) = preview(cx, false);
    click(cx, ACTION);
    finish(cx);
    assert!(cx.debug_bounds("propagation-stage-Refreshing").is_some());
    assert!(cx.debug_bounds("propagation-result-Payment form").is_some());
    assert!(cx.debug_bounds("select-Receipt").is_some());
    finish(cx);
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    cancel(cx);
    click(cx, "propagation-open-Payment form");
    click(cx, "approve-refresh");
    finish(cx);
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(model.details("Checkout", true).outdated_reason.is_none());
        assert_eq!(
            model
                .saved_value("Payment form", Content, "Requires sign-in")
                .unwrap(),
            false
        );
        assert!(model.refresh_result("Receipt").is_none());
        assert!(model.details("Receipt", true).outdated_reason.is_some());
        assert_eq!(
            g.session_for(1)
                .inspector
                .read(cx)
                .saved_value("Payment form", Content, "Requires sign-in")
                .unwrap(),
            true
        );
    });
}

#[gpui::test]
fn external_source_stays_read_only_and_only_consumers_refresh(cx: &mut TestAppContext) {
    let (screen, cx) = preview(cx, true);
    assert!(
        cx.debug_bounds("propagation-ready-Go/context/context.go/Context")
            .is_none()
    );
    click(
        cx,
        "propagation-source-Code/shop/internal/checkout/payment.go/PaymentGateway-Go/context/context.go/Context",
    );
    assert!(cx.debug_bounds("external-source").is_some());
    click(cx, "tab-Propagation");
    click(cx, ACTION);
    finish(cx);
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(model.refresh_result(go::CONTEXT).is_none());
        assert!(
            model
                .details(go::CONTEXT, true)
                .used_by
                .into_iter()
                .any(|(doc, _)| model.refresh_result(doc.name).is_some())
        );
    });
    assert!(cx.debug_bounds("review-mode").is_none());
    assert!(
        cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("No changes")
    );
    click(cx, "approve-iteration");
    assert!(cx.debug_bounds("propagation-stage-Refreshing").is_some());
    assert!(cx.debug_bounds("group-Iteration 1").is_some());
    assert!(cx.debug_bounds("group-Iteration 2").is_some());
}

#[gpui::test]
fn only_the_entity_review_browses_earlier_revisions(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(1150.), px(790.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(cx.debug_bounds("revision-picker").is_none());
    click(cx, "propagation-open-Payment form");
    assert!(labels(cx).contains("Revision 10 of 10"));
    assert!(!labels(cx).contains("Request revisions"));
    click(cx, "toggle-After");
    assert!(labels(cx).contains("Primary action · Place order"));
    click(cx, "revision-picker");
    click(cx, "menu-0-row-1");
    assert!(labels(cx).contains("Revision 9 of 10"));
    assert!(labels(cx).contains("Primary action · Confirm payment"));
    assert!(cx.debug_bounds("approve-refresh").is_none());
    assert!(cx.debug_bounds("refresh-feedback").is_none());
    click(cx, "revision-picker");
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("approve-refresh").is_some());
    click(cx, "revision-picker");
    click(cx, "menu-0-row-9");
    assert!(labels(cx).contains("Revision 1 of 10"));
    assert!(labels(cx).contains("Primary action · Continue as guest"));
    click(cx, "tab-Propagation");
    assert!(cx.debug_bounds("revision-picker").is_none());
    click(cx, "expand-all");
    click(cx, "toggle-After");
    assert!(labels(cx).contains("Primary action · Place order"));
    let saved = |cx: &VisualTestContext| {
        screen.read_with(cx, |g, cx| {
            g.session()
                .inspector
                .read(cx)
                .saved_value("Payment form", Content, "Primary action")
                .unwrap()
                .clone()
        })
    };
    assert_ne!(saved(cx), "Place order");
    click(cx, APPROVE_ALL);
    assert_eq!(saved(cx), "Place order");
    assert!(cx.debug_bounds("propagation-result-Receipt").is_some());
}

#[gpui::test]
fn approve_all_saves_the_review_and_advances_once(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(1150.), px(790.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    assert!(cx.debug_bounds("approve-refresh").is_some());
    assert!(cx.debug_bounds("approve-iteration").is_none());
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Approve all changes"));
    click(cx, APPROVE_ALL);
    assert!(cx.debug_bounds(APPROVE_ALL).is_none());
    assert!(cx.debug_bounds("propagation-stage-Refreshing").is_some());
    assert!(cx.debug_bounds("group-Iteration 3").is_some());
    assert!(cx.debug_bounds("propagation-result-Receipt").is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(
            model
                .saved_value("Payment rules", Content, "Body")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("Place order")
        );
        assert_eq!(
            model
                .saved_value("Payment form", Content, "Primary action")
                .unwrap(),
            "Place order"
        );
        for name in ["Payment rules", "Payment form", "Delivery area"] {
            assert!(
                model.details(name, true).outdated_reason.is_none(),
                "{name}"
            );
        }
    });
    click(cx, "group-Iteration 2");
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Approved together"));
    for row in [
        "propagation-result-Payment rules",
        "propagation-result-Payment form",
        "propagation-result-Delivery area",
    ] {
        assert!(cx.debug_bounds(row).is_some(), "{row}");
    }
    assert!(cx.debug_bounds(APPROVE_ALL).is_none());
}

#[gpui::test]
fn approve_all_waits_for_unsaved_files(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(1150.), px(790.)));
    screen.update(cx, |g, cx| {
        g.theme = components::Theme::dark();
        g.session().inspector.update(cx, |model, _| {
            model.change("Payment form", Content, "Primary action", "Draft".into());
        });
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, APPROVE_ALL);
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model
                .value("Payment form", Content, "Primary action")
                .unwrap(),
            "Draft"
        );
        assert!(
            model
                .saved_value("Payment rules", Content, "Body")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("Pay now")
        );
    });
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            model.revert("Payment form", Content, "Primary action");
        });
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "propagation-toggle-Payment rules");
    cx.simulate_keystrokes("shift-tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(cx.debug_bounds("propagation-stage-Refreshing").is_some());
}

#[gpui::test]
fn joint_dependency_cycle_keeps_both_proposals_open(cx: &mut TestAppContext) {
    use app::models::fields::{Field, Kind, Schema};

    const SCHEMAS: &[Schema] = &[Schema {
        name: "Feature",
        fields: &[Field::new(Content, "Summary", Kind::Text)],
        children: &[],
    }];
    let (screen, cx) = preview(cx, false);
    screen.update(cx, |g, cx| {
        let names = ["checkout", "invoice"];
        let docs = names.map(|name| Document {
            name,
            kind: "Feature",
            choices: &["checkout", "invoice"],
            ..Document::default()
        });
        g.session().inspector.update(cx, |model, _| {
            let values =
                names.map(|name| (name, serde_json::json!({"Content": {"Summary": name}})));
            *model = Inspector::new(Catalog::new(&names, &docs, SCHEMAS, values));
            for name in names {
                model.add_feedback(name, "Link the related feature.");
            }
        });
        g.set_refresher(|_, request, _| {
            let other = if request.name == "checkout" {
                "invoice"
            } else {
                "checkout"
            };
            gpui::Task::ready(Outcome::Success(Report {
                edits: vec![
                    Edit::Content("Summary", format!("See {other}").into()),
                    Edit::AddDependency(other),
                ],
                ..Report::default()
            }))
        });
        g.start_propagation(cx);
    });
    cx.run_until_parked();
    click(cx, APPROVE_ALL);
    assert!(cx.debug_bounds("iteration-approval-error").is_some());
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Dependency cycle: checkout → invoice → checkout"));
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    assert!(cx.debug_bounds(APPROVE_ALL).is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        for name in ["checkout", "invoice"] {
            let details = model.details(name, true);
            assert!(details.depends_on.is_empty());
            assert!(details.outdated_reason.is_some());
            assert_eq!(model.saved_value(name, Content, "Summary").unwrap(), name);
        }
    });
    click(cx, "approve-refresh");
    assert!(cx.debug_bounds("iteration-approval-error").is_none());
    assert!(cx.debug_bounds("propagation-result-checkout").is_none());
    assert!(cx.debug_bounds("propagation-result-invoice").is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.saved_value("checkout", Content, "Summary").unwrap(),
            "See invoice"
        );
        assert_eq!(
            model.saved_value("invoice", Content, "Summary").unwrap(),
            "invoice"
        );
    });
}

#[gpui::test]
fn approved_changes_leave_the_list_and_cancel_preserves_the_rest(cx: &mut TestAppContext) {
    let (_screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    click(cx, "approve-refresh");
    assert!(
        cx.debug_bounds("propagation-result-Payment rules")
            .is_none()
    );
    assert!(cx.debug_bounds("select-Payment rules").is_some());
    assert!(cx.debug_bounds("refresh-diff-Primary action").is_some());
    cancel(cx);
    click(cx, "approve-refresh");
    assert!(
        cx.debug_bounds("propagation-unchanged-Delivery area")
            .is_some()
    );
    click(cx, "approve-refresh");
    finish(cx);
    click(cx, "disclosure-Iteration 2");
    assert!(cx.debug_bounds("select-Payment form").is_some());
    assert!(cx.debug_bounds("propagation-result-Payment form").is_none());
    assert!(cx.debug_bounds("propagation-ready-Receipt").is_some());
    assert!(cx.debug_bounds("propagation-stage-Canceled").is_some());
    click(cx, "group-Iteration 2");
    click(cx, "group-Iteration 3");
    click(cx, ACTION);
    assert!(cx.debug_bounds("tree-selection-Iteration 3").is_some());
    click(cx, "tab-Iteration 2");
    assert!(cx.debug_bounds("propagation-result-Payment form").is_some());
}

#[gpui::test]
fn propagation_cannot_start_on_the_primary_or_an_inactive_branch(cx: &mut TestAppContext) {
    let (screen, cx) = preview(cx, false);
    for primary in [true, false] {
        screen.update(cx, |g, cx| {
            g.sidebar.branches.update(cx, |branches, _| {
                branches.primary = if primary { g.branch } else { 1 };
                branches.local.get_mut(&g.branch).unwrap().active = primary;
            });
            cx.notify();
        });
        cx.run_until_parked();
        click(cx, ACTION);
        finish(cx);
        assert!(cx.debug_bounds("propagation-ready-Checkout").is_some());
        assert!(cx.debug_bounds("propagation-stage-Preview").is_some());
    }
}

#[gpui::test]
fn iteration_header_controls_all_diffs_and_separate_tabs_keep_their_own_mode(
    cx: &mut TestAppContext,
) {
    let (_screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(1150.), px(790.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let sidebar = cx.debug_bounds("sidebar-Changes").unwrap();
    let page = cx.debug_bounds("propagation-page").unwrap();
    assert!(cx.debug_bounds("select-Checkout").is_none());
    assert!(cx.debug_bounds("group-History").is_none());
    assert!(cx.debug_bounds("group-Changed inputs").is_none());
    for id in [
        "group-Iteration 1",
        "group-Iteration 2",
        "select-Payment form",
        "select-Payment rules",
        "group-Waiting to refresh",
        "select-Receipt",
        "select-Cart drawer",
    ] {
        assert!(
            sidebar.contains(&cx.debug_bounds(id).expect(id).center()),
            "{id}"
        );
    }
    assert!(cx.debug_bounds("propagation-result-Checkout").is_none());
    for id in [
        "propagation-toggle-Payment rules",
        "propagation-toggle-Payment form",
        "review-mode",
    ] {
        assert!(
            page.contains(&cx.debug_bounds(id).expect(id).center()),
            "{id}"
        );
    }
    let selector = cx.debug_bounds("review-mode").unwrap();
    let header = cx.debug_bounds("propagation-header").unwrap();
    assert!(header.contains(&selector.center()));
    assert!(
        header.bottom()
            <= cx
                .debug_bounds("propagation-result-Payment rules")
                .unwrap()
                .top()
    );
    click(cx, "propagation-toggle-Payment form");
    assert!(
        cx.debug_bounds("propagation-inline-Payment rules")
            .is_some()
    );
    assert!(cx.debug_bounds("propagation-inline-Payment form").is_some());
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert_eq!(labels(cx).matches("Review mode").count(), 1);
    click(cx, "toggle-Side by side");
    assert_eq!(labels(cx).matches("Before · Body").count(), 2);
    click(cx, "propagation-toggle-Payment rules");
    assert!(
        cx.debug_bounds("propagation-inline-Payment rules")
            .is_none()
    );
    assert!(cx.debug_bounds("refresh-diff-Primary action").is_some());
    assert!(cx.debug_bounds("review-before").is_some());
    click(cx, "toggle-Before");
    assert!(cx.debug_bounds("review-preview-Status").is_some());
    click(cx, "toggle-After");
    assert!(
        cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("Primary action · Place order")
    );
    click(cx, "toggle-Inline");
    assert!(cx.debug_bounds("review-word-changes").is_some());
    click(cx, "propagation-toggle-Payment form");
    assert_eq!(cx.debug_bounds("review-mode"), Some(selector));
    click(cx, "toggle-Side by side");
    click(cx, "propagation-toggle-Payment rules");
    assert!(cx.debug_bounds("review-before").is_some());
    click(cx, "propagation-open-Payment rules");
    assert!(cx.debug_bounds("review-before").is_some());
    assert!(cx.debug_bounds("propagation-page").is_none());
    click(cx, "toggle-Inline");
    assert!(cx.debug_bounds("review-before").is_none());
    click(cx, "tab-Propagation");
    assert!(cx.debug_bounds("review-before").is_some());
    click(cx, "propagation-toggle-Payment form");
    assert_eq!(labels(cx).matches("Before · Body").count(), 2);
    assert!(cx.debug_bounds("refresh-diff-Primary action").is_some());
}

#[gpui::test]
fn bulk_controls_only_change_the_open_iteration(cx: &mut TestAppContext) {
    let (_screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(1150.), px(790.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();

    let marker = cx
        .debug_bounds("propagation-unchanged-Delivery area")
        .unwrap();
    assert!(
        cx.debug_bounds("propagation-result-Delivery area")
            .unwrap()
            .contains(&marker.center())
    );
    assert!(
        cx.debug_bounds("propagation-unchanged-Payment form")
            .is_none()
    );
    assert!(cx.debug_bounds("change-status-Delivery area").is_some());
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert_eq!(labels.matches("No changes").count(), 2);

    let rows = [
        "propagation-inline-Payment rules",
        "propagation-inline-Payment form",
        "propagation-inline-Delivery area",
    ];
    click(cx, "expand-all");
    for row in rows {
        assert!(cx.debug_bounds(row).is_some(), "{row}");
    }
    click(cx, "group-Iteration 1");
    assert!(cx.debug_bounds(APPROVE_ALL).is_none());
    assert!(cx.debug_bounds("propagation-inline-Checkout").is_none());
    click(cx, "expand-all");
    assert!(cx.debug_bounds("propagation-inline-Checkout").is_some());
    click(cx, "group-Iteration 2");
    click(cx, "collapse-all");
    for row in rows {
        assert!(cx.debug_bounds(row).is_none(), "{row}");
    }
    assert!(
        cx.debug_bounds("propagation-unchanged-Delivery area")
            .is_some()
    );
    assert!(cx.debug_bounds("select-Delivery area").is_some());
    click(cx, "group-Iteration 1");
    assert!(cx.debug_bounds("propagation-inline-Checkout").is_some());
}

#[gpui::test]
fn sidebar_can_stop_propagation_while_reviewing_a_file(cx: &mut TestAppContext) {
    let (_screen, cx) = preview(cx, false);
    click(cx, ACTION);
    click(cx, "select-Checkout");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    stop_from_menu(cx);
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds(ACTION).is_some());
    click(cx, "tab-Propagation");
    assert!(cx.debug_bounds("propagation-stage-Canceled").is_some());
}

#[gpui::test]
fn propagation_action_resumes_pending_reviews_in_place(cx: &mut TestAppContext) {
    let (_screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(1150.), px(790.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    click(cx, "propagation-toggle-Payment form");
    let action = cx.debug_bounds(ACTION).unwrap();
    let check_review = |cx: &mut VisualTestContext, label: &str| {
        assert_eq!(cx.debug_bounds(ACTION), Some(action));
        assert!(
            cx.debug_bounds("propagation-inline-Payment rules")
                .is_some()
        );
        assert!(cx.debug_bounds("propagation-inline-Payment form").is_some());
        assert!(
            cx.debug_bounds("propagation-unchanged-Delivery area")
                .is_some()
        );
        assert!(cx.debug_bounds("tree-selection-Iteration 2").is_some());
        let json = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(tree["nodes"].as_object().unwrap().values().any(|node| {
            let aria = &node["aria"];
            aria["role"] == "Button" && aria["label"] == label
        }));
    };
    click(cx, "group-Iteration 1");
    click(cx, ACTION);
    check_review(cx, "Propagation");
    cancel(cx);
    check_review(cx, "Start propagation");
    click(cx, ACTION);
    cx.run_until_parked();
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    check_review(cx, "Propagation");
}

#[gpui::test]
fn propagation_header_fits_narrow_windows(cx: &mut TestAppContext) {
    let (_screen, cx) = open(cx, Fixture::CurrentIteration);
    for width in [520., 665., 820., 940., 1220.] {
        cx.simulate_resize(size(px(width), px(620.)));
        cx.run_until_parked();
        let header = cx.debug_bounds("propagation-header").unwrap();
        let mode = cx.debug_bounds("review-mode").unwrap();
        let title = cx.debug_bounds("propagation-stage-Review").unwrap();
        let action = cx.debug_bounds(ACTION).unwrap();
        let first = cx.debug_bounds("group-Iteration 1").unwrap();
        assert_eq!(action.left(), first.left(), "{width}");
        assert_eq!(action.right(), first.right(), "{width}");
        assert_eq!(action.size.height, px(28.), "{width}");
        assert!(action.bottom() <= first.top(), "{width}");
        for id in ["expand-all", "collapse-all", APPROVE_ALL] {
            let button = cx.debug_bounds(id).expect(id);
            assert!(
                button.left() >= header.left() && button.right() <= header.right(),
                "{width} {id} {button:?}"
            );
            assert!(
                button.top() >= header.top() && button.bottom() <= header.bottom(),
                "{width} {id}"
            );
            assert!(
                !button.intersects(&mode) && !button.intersects(&title),
                "{width} {id}"
            );
        }
        assert!(
            mode.left() >= header.left() && mode.right() <= header.right(),
            "{width}"
        );
        assert!(
            mode.top() >= header.top() && mode.bottom() <= header.bottom(),
            "{width}"
        );
        assert!(
            !mode.intersects(&title) && !mode.intersects(&action),
            "{width}"
        );
    }
}

#[gpui::test]
fn iteration_titles_navigate_chevrons_fold_and_rows_open_files(cx: &mut TestAppContext) {
    let (_screen, cx) = open(cx, Fixture::CurrentIteration);
    cx.simulate_resize(size(px(1150.), px(790.)));
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("tree-selection-Iteration 2").unwrap(),
        cx.debug_bounds("group-Iteration 2").unwrap()
    );
    click(cx, "propagation-toggle-Payment form");
    click(cx, "select-Payment form");
    assert!(cx.debug_bounds("tree-selection-Iteration 2").is_none());
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(cx.debug_bounds("review-Design/Payment form").is_none());
    click(cx, "select-Receipt");
    assert!(cx.debug_bounds("entity-Design/Receipt").is_some());
    click(cx, "group-Iteration 1");
    assert_eq!(
        cx.debug_bounds("tree-selection-Iteration 1").unwrap(),
        cx.debug_bounds("group-Iteration 1").unwrap()
    );
    assert!(cx.debug_bounds("propagation-iteration-1").is_some());
    assert!(cx.debug_bounds("propagation-result-Checkout").is_some());
    assert!(cx.debug_bounds("propagation-result-Payment form").is_none());
    assert!(
        cx.debug_bounds("sidebar-Changes")
            .unwrap()
            .contains(&cx.debug_bounds(ACTION).unwrap().center())
    );
    assert!(cx.debug_bounds("propagation-unchanged-Checkout").is_some());
    assert!(cx.debug_bounds("select-Checkout").is_none());
    click(cx, "propagation-toggle-Checkout");
    assert!(cx.debug_bounds("propagation-inline-Checkout").is_some());
    assert!(cx.debug_bounds("start-refresh").is_none());
    click(cx, "disclosure-Iteration 1");
    assert!(cx.debug_bounds("propagation-iteration-1").is_some());
    click(cx, "select-Checkout");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, "group-Iteration 2");
    assert!(cx.debug_bounds("propagation-stage-Review").is_some());
    assert!(cx.debug_bounds("propagation-inline-Payment form").is_some());
    assert!(
        cx.debug_bounds("propagation-inline-Payment rules")
            .is_some()
    );
    click(cx, "disclosure-Iteration 2");
    assert!(cx.debug_bounds("select-Payment form").is_none());
    assert!(cx.debug_bounds("propagation-inline-Payment form").is_some());
}

#[gpui::test]
fn workspace_changes_navigate_between_saved_iterations_and_files(cx: &mut TestAppContext) {
    let (_screen, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(1150.), px(790.)));
    cx.run_until_parked();
    click(cx, "activity-Changes");
    click(cx, "group-Iteration 2");
    assert!(cx.debug_bounds("propagation-toggle-Payment form").is_some());
    assert!(cx.debug_bounds("propagation-toggle-Cart drawer").is_some());
    click(cx, "select-Receipt");
    assert!(cx.debug_bounds("entity-Design/Receipt").is_some());
    click(cx, "group-Iteration 1");
    assert!(cx.debug_bounds("propagation-toggle-Checkout").is_some());
    assert!(cx.debug_bounds("propagation-toggle-Payment form").is_none());
    click(cx, "tab-Iteration 2");
    assert!(cx.debug_bounds("tree-selection-Iteration 2").is_some());
}
