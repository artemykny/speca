use crate::tests::{click, focus_story};
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn saving_the_draft_changes_the_comparison_and_each_choice_keeps_its_label(
    cx: &mut TestAppContext,
) {
    let (_, cx) = crate::tests::open_case(cx, super::CONFLICT.name, None);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let labels = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
    };
    click(cx, "save-file");
    assert!(cx.debug_bounds("refresh-Approval paused").is_some());
    assert!(cx.debug_bounds("approve-refresh").is_none());
    assert!(labels(cx).contains("Before · Pay now"));

    click(cx, "Save file");
    assert!(cx.debug_bounds("save-file").is_none());
    assert!(labels(cx).contains("Before · Place order"));
    assert!(labels(cx).contains("After · Pay as guest"));
    for (action, choice, status, value) in [
        (
            "keep-disk-Payment form",
            "Keep disk",
            "refresh-Kept disk version",
            "Place order",
        ),
        (
            "accept-refresh-Payment form",
            "Accept refresh",
            "refresh-Accepted refresh",
            "Pay as guest",
        ),
    ] {
        click(cx, action);
        assert!(cx.debug_bounds("refresh-Conflict").is_some());
        click(cx, choice);
        assert!(cx.debug_bounds(status).is_some());
        assert!(labels(cx).contains(&format!("Primary action · {value}")));
        assert!(cx.debug_bounds("scenario-end").is_some());
        click(cx, "scenario-back");
    }

    click(cx, "Checkout changes");
    click(cx, "Keep disk");
    assert!(cx.debug_bounds("refresh-Refreshing").is_some());
    assert!(cx.debug_bounds("refresh-diff-Primary action").is_none());
    click(cx, "Checks pass");
    assert!(cx.debug_bounds("refresh-Approved automatically").is_some());
    assert!(cx.debug_bounds("refresh-no-edits").is_some());
}

#[gpui::test]
fn review_keeps_its_toolbar_and_replaces_only_the_header_and_edits(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::REVIEW.name);
    cx.simulate_resize(size(px(1040.), px(780.)));
    cx.run_until_parked();
    let header = cx.debug_bounds("review-header").unwrap();
    let body = cx.debug_bounds("refresh-diff-Body").unwrap();
    let toolbar = cx.debug_bounds("review-mode").unwrap();
    for action in [
        "approve-refresh",
        "review-open-entity",
        "toggle-Side by side",
    ] {
        click(cx, action);
        assert!(cx.debug_bounds("refresh-Awaiting approval").is_some());
        assert_eq!(cx.debug_bounds("refresh-diff-Body"), Some(body));
        assert!(cx.debug_bounds("review-before").is_none());
    }
    click(cx, "toggle-Structure");
    assert!(cx.debug_bounds("review-header").is_none());
    assert!(cx.debug_bounds("refresh-diff-Body").is_none());
    for (slot, content) in [
        ("slot-Review header", header),
        ("slot-Proposed edits", body),
        ("review-mode", toolbar),
    ] {
        let bounds = cx.debug_bounds(slot).expect(slot);
        assert_eq!(bounds.left(), content.left());
        assert_eq!(bounds.right(), content.right());
        assert!(bounds.size.height > px(0.));
    }
    click(cx, "toggle-Composed");
    assert_eq!(cx.debug_bounds("refresh-diff-Body"), Some(body));
}

#[gpui::test]
fn iteration_error_and_change_details_are_independent(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, super::PROPAGATION.name);
    gallery.update(cx, |g, cx| g.set_story(&super::PROPAGATION, 1, cx));
    cx.run_until_parked();
    for action in [
        "approve-all-changes",
        "collapse-all",
        "propagation-open-Payment form",
    ] {
        click(cx, action);
        assert!(cx.debug_bounds("iteration-approval-error").is_some());
        assert!(cx.debug_bounds("refresh-diff-Body").is_some());
    }
    let toolbar = cx.debug_bounds("propagation-header").unwrap();
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("propagation-header"), Some(toolbar));
    assert!(cx.debug_bounds("iteration-approval-error").is_some());
    assert!(cx.debug_bounds("slot-Changes").is_some());
    assert!(cx.debug_bounds("slot-Proposed edits").is_none());
    assert!(cx.debug_bounds("propagation-result-Payment form").is_none());

    gallery.update(cx, |g, cx| g.set_story(&super::CHANGE_ROW, 1, cx));
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("propagation-unchanged-Payment form")
            .is_some()
    );
    assert!(cx.debug_bounds("slot-Summary").is_some());
    assert!(cx.debug_bounds("propagation-header").is_none());
}

#[gpui::test]
fn failure_and_conflict_controls_do_not_start_a_refresh(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, super::HEADER.name);
    for (case, status, action) in [
        (2, "refresh-Refresh failed", "retry-refresh"),
        (3, "refresh-Approval blocked", "retry-refresh"),
        (4, "refresh-Conflict", "keep-disk-Payment form"),
    ] {
        gallery.update(cx, |g, cx| g.set_story(&super::HEADER, case, cx));
        cx.run_until_parked();
        let initial = cx.debug_bounds(status).expect(status);
        assert_eq!(cx.debug_bounds("refresh-warning").is_some(), case != 2);
        click(cx, action);
        assert_eq!(cx.debug_bounds(status), Some(initial));
    }
}

#[gpui::test]
fn changes_and_comments_open_in_the_selected_state(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, super::EDITS.name);
    for (story, case, selector) in [
        (&super::EDITS, 1, "review-before"),
        (&super::EDITS, 2, "review-preview-Body"),
        (&super::EDITS, 3, "refresh-no-edits"),
        (&super::SOURCE, 0, "source-diff-counts"),
        (&super::COMMENTS, 0, "comments-panel"),
        (&super::COMMENTS, 1, "add-comment"),
        (&super::COMMENTS, 2, "save-comment"),
    ] {
        gallery.update(cx, |g, cx| g.set_story(story, case, cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    click(cx, "save-comment");
    assert!(cx.debug_bounds("comment-popup").is_some());
    assert!(cx.debug_bounds("comment-excerpt").is_some());

    gallery.update(cx, |g, cx| {
        g.preview_size = size(Some(px(280.)), Some(px(140.)));
        cx.notify();
    });
    cx.run_until_parked();
    let stage = cx.debug_bounds("story-stage").unwrap();
    let popup = cx.debug_bounds("comment-popup").unwrap();
    assert!(popup.top() >= stage.top());
    assert!(popup.left() >= stage.left() && popup.right() <= stage.right());
}

#[gpui::test]
fn feedback_stays_on_the_diff_and_comments_open_below_the_counter(cx: &mut TestAppContext) {
    let (_, cx) = crate::tests::open_case(cx, super::SCENARIO.name, Some("Feedback added"));
    for width in [1160., 820.] {
        cx.simulate_resize(size(px(width), px(780.)));
        cx.run_until_parked();
        let regions = [
            "review-content",
            "refresh-diff-Primary action",
            "show-comments-Payment form",
        ];
        let initial = regions.map(|key| cx.debug_bounds(key).expect(key));
        assert!(cx.debug_bounds("comments-panel").is_none());
        assert!(cx.debug_bounds("request-revisions").is_some());
        click(cx, "Show comments");
        let counter = cx.debug_bounds("show-comments-Payment form").unwrap();
        let list = cx.debug_bounds("comments-panel").unwrap();
        let stage = cx.debug_bounds("story-stage").unwrap();
        assert!(
            list.top() >= counter.bottom() && list.top() < counter.bottom() + px(12.),
            "{list:?} {counter:?}"
        );
        assert!(list.left() <= counter.center().x && list.right() >= counter.center().x);
        assert!(
            stage.contains(&list.origin) && stage.contains(&list.bottom_right()),
            "{stage:?} {list:?}"
        );
        assert!(cx.debug_bounds("comment-excerpt").is_some());
        assert!(cx.debug_bounds("refresh-comment-0").is_some());
        assert_eq!(regions.map(|key| cx.debug_bounds(key).expect(key)), initial);
        click(cx, "Close comments");
        assert!(cx.debug_bounds("comments-panel").is_none());
    }
}

#[gpui::test]
fn automatic_and_blocked_approvals_stay_on_the_review_page(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::SCENARIO.name);
    for (action, expected) in [
        ("Act independently", "start-refresh"),
        ("Start refresh", "refresh-Approved automatically"),
        ("scenario-restart", "start-refresh"),
        ("Start refresh", "refresh-Refreshing"),
        ("Edits proposed", "approve-refresh"),
        ("Approval blocked", "refresh-warning"),
        ("Retry refresh", "refresh-Refreshing"),
    ] {
        click(cx, action);
        assert!(cx.debug_bounds(expected).is_some(), "{action}");
        assert!(cx.debug_bounds("review-content").is_some());
    }
}

#[gpui::test]
fn receipt_stays_in_the_iteration_from_first_warning_to_approval(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::PROPAGATE.name);
    for (action, expected) in [
        (None, "propagation-source-Receipt-Payment form"),
        (Some("Start propagation"), "propagation-result-Receipt"),
        (Some("Review Receipt"), "refresh-diff-Body"),
        (Some("Approve edits"), "review-preview-Body"),
    ] {
        if let Some(action) = action {
            click(cx, action);
        }
        assert!(cx.debug_bounds(expected).is_some(), "{expected}");
        assert!(cx.debug_bounds("propagation-page").is_some());
        assert!(cx.debug_bounds("sidebar-Changes").is_none());
    }
}
