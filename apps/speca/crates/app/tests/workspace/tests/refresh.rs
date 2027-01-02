use super::{click, open, reset};
use crate::{
    project::{catalog, go},
    refresh::Scenario,
    setup::Fixture,
};
use app::{
    WorkspaceScreen,
    models::inspector::{
        Group::{Brief, Content},
        Inspector,
        refresh::{Check, Edit, FileEdit, Outcome, PackageEdit, Report},
    },
    views::window_layout::{open_file, open_review},
};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use std::time::Duration;

const PAYMENT: &str = "Payment form";
const PAYMENT_COMMENTS: &str = "show-comments-Payment form";
const SIGN_IN: &str = "Requires sign-in";

fn workspace(
    cx: &mut TestAppContext,
    fixture: Fixture,
) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (screen, cx) = open(cx, fixture);
    cx.simulate_resize(size(px(1400.), px(900.)));
    cx.run_until_parked();
    (screen, cx)
}

fn finish(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
}

fn show_comments(cx: &mut VisualTestContext, button: &'static str) {
    assert!(cx.debug_bounds("sidebar-comments").is_none());
    assert!(cx.debug_bounds("comments-panel").is_none());
    click(cx, button);
    let panel = cx.debug_bounds("comments-panel").unwrap();
    assert!(panel.contains(&cx.debug_bounds("refresh-comment-0").unwrap().center()));
    assert!(panel.contains(&cx.debug_bounds("new-comment").unwrap().center()));
}

fn payment(
    screen: &Entity<WorkspaceScreen>,
    cx: &VisualTestContext,
    sign_in: bool,
    fresh: bool,
) -> u32 {
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.saved_value(PAYMENT, Content, SIGN_IN).unwrap(),
            sign_in
        );
        let details = model.details(PAYMENT, true);
        assert_eq!(details.outdated_reason.is_none(), fresh);
        details.document.version
    })
}

#[gpui::test]
fn review_compares_the_snapshot_and_keeps_chat_in_the_lower_right(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Edits));
    cx.simulate_accessibility_activation();
    let page = cx.debug_bounds("review-Design/Payment form").unwrap();
    assert!(cx.debug_bounds("editor-Primary action").is_none());
    assert!(cx.debug_bounds("review-word-changes").is_some());
    assert!(cx.debug_bounds("refresh-diff-Primary action").is_some());
    assert!(cx.debug_bounds("review-preview-Status").is_none());
    assert!(cx.debug_bounds("refresh-feedback").is_none());
    let sidebar = cx.debug_bounds("right-sidebar").unwrap();
    assert!(cx.debug_bounds("sidebar-comments").is_none());
    assert!(page.contains(&cx.debug_bounds(PAYMENT_COMMENTS).unwrap().center()));
    for selector in [
        "review-dependency-Checkout",
        "review-dependency-Cart",
        "review-dependency-Orders",
    ] {
        assert!(sidebar.contains(&cx.debug_bounds(selector).expect(selector).center()));
    }
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let changes = labels(cx);
    let selector = cx.debug_bounds("review-mode").unwrap();
    let mut previous = selector.left();
    for mode in [
        "toggle-Inline",
        "toggle-Side by side",
        "toggle-Before",
        "toggle-After",
    ] {
        let option = cx.debug_bounds(mode).expect(mode);
        assert!(selector.contains(&option.center()));
        assert!(option.left() >= previous);
        previous = option.right();
    }
    assert!(!changes.contains("Compare content"));
    assert!(!changes.contains("Jump to"));
    assert!(!changes.contains("Add feedback"));
    assert!(!changes.contains("Validation"));
    assert!(!changes.contains("```"));
    for change in [
        "TypeScript",
        "JSON",
        "allowSignUp",
        "Update Checkout from @c4e7 to @d982",
        "Add dependency Cart@3c12",
        "Remove dependency Orders@07bf",
    ] {
        assert!(changes.contains(change), "{change}");
    }
    click(cx, "toggle-Before");
    assert!(labels(cx).contains("Primary action · Pay now"));
    assert!(cx.debug_bounds("review-preview-Status").is_some());
    assert!(cx.debug_bounds("review-word-changes").is_none());
    click(cx, "toggle-After");
    assert!(labels(cx).contains("Primary action · Place order"));
    assert!(cx.debug_bounds("review-preview-Primary action").is_some());
    payment(&screen, cx, true, false);
    click(cx, "toggle-Inline");
    click(cx, "review-dependency-Checkout");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, "Back");
    assert!(cx.debug_bounds("review-word-changes").is_some());

    click(cx, "agent-restore");
    let popup = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(page.right() - popup.right(), px(12.));
    assert_eq!(page.bottom() - popup.bottom(), px(12.));
    click(cx, "prompt-editor");
    cx.simulate_input("What changed?");
    cx.simulate_keystrokes("enter");
    cx.executor().advance_clock(Duration::from_secs(8));
    cx.run_until_parked();
    screen.read_with(cx, |g, cx| {
        let chat = g.session().agent.chat();
        let reply = &chat.read(cx).conversation().runs[0];
        assert_eq!(reply.request.entity, Some("Design/Payment form"));
        assert!(reply.output().contains("Place order"));
        assert!(reply.output().contains("Guest checkout test passed."));
    });
    click(cx, "agent-minimize");
    click(cx, "close-Review · Payment form");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(cx.debug_bounds("review-Design/Payment form").is_none());
    click(cx, "toggle-refresh");
    assert!(cx.debug_bounds("review-word-changes").is_some());
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
    click(cx, "approve-refresh");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        let dependencies = model.details(PAYMENT, true).depends_on;
        assert!(dependencies.iter().any(|(doc, _)| doc.name == "Cart"));
        assert!(!dependencies.iter().any(|(doc, _)| doc.name == "Orders"));
        assert!(model.details(PAYMENT, true).outdated_reason.is_none());
        assert_eq!(
            model
                .saved_value(PAYMENT, Content, "Primary action")
                .unwrap(),
            "Place order"
        );
        assert!(
            model
                .saved_value(PAYMENT, Content, "Body")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("card fields for guests")
        );
    });
}

#[gpui::test]
fn long_review_keeps_controls_visible_and_can_expand_unchanged_sections(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Refresh(Scenario::Edits));
    let approval = cx.debug_bounds("approve-refresh").unwrap();
    let page = cx.debug_bounds("review-content").unwrap();
    assert!(cx.debug_bounds("review-table").is_some());
    assert!(cx.debug_bounds("review-code").is_some());
    let fold = cx.debug_bounds("review-fold").unwrap();
    cx.simulate_event(gpui::ScrollEvent {
        position: page.center(),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), page.center().y - fold.center().y)),
        ..Default::default()
    });
    cx.run_until_parked();
    let fold = cx.debug_bounds("review-fold").unwrap();
    assert!(page.contains(&fold.center()), "{page:?} {fold:?}");
    let before = cx.debug_bounds("refresh-diff-Body").unwrap().size.height;
    click(cx, "review-fold");
    assert!(cx.debug_bounds("refresh-diff-Body").unwrap().size.height > before);
    click(cx, "toggle-Side by side");
    assert!(cx.debug_bounds("review-before").is_some());
    let expanded = cx.debug_bounds("refresh-diff-Body").unwrap().size.height;
    click(cx, "review-fold");
    assert!(cx.debug_bounds("refresh-diff-Body").unwrap().size.height < expanded);
    assert_eq!(cx.debug_bounds("approve-refresh"), Some(approval));
    click(cx, "toggle-After");
    assert!(cx.debug_bounds("review-fold").is_none());
    assert!(page.contains(&cx.debug_bounds("review-table").unwrap().center()));
}

#[gpui::test]
fn review_mode_selector_fits_the_narrowest_document(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Refresh(Scenario::Edits));
    cx.simulate_resize(size(px(440.), px(780.)));
    cx.run_until_parked();
    let page = cx.debug_bounds("review-Design/Payment form").unwrap();
    let selector = cx.debug_bounds("review-mode").unwrap();
    assert!(selector.right() <= page.right(), "{selector:?} {page:?}");
    click(cx, "toggle-After");
    assert!(cx.debug_bounds("review-preview-Status").is_some());
}

#[gpui::test]
fn review_switches_directly_between_aligned_diffs_and_previews(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Edits));
    cx.simulate_accessibility_activation();
    let selector = cx.debug_bounds("review-mode").unwrap();
    let inline_top = cx.debug_bounds("review-content").unwrap().top();
    assert!(cx.debug_bounds("review-before").is_none());
    click(cx, "toggle-Side by side");
    let check_alignment = |cx: &mut VisualTestContext| {
        let before = cx.debug_bounds("review-before").unwrap();
        let after = cx.debug_bounds("review-after").unwrap();
        let body = cx.debug_bounds("refresh-diff-Body").unwrap();
        assert!(body.contains(&before.center()) && body.contains(&after.center()));
        assert_eq!(before.top(), after.top());
        assert!(before.right() < after.left());
        for (old, new) in [
            (
                "review-code-before-TypeScript",
                "review-code-after-TypeScript",
            ),
            ("review-code-before-JSON", "review-code-after-JSON"),
        ] {
            let left = cx.debug_bounds(old).unwrap();
            let right = cx.debug_bounds(new).unwrap();
            assert_eq!(before.left(), left.left());
            assert_eq!(after.left(), right.left());
            assert_eq!(left.size, right.size);
            assert_eq!(left.top(), right.top());
        }
        assert!(cx.debug_bounds("review-table").is_some());
    };
    assert_eq!(cx.debug_bounds("review-content").unwrap().top(), inline_top);
    check_alignment(cx);
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    for label in [
        "Before · Body",
        "After · Body",
        "Before · Show the order total alongside",
        "After · Show the order total above",
        "Before · TypeScript",
        "After · TypeScript",
        "Before · Hidden",
        "After · Required",
    ] {
        assert!(labels.contains(label), "{label}");
    }
    click(cx, "toggle-Before");
    assert_eq!(cx.debug_bounds("review-mode"), Some(selector));
    assert!(cx.debug_bounds("review-code-before-TypeScript").is_none());
    assert!(cx.debug_bounds("review-preview-Status").is_some());
    click(cx, "toggle-Side by side");
    assert!(cx.debug_bounds("review-before").is_some());
    click(cx, "toggle-Inline");
    assert!(cx.debug_bounds("review-before").is_none());
    assert!(cx.debug_bounds("review-code").is_some());
    cx.simulate_keystrokes("right enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    check_alignment(cx);
    click(cx, "approve-refresh");
    payment(&screen, cx, false, true);
}

#[gpui::test]
fn code_review_compares_the_method_and_updates_its_owning_file(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Code));
    cx.simulate_accessibility_activation();
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(cx.debug_bounds("source-diff").is_some());
    assert!(cx.debug_bounds("refresh-diff-Body").is_none());
    let inline = labels(cx);
    for label in [
        go::SERVICE,
        "8 lines added, 1 removed",
        "Total: req.Cart.Total()",
        "Total: total,",
        "ctx.Err()",
    ] {
        assert!(inline.contains(label), "{label}");
    }
    assert!(!inline.contains("func NewService("));
    assert!(cx.debug_bounds("source-before-43").is_some());
    click(cx, "toggle-Side by side");
    let before = cx.debug_bounds("source-before-43").unwrap();
    let after = cx.debug_bounds("source-after-50").unwrap();
    assert!(before.right() < after.left());
    assert_eq!(before.top(), after.top());
    assert_eq!(
        cx.debug_bounds("source-before-44").unwrap().top(),
        cx.debug_bounds("source-after-51").unwrap().top()
    );
    click(cx, "toggle-Before");
    assert!(cx.debug_bounds("source-before-34").is_some());
    assert!(cx.debug_bounds("source-diff-counts").is_none());
    assert!(!labels(cx).contains("ctx.Err()"));
    click(cx, "toggle-After");
    assert!(labels(cx).contains("ctx.Err()"));
    assert!(!labels(cx).contains("Total: req.Cart.Total()"));
    let check = |cx: &VisualTestContext, approved| {
        screen.read_with(cx, |g, cx| {
            let model = g.session().inspector.read(cx);
            if approved {
                assert!(
                    model
                        .details(go::PLACE_ORDER, true)
                        .outdated_reason
                        .is_none()
                );
            }
            for (entity, field) in [(go::SERVICE, "Source"), (go::PLACE_ORDER, "Body")] {
                let value = model
                    .saved_value(entity, Content, field)
                    .unwrap()
                    .as_str()
                    .unwrap();
                assert_eq!(value.contains("order details changed"), approved);
                assert!(value.contains("s.notifier.SendReceipt(order)"));
            }
        })
    };
    check(cx, false);
    click(cx, "approve-refresh");
    check(cx, true);
    click(cx, "toggle-Before");
    assert!(!labels(cx).contains("ctx.Err()"));
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("refresh-no-edits").is_some());
}

#[gpui::test]
fn file_refresh_folds_distant_lines_and_keeps_context_when_switching(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::GoShop);
    click(cx, "toggle-refresh");
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("source-diff-counts").is_some());
    assert!(cx.debug_bounds("source-after-1").is_none());
    click(cx, "source-fold-0");
    assert!(cx.debug_bounds("source-after-1").is_some());
    click(cx, "toggle-Side by side");
    assert!(cx.debug_bounds("source-before-1").is_some());
    click(cx, "source-fold-0");
    assert!(cx.debug_bounds("source-before-1").is_none());
    click(cx, "toggle-Before");
    assert!(cx.debug_bounds("source-before-1").is_some());
    assert!(cx.debug_bounds("source-fold-0").is_none());
    click(cx, "toggle-After");
    assert!(cx.debug_bounds("source-after-1").is_some());
    click(cx, "toggle-Side by side");
    assert!(cx.debug_bounds("source-after-1").is_none());
    assert!(cx.debug_bounds("source-before-43").is_some());
    click(cx, "approve-refresh");
    screen.read_with(cx, |g, cx| {
        assert!(
            g.session()
                .inspector
                .read(cx)
                .saved_value(go::PLACE_ORDER, Content, "Body")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("order details changed")
        );
    });
}

#[gpui::test]
fn package_review_expands_entities_and_publishes_all_three_files_together(cx: &mut TestAppContext) {
    const METHOD: &str = "go-peek-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const STRUCT: &str = "go-peek-Code/shop/internal/checkout/retry.go/RetryConflict";
    const UNCHANGED: &str = "go-peek-Code/shop/internal/checkout/service.go/Request";
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Package));
    cx.simulate_accessibility_activation();
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let initial = labels(cx);
    for label in [
        "Added Go struct RetryConflict",
        "Added Go method Request.checkRetry",
        "Modified Go method Service.PlaceOrder",
        "Modified Go function guest",
        "Modified Go function testService",
        "Removed Go test TestGuestCheckout",
        "Modified Go test TestRetryDoesNotChargeTwice",
    ] {
        assert!(initial.contains(label), "{label}");
    }
    assert!(cx.debug_bounds("source-diff").is_none());
    assert!(cx.debug_bounds("go-layers").is_some());
    assert!(cx.debug_bounds(UNCHANGED).is_none());
    click(cx, "go-review-context");
    assert!(cx.debug_bounds(UNCHANGED).is_some());
    click(cx, "go-review-context");
    click(cx, "go-filter");
    cx.simulate_input("RetryConflict");
    assert!(cx.debug_bounds(METHOD).is_none());
    click(cx, STRUCT);
    assert!(labels(cx).contains("Identifies the existing order"));
    click(cx, "go-group-Code/shop/internal/checkout/retry.go");
    assert!(cx.debug_bounds(STRUCT).is_none());
    click(cx, "go-filter-clear");
    assert!(cx.debug_bounds(STRUCT).is_some());
    click(cx, METHOD);
    assert!(labels(cx).contains("req.checkRetry(saved)"));
    assert!(labels(cx).contains("Identifies the existing order"));
    click(
        cx,
        "go-logic-Code/shop/internal/checkout/service.go/Service.PlaceOrder",
    );
    assert!(!labels(cx).contains("req.checkRetry(saved)"));
    click(cx, "tab-1");
    assert!(cx.debug_bounds("structured-go").is_some());
    let structure = labels(cx);
    for signature in [
        "func guest() Request { … }",
        "func guest(email string) Request { … }",
        "func testService(gateway PaymentGateway) *Service { … }",
        "func testService() (*Service, *mockGateway) { … }",
    ] {
        assert!(structure.contains(signature), "{signature}");
    }
    assert!(!structure.contains("basket.Add"));
    assert!(
        cx.debug_bounds("go-signature-Code/shop/internal/checkout/service.go/Service.PlaceOrder-0")
            .is_none()
    );
    assert!(labels(cx).contains("Name of the changed field"));
    click(cx, "tab-checkout");
    assert!(cx.debug_bounds("go-review-context").is_none());
    click(cx, "tab-Review · checkout");
    assert!(cx.debug_bounds("structured-go").is_some());
    assert!(labels(cx).contains("Identifies the existing order"));
    assert!(!labels(cx).contains("err.(*RetryConflict)"));
    click(cx, "toggle-Side by side");
    assert!(labels(cx).contains("Identifies the existing order"));
    assert!(cx.debug_bounds("structured-go").is_some());
    let left = cx.debug_bounds("source-before-27").unwrap();
    let right = cx.debug_bounds("source-after-27").unwrap();
    assert!(left.right() < right.left());
    assert_eq!(left.top(), right.top());
    click(cx, "toggle-Inline");
    click(cx, "tab-2");
    assert!(labels(cx).contains("err.(*RetryConflict)"));
    click(cx, "tab-0");
    assert!(cx.debug_bounds("source-diff").is_none());
    let check = |cx: &VisualTestContext, approved| {
        screen.read_with(cx, |g, cx| {
            let model = g.session().inspector.read(cx);
            assert_eq!(model.catalog().path(go::RETRY).is_some(), approved);
            assert_eq!(model.catalog().path(go::GUEST_TEST).is_none(), approved);
            assert_eq!(g.sidebar.catalog.path(go::RETRY).is_some(), approved);
            assert_eq!(
                model.catalog().children(go::RETRY).count(),
                if approved { 3 } else { 0 }
            );
            for (file, needle) in [
                (go::SERVICE, "req.checkRetry(saved)"),
                (go::SERVICE_TEST, "err.(*RetryConflict)"),
                (go::SERVICE_TEST, "func guest(email string)"),
                (go::SERVICE_TEST, "func testService()"),
            ] {
                let saved = model
                    .saved_value(file, Content, "Source")
                    .unwrap()
                    .as_str()
                    .unwrap();
                assert_eq!(saved.contains(needle), approved);
            }
            let tests = model
                .saved_value(go::SERVICE_TEST, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap();
            assert_eq!(!tests.contains("func TestGuestCheckout("), approved);
            let retry = model
                .saved_value(go::RETRY_TEST, Content, "Body")
                .unwrap()
                .as_str()
                .unwrap();
            assert_eq!(
                retry.contains("order.Total != 2400 || order.Status != orders.Paid"),
                approved
            );
            for (path, count) in [
                (
                    "Code/shop/internal/checkout/service_test.go/guest",
                    usize::from(approved),
                ),
                (
                    "Code/shop/internal/checkout/service_test.go/testService",
                    usize::from(!approved),
                ),
            ] {
                assert_eq!(
                    model
                        .saved_value(path, Content, "Parameters")
                        .unwrap()
                        .as_array()
                        .unwrap()
                        .len(),
                    count
                );
            }
        });
    };
    check(cx, false);
    click(cx, "toggle-Before");
    assert!(cx.debug_bounds(STRUCT).is_none());
    assert!(
        cx.debug_bounds("go-peek-Code/shop/internal/checkout/service_test.go/TestGuestCheckout")
            .is_some()
    );
    assert!(cx.debug_bounds(UNCHANGED).is_some());
    click(cx, "toggle-After");
    assert!(cx.debug_bounds(STRUCT).is_some());
    assert!(
        cx.debug_bounds("go-peek-Code/shop/internal/checkout/service_test.go/TestGuestCheckout")
            .is_none()
    );
    click(cx, "toggle-Side by side");
    click(cx, METHOD);
    assert!(labels(cx).contains("req.checkRetry(saved)"));
    assert!(cx.debug_bounds("source-before-39").is_some());
    click(
        cx,
        "go-link-Source files-Code/shop/internal/checkout/service.go",
    );
    assert!(cx.debug_bounds("source-fold-0").is_some());
    assert!(cx.debug_bounds(METHOD).is_none());
    click(
        cx,
        "go-link-Source files-Code/shop/internal/checkout/service.go",
    );
    assert!(cx.debug_bounds(METHOD).is_some());
    click(cx, "approve-refresh");
    assert!(cx.debug_bounds("refresh-Approved").is_some());
    check(cx, true);
    assert!(catalog().path(go::RETRY).is_none());
    click(cx, "toggle-Before");
    assert!(!labels(cx).contains("err.(*RetryConflict)"));
    assert!(
        cx.debug_bounds("go-peek-Code/shop/internal/checkout/service_test.go/TestGuestCheckout")
            .is_some()
    );
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("refresh-no-edits").is_some());
    screen.update(cx, |g, cx| open_file(g, go::RETRY, cx));
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("go-declaration-Code/shop/internal/checkout/retry.go/RetryConflict")
            .is_some()
    );
}

#[gpui::test]
fn deleted_test_expands_on_the_left_and_its_original_survives_approval(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Refresh(Scenario::Package));
    cx.simulate_accessibility_activation();
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    click(cx, "go-filter");
    cx.simulate_input("TestGuestCheckout");
    click(cx, "tab-1");
    click(
        cx,
        "go-declaration-Code/shop/internal/checkout/service_test.go/TestGuestCheckout",
    );
    assert!(cx.debug_bounds("tab-TestGuestCheckout").is_some());
    click(cx, "tab-Review · checkout");
    click(cx, "toggle-Side by side");
    click(
        cx,
        "go-logic-Code/shop/internal/checkout/service_test.go/TestGuestCheckout",
    );
    let body = labels(cx);
    assert!(body.contains("Removed Go test TestGuestCheckout"));
    assert!(body.contains("order.Total != 2400"));
    assert!(cx.debug_bounds("source-before-40").is_some());
    assert!(cx.debug_bounds("source-after-40").is_none());
    click(cx, "approve-refresh");
    assert!(cx.debug_bounds("refresh-Approved").is_some());
    assert!(cx.debug_bounds("tab-TestGuestCheckout").is_none());
    click(cx, "toggle-After");
    assert!(cx.debug_bounds("go-no-matches").is_some());
    click(cx, "toggle-Before");
    assert!(
        cx.debug_bounds("go-detail-Code/shop/internal/checkout/service_test.go/TestGuestCheckout")
            .is_some()
    );
}

#[gpui::test]
fn modified_structure_keeps_descriptions_on_their_fields(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::GoShop);
    cx.simulate_accessibility_activation();
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            let request = "Code/shop/internal/checkout/service.go/Request";
            let mut fields = model.value(request, Content, "Fields").unwrap().clone();
            fields[1]["Description"] = "Receipt destination".into();
            model.change(request, Content, "Fields", fields);
            model.save(go::SERVICE);
            let source = model
                .begin_refresh(go::CHECKOUT)
                .unwrap()
                .files
                .iter()
                .find(|f| f.file == go::SERVICE)
                .unwrap()
                .text
                .replace(
                    "ID           orders.ID",
                    "Note         string\n\tID           orders.ID",
                )
                .replace("\tCart         cart.Cart\n", "");
            model.finish_refresh(
                go::CHECKOUT,
                Outcome::Success(Report {
                    edits: vec![Edit::Package(PackageEdit {
                        catalog: catalog(),
                        files: vec![FileEdit {
                            path: go::SERVICE,
                            text: Some(source),
                        }],
                    })],
                    ..Report::default()
                }),
            );
        });
        open_review(g, go::CHECKOUT, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    click(cx, "tab-1");
    let inline = labels(cx);
    assert!(inline.contains("Modified Go struct Request"));
    assert!(inline.contains("Items being purchased"));
    assert!(inline.contains("Receipt destination"));
    assert!(inline.contains("Request.Note"));
    assert!(cx.debug_bounds("structured-go").is_some());
    assert!(cx.debug_bounds("source-diff").is_none());
    click(cx, "toggle-Side by side");
    let split = labels(cx);
    assert!(split.contains("Request.Note") && split.contains("Items being purchased"));
    click(cx, "toggle-After");
    let after = labels(cx);
    assert!(!after.contains("Items being purchased"));
    assert!(after.contains("Receipt destination"));
    click(cx, "toggle-Before");
    assert!(!labels(cx).contains("Request.Note"));
}

#[gpui::test]
fn removed_struct_keeps_its_original_fields_after_approval(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::GoShop);
    cx.simulate_accessibility_activation();
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            let forward = model.begin_refresh(go::CHECKOUT).unwrap();
            let originals: Vec<_> = forward
                .files
                .iter()
                .filter(|f| matches!(f.file, go::SERVICE | go::SERVICE_TEST))
                .map(|f| FileEdit {
                    path: f.file,
                    text: Some(f.text.clone()),
                })
                .collect();
            let outcome = crate::refresh::check(forward, false);
            model.finish_refresh(go::CHECKOUT, outcome);
            model.approve_refresh(go::CHECKOUT, false);
            model.begin_refresh(go::CHECKOUT).unwrap();
            let mut files = originals;
            files.push(FileEdit {
                path: go::RETRY,
                text: None,
            });
            model.finish_refresh(
                go::CHECKOUT,
                Outcome::Success(Report {
                    edits: vec![Edit::Package(PackageEdit {
                        catalog: catalog(),
                        files,
                    })],
                    ..Report::default()
                }),
            );
        });
        open_review(g, go::CHECKOUT, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels(cx).contains("Removed Go struct RetryConflict"));
    click(cx, "tab-1");
    assert!(labels(cx).contains("Identifies the existing order"));
    click(cx, "toggle-After");
    assert!(!labels(cx).contains("Identifies the existing order"));
    click(cx, "approve-refresh");
    screen.read_with(cx, |g, cx| {
        assert!(
            g.session()
                .inspector
                .read(cx)
                .catalog()
                .path(go::RETRY)
                .is_none()
        );
    });
    click(cx, "tab-service.go");
    click(cx, "tab-Review · checkout");
    click(cx, "toggle-Before");
    assert!(labels(cx).contains("Identifies the existing order"));
}

#[gpui::test]
fn file_choices_are_independent_and_reset_restores_the_conflict(cx: &mut TestAppContext) {
    let fixture = Fixture::Refresh(Scenario::Conflict);
    let (screen, cx) = workspace(cx, fixture);
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.run_until_parked();
    let keep = "keep-disk-Code/shop/internal/checkout/service_test.go";
    let accept = "accept-refresh-Code/shop/internal/checkout/service_test.go";
    for (action, attempts) in [(keep, "i < 4"), (accept, "i < 3")] {
        assert!(
            cx.debug_bounds("conflict-Applied-Code/shop/internal/checkout/service.go")
                .is_some()
        );
        assert!(cx.debug_bounds("review-mode").is_some());
        assert!(cx.debug_bounds("source-diff").is_some());
        click(cx, "toggle-Side by side");
        let before = cx.debug_bounds("source-before-56").unwrap();
        let after = cx.debug_bounds("source-after-56").unwrap();
        assert!(before.right() < after.left());
        assert_eq!(before.top(), after.top());
        click(cx, "toggle-Before");
        assert!(cx.debug_bounds("source-before-56").is_some());
        assert!(cx.debug_bounds("source-after-56").is_none());
        click(cx, "toggle-After");
        assert!(cx.debug_bounds("source-before-56").is_none());
        assert!(cx.debug_bounds("source-after-56").is_some());
        click(cx, "toggle-Inline");
        let left = cx.debug_bounds(keep).unwrap();
        let right = cx.debug_bounds(accept).unwrap();
        assert!(left.right() < right.left());
        assert!(
            cx.debug_bounds("review-content")
                .unwrap()
                .contains(&right.center())
        );
        click(cx, action);
        assert!(cx.debug_bounds("refresh-Refresh complete").is_some());
        assert!(cx.debug_bounds(keep).is_none());
        assert!(cx.debug_bounds(accept).is_none());
        screen.read_with(cx, |g, cx| {
            let m = g.session().inspector.read(cx);
            let source = |file| {
                m.saved_value(file, Content, "Source")
                    .unwrap()
                    .as_str()
                    .unwrap()
            };
            assert!(source(go::SERVICE_TEST).contains(attempts));
            assert!(source(go::SERVICE).contains("order details changed"));
        });
        screen.update(cx, |g, cx| reset(g, fixture, cx));
        cx.run_until_parked();
    }
}

#[gpui::test]
fn a_method_conflict_compares_and_selects_the_whole_file(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Code));
    cx.simulate_accessibility_activation();
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            let source = model
                .saved_value(go::SERVICE, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap();
            let disk = format!("// Saved outside the method\n{source}");
            model.change(go::SERVICE, Content, "Source", disk.into());
            model.save(go::SERVICE);
        });
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "approve-refresh");
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(cx.debug_bounds("refresh-Conflict").is_some());
    click(cx, "toggle-Before");
    assert!(labels(cx).contains("Saved outside the method"));
    click(cx, "toggle-After");
    assert!(!labels(cx).contains("Saved outside the method"));
    assert!(labels(cx).contains("ctx.Err()"));
    click(cx, "accept-refresh-Code/shop/internal/checkout/service.go");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        let source = model
            .saved_value(go::SERVICE, Content, "Source")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(source.contains("ctx.Err()"));
        assert!(!source.contains("Saved outside the method"));
    });
}

#[gpui::test]
fn accepting_one_file_preserves_an_earlier_resolution_and_later_edits(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Package));
    cx.simulate_accessibility_activation();
    let save = |target, cx: &mut VisualTestContext| {
        screen.update(cx, |g, cx| {
            g.session().inspector.update(cx, |m, _| {
                let old = m
                    .saved_value(target, Content, "Source")
                    .unwrap()
                    .as_str()
                    .unwrap();
                let edited = format!("// Local change\n{old}");
                m.change(target, Content, "Source", edited.into());
                m.save(target);
            });
            cx.notify();
        });
        cx.run_until_parked();
    };
    save(go::SERVICE, cx);
    save(go::SERVICE_TEST, cx);
    click(cx, "approve-refresh");
    click(cx, "keep-disk-Code/shop/internal/checkout/service.go");
    assert!(cx.debug_bounds("refresh-Conflict").is_some());
    save(go::SERVICE, cx);
    click(cx, "conflict-toggle-Code/shop/internal/checkout/service.go");
    click(
        cx,
        "accept-refresh-Code/shop/internal/checkout/service_test.go",
    );
    assert!(cx.debug_bounds("refresh-Refresh complete").is_some());
    screen.read_with(cx, |g, cx| {
        let m = g.session().inspector.read(cx);
        assert!(m.catalog().path(go::GUEST_TEST).is_none());
        assert!(m.catalog().path(go::RETRY).is_some());
        let source = |file| {
            m.saved_value(file, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap()
        };
        assert!(source(go::SERVICE).starts_with("// Local change\n// Local change"));
        assert!(!source(go::SERVICE).contains("req.checkRetry"));
        assert!(source(go::SERVICE_TEST).contains("err.(*RetryConflict)"));
    });
}

#[gpui::test]
fn saved_package_conflict_keeps_the_file_and_its_declarations(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Package));
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            let tests = model
                .saved_value(go::SERVICE_TEST, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap();
            let edited = format!("// Local change\n{tests}");
            model.change(go::SERVICE_TEST, Content, "Source", edited.into());
        });
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("refresh-Approval paused").is_some());
    click(cx, "approve-refresh");
    assert!(cx.debug_bounds("refresh-Approval paused").is_some());
    click(cx, "save-file");
    click(cx, "approve-refresh");
    assert!(cx.debug_bounds("refresh-Conflict").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    click(cx, "keep-disk-Code/shop/internal/checkout/service_test.go");
    assert!(cx.debug_bounds("refresh-Refresh complete").is_some());
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(model.catalog().path(go::RETRY).is_some());
        assert!(model.catalog().path(go::GUEST_TEST).is_some());
        let tests = model
            .saved_value(go::SERVICE_TEST, Content, "Source")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(tests.starts_with("// Local change"));
        assert!(!tests.contains("err.(*RetryConflict)"));
    });
}

#[test]
fn only_a_conflict_allows_other_valid_package_files_to_be_applied() {
    for stale in [false, true] {
        let mut model = Inspector::new(catalog());
        let req = model.begin_refresh(go::CHECKOUT).unwrap();
        let Outcome::Success(mut report) = crate::refresh::check(req, false) else {
            panic!()
        };
        let Edit::Package(package) = &mut report.edits[0] else {
            panic!()
        };
        if stale {
            let tests = model
                .saved_value(go::SERVICE_TEST, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap();
            let changed = format!("// Local change\n{tests}");
            model.change(go::SERVICE_TEST, Content, "Source", changed.clone().into());
            model.save(go::SERVICE_TEST);
        } else {
            package.files.last_mut().unwrap().text = Some("func (".to_owned());
        }
        let previous = model
            .saved_value(go::SERVICE_TEST, Content, "Source")
            .unwrap()
            .clone();
        model.finish_refresh(go::CHECKOUT, Outcome::Success(report));
        model.approve_refresh(go::CHECKOUT, false);
        assert_eq!(
            model.refresh_result(go::CHECKOUT).unwrap().1.is_none(),
            stale
        );
        assert_eq!(
            model.saved_value(go::SERVICE_TEST, Content, "Source"),
            Some(&previous)
        );
        assert_eq!(
            model.changed(go::SERVICE, Content, "Source").is_some(),
            stale
        );
        assert_eq!(model.catalog().path(go::RETRY).is_some(), stale);
        assert!(model.catalog().path(go::GUEST_TEST).is_some());
    }
}

#[test]
fn invalid_code_edits_and_stale_snapshots_do_not_overwrite_source() {
    let mut model = Inspector::new(catalog());
    let original = model
        .saved_value(go::SERVICE, Content, "Source")
        .unwrap()
        .clone();
    let outcome = |text| {
        Outcome::Success(Report {
            edits: vec![Edit::Source(text)],
            ..Report::default()
        })
    };
    model.begin_refresh(go::PLACE_ORDER).unwrap();
    model.finish_refresh(go::PLACE_ORDER, outcome("func (".to_owned()));
    model.approve_refresh(go::PLACE_ORDER, false);
    assert_eq!(
        model.saved_value(go::SERVICE, Content, "Source"),
        Some(&original)
    );
    let request = model.begin_refresh(go::PLACE_ORDER).unwrap();
    assert!(request.retry_reason.is_some());
    let updated = request
        .source
        .as_ref()
        .unwrap()
        .text
        .replace("return saved, nil", "return saved, ctx.Err()");
    model.finish_refresh(go::PLACE_ORDER, outcome(updated));
    let view = model
        .catalog()
        .custom_type("Go method")
        .unwrap()
        .source
        .as_ref()
        .unwrap();
    let edited = original
        .as_str()
        .unwrap()
        .replace("// PlaceOrder reuses", "// Retrying checkout uses");
    (view.save)(&mut model, go::SERVICE, &edited).unwrap();
    model.save(go::SERVICE);
    model.approve_refresh(go::PLACE_ORDER, false);
    assert_eq!(
        model.saved_value(go::SERVICE, Content, "Source").unwrap(),
        &edited
    );
    assert!(model.refresh_result(go::PLACE_ORDER).unwrap().1.is_none());
    assert!(model.begin_refresh(go::PLACE_ORDER).is_none());
}

#[gpui::test]
fn approval_applies_the_edit_once_and_the_next_refresh_needs_no_edits(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Workspace);
    click(cx, "toggle-refresh");
    click(cx, "toggle-Right sidebar");
    click(cx, PAYMENT_COMMENTS);
    click(cx, "refresh-feedback");
    cx.simulate_input("Check guest access.");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("right-sidebar").is_none());
    show_comments(cx, PAYMENT_COMMENTS);
    click(cx, "new-comment");
    cx.simulate_input("Run the checkout test.");
    click(cx, "add-comment");
    click(cx, "start-refresh");
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(cx.debug_bounds("refresh-comment-1").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    finish(cx);
    assert!(cx.debug_bounds("refresh-Awaiting approval").is_some());
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
    assert!(cx.debug_bounds("refresh-diff-Requires sign-in").is_some());
    let original = payment(&screen, cx, true, false);
    click(cx, "approve-refresh");
    let applied = payment(&screen, cx, false, true);
    assert_ne!(original, applied);
    assert!(cx.debug_bounds("save-file").is_none());
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("refresh-no-edits").is_some());
    assert!(cx.debug_bounds("refresh-diff-Requires sign-in").is_none());
    click(cx, "approve-refresh");
    assert_eq!(payment(&screen, cx, false, true), applied);
    click(cx, "tab-Payment form");
    click(cx, "editor-Requires sign-in");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(model.value(PAYMENT, Content, SIGN_IN).unwrap(), true);
        assert_eq!(model.saved_value(PAYMENT, Content, SIGN_IN).unwrap(), false);
    });
}

#[gpui::test]
fn no_edit_review_updates_only_the_read_versions_on_its_branch(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::NoEdits));
    let before = payment(&screen, cx, false, false);
    click(cx, "close-Review · Payment form");
    click(cx, "tab-Checkout");
    click(cx, "activity-Changes");
    click(cx, "select-Payment form");
    assert!(cx.debug_bounds("refresh-no-edits").is_some());
    click(cx, "approve-refresh");
    assert_eq!(payment(&screen, cx, false, true), before);
    screen.read_with(cx, |g, cx| {
        for (branch, expected) in [(0, 0xd982), (1, 0xc4e7)] {
            let model = g.session_for(branch).inspector.read(cx);
            let details = model.details("Checkout", true);
            let (_, recorded) = details
                .used_by
                .iter()
                .find(|(doc, _)| doc.name == PAYMENT)
                .unwrap();
            assert_eq!(*recorded, expected);
        }
    });
}

#[gpui::test]
fn failed_refresh_keeps_only_outstanding_work_and_returns_to_its_branch(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Failed));
    screen.read_with(cx, |g, cx| {
        let (report, _) = g
            .session()
            .inspector
            .read(cx)
            .refresh_result(PAYMENT)
            .unwrap();
        assert!(
            report
                .checks
                .iter()
                .any(|check| matches!(check, Check::Unfinished(_)))
        );
    });
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(cx.debug_bounds("refresh-comment-1").is_none());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    click(cx, PAYMENT_COMMENTS);
    click(cx, "retry-refresh");
    assert!(cx.debug_bounds("refresh-Refreshing").is_some());
    show_comments(cx, PAYMENT_COMMENTS);
    click(cx, "tree-item-branch-saved-carts");
    finish(cx);
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    payment(&screen, cx, true, false);
    click(cx, "tree-item-update-guest-checkout-Payment form");
    assert!(cx.debug_bounds("refresh-Awaiting approval").is_some());
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
    click(cx, "approve-refresh");
    payment(&screen, cx, false, true);
}

#[gpui::test]
fn approval_rejects_the_whole_cycle_and_both_policies_retry(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Blocked));
    assert!(cx.debug_bounds("refresh-Approval blocked").is_some());
    assert!(cx.debug_bounds("refresh-warning").is_some());
    payment(&screen, cx, true, false);
    screen.read_with(cx, |g, cx| {
        let data = g.session().inspector.read(cx).details(PAYMENT, true);
        assert!(!data.depends_on.iter().any(|(doc, _)| doc.name == "Receipt"));
    });
    click(cx, "retry-refresh");
    assert!(cx.debug_bounds("refresh-Refreshing").is_some());
    finish(cx);
    click(cx, "approve-refresh");
    payment(&screen, cx, false, true);

    screen.update(cx, |g, cx| {
        reset(g, Fixture::Refresh(Scenario::Automatic), cx)
    });
    cx.run_until_parked();
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("refresh-Retrying automatically").is_some());
    assert!(cx.debug_bounds("refresh-warning").is_some());
    payment(&screen, cx, true, false);
    finish(cx);
    assert!(cx.debug_bounds("refresh-Approved automatically").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    let after = payment(&screen, cx, false, true);
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("refresh-no-edits").is_some());
    assert_eq!(payment(&screen, cx, false, true), after);
}

#[gpui::test]
fn unsaved_edits_pause_approval_and_a_saved_change_is_not_overwritten(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Edits));
    click(cx, "tab-Payment form");
    let body = cx.debug_bounds("editor-Body").unwrap();
    cx.simulate_click(body.origin + point(px(40.), px(12.)), Modifiers::none());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Submit payment");
    click(cx, "tab-Review · Payment form");
    assert!(cx.debug_bounds("refresh-Approval paused").is_some());
    click(cx, "approve-refresh");
    payment(&screen, cx, true, false);
    click(cx, "save-file");
    assert!(cx.debug_bounds("refresh-Conflict").is_some());
    assert!(cx.debug_bounds("retry-refresh").is_none());
    assert!(cx.debug_bounds("refresh-diff-Body").is_some());
    click(cx, "toggle-Side by side");
    assert!(cx.debug_bounds("review-before").is_some());
    assert!(cx.debug_bounds("review-after").is_some());
    click(cx, "keep-disk-Payment form");
    payment(&screen, cx, true, true);
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.saved_value(PAYMENT, Content, "Body").unwrap(),
            "Submit payment"
        );
    });
}

#[gpui::test]
fn keeping_disk_refreshes_again_only_if_inputs_advanced(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Refresh(Scenario::Edits));
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            model.change(PAYMENT, Content, "Body", "Pay at checkout".into());
            model.save(PAYMENT);
        });
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "approve-refresh");
    screen.update(cx, |g, cx| {
        g.session().inspector.update(cx, |model, _| {
            model.change("Checkout", Content, "Summary", "Update the total".into());
            model.save("Checkout");
            model.change(PAYMENT, Content, "Body", "Pay by card".into());
        });
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "accept-refresh-Payment form");
    assert!(cx.debug_bounds("refresh-Conflict").is_some());
    click(cx, "save-file");
    click(cx, "keep-disk-Payment form");
    assert!(cx.debug_bounds("refresh-Refreshing").is_some());
    finish(cx);
    click(cx, "approve-refresh");
    payment(&screen, cx, false, true);
    screen.read_with(cx, |g, cx| {
        let m = g.session().inspector.read(cx);
        assert_eq!(
            m.saved_value(PAYMENT, Content, "Body").unwrap(),
            "Pay by card"
        );
    });
}

#[gpui::test]
fn refresh_is_available_for_valid_collections_and_respects_read_only_files(
    cx: &mut TestAppContext,
) {
    let (screen, cx) = workspace(cx, Fixture::Inspection { failed: false });
    assert!(cx.debug_bounds("toggle-refresh").is_none());
    click(cx, "tree-item-local-main");
    assert!(cx.debug_bounds("toggle-refresh").is_none());
    screen.update(cx, |g, cx| {
        g.branch = 0;
        open_file(g, go::CONTEXT, cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("toggle-refresh").is_none());
    click(cx, "activity-Workspace");
    click(cx, "tree-item-Design/Cart drawer");
    click(cx, "toggle-refresh");
    click(cx, "start-refresh");
    assert!(cx.debug_bounds("refresh-warning").is_some());
    assert!(cx.debug_bounds("refresh-Refreshing").is_none());
    click(cx, "review-open-entity");
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("status-Fresh").is_some());
    click(cx, "toggle-refresh");
    click(cx, "show-comments-Design");
    click(cx, "refresh-feedback");
    cx.simulate_input("Check the checkout screens.");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("refresh-no-edits").is_some());
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "approve-refresh");
    assert!(cx.debug_bounds("status-Fresh").is_some());
}

#[test]
fn feedback_and_input_versions_belong_to_the_attempt_that_read_them() {
    let mut model = Inspector::new(catalog());
    model.change("Checkout", Content, "Summary", "First".into());
    model.save("Checkout");
    model.change(PAYMENT, Brief, "Intent", "First".into());
    model.save(PAYMENT);
    model.add_feedback(PAYMENT, "First request");
    let request = model.begin_refresh(PAYMENT).unwrap();
    assert_eq!(request.feedback.len(), 1);
    assert_eq!(request.feedback[0].text, "First request");
    assert!(request.dependencies.contains(&("Checkout", 0xd983)));
    assert!(model.begin_refresh(PAYMENT).is_none());
    model.add_feedback(PAYMENT, "Second request");
    model.change("Checkout", Content, "Summary", "Second".into());
    model.save("Checkout");
    model.change(PAYMENT, Brief, "Intent", "Second".into());
    model.save(PAYMENT);
    model.finish_refresh(PAYMENT, Outcome::Success(Report::default()));
    model.approve_refresh(PAYMENT, false);
    assert!(model.begin_refresh(PAYMENT).is_none());
    let revision = model.begin_revision(PAYMENT).unwrap();
    assert_eq!(revision.feedback.len(), 1);
    assert_eq!(revision.feedback[0].text, "Second request");
    assert!(revision.dependencies.contains(&("Checkout", 0xd983)));
    model.finish_refresh(PAYMENT, Outcome::Success(Report::default()));
    model.approve_refresh(PAYMENT, false);
    let details = model.details(PAYMENT, true);
    assert_eq!(
        details.outdated_reason.as_deref(),
        Some("Checkout changed from @d983 to @d984.")
    );
    let retry = model.begin_refresh(PAYMENT).unwrap();
    assert!(retry.feedback.is_empty());
    model.finish_refresh(PAYMENT, Outcome::Success(Report::default()));
    model.approve_refresh(PAYMENT, false);
    assert!(model.details(PAYMENT, true).outdated_reason.is_none());
    model.revert(PAYMENT, Brief, "Intent");
    assert!(model.details(PAYMENT, true).outdated_reason.is_some());
}

#[test]
fn payment_rules_revision_uses_the_new_button_label_only_after_approval() {
    let mut model = Inspector::new(catalog());
    let name = "Payment rules";
    model.add_feedback(name, "Use “Place order” for the payment button.");
    let request = model.begin_refresh(name).unwrap();
    let outcome = crate::refresh::current_iteration(request);
    model.finish_refresh(name, outcome);
    model.add_feedback(name, "Rename the button to “Confirm payment”.");
    let request = model.begin_revision(name).unwrap();
    let outcome = crate::refresh::check(request, false);
    model.finish_refresh(name, outcome);
    let body = |model: &Inspector| {
        model
            .saved_value(name, Content, "Body")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(body(&model).contains("Pay now"));
    model.approve_refresh(name, false);
    assert!(body(&model).contains("Confirm payment"));
}

#[test]
fn invalid_proposal_leaves_all_fields_and_versions_untouched() {
    let mut model = Inspector::new(catalog());
    assert!(model.begin_refresh(go::CONTEXT).is_none());
    assert!(model.begin_refresh("Cart drawer").is_none());
    model.begin_refresh(PAYMENT).unwrap();
    model.finish_refresh(
        PAYMENT,
        Outcome::Success(Report {
            edits: vec![
                Edit::Content(SIGN_IN, false.into()),
                Edit::Content("Status", "Published".into()),
            ],
            ..Report::default()
        }),
    );
    model.approve_refresh(PAYMENT, false);
    assert_eq!(model.value(PAYMENT, Content, SIGN_IN).unwrap(), true);
    assert!(model.details(PAYMENT, true).outdated_reason.is_some());
    assert_eq!(model.begin_refresh(PAYMENT).unwrap().attempt, 2);
}

fn select_text(cx: &mut VisualTestContext, selector: &'static str, width: f32) {
    use gpui::MouseButton::Left;
    let bounds = cx.debug_bounds(selector).expect(selector);
    let from = bounds.origin + point(px(1.), px(9.));
    let to = from + point(px(width), px(0.));
    cx.simulate_mouse_down(from, Left, Modifiers::none());
    cx.simulate_mouse_move(to, Left, Modifiers::none());
    cx.simulate_mouse_up(to, Left, Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("comment-selection").is_some(), "{selector}");
    click(cx, "comment-selection");
    let popup = cx.debug_bounds("comment-popup").unwrap();
    let main = cx
        .debug_bounds("entity-selection")
        .or_else(|| cx.debug_bounds("review-selection"))
        .or_else(|| cx.debug_bounds("propagation-page"))
        .unwrap();
    assert!(main.contains(&popup.origin) && main.contains(&popup.bottom_right()));
    assert!(popup.contains(&cx.debug_bounds("refresh-feedback").unwrap().center()));
    assert!(cx.debug_bounds("comment-selection").is_none());
}

#[gpui::test]
fn narrow_entity_and_refresh_comment_popups_stay_inside_the_document(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Refresh(Scenario::Comments));
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.run_until_parked();
    for selector in ["entity-selection", "review-selection"] {
        if selector == "review-selection" {
            click(cx, "toggle-refresh");
        }
        let page = cx.debug_bounds(selector).unwrap();
        assert!(cx.debug_bounds("right-sidebar").is_some());
        show_comments(cx, PAYMENT_COMMENTS);
        let panel = cx.debug_bounds("comments-panel").unwrap();
        assert!(
            page.contains(&panel.origin) && page.contains(&panel.bottom_right()),
            "{page:?} {panel:?}"
        );
        click(cx, "new-comment");
        let editor = cx.debug_bounds("comment-popup").unwrap();
        assert!(
            page.contains(&editor.origin) && page.contains(&editor.bottom_right()),
            "{page:?} {editor:?}"
        );
        click(cx, "cancel-comment");
    }
}

#[gpui::test]
fn entity_comments_are_shared_with_refresh_without_changing_the_sidebar(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Workspace);
    cx.simulate_accessibility_activation();
    let sidebar = cx.debug_bounds("right-sidebar").unwrap();
    let page = cx.debug_bounds("entity-Design/Payment form").unwrap();
    let button = cx.debug_bounds(PAYMENT_COMMENTS).unwrap();
    assert!(page.contains(&button.center()));
    assert!(cx.debug_bounds("sidebar-comments").is_none());
    click(cx, PAYMENT_COMMENTS);
    let editor = cx.debug_bounds("comment-popup").unwrap();
    assert!(editor.top() >= button.bottom());
    assert!(page.contains(&editor.center()));
    cx.simulate_input("Check the guest checkout steps.");
    click(cx, "add-comment");
    show_comments(cx, PAYMENT_COMMENTS);
    assert_eq!(cx.debug_bounds("right-sidebar"), Some(sidebar));
    assert!(cx.debug_bounds("comment-excerpt").is_none());
    click(cx, PAYMENT_COMMENTS);
    click(cx, "toggle-refresh");
    show_comments(cx, PAYMENT_COMMENTS);
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Check the guest checkout steps."));
    click(cx, "remove-comment-0");
    click(cx, "tab-Payment form");
    click(cx, PAYMENT_COMMENTS);
    assert!(cx.debug_bounds("add-comment").is_some());
    assert!(cx.debug_bounds("comments-panel").is_none());
}

#[gpui::test]
fn comment_on_entity_and_revise_a_selection_without_approving(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::Workspace);
    cx.simulate_accessibility_activation();
    select_text(cx, "editor-Body", 100.);
    cx.simulate_input("Check guest access.");
    click(cx, "add-comment");
    assert!(cx.debug_bounds("refresh-feedback").is_none());
    show_comments(cx, PAYMENT_COMMENTS);
    screen.read_with(cx, |g, cx| {
        assert_eq!(
            g.session()
                .inspector
                .read(cx)
                .value(PAYMENT, Content, SIGN_IN)
                .unwrap(),
            true
        );
    });
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels(cx).contains("Show the order"));
    click(cx, PAYMENT_COMMENTS);
    click(cx, "toggle-refresh");
    click(cx, "start-refresh");
    finish(cx);
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
    select_text(cx, "review-word-changes", 94.);
    cx.simulate_input("Use “Confirm payment” for the button.");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("request-revisions").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    let word = cx.debug_bounds("review-word-changes").unwrap().origin + point(px(34.), px(9.));
    cx.simulate_click(word, Modifiers::none());
    assert!(cx.debug_bounds("save-comment").is_some());
    click(cx, "cancel-comment");
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(labels(cx).contains("Revision 1"));
    click(cx, PAYMENT_COMMENTS);
    click(cx, "request-revisions");
    assert!(cx.debug_bounds("refresh-Refreshing").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    finish(cx);
    assert!(labels(cx).contains("Revision 2 of 2"));
    assert!(labels(cx).contains("Confirm payment"));
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
    payment(&screen, cx, true, false);
    click(cx, "revision-picker");
    click(cx, "menu-0-row-1");
    assert!(cx.debug_bounds("approve-refresh").is_none());
    assert!(cx.debug_bounds(PAYMENT_COMMENTS).is_none());
    assert!(!labels(cx).contains("Confirm payment"));
    click(cx, "revision-picker");
    click(cx, "menu-0-row-0");
    click(cx, "approve-refresh");
    payment(&screen, cx, false, true);
    screen.read_with(cx, |g, cx| {
        assert_eq!(
            g.session()
                .inspector
                .read(cx)
                .saved_value(PAYMENT, Content, "Primary action")
                .unwrap(),
            "Confirm payment"
        );
    });
}

#[gpui::test]
fn edit_a_highlight_and_remove_it_from_the_entity_comments_popover(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Workspace);
    cx.simulate_accessibility_activation();
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    click(cx, "toggle-Right sidebar");
    select_text(cx, "editor-Body", 100.);
    cx.simulate_input("   ");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("comment-popup").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("comment-popup").is_none());
    assert!(cx.debug_bounds("right-sidebar").is_none());
    select_text(cx, "editor-Body", 100.);
    cx.simulate_input("Check guest access.");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("right-sidebar").is_none());
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(cx.debug_bounds("comment-excerpt").is_some());
    click(cx, PAYMENT_COMMENTS);

    let body = cx.debug_bounds("editor-Body").unwrap();
    let word = body.origin + point(px(34.), px(9.));
    cx.simulate_mouse_move(word, None, Modifiers::none());
    let icon = cx.debug_bounds("comment-hover").unwrap();
    assert!(icon.bottom() < word.y);
    cx.simulate_mouse_move(icon.center(), None, Modifiers::none());
    click(cx, "comment-hover");
    assert!(cx.debug_bounds("save-comment").is_some());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Let guests pay.");
    click(cx, "save-comment");
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(labels(cx).contains("Let guests pay."));
    assert!(!labels(cx).contains("Check guest access."));
    assert!(cx.debug_bounds("refresh-comment-1").is_none());
    click(cx, PAYMENT_COMMENTS);
    cx.simulate_click(word, Modifiers::none());
    assert!(cx.debug_bounds("save-comment").is_some());
    cx.simulate_input("Cancelled edit");
    click(cx, "cancel-comment");
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(!labels(cx).contains("Cancelled edit"));
    click(cx, "edit-comment-0");
    assert!(cx.debug_bounds("save-comment").is_some());
    click(cx, "cancel-comment");
    show_comments(cx, PAYMENT_COMMENTS);
    click(cx, "remove-comment-0");
    assert!(cx.debug_bounds("comments-panel").is_none());
    assert!(cx.debug_bounds("right-sidebar").is_none());
    cx.simulate_mouse_move(word, None, Modifiers::none());
    assert!(cx.debug_bounds("comment-hover").is_none());
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
}

#[gpui::test]
fn a_code_selection_can_be_removed_before_requesting_revisions(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Refresh(Scenario::Code));
    click(cx, "toggle-Side by side");
    select_text(cx, "source-after-50", 102.);
    cx.simulate_input("Check the total before submitting.");
    click(cx, "add-comment");
    assert!(cx.debug_bounds("request-revisions").is_some());
    show_comments(
        cx,
        "show-comments-Code/shop/internal/checkout/service.go/Service.PlaceOrder",
    );
    click(cx, "edit-comment-0");
    assert!(cx.debug_bounds("comments-panel").is_none());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    click(cx, "remove-comment");
    assert!(cx.debug_bounds("approve-refresh").is_some());
    assert!(cx.debug_bounds("request-revisions").is_none());
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
}

#[gpui::test]
fn edits_and_removals_during_refresh_do_not_change_its_snapshot(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Refresh(Scenario::Feedback));
    cx.simulate_accessibility_activation();
    click(cx, "start-refresh");
    show_comments(cx, PAYMENT_COMMENTS);
    click(cx, "remove-comment-0");
    click(cx, "edit-comment-0");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Use “Confirm payment” instead.");
    click(cx, "save-comment");
    finish(cx);
    let labels =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels(cx).contains("Place order"));
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(labels(cx).contains("Use “Confirm payment” instead."));
    assert!(cx.debug_bounds("refresh-comment-1").is_none());
    click(cx, PAYMENT_COMMENTS);
    click(cx, "request-revisions");
    finish(cx);
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
    click(cx, "toggle-After");
    assert!(labels(cx).contains("Primary action · Confirm payment"));
}

#[gpui::test]
fn dragging_across_a_linked_row_selects_text_without_opening_it(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Workspace);
    let cell = "table-cell-Design/Payment form/Card selector-Intent";
    let from = cx.debug_bounds(cell).unwrap().origin + point(px(9.), px(13.));
    let to = from + point(px(65.), px(0.));
    cx.simulate_mouse_down(from, gpui::MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, gpui::MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds(cell).is_some());
    click(cx, "comment-selection");
    cx.simulate_input("Mention the default card.");
    click(cx, "add-comment");
    show_comments(cx, PAYMENT_COMMENTS);
    click(cx, PAYMENT_COMMENTS);
    click(cx, cell);
    assert!(cx.debug_bounds(cell).is_none());
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
}

#[gpui::test]
fn comment_on_an_inline_proposal_and_revise_it_in_propagation(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::CurrentIteration);
    cx.simulate_accessibility_activation();
    click(cx, "propagation-toggle-Payment rules");
    click(cx, "propagation-toggle-Payment form");
    let page = cx.debug_bounds("propagation-page").unwrap();
    select_text(cx, "review-word-changes", 94.);
    cx.simulate_input("Use “Confirm payment” for the button.");
    click(cx, "add-comment");
    assert!(cx.debug_bounds("request-revisions").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    assert!(cx.debug_bounds("approve-all-changes").is_none());
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(cx.debug_bounds("right-sidebar").is_none());
    assert_eq!(cx.debug_bounds("propagation-page"), Some(page));
    let panel = cx.debug_bounds("comments-panel").unwrap();
    assert!(panel.contains(&cx.debug_bounds("comment-excerpt").unwrap().center()));
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Revision 10"));
    assert!(labels.contains("Show 1 comment for Payment form"));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("comments-panel").is_none());
    click(cx, "propagation-open-Payment form");
    show_comments(cx, PAYMENT_COMMENTS);
    assert!(cx.debug_bounds("comment-excerpt").is_some());
    click(cx, PAYMENT_COMMENTS);
    click(cx, "revision-picker");
    click(cx, "menu-0-row-1");
    assert!(cx.debug_bounds(PAYMENT_COMMENTS).is_none());
    click(cx, "tab-Propagation");
    click(cx, "request-revisions");
    show_comments(cx, PAYMENT_COMMENTS);
    finish(cx);
    assert!(cx.debug_bounds("comments-panel").is_none());
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
    assert!(cx.debug_bounds("approve-all-changes").is_some());
    assert!(
        cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("Confirm payment")
    );
    payment(&screen, cx, true, false);
}

#[gpui::test]
fn propagation_comment_popovers_are_scoped_to_each_collapsed_entity(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::CurrentIteration);
    cx.simulate_accessibility_activation();
    click(cx, "collapse-all");
    click(cx, "show-comments-Payment rules");
    cx.simulate_input("Explain the retry limit.");
    click(cx, "add-comment");
    assert!(
        cx.debug_bounds("propagation-inline-Payment rules")
            .is_none()
    );
    click(cx, "show-comments-Delivery area");
    cx.simulate_input("Check pickup times.");
    click(cx, "add-comment");
    show_comments(cx, "show-comments-Delivery area");
    click(cx, "edit-comment-0");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Check weekend pickup.");
    click(cx, "save-comment");
    show_comments(cx, "show-comments-Delivery area");
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Check weekend pickup."));
    assert!(!labels.contains("Explain the retry limit."));
    click(cx, "remove-comment-0");
    assert!(cx.debug_bounds("comments-panel").is_none());
    assert!(cx.debug_bounds("approve-all-changes").is_none());
    show_comments(cx, "show-comments-Payment rules");
    assert!(
        cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("Explain the retry limit.")
    );
    click(cx, "remove-comment-0");
    assert!(cx.debug_bounds("approve-all-changes").is_some());
    click(cx, "group-Iteration 1");
    click(cx, "propagation-toggle-Checkout");
    assert!(cx.debug_bounds("sidebar-comments").is_none());
    assert!(cx.debug_bounds("show-comments-Checkout").is_none());
}

#[gpui::test]
fn revising_one_proposal_keeps_the_current_iteration_pending(cx: &mut TestAppContext) {
    let (screen, cx) = workspace(cx, Fixture::CurrentIteration);
    cx.simulate_accessibility_activation();
    click(cx, "propagation-open-Payment form");
    select_text(cx, "review-word-changes", 94.);
    cx.simulate_input("Use “Confirm payment” for the button.");
    click(cx, "add-comment");
    assert!(cx.debug_bounds("approve-refresh").is_none());
    click(cx, "tab-Propagation");
    assert!(cx.debug_bounds("approve-all-changes").is_none());
    assert!(cx.debug_bounds("approve-iteration").is_none());
    click(cx, "propagation-open-Payment form");
    click(cx, "request-revisions");
    finish(cx);
    let labels = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(labels.contains("Revision 11 of 11"));
    assert!(labels.contains("Confirm payment"));
    payment(&screen, cx, true, false);
    click(cx, "tab-Propagation");
    assert!(cx.debug_bounds("approve-all-changes").is_some());
    assert!(cx.debug_bounds("propagation-open-Payment form").is_some());
}

#[gpui::test]
fn select_text_with_the_keyboard_and_cancel_without_changing_the_entity(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx, Fixture::Workspace);
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a");
    click(cx, "comment-selection");
    assert!(cx.debug_bounds("comment-popup").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("refresh-comment-0").is_none());
}
