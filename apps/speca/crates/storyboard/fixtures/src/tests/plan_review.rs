use super::{click, open, reset};
use crate::examples::{IACGENIE, RPMGUARD, View};
use gpui::{Pixels, TestAppContext, VisualTestContext, px, size};

fn scroll(cx: &mut VisualTestContext, dy: Pixels) {
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    cx.simulate_event(gpui::ScrollEvent {
        position: viewport.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), dy)),
        ..Default::default()
    });
}

#[gpui::test]
fn scrolling_a_long_diff_only_renders_visible_lines(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, IACGENIE);
    let diff = "plan-diff-frontend/store/useAppStore.ts";
    let first = "plan-line-frontend/store/useAppStore.ts-0";
    let second = "plan-line-frontend/store/useAppStore.ts-1";
    let later = "plan-line-frontend/store/useAppStore.ts-40";
    for (width, wraps) in [(360., true), (1040., false)] {
        cx.simulate_resize(size(px(width), px(420.)));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        let viewport = cx.debug_bounds("plan-scroll").unwrap();
        cx.simulate_mouse_move(viewport.center(), None, gpui::Modifiers::none());
        let file = cx.debug_bounds(diff).unwrap();
        scroll(cx, viewport.top() - file.top());
        let start = cx.debug_bounds(first).unwrap();
        let next = cx.debug_bounds(second).unwrap();
        assert_eq!(start.size.height > next.size.height, wraps);
        assert_eq!(start.bottom(), next.top());
        assert!(cx.debug_bounds(later).is_none());
        assert!(cx.debug_bounds("plan-narration-0").is_none());

        scroll(cx, viewport.top() - next.top() + px(1.));
        assert_eq!(
            cx.debug_bounds(first).unwrap().bottom(),
            viewport.top() + px(1.)
        );
        scroll(cx, px(-1.));
        assert!(cx.debug_bounds(first).is_none());
        assert_eq!(cx.debug_bounds(second).unwrap().top(), viewport.top());
        assert_eq!(cx.debug_bounds(diff).unwrap().size, file.size);
        scroll(cx, next.top() - viewport.top());
        assert_eq!(cx.debug_bounds(first).unwrap(), start);
        scroll(cx, -(file.size.height * 0.3).round());
        assert!(cx.debug_bounds(later).unwrap().intersects(&viewport));
        assert!(cx.debug_bounds(first).is_none());
    }
}

#[gpui::test]
fn questions_and_outline_links_stay_accessible_while_scrolling(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, RPMGUARD);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    for _ in 0..2 {
        scroll(cx, px(-8.));
    }
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains("Overview"));
    assert!(tree.contains("Open question"));
    let question = &crate::plans::RPMGUARD.sections[1].questions[0];
    assert!(tree.contains(question.text));
    assert!(tree.contains("Write an answer"));
    assert!(!tree.contains("Submit answer"));
    for answer in question.choices {
        assert!(tree.contains(answer.title));
        assert!(tree.contains(answer.text));
    }
}

#[gpui::test]
fn inline_answer_can_be_written_edited_or_replaced_with_a_suggestion(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, RPMGUARD);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let input = "plan-input-report-scope";
    let submit = "plan-submit-report-scope";
    let answer = "plan-answer-report-scope";
    let edit = "plan-edit-report-scope";
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    click(cx, "plan-jump-question-report-scope");
    let write = "plan-write-report-scope";
    assert!(cx.debug_bounds(input).is_none());
    assert!(cx.debug_bounds(submit).is_none());
    click(cx, write);
    assert!(cx.debug_bounds(write).is_none());
    assert!(viewport.contains(&cx.debug_bounds(input).unwrap().center()));
    let opened = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let question = &crate::plans::RPMGUARD.sections[1].questions[0];
    assert!(opened.contains(&format!("Answer to {}", question.text)));
    assert!(opened.contains("Submit answer"));
    cx.simulate_input("   ");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds(answer).is_none());
    cx.simulate_input("Only failures.");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("Include a count.");
    assert!(cx.debug_bounds("plan-choice-report-scope-0").is_some());
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds(input).is_none());
    assert!(cx.debug_bounds(answer).is_some());
    let saved = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(saved.contains("Only failures.\\nInclude a count."));
    assert!(!saved.contains("Reopen"));
    click(cx, edit);
    assert!(cx.debug_bounds("plan-cancel-report-scope").is_some());
    assert!(cx.debug_bounds("plan-choice-report-scope-0").is_some());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("All packages.");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds(input).is_none());
    let after_cancel = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(after_cancel.contains("Only failures.\\nInclude a count."));
    click(cx, edit);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("All packages.");
    click(cx, submit);
    let updated = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(updated.contains("All packages."));
    click(cx, edit);
    assert!(cx.debug_bounds(input).is_some());
    assert!(cx.debug_bounds("plan-choice-report-scope-1").is_some());
    assert!(cx.debug_bounds(answer).is_none());
    let editing = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(editing.contains("All packages."));
    click(cx, "plan-choice-report-scope-1");
    assert!(cx.debug_bounds(answer).is_some());
    assert!(cx.debug_bounds(input).is_none());
    let replaced = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(replaced.contains(question.choices[1].title));
    assert!(replaced.contains(question.choices[1].text));
    assert!(!replaced.contains(question.choices[0].title));
    assert!(!replaced.contains("All packages."));
    screen.update(cx, |g, cx| reset(g, RPMGUARD, cx));
    cx.run_until_parked();
    let fresh = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(!fresh.contains("All packages."));
    assert!(cx.debug_bounds(write).is_some());
    assert!(cx.debug_bounds(input).is_none());
}

#[gpui::test]
fn leaving_the_custom_field_keeps_the_draft_and_suggestions_available(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, RPMGUARD);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    click(cx, "plan-jump-question-report-scope");
    let input = "plan-input-report-scope";
    let suggestion = "plan-choice-report-scope-0";
    let initial = cx.debug_bounds(suggestion).unwrap();
    let write = "plan-write-report-scope";
    click(cx, write);
    click(cx, "plan-cancel-report-scope");
    assert!(cx.debug_bounds(input).is_none());
    click(cx, write);
    cx.simulate_input("Include a breakdown by repository.");
    cx.simulate_keystrokes("escape");
    let draft = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(draft.contains("Include a breakdown by repository."));
    assert_eq!(cx.debug_bounds(suggestion), Some(initial));
    assert!(cx.debug_bounds(input).is_some());
    click(cx, suggestion);
    assert!(cx.debug_bounds("plan-answer-report-scope").is_some());
    assert!(cx.debug_bounds(input).is_none());
    click(cx, "plan-edit-report-scope");
    assert!(cx.debug_bounds(input).is_none());
    assert!(cx.debug_bounds("plan-selected-report-scope-0").is_some());
    click(cx, write);
    assert!(cx.debug_bounds(input).is_some());
    assert!(cx.debug_bounds("plan-selected-report-scope-0").is_none());
    let fresh = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(!fresh.contains("Include a breakdown by repository."));
}

#[gpui::test]
fn editing_distinguishes_a_selected_suggestion_from_identical_custom_text(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, RPMGUARD);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    click(cx, "plan-jump-question-report-scope");
    let edit = "plan-edit-report-scope";
    let input = "plan-input-report-scope";
    let write = "plan-write-report-scope";
    let first = "plan-selected-report-scope-0";
    let second = "plan-selected-report-scope-1";
    click(cx, "plan-choice-report-scope-1");
    click(cx, edit);
    assert!(cx.debug_bounds(first).is_none());
    assert!(cx.debug_bounds(second).is_some());
    assert!(cx.debug_bounds(write).is_some());
    assert!(cx.debug_bounds(input).is_none());
    assert!(cx.debug_bounds("plan-submit-report-scope").is_none());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("plan-answer-report-scope").is_some());
    click(cx, edit);
    click(cx, "plan-choice-report-scope-0");
    click(cx, edit);
    assert!(cx.debug_bounds(first).is_some());
    assert!(cx.debug_bounds(second).is_none());
    click(cx, write);
    click(cx, "plan-cancel-report-scope");
    click(cx, edit);
    assert!(cx.debug_bounds(first).is_some());
    click(cx, write);
    let suggestion = &crate::plans::RPMGUARD.sections[1].questions[0].choices[0];
    cx.simulate_input(suggestion.text);
    cx.simulate_keystrokes("enter");
    let saved = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(saved.contains(suggestion.text));
    assert!(!saved.contains(suggestion.title));
    click(cx, edit);
    assert!(cx.debug_bounds(input).is_some());
    assert!(cx.debug_bounds(first).is_none());
    assert!(cx.debug_bounds(second).is_none());
}

#[gpui::test]
fn two_open_editors_keep_their_own_input_and_focus(cx: &mut TestAppContext) {
    let (_, cx) = open(
        cx,
        View::PlanReview {
            plan: crate::plans::SAVE_CART,
            expanded: true,
        },
    );
    cx.simulate_resize(size(px(1040.), px(670.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    click(cx, "plan-write-guest-cart");
    cx.simulate_input("For one day.");
    click(cx, "plan-jump-question-restore-cart");
    click(cx, "plan-write-restore-cart");
    cx.simulate_input("Ask each time.");
    click(cx, "plan-jump-question-guest-cart");
    click(cx, "plan-input-guest-cart");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("For one week.");
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("plan-answer-guest-cart").is_some());
    assert!(cx.debug_bounds("plan-input-restore-cart").is_some());
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains("For one week.") && tree.contains("Ask each time."));
    assert!(!tree.contains("For one day."));
}

#[gpui::test]
fn plan_answers_follow_the_branch_and_update_pending_counts(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(1350.), px(800.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    click(cx, "tree-item-update-saved-carts-Save a cart");
    click(cx, "plan-choice-guest-cart-0");
    assert!(cx.debug_bounds("plan-answer-guest-cart").is_some());
    let pending = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(pending.contains("1 question"));
    click(cx, "plan-jump-question-restore-cart");
    click(cx, "plan-write-restore-cart");
    cx.simulate_input("Merge the items.");
    click(cx, "tree-item-branch-guest-checkout");
    assert!(cx.debug_bounds("plan-question-guest-cart").is_none());
    click(cx, "tree-item-update-saved-carts-Save a cart");
    let restored = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(restored.contains("Save the guest’s cart in this browser"));
    assert!(restored.contains("Merge the items."));
    click(cx, "plan-submit-restore-cart");
    assert!(cx.debug_bounds("plan-answer-restore-cart").is_some());
    click(cx, "activity-Plan");
    let complete = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(complete.contains("Ready for review"));
    click(cx, "plan-edit-restore-cart");
    let pending = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(pending.contains("1 open question"));
    click(cx, "plan-cancel-restore-cart");
    let restored = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(restored.contains("Ready for review"));
    assert!(restored.contains("Merge the items."));
}

#[gpui::test]
fn narrow_plan_wraps_choices_and_keeps_questions_available_with_folded_diffs(
    cx: &mut TestAppContext,
) {
    let (_, cx) = open(cx, IACGENIE);
    cx.simulate_resize(size(px(360.), px(560.)));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    click(cx, "toggle-plan-outline");
    click(cx, "plan-toggle-diffs");
    let outline = cx.debug_bounds("plan-outline-list").unwrap();
    let link = "plan-jump-question-owner-recovery";
    let distance = outline.center().y - cx.debug_bounds(link).unwrap().center().y;
    cx.simulate_event(gpui::ScrollEvent {
        position: outline.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), distance)),
        ..Default::default()
    });
    click(cx, link);
    assert!(cx.debug_bounds("plan-outline").is_none());
    let question = cx.debug_bounds("plan-question-owner-recovery").unwrap();
    assert!(question.top() >= viewport.top() && question.bottom() <= viewport.bottom());
    let options = [
        "plan-choice-owner-recovery-0",
        "plan-choice-owner-recovery-1",
        "plan-choice-owner-recovery-2",
    ];
    let mut bottom = question.top();
    for option in options {
        let button = cx.debug_bounds(option).unwrap();
        assert!(button.top() > bottom);
        assert!(button.left() >= question.left() && button.right() <= question.right());
        assert!(button.size.width > question.size.width * 0.8);
        bottom = button.bottom();
    }
    let row = "plan-editor-owner-recovery";
    let input = "plan-input-owner-recovery";
    let action = "plan-submit-owner-recovery";
    let write = "plan-write-owner-recovery";
    let link = cx.debug_bounds(write).unwrap();
    assert!(link.top() > bottom && link.bottom() <= question.bottom());
    assert!(cx.debug_bounds(row).is_none());
    click(cx, write);
    let question = cx.debug_bounds("plan-question-owner-recovery").unwrap();
    let editor = cx.debug_bounds(row).unwrap();
    assert!(editor.top() > bottom && editor.bottom() <= question.bottom());
    let first = cx.debug_bounds(options[0]).unwrap();
    assert_eq!(editor.left(), first.left());
    assert_eq!(editor.right(), first.right());
    let submit = cx.debug_bounds(action).unwrap();
    assert!(cx.debug_bounds(input).unwrap().right() < submit.left());
    assert_eq!(submit.right(), editor.right());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds(row).is_none());
    assert_eq!(cx.debug_bounds(write).unwrap(), link);
    click(cx, options[2]);
    let prompt = cx.debug_bounds("plan-prompt-owner-recovery").unwrap();
    let answer = cx.debug_bounds("plan-answer-owner-recovery").unwrap();
    let edit = cx.debug_bounds("plan-edit-owner-recovery").unwrap();
    assert_eq!(edit.top(), prompt.top());
    assert!(edit.left() > prompt.right() && edit.right() <= question.right());
    assert!(answer.top() > prompt.bottom() && answer.top() > edit.bottom());
    assert_eq!(answer.right(), edit.right());
    assert!(cx.debug_bounds(options[0]).is_none());
    click(cx, "plan-edit-owner-recovery");
    assert!(cx.debug_bounds(row).is_none());
    let selected = cx.debug_bounds("plan-selected-owner-recovery-2").unwrap();
    assert!(
        cx.debug_bounds(options[2])
            .unwrap()
            .contains(&selected.center())
    );
    click(cx, write);
    cx.simulate_input("Ask the organization’s other administrators to verify the request.");
    let expanded = cx.debug_bounds(row).unwrap();
    let active = cx.debug_bounds(action).unwrap();
    assert!(expanded.size.height > editor.size.height);
    assert_eq!(active.right(), submit.right());
    assert_eq!(active.bottom(), expanded.bottom());
    click(cx, options[0]);
    assert!(cx.debug_bounds("plan-answer-owner-recovery").is_some());
}

#[gpui::test]
fn right_outline_opens_sections_without_a_toolbar(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, RPMGUARD);
    cx.simulate_resize(size(px(820.), px(840.)));
    cx.run_until_parked();
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    let first = cx.debug_bounds("plan-section-0").unwrap();
    let edit = cx.debug_bounds("plan-diff-docs/usage.md").unwrap();
    let second = cx.debug_bounds("plan-section-1").unwrap();
    assert!(first.top() < edit.top() && edit.bottom() <= second.top());
    let question = cx.debug_bounds("plan-question-report-scope").unwrap();
    assert!(second.bottom() <= question.top());
    assert!(
        question.bottom()
            < cx.debug_bounds("plan-diff-internal/check/checker.go")
                .unwrap()
                .top()
    );

    assert_eq!(viewport.top(), px(0.));
    assert_eq!(viewport.left(), px(0.));
    let link = cx.debug_bounds("plan-jump-3").unwrap();
    assert!(link.left() >= viewport.right());
    click(cx, "plan-jump-3");
    assert_eq!(
        cx.debug_bounds("plan-section-2").unwrap().top(),
        viewport.top()
    );
    let diff = "plan-diff-internal/repo/primary.go";
    let more = "plan-more-internal/repo/primary.go";
    let preview = cx.debug_bounds(diff).unwrap();
    assert!(cx.debug_bounds(more).unwrap().bottom() <= viewport.bottom());
    click(cx, more);
    assert!(cx.debug_bounds(more).is_none());
    assert!(cx.debug_bounds(diff).unwrap().size.height > preview.size.height);
    scroll(cx, viewport.top() - preview.top() - px(100.));
    assert!(cx.debug_bounds(diff).unwrap().top() < viewport.top());
    assert_eq!(cx.debug_bounds("plan-jump-3").unwrap(), link);
    click(cx, "plan-less-internal/repo/primary.go");
    assert_eq!(cx.debug_bounds(diff).unwrap().size, preview.size);
    assert!(cx.debug_bounds(more).unwrap().bottom() <= viewport.bottom());

    click(cx, "plan-jump-7");
    let last = cx
        .debug_bounds("plan-diff-cmd/rpmguard/main_test.go")
        .unwrap();
    assert!(last.top() >= viewport.top() && last.bottom() <= viewport.bottom());
    click(cx, "toggle-plan-outline");
    assert!(cx.debug_bounds("plan-outline").is_none());
    assert!(cx.debug_bounds("plan-scroll").unwrap().size.width > viewport.size.width);
    click(cx, "toggle-plan-outline");
    assert!(cx.debug_bounds("plan-outline").is_some());
}

#[gpui::test]
fn folding_files_keeps_the_narration_and_reset_restores_full_diffs(cx: &mut TestAppContext) {
    let (screen, cx) = open(cx, IACGENIE);
    cx.simulate_resize(size(px(360.), px(640.)));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    let file = "plan-file-platform/docs/projects.md";
    let diff = "plan-diff-platform/docs/projects.md";
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    let original = cx.debug_bounds("plan-section-1").unwrap();
    let first = cx.debug_bounds("plan-section-0").unwrap();
    scroll(cx, viewport.top() - first.top());
    let before_fold = cx.debug_bounds("plan-section-1").unwrap();
    assert!(cx.debug_bounds(file).unwrap().right() <= viewport.right());
    click(cx, file);
    assert!(cx.debug_bounds(diff).is_none());
    assert!(cx.debug_bounds("plan-section-1").unwrap().top() < before_fold.top());
    assert!(
        cx.debug_bounds("plan-diff-backend/db/adapters/persistence_adapter.py")
            .is_some()
    );
    assert!(cx.debug_bounds("plan-outline").is_none());
    click(cx, "toggle-plan-outline");
    assert_eq!(cx.debug_bounds("plan-scroll").unwrap(), viewport);
    click(cx, "plan-toggle-diffs");
    assert!(
        cx.debug_bounds("plan-diff-backend/db/adapters/persistence_adapter.py")
            .is_none()
    );
    assert!(cx.debug_bounds("plan-section-18").is_some());
    click(cx, "plan-jump-2");
    assert!(cx.debug_bounds("plan-outline").is_none());
    assert_eq!(
        cx.debug_bounds("plan-section-1").unwrap().top(),
        viewport.top()
    );
    screen.update(cx, |g, cx| reset(g, IACGENIE, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds(diff).is_some());
    assert!(
        cx.debug_bounds("plan-less-backend/migrations/versions/041_organizations.py")
            .is_some()
    );
    assert_eq!(cx.debug_bounds("plan-section-1").unwrap(), original);
}

#[gpui::test]
fn long_file_header_stays_clickable_and_leaves_with_the_diff(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, IACGENIE);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.run_until_parked();
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    let file = "plan-file-frontend/store/useAppStore.ts";
    let diff = "plan-diff-frontend/store/useAppStore.ts";
    let footer = "plan-less-frontend/store/useAppStore.ts";
    cx.simulate_mouse_move(viewport.center(), None, gpui::Modifiers::none());
    let code = cx.debug_bounds(diff).unwrap();
    scroll(cx, viewport.top() - code.center().y);
    let pinned = cx.debug_bounds(file).unwrap();
    assert_eq!(pinned.top(), viewport.top());
    assert_eq!(pinned.size.width, code.size.width);
    scroll(cx, px(-90.));
    assert_eq!(cx.debug_bounds(file).unwrap(), pinned);
    click(cx, file);
    assert!(cx.debug_bounds(diff).is_none());
    assert!(viewport.contains(&cx.debug_bounds(file).unwrap().center()));
    click(cx, file);
    let end = cx.debug_bounds(diff).unwrap().bottom();
    scroll(cx, viewport.top() + px(12.) - end);
    let leaving = cx.debug_bounds(file).unwrap();
    assert!(leaving.top() < viewport.top());
    assert_eq!(leaving.bottom(), cx.debug_bounds(footer).unwrap().top());
    scroll(cx, px(-12.));
    assert!(cx.debug_bounds(file).is_none());
}

#[gpui::test]
fn long_plan_keeps_the_last_section_in_view_when_expanding_all_files(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, IACGENIE);
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.run_until_parked();
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    let outline = cx.debug_bounds("plan-outline-list").unwrap();
    let end = cx.debug_bounds("plan-jump-19").unwrap();
    cx.simulate_event(gpui::ScrollEvent {
        position: outline.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), -end.bottom())),
        ..Default::default()
    });
    click(cx, "plan-jump-19");
    let last = cx.debug_bounds("plan-section-18").unwrap();
    assert_eq!(last.top(), viewport.top());

    click(cx, "plan-toggle-diffs");
    assert_eq!(cx.debug_bounds("plan-section-18").unwrap(), last);
    click(cx, "plan-toggle-diffs");
    assert_eq!(cx.debug_bounds("plan-section-18").unwrap(), last);
    let file = "plan-diff-platform/docs/self-host/upgrade.md";
    let diff = cx.debug_bounds(file).unwrap();
    assert!(diff.size.height > viewport.size.height);
    scroll(cx, -diff.bottom());
    let rows = "plan-rows-platform/docs/self-host/upgrade.md";
    let rendered = cx.debug_bounds(rows).unwrap();
    assert!(rendered.bottom() <= viewport.bottom());
    assert_eq!(rendered.bottom(), cx.debug_bounds(file).unwrap().bottom());
    assert!(
        cx.debug_bounds("plan-rows-platform/docs/projects.md")
            .is_none()
    );
    cx.simulate_event(gpui::ScrollEvent {
        position: outline.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), end.bottom())),
        ..Default::default()
    });
    click(cx, "plan-jump-0");
    assert!(cx.debug_bounds(rows).is_none());
    assert!(
        cx.debug_bounds("plan-rows-platform/docs/projects.md")
            .is_some()
    );
}

#[gpui::test]
fn plans_follow_branch_tabs_history_and_outline(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(1350.), px(800.)));
    cx.run_until_parked();
    click(cx, "tree-item-update-guest-checkout-Guest checkout");
    let file = "plan-file-Product/Checkout/Guest checkout.md";
    let diff = "plan-diff-Product/Checkout/Guest checkout.md";
    let outline = cx.debug_bounds("plan-outline").unwrap();
    assert!(outline.contains(&cx.debug_bounds("plan-toggle-diffs").unwrap().center()));
    click(cx, "toggle-Right sidebar");
    assert!(cx.debug_bounds("plan-outline").is_none());
    assert!(cx.debug_bounds("plan-toggle-diffs").is_none());
    click(cx, "toggle-Right sidebar");
    click(cx, file);
    click(cx, "Back");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    click(cx, "Forward");
    assert!(cx.debug_bounds(diff).is_none());
    click(cx, "tree-item-update-saved-carts-Save a cart");
    assert!(cx.debug_bounds("plan-Save a cart").is_some());
    assert!(cx.debug_bounds("plan-question-guest-cart").is_some());
    click(cx, "tree-item-branch-guest-checkout");
    assert!(cx.debug_bounds(file).is_some());
    assert!(cx.debug_bounds(diff).is_none());
    click(cx, "plan-jump-Product/Checkout/Guest checkout.md");
    assert!(cx.debug_bounds(diff).is_some());
    let viewport = cx.debug_bounds("plan-scroll").unwrap();
    assert!(cx.debug_bounds("plan-section-0").unwrap().bottom() <= viewport.top());
    assert!(cx.debug_bounds(file).unwrap().top() >= viewport.top());
    click(cx, "plan-jump-3");
    let last = cx
        .debug_bounds("plan-diff-internal/checkout/service_test.go")
        .unwrap();
    assert!(last.top() >= viewport.top() && last.bottom() <= viewport.bottom());
    click(cx, "close-Plan");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(cx.debug_bounds("tab-Plan").is_none());
}
