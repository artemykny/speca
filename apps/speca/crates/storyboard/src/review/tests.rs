use super::*;
use crate::tests::{click, focus_story};
use gpui::{Modifiers, MouseButton, TestAppContext, point, size};

#[gpui::test]
fn comparison_keeps_its_split_and_matches_the_requested_mode(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Window layout");
    cx.simulate_resize(size(px(1160.), px(780.)));
    click(cx, "case-Sidebars closed");
    let stage = cx.debug_bounds("story-stage").unwrap();
    click(cx, "Compare");
    gallery.update(cx, |g, cx| {
        g.review.as_mut().unwrap().split = 0.3;
        cx.notify();
    });
    let modes = Before::modes("Views", "Window layout").unwrap_or_default();
    for (selector, structure) in [
        ("toggle-Structure", true),
        ("toggle-Composed", false),
        ("toggle-Structure", true),
    ] {
        click(cx, selector);
        assert_eq!(cx.debug_bounds("story-stage"), Some(stage));
        let available = modes.contains(&structure);
        assert_eq!(cx.debug_bounds("comparison-divider").is_some(), available);
        gallery.read_with(cx, |g, _| {
            let review = g.review.as_ref().unwrap();
            assert_eq!(review.before.is_some(), available);
            assert!(review.view == View::Split);
            assert_eq!(review.split, 0.3);
            assert_eq!(g.story.case, 1);
        });
        if available {
            click(cx, "tab-2");
        }
        assert_eq!(cx.debug_bounds("slot-Document").is_some(), structure);
        assert_eq!(
            cx.debug_bounds("entity-Design/Payment form").is_some(),
            !structure
        );
        if available {
            click(cx, "tab-1");
        }
    }
}

#[gpui::test]
fn rebuild_is_available_during_scans_and_shared_with_comparison(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |g, cx| {
        g.changes.scanning = true;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("sidebar-rebuild").is_some());
    click(cx, "Compare");
    gallery.update(cx, |g, cx| {
        g.build_status = BuildStatus::Building;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("sidebar-rebuild").is_none());
    assert!(cx.debug_bounds("Rebuild").is_none());
    gallery.update(cx, |g, cx| {
        g.build_status = BuildStatus::Failed("Build failed".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("Retry build").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("sidebar-rebuild").is_some());
}

#[gpui::test]
fn split_routes_clicks_to_each_revision_without_reflow(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Button");
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let button = cx.debug_bounds("example-button-0").unwrap();
    click(cx, "Compare");
    if baseline::COMMIT.is_none() {
        assert!(cx.debug_bounds("comparison-divider").is_none());
        click(cx, "example-button-0");
        gallery.read_with(cx, |g, _| assert_eq!(g.story.actions.len(), 1));
        return;
    }
    let stage = cx.debug_bounds("story-stage").unwrap();
    let offset = point(px(20.), px(0.));
    cx.simulate_click(button.center() - offset, Modifiers::none());
    gallery.read_with(cx, |g, cx| {
        assert_eq!(g.inspected_before().unwrap().read(cx).actions().len(), 1);
        assert!(g.story.actions.is_empty());
    });
    cx.simulate_click(button.center() + offset, Modifiers::none());
    gallery.read_with(cx, |g, cx| {
        let review = g.review.as_ref().unwrap();
        assert_eq!(review.split, 0.5);
        assert!(g.inspected_before().is_none());
        assert_eq!(review.before.as_ref().unwrap().read(cx).actions().len(), 1);
        assert_eq!(g.story.actions.len(), 1);
    });
    let x = stage.left() + stage.size.width * 0.25;
    let end = point(x, stage.center().y);
    cx.simulate_mouse_down(stage.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    assert_eq!(cx.debug_bounds("example-button-0"), Some(button));
    gallery.read_with(cx, |g, _| {
        let review = g.review.as_ref().unwrap();
        assert!(!review.dragging);
        assert!((review.split - 0.25).abs() < 0.01);
        assert_eq!(g.story.actions.len(), 1);
    });
    cx.simulate_click(button.center() - offset, Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.actions.len(), 2));
}

#[gpui::test]
fn editors_retain_independent_text_across_comparison_tabs(cx: &mut TestAppContext) {
    if baseline::COMMIT.is_none() {
        return;
    }
    let (gallery, cx) = crate::tests::focus_story(cx, "Input");
    cx.simulate_input("draft");
    click(cx, "Compare");
    click(cx, "tab-0");
    click(cx, "story-stage");
    cx.simulate_input("before");
    cx.simulate_keystrokes("enter");
    for (tab, text) in [("tab-2", "draft"), ("tab-0", "before")] {
        click(cx, tab);
        click(cx, "story-stage");
        cx.simulate_keystrokes("enter");
        gallery.read_with(cx, |g, cx| {
            let actions = if tab == "tab-0" {
                g.inspected_before().unwrap().read(cx).actions()
            } else {
                &g.story.actions
            };
            assert_eq!(actions.front().unwrap(), &format!("Submitted “{text}”"));
        });
    }
    click(cx, "tab-1");
    cx.simulate_keystrokes("escape");
    gallery.read_with(cx, |g, _| {
        assert!(g.review.is_none());
        assert_eq!(g.story.actions.front().unwrap(), "Submitted “draft”");
    });
}

#[gpui::test]
fn controls_and_reset_apply_to_both_revisions(cx: &mut TestAppContext) {
    if baseline::COMMIT.is_none() {
        return;
    }
    let (gallery, cx) = crate::tests::focus_story(cx, "Checkbox");
    click(cx, "Compare");
    click(cx, "tab-0");
    click(cx, "include-dependencies");
    gallery.update(cx, |g, cx| {
        let controls = g.story.definition.controls;
        assert_eq!(g.control_value(&controls[0], cx), 1);
        assert!(!g.story.enabled("Checked"));
        g.set_control(&controls[1], 1, cx);
    });
    cx.run_until_parked();
    for tab in ["tab-0", "tab-2"] {
        click(cx, tab);
        click(cx, "include-dependencies");
    }
    gallery.update(cx, |g, cx| {
        let before = g.review.as_ref().unwrap().before.as_ref().unwrap().read(cx);
        assert_eq!(before.actions().len(), 1);
        assert!(g.story.actions.is_empty());
        g.set_story(g.story.definition, 0, cx);
        let before = g.review.as_ref().unwrap().before.as_ref().unwrap().read(cx);
        assert!(before.actions().is_empty());
        assert_eq!(before.enabled("Checked"), Some(false));
        assert_eq!(before.enabled("Disabled"), Some(false));
        assert!(!g.story.enabled("Disabled"));
    });
    click(cx, "tab-0");
    cx.simulate_keystrokes("ctrl-k b u t t o n enter");
    click(cx, "example-button-0");
    gallery.read_with(cx, |g, cx| {
        assert_eq!(g.story.definition.name, "Button");
        assert_eq!(g.inspected_before().unwrap().read(cx).actions().len(), 1);
        assert!(g.story.actions.is_empty());
    });
}

#[gpui::test]
fn keyboard_focus_selects_the_active_log_and_divider(cx: &mut TestAppContext) {
    if baseline::COMMIT.is_none() {
        return;
    }
    let (gallery, cx) = crate::tests::focus_story(cx, "Input");
    cx.update(|window, _| window.activate_window());
    click(cx, "Compare");
    cx.simulate_keystrokes("shift-tab left");
    gallery.read_with(cx, |g, _| {
        assert!((g.review.as_ref().unwrap().split - 0.45).abs() < 0.001);
    });
    cx.simulate_keystrokes("shift-tab shift-tab");
    gallery.read_with(cx, |g, _| assert!(g.inspected_before().is_some()));
    cx.simulate_input("left");
    cx.simulate_keystrokes("tab");
    gallery.read_with(cx, |g, _| assert!(g.inspected_before().is_none()));
    cx.simulate_input("right");
    gallery.read_with(cx, |g, cx| {
        let before = g.review.as_ref().unwrap().before.as_ref().unwrap().read(cx);
        assert_eq!(before.actions().front().unwrap(), "Edited · 4 characters");
        assert_eq!(g.story.actions.front().unwrap(), "Edited · 5 characters");
    });
}

#[gpui::test]
fn changed_story_matches_options_by_label_and_keeps_new_cases_live(cx: &mut TestAppContext) {
    static MODIFIED: Story = Story::component("Button", Icon::Button, "", |g, _, cx| {
        components::Button::new("working-tree", "Save")
            .on_click(cx.listener(|g, _, _, cx| {
                g.story.log("Saved");
                cx.notify();
            }))
            .render(g.theme)
            .debug_selector(|| "save".into())
            .into_any_element()
    })
    .cases(&["Playground", "New case"])
    .controls(&[Control::Choice("Size", &["Large", "Default"], 0)]);

    let (gallery, cx) = crate::tests::focus_story(cx, "Button");
    gallery.update(cx, |g, cx| g.set_story(&MODIFIED, 0, cx));
    cx.run_until_parked();
    click(cx, "Compare");
    if baseline::COMMIT.is_some() {
        click(cx, "tab-0");
        assert!(cx.debug_bounds("save").is_none());
        click(cx, "example-button-0");
        gallery.read_with(cx, |g, cx| {
            let before = g.inspected_before().unwrap().read(cx);
            assert_eq!(before.choice("Size"), Some("Large"));
            assert_eq!(before.actions().len(), 1);
            assert!(g.story.actions.is_empty());
        });
    }
    gallery.update(cx, |g, cx| g.set_story(&MODIFIED, 1, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("comparison-divider").is_none());
    click(cx, "save");
    gallery.read_with(cx, |g, _| {
        assert!(g.review.as_ref().unwrap().before.is_none());
        assert_eq!(g.story.actions.front().unwrap(), "Saved");
    });
}

#[gpui::test]
fn dragging_a_slider_across_the_split_keeps_its_original_target(cx: &mut TestAppContext) {
    if baseline::COMMIT.is_none() {
        return;
    }
    let (gallery, cx) = crate::tests::focus_story(cx, "Slider");
    click(cx, "Compare");
    // The two revisions may position the track differently. Start on the
    // committed track, which receives the drag from the left half.
    click(cx, "tab-0");
    let track = cx.debug_bounds("preview-scale").unwrap();
    click(cx, "tab-1");
    let start = point(track.left() + px(25.), track.center().y);
    let end = point(track.right(), track.center().y);
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |g, cx| {
        assert_eq!(g.review.as_ref().unwrap().split, 0.5);
        let before = g.inspected_before().unwrap().read(cx);
        assert_eq!(before.actions().front().unwrap(), "150%");
        assert!(g.story.actions.is_empty());
    });
}
