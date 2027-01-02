use crate::{Catalog, Control, Project, Scenario, Story, StoryState};
use gpui::{AnyElement, Context, TestAppContext, Window, div, prelude::*};

pub(crate) struct Demo;
pub(crate) type Gallery = crate::Gallery<Demo>;

fn render(_: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    div().child("Sample").into_any_element()
}

impl Catalog for Demo {
    type Icon = ();
    type Before = Gallery;

    const STORIES: &'static [Story<Self>] = &[
        Story::foundation("Colors", (), "", render),
        Story::foundation("Typography", (), "", render),
        Story::foundation("Icons", (), "", render),
        Story::component("Button", (), "", render)
            .cases(&["Default", "Variants"])
            .controls(&[
                Control::Choice("Size", &["Tiny", "Small", "Medium", "Large"], 2),
                Control::Toggle("Disabled", false),
            ]),
        Story::component("Label", (), "", render),
        Story::component("Select", (), "", render).cases(&[
            "Default",
            "Empty list",
            "Selected value",
            "Multiple values",
            "Disabled options",
            "Long labels",
        ]),
        Story::view("Panel", (), "", render)
            .composable()
            .cases(&["Open", "Closed"]),
        Story::view("Details", (), "", render),
        Story::view("Toolbar", (), "", render),
        Story::screen("Dashboard", (), "", render),
        Story::scenario(
            "Save a draft",
            (),
            "",
            render,
            &Scenario::new([
                ("Draft", &[("Save", 1)]),
                ("Saving", &[("Success", 2), ("Failure", 3)]),
                ("Saved", &[]),
                ("Save failed", &[("Retry", 1)]),
            ]),
        ),
    ];
    const DEFAULT: &'static Story<Self> = &Self::STORIES[3];

    const PROJECT: Option<Project<'static>> = Some(Project {
        workspace: env!("CARGO_MANIFEST_DIR"),
        package: "demo",
        binary: "example",
        watch: &["src"],
        commit: Some("0123456"),
        changes: |_| Default::default(),
    });
}

pub(crate) fn focus_story<'a>(
    cx: &'a mut TestAppContext,
    title: &str,
) -> (gpui::Entity<Gallery>, &'a mut gpui::VisualTestContext) {
    let story = Demo::STORIES.iter().find(|s| s.name == title).unwrap();
    cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.set_story(story, 0, cx);
        gallery.expanded = true;
        gallery
    })
}

#[test]
fn search_finds_names_and_groups() {
    assert!(Demo::DEFAULT.matches("  bUTTon "));
    assert!(Demo::DEFAULT.matches("basic components"));
    assert!(Demo::DEFAULT.matches("components"));
    assert!(!Demo::DEFAULT.matches("workSpace"));
    assert!(Demo::STORIES.iter().all(|story| story.matches("")));
}

#[test]
fn actions_keep_most_recent_first() {
    let mut state = StoryState::new(Demo::DEFAULT, 0);
    for i in 0..110 {
        state.log(i.to_string());
    }
    assert_eq!(state.actions.len(), 100);
    assert_eq!(state.actions[0], "109");
    assert_eq!(state.actions[99], "10");
}

#[test]
fn reset_rebuilds_the_selected_case() {
    let mut state = StoryState::new(Demo::DEFAULT, 0);
    state.set("Disabled", 1);
    state.set("Size", 1);
    state.log("Clicked");
    state = StoryState::new(state.definition, state.case);
    assert!(state.actions.is_empty());
    assert!(!state.enabled("Disabled"));
    assert_eq!(state.value("Size"), 2);
}

#[cfg(debug_assertions)]
pub(crate) fn click(cx: &mut gpui::VisualTestContext, selector: &'static str) {
    let target = cx.debug_bounds(selector).expect(selector);
    cx.simulate_click(target.center(), gpui::Modifiers::none());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn long_choice_lists_scroll_independently_of_the_preview(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollEvent, point, px, size};

    const STORY: &Story<Demo> = &Story::scenario(
        "Open a draft",
        (),
        "",
        render,
        &Scenario::new([
            (
                "Drafts",
                &[
                    ("First", 1),
                    ("Second", 2),
                    ("Third", 3),
                    ("Fourth", 4),
                    ("Fifth", 5),
                    ("Sixth", 6),
                    ("Seventh", 7),
                    ("Eighth", 8),
                    ("Ninth", 9),
                    ("Tenth", 10),
                    ("Last", 11),
                ],
            ),
            ("One", &[]),
            ("Two", &[]),
            ("Three", &[]),
            ("Four", &[]),
            ("Five", &[]),
            ("Six", &[]),
            ("Seven", &[]),
            ("Eight", &[]),
            ("Nine", &[]),
            ("Ten", &[]),
            ("Eleven", &[]),
        ]),
    );
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(820.), px(600.)));
    for expanded in [false, true] {
        gallery.update(cx, |g, cx| {
            g.expanded = expanded;
            g.set_story(STORY, 0, cx);
        });
        cx.run_until_parked();
        let stage = cx.debug_bounds("story-stage").unwrap();
        let list = cx.debug_bounds("scenario-choices").unwrap();
        assert!(list.contains(&cx.debug_bounds("First").unwrap().center()));
        assert!(!list.contains(&cx.debug_bounds("Last").unwrap().center()));
        cx.simulate_event(ScrollEvent {
            position: list.center(),
            delta: ScrollDelta::Pixels(point(px(0.), -px(500.))),
            ..Default::default()
        });
        assert_eq!(cx.debug_bounds("story-stage"), Some(stage));
        assert!(list.contains(&cx.debug_bounds("Last").unwrap().center()));
        click(cx, "Last");
        gallery.read_with(cx, |g, _| assert_eq!(g.story.case, 11));
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn default_menus_select_a_case_and_resize_the_preview(cx: &mut TestAppContext) {
    use gpui::{px, size};

    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(820.), px(600.)));
    cx.run_until_parked();
    click(cx, "story-Select");
    click(cx, "case-selector");
    click(cx, "case-Long labels");
    let stage = cx.debug_bounds("story-stage").unwrap().size;
    click(cx, "preview-size");
    click(cx, "Decrease width");
    click(cx, "Increase height");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.case, 5);
        assert_eq!(g.preview_size.width, Some(stage.width - px(1.)));
        assert_eq!(g.preview_size.height, Some(stage.height + px(1.)));
    });
    click(cx, "reset-size");
    assert_eq!(cx.debug_bounds("story-stage").unwrap().size, stage);
    click(cx, "preview-size");
    assert!(cx.debug_bounds("reset-size").is_none());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn changed_filter_combines_sources_and_previews_across_sections(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.changes.sources = ["Colors", "Typography", "Button", "Panel"]
            .map(String::from)
            .into();
        gallery.changes.previews = ["Button", "Label", "Details", "Dashboard"]
            .map(String::from)
            .into();
        gallery
    });
    cx.run_until_parked();
    for (selector, story, visible) in [
        ("filter-Changed", "story-Button", true),
        ("section-Views", "story-Panel", true),
        ("story-Details", "story-Toolbar", false),
        ("section-Screens", "story-Dashboard", true),
        ("section-Foundations", "story-Icons", false),
        ("story-Colors", "story-Typography", true),
        ("section-Components", "story-Select", false),
    ] {
        click(cx, selector);
        assert_eq!(cx.debug_bounds(story).is_some(), visible, "{story}");
    }
    assert!(cx.debug_bounds("story-Colors").is_none());
    assert!(cx.debug_bounds("story-Label").is_some());
    let all = cx.debug_bounds("filter-All").unwrap();
    cx.simulate_click(all.center(), gpui::Modifiers::none());
    assert!(cx.debug_bounds("story-Select").is_some());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn global_search_only_opens_matches_in_the_changed_filter(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.changes.previews.insert("Panel".into());
        gallery
    });
    cx.run_until_parked();
    let changed = cx.debug_bounds("filter-Changed").unwrap();
    cx.simulate_click(changed.center(), gpui::Modifiers::none());
    cx.simulate_keystrokes("ctrl-k s e l e c t enter");
    assert!(cx.debug_bounds("story-Select").is_none());
    gallery.read_with(cx, |g, _| assert_eq!(g.query, "select"));
    cx.simulate_keystrokes("ctrl-k p a n e l enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Panel");
        assert!(g.query.is_empty());
        assert!(g.changed_only);
    });
}

#[cfg(debug_assertions)]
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
        g.build_status = crate::review::BuildStatus::Building;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("sidebar-rebuild").is_none());
    assert!(cx.debug_bounds("Rebuild").is_none());
    gallery.update(cx, |g, cx| {
        g.build_status = crate::review::BuildStatus::Failed("Build failed".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("Retry build").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("sidebar-rebuild").is_some());
}

#[test]
fn presets_reuse_the_declared_choices_bounds_and_slot_defaults() {
    struct Samples;
    impl Catalog for Samples {
        type Icon = ();
        type Before = crate::Gallery<Self>;

        const STORIES: &'static [Story<Self>] = &[
            crate::component!(
                "Task", (), "",
                {
                    status: choice(&["Draft", "Ready"], 0),
                    count: number(1, 0, 5),
                    action: slot("None", "Button" { "Compact" => "true" }),
                },
                |host, _, _| div().child(format!("{status}: {count}")).children(action),
                "Ready" => props(
                    status: choice("Ready"),
                    count: number(3),
                    action: slot("Button" { "Label" => "Review" }),
                ),
            ),
            crate::component!(
                "Button", (), "",
                { label: text("Save"), compact: false },
                |host, _, _| div().when(compact, |s| s.p_1()).child(label),
            ),
        ];
    }
    let mut preset = StoryState::new(Samples::DEFAULT, 1);
    assert_eq!(preset.value("Status"), 1);
    assert_eq!(preset.property("Count"), Some("3".into()));
    assert_eq!(preset.property("Action"), Some("Button".into()));
    assert_eq!(
        preset.property("Action/Button/Label"),
        Some("Review".into())
    );
    assert!(preset.enabled("Action/Button/Compact"));
    assert!(!preset.set_property("Action", "Task".into()));
    assert!(!preset.set_property("Action/Button/Compact", "true".into()));
    assert!(!preset.set_property("Unknown", false.into()));
    let initial = StoryState::new(Samples::DEFAULT, 0);
    assert_eq!(initial.property("Action"), Some("None".into()));
    assert_eq!(initial.property("Action/Button/Label"), Some("Save".into()));
}
