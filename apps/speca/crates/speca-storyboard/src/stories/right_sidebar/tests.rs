use super::STORY;
use crate::{Gallery, StoryState};
use gpui::{Modifiers, TestAppContext, px, size};

#[gpui::test]
fn inspector_shows_the_selected_references_with_either_extension(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(1160.), px(780.)));
    for (name, status, reference) in [
        ("Outdated", "status-Outdated", "relation-warning-Checkout"),
        ("Fresh", "status-Fresh", "relation-version-Checkout-d982"),
        (
            "Field references",
            "status-Outdated",
            "relation-field-Checkout",
        ),
        ("Invalid", "status-Invalid", "relation-unresolved-Checkout"),
        (
            "Proposed changes",
            "status-Outdated",
            "review-dependency-Checkout",
        ),
    ] {
        let case = STORY.cases.iter().position(|&label| label == name).unwrap();
        for structure in [false, true] {
            gallery.update(cx, |g, cx| {
                g.story = StoryState::new(&STORY, case);
                g.preview_size.width = Some(px(260.));
                g.structure = structure;
                cx.notify();
            });
            cx.run_until_parked();
            let pane = cx.debug_bounds("sidebar-navigation").unwrap();
            assert_eq!(pane, cx.debug_bounds("story-stage").unwrap());
            for selector in [
                status,
                reference,
                "agent-autonomy",
                "relation-Card selector",
            ] {
                let item = cx.debug_bounds(selector).expect(selector);
                assert!(
                    pane.contains(&item.center()),
                    "{name} - {selector} at {item:?} outside {pane:?}"
                );
            }
            assert_eq!(
                cx.debug_bounds("slot-Entity extension").is_some(),
                structure
            );
            assert_eq!(cx.debug_bounds("group-Brief").is_some(), !structure);
            assert_eq!(cx.debug_bounds("field-Intent").is_some(), !structure);
            assert_eq!(
                cx.debug_bounds("relation-field-Receipt").is_some(),
                name == "Field references"
            );
            assert_eq!(
                cx.debug_bounds("add-dependency").is_some(),
                name != "Proposed changes"
            );
        }
    }
}

#[gpui::test]
fn reference_tooltips_work_without_workspace_actions(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let row = cx.debug_bounds("relation-Checkout").unwrap();
    cx.simulate_mouse_move(row.center(), None, Modifiers::none());
    assert!(cx.debug_bounds("dependency-Recorded-c4e7").is_some());
    assert!(cx.debug_bounds("dependency-Current-d982").is_some());
    for selector in ["relation-Checkout", "add-dependency", "agent-autonomy"] {
        let center = cx.debug_bounds(selector).expect(selector).center();
        cx.simulate_click(center, Modifiers::none());
        assert_eq!(cx.debug_bounds("relation-Checkout"), Some(row));
        assert!(cx.debug_bounds("menu-0").is_none());
    }
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
}

#[gpui::test]
fn the_dependency_warning_moves_from_payment_to_receipt(cx: &mut TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, super::SCENARIO.name);
    for (action, status, reference) in [
        (None, "status-Fresh", "relation-version-Receipt-8b16"),
        (
            Some("Brief changed"),
            "status-Outdated",
            "relation-version-Receipt-8b16",
        ),
        (
            Some("Form approved"),
            "status-Fresh",
            "relation-warning-Receipt",
        ),
        (
            Some("Receipt approved"),
            "status-Fresh",
            "relation-version-Receipt-8b17",
        ),
    ] {
        if let Some(action) = action {
            crate::tests::click(cx, action);
        }
        for selector in ["sidebar-Inspector", status, reference] {
            assert!(cx.debug_bounds(selector).is_some(), "{action:?} {selector}");
        }
        assert!(cx.debug_bounds("layout-tabs").is_none());
    }
}
