use super::click;
use crate::{Gallery, stories::STORIES};
use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext, px, size};
use std::collections::HashSet;
use storyboard::Section;

#[test]
fn all_steps_are_reachable_and_have_a_path_to_an_ending() {
    for story in STORIES.iter().filter(|s| s.section == Section::Scenarios) {
        let steps = story.choices;
        assert_eq!(steps.len(), story.cases.len());
        let mut visited = HashSet::new();
        let mut pending = vec![0];
        while let Some(i) = pending.pop() {
            if visited.insert(i) {
                let mut labels = HashSet::new();
                for &(choice, next) in steps[i] {
                    assert!(!choice.is_empty() && labels.insert(choice));
                    pending.push(next);
                }
            }
        }
        assert_eq!(
            visited.len(),
            steps.len(),
            "Unreachable step in {}",
            story.name
        );
        let mut finished = HashSet::new();
        for _ in 0..steps.len() {
            for (i, choices) in steps.iter().enumerate() {
                if choices.is_empty() || choices.iter().any(|(_, next)| finished.contains(next)) {
                    finished.insert(i);
                }
            }
        }
        assert_eq!(finished, visited, "No ending in {}", story.name);
    }
}

#[gpui::test]
fn every_choice_is_visible_and_navigable_at_minimum_width(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(820.), px(600.)));
    cx.run_until_parked();
    click(cx, "section-Scenarios");
    for story in STORIES.iter().filter(|s| s.section == Section::Scenarios) {
        super::find_story(cx, story.name);
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.definition.name, story.name);
            assert_eq!(g.story.case, 0);
        });
        for (i, choices) in story.choices.iter().enumerate() {
            gallery.update(cx, |g, cx| g.set_story(story, i, cx));
            cx.run_until_parked();
            assert_eq!(
                cx.debug_bounds("scenario-end").is_some(),
                choices.is_empty()
            );
            assert!(
                cx.debug_bounds("scenario-step").unwrap().size.width >= px(140.),
                "{} / {}",
                story.name,
                story.cases[i]
            );
            let mut bottom = px(0.);
            for &(label, next) in *choices {
                let list = cx.debug_bounds("scenario-choices").unwrap();
                let button = cx.debug_bounds(label).expect(label);
                assert!(list.contains(&button.center()), "{label}");
                assert!(button.top() >= bottom, "{label}");
                assert!(
                    button.left() >= cx.debug_bounds("story-stage").unwrap().right(),
                    "{label}"
                );
                bottom = button.bottom();
                cx.simulate_click(button.center(), Modifiers::none());
                gallery.read_with(cx, |g, _| assert_eq!(g.story.case, next, "{label}"));
                click(cx, "scenario-back");
                gallery.read_with(cx, |g, _| assert_eq!(g.story.case, i, "{label}"));
            }
        }
    }
}

#[gpui::test]
fn review_follows_the_chosen_path_through_retry_and_revisions(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for (action, expected) in [
        ("section-Scenarios", "Start refresh"),
        ("Start refresh", "Refresh fails"),
        ("Refresh fails", "retry-refresh"),
        ("Retry refresh", "Edits proposed"),
        ("Edits proposed", "approve-refresh"),
        ("Add feedback", "request-revisions"),
        ("Request revisions", "approve-refresh"),
        ("Approve revision", "refresh-Approved"),
        ("scenario-back", "Approve revision"),
        ("scenario-back", "request-revisions"),
        ("scenario-back", "Approve edits"),
        ("Approve edits", "scenario-end"),
        ("scenario-back", "Add feedback"),
        ("scenario-back", "Refresh fails"),
        ("scenario-back", "retry-refresh"),
        ("scenario-restart", "Start refresh"),
    ] {
        click(cx, action);
        assert!(cx.debug_bounds(expected).is_some(), "{action} → {expected}");
    }
    assert!(cx.debug_bounds("scenario-back").is_none());
    click(cx, "scenario-step");
    click(cx, "picker-option-3");
    assert!(cx.debug_bounds("refresh-Awaiting approval").is_some());
    click(cx, "Compare");
    click(cx, "Approve edits");
    assert!(cx.debug_bounds("review-preview-Primary action").is_some());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.cases[g.story.case], "Edits approved")
    });
}

#[gpui::test]
fn map_follows_choices_and_opens_any_step(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(820.), px(600.)));
    cx.run_until_parked();
    click(cx, "section-Scenarios");
    click(cx, "Start refresh");
    click(cx, "toggle-Map");
    let map = cx.debug_bounds("scenario-map").unwrap();
    for action in [
        "toggle-Preview",
        "toggle-Map",
        "scenario-step",
        "scenario-back",
        "scenario-restart",
        "Edits proposed",
        "No edits needed",
        "Refresh fails",
    ] {
        let control = cx.debug_bounds(action).expect(action);
        assert!(control.left() >= map.right(), "{action}");
        assert!(
            control.top() >= map.top() && control.bottom() <= map.bottom(),
            "{action}"
        );
    }
    click(cx, "No edits needed");
    assert!(cx.debug_bounds("scenario-map").is_some());
    assert!(cx.debug_bounds("Approve refresh").is_some());
    click(cx, "scenario-back");
    click(cx, "Revised edits");
    assert!(cx.debug_bounds("scenario-map").is_none());
    assert!(cx.debug_bounds("Approve revision").is_some());
    click(cx, "scenario-back");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.case, 1));
    click(cx, "toggle-Map");
    for story in STORIES.iter().filter(|s| s.section == Section::Scenarios) {
        super::find_story(cx, story.name);
        let map = cx.debug_bounds("scenario-map").unwrap();
        let diagram = cx.debug_bounds("scenario-diagram").unwrap();
        let fits = diagram.size.width <= map.size.width && diagram.size.height <= map.size.height;
        let bounds = if fits { map } else { diagram };
        for &case in story.cases {
            let state = cx.debug_bounds(case).expect(case);
            assert!(
                bounds.contains(&state.origin) && bounds.contains(&state.bottom_right()),
                "{} / {case}",
                story.name
            );
        }
    }
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("story-stage").is_some());
}

#[gpui::test]
fn map_scrolls_and_follows_the_selected_step(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(960.), px(410.)));
    cx.run_until_parked();
    super::find_story(cx, "Review edits");
    click(cx, "toggle-Map");
    let viewport = cx.debug_bounds("scenario-map").unwrap();
    let visible = |cx: &mut gpui::VisualTestContext, name| {
        let step = cx.debug_bounds(name).expect(name);
        viewport.contains(&step.origin) && viewport.contains(&step.bottom_right())
    };
    assert!(visible(cx, "Ready to refresh"));
    assert!(!visible(cx, "Revision approved"));
    click(cx, "scenario-step");
    cx.simulate_keystrokes("end enter");
    assert!(visible(cx, "Revision approved"));
    click(cx, "scenario-back");
    assert!(visible(cx, "Ready to refresh"));
    let target = cx.debug_bounds("Comments open").unwrap();
    cx.simulate_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(viewport.center() - target.center()),
        ..Default::default()
    });
    assert!(visible(cx, "Comments open"));
    click(cx, "Comments open");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.cases[g.story.case], "Comments open");
    });
}
