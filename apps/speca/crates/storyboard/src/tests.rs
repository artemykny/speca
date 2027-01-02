use super::*;
use gpui::TestAppContext;

#[gpui::test]
fn renders_every_story_and_case_in_both_themes(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for (width, height) in [(1160., 780.), (820., 600.)] {
        cx.simulate_resize(size(px(width), px(height)));
        for story in stories::STORIES {
            for case in 0..story.cases.len().max(1) {
                for &structure in story.modes() {
                    for theme in [Theme::light(), Theme::dark()] {
                        gallery.update(cx, |gallery, cx| {
                            gallery.story = StoryState::new(story, case);
                            gallery.theme = theme;
                            gallery.structure = structure;
                            cx.notify();
                        });
                        cx.run_until_parked();
                        #[cfg(debug_assertions)]
                        check_preview(cx, story, case, structure, width);
                    }
                }
            }
        }
    }
}

#[cfg(debug_assertions)]
fn check_preview(
    cx: &mut gpui::VisualTestContext,
    story: &Story,
    case: usize,
    structure: bool,
    width: f32,
) {
    let name = story.name;
    assert_eq!(
        cx.debug_bounds("composition").is_some(),
        story.composable,
        "{name}"
    );
    assert_eq!(
        cx.debug_bounds("structure-placeholder").is_some(),
        structure,
        "{name} case {case} at {width}"
    );
    for tool in ["Select", "Compare"]
        .into_iter()
        .chain(story.composable.then_some("composition"))
    {
        let bounds = cx.debug_bounds(tool).unwrap();
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(width),
            "{tool} outside the window on {name}"
        );
    }
    if !story.full {
        let outer = cx.debug_bounds("preview-viewport").unwrap();
        let inner = cx.debug_bounds("preview-content").unwrap();
        assert!(outer.size.height > px(0.), "{name} has no preview space");
        assert_eq!(
            inner.origin, outer.origin,
            "{name} starts outside its viewport"
        );
        if width == 1160. {
            assert_eq!(
                inner.size, outer.size,
                "{name} needs scrolling at the default window size"
            );
        }
    }
}

pub(crate) fn focus_story<'a>(
    cx: &'a mut TestAppContext,
    title: &str,
) -> (gpui::Entity<Gallery>, &'a mut gpui::VisualTestContext) {
    let (gallery, cx) = open_case(cx, title, None);
    cx.simulate_keystrokes("shift-tab");
    (gallery, cx)
}

pub(crate) fn open_case<'a>(
    cx: &'a mut TestAppContext,
    title: &str,
    case: Option<&str>,
) -> (gpui::Entity<Gallery>, &'a mut gpui::VisualTestContext) {
    let story = stories::STORIES
        .iter()
        .find(|s| s.name == title)
        .expect(title);
    let case = case.map_or(0, |name| {
        story.cases.iter().position(|&s| s == name).expect(name)
    });
    cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(story, case);
        gallery.expanded = true;
        gallery
    })
}

#[gpui::test]
fn edits_and_submits_a_text_selection(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Input");
    cx.simulate_input("draft");
    cx.simulate_keystrokes("shift-left shift-left backspace enter");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.story.actions.front().unwrap(), "Submitted “dra”");
    });
}

#[gpui::test]
fn filters_commands_and_invokes_the_match(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Command");
    cx.simulate_input("rev");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.story.actions.front().unwrap(), "Open review");
    });
}

#[gpui::test]
fn chooses_a_status_with_arrow_keys(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Select");
    cx.simulate_keystrokes("down down enter");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.story.value("Status"), 1);
    });
}

#[gpui::test]
fn filters_and_selects_a_combobox_option(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Combobox");
    cx.simulate_input("app");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |gallery, _| assert!(gallery.story.actions.is_empty()));
    cx.simulate_input("app");
    cx.simulate_keystrokes("down enter");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.story.actions.front().unwrap(), "Selected Approved");
    });
}

#[gpui::test]
fn steps_over_the_month_boundary(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Calendar");
    cx.simulate_keystrokes("up up left enter");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(
            gallery.story.actions.front().unwrap(),
            "Selected 2026-10-31"
        );
    });
}

#[cfg(debug_assertions)]
#[gpui::test]
fn calendar_focus_surrounds_one_day_and_follows_the_week(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, "Calendar");
    let initial = cx.debug_bounds("calendar-focus").unwrap();
    assert_eq!(initial.size, size(px(38.), px(38.)));
    cx.simulate_keystrokes("right down");
    let moved = cx.debug_bounds("calendar-focus").unwrap();
    assert_eq!(moved.origin - initial.origin, gpui::point(px(32.), px(40.)));
    cx.simulate_keystrokes("end");
    assert_eq!(
        cx.debug_bounds("calendar-focus").unwrap().left(),
        initial.left() + px(192.)
    );
    cx.simulate_keystrokes("home up");
    assert_eq!(cx.debug_bounds("calendar-focus").unwrap(), initial);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn calendar_focus_moves_on_press_before_selection(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = focus_story(cx, "Calendar");
    let initial = cx.debug_bounds("calendar-focus").unwrap();
    let position = initial.center() + point(px(64.), px(0.));
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    assert_eq!(
        cx.debug_bounds("calendar-focus").unwrap().center(),
        position
    );
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Selected 2026-11-17");
    });
}

#[gpui::test]
fn input_otp_only_accepts_six_digits(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Input OTP");
    cx.simulate_input("aa123x4567");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(
            gallery.story.actions.front().unwrap(),
            "Edited · 6 characters"
        );
    });
}

#[cfg(debug_assertions)]
#[gpui::test]
fn slider_drag_tracks_the_pointer_outside_the_track(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = focus_story(cx, "Slider");
    let bounds = cx.debug_bounds("preview-scale").unwrap();
    assert_eq!(bounds.size, size(px(384.), px(4.)));
    let end = point(bounds.right() + px(30.), bounds.center().y);
    cx.simulate_mouse_down(bounds.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.story.actions.front().unwrap(), "150%");
    });
}

#[cfg(debug_assertions)]
#[gpui::test]
fn clicking_the_label_focuses_its_input(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Label");
    cx.simulate_keystrokes("shift-tab");
    let label = cx.debug_bounds("name-label").unwrap();
    cx.simulate_click(label.center(), gpui::Modifiers::none());
    cx.simulate_input("abc");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(
            gallery.story.actions.front().unwrap(),
            "Edited · 3 characters"
        );
    });
}

#[gpui::test]
fn radio_group_wraps_the_selection(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Radio group");
    cx.simulate_keystrokes("up");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.story.value("Status"), 2)
    });
}

#[gpui::test]
fn keyboard_search_prefers_an_exact_match(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_keystrokes("ctrl-k s e l e c t enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Select");
        assert!(g.query.is_empty());
    });
    cx.simulate_keystrokes("ctrl-k t r a c e enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Trace");
        assert_eq!(g.story.definition.group, "AI components");
    });
}

#[cfg(debug_assertions)]
pub(crate) fn click(cx: &mut gpui::VisualTestContext, selector: &'static str) {
    let target = cx.debug_bounds(selector).expect(selector);
    cx.simulate_click(target.center(), gpui::Modifiers::none());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn activity_bar_restores_the_last_story_in_a_section(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.run_until_parked();
    assert!(cx.debug_bounds("story-Button").is_some());
    assert!(cx.debug_bounds("story-Colors").is_none());
    assert!(cx.debug_bounds("story-Window layout").is_none());
    for (selector, expected) in [
        ("section-Foundations", "Colors"),
        ("story-Typography", "Typography"),
        ("section-Views", "Window layout"),
        ("section-Components", "Button"),
        ("section-Foundations", "Typography"),
        ("section-Screens", "Entity"),
    ] {
        click(cx, selector);
        gallery.read_with(cx, |g, _| assert_eq!(g.story.definition.name, expected));
    }
    assert!(cx.debug_bounds("story-Window layout").is_none());
    assert!(cx.debug_bounds("story-Entity").is_some());
    assert!(cx.debug_bounds("sidebar-Workspace").is_some());
    assert!(cx.debug_bounds("filter-All").is_some());
    click(cx, "section-Views");
    assert!(cx.debug_bounds("layout-tabs").is_some());
    cx.simulate_keystrokes("ctrl-k b r a n c h e s enter");
    assert!(cx.debug_bounds("sidebar-Branches").is_some());
}

#[cfg(debug_assertions)]
fn find_story(cx: &mut gpui::VisualTestContext, name: &str) {
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(name.into())));
    cx.simulate_keystrokes("ctrl-k ctrl-v enter");
}

#[cfg(debug_assertions)]
#[gpui::test]
fn application_shortcuts_are_inert_and_search_dialog_is_directly_available(
    cx: &mut TestAppContext,
) {
    let (_, cx) = focus_story(cx, "Entity");
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-p"
    } else {
        "ctrl-p"
    });
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    assert!(cx.debug_bounds("entity-search-popup").is_none());
    find_story(cx, "Search dialog");
    let stage = cx.debug_bounds("story-stage").unwrap();
    let popup = cx.debug_bounds("entity-search-popup").unwrap();
    assert_eq!(stage.center(), popup.center());
    assert!(
        cx.debug_bounds("search-result-Design/Payment form")
            .is_some()
    );
    assert!(cx.debug_bounds("layout-tabs").is_none());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn composition_is_a_view_preference_independent_of_variant_theme_and_size(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Window layout");
    cx.simulate_resize(size(px(1400.), px(900.)));
    let dimensions = size(px(1040.), px(540.));
    gallery.update(cx, |g, cx| {
        assert!(!g.structure);
        g.preview_size = dimensions.map(Some);
        g.theme = Theme::light();
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "case-Sidebars closed");
    click(cx, "theme");
    let stage = cx.debug_bounds("story-stage").unwrap();
    assert_eq!(stage.size, dimensions);
    for (control, structure) in [
        ("toggle-Structure", true),
        ("toggle-Composed", false),
        ("toggle-Structure", true),
    ] {
        click(cx, control);
        assert_eq!(cx.debug_bounds("story-stage"), Some(stage));
        assert_eq!(cx.debug_bounds("slot-Document").is_some(), structure);
        assert!(cx.debug_bounds("pane-Left sidebar").is_none());
        gallery.read_with(cx, |g, _| {
            assert!(g.theme.dark);
            assert_eq!(g.structure, structure);
            assert_eq!(g.story.case, 1);
            assert_eq!(g.preview_size, dimensions.map(Some));
        });
    }

    find_story(cx, "Entity view");
    assert!(cx.debug_bounds("slot-Entity header").is_some());
    assert!(cx.debug_bounds("slot-Markdown").is_none());
    for (name, content) in [
        ("Entity header", "entity-header"),
        ("Entity", "entity-Design/Payment form"),
        ("Changes", "propagation-page"),
        ("Review", "review-content"),
        ("Workspace setup", "workspace-setup"),
    ] {
        find_story(cx, name);
        assert!(cx.debug_bounds("composition").is_none(), "{name}");
        assert!(cx.debug_bounds("structure-placeholder").is_none(), "{name}");
        assert!(cx.debug_bounds(content).is_some(), "{name}");
        assert_eq!(cx.debug_bounds("story-stage").unwrap().size, dimensions);
    }
    find_story(cx, "Window layout");
    assert!(cx.debug_bounds("slot-Left sidebar").is_some());
    click(cx, "toggle-Composed");
    assert!(cx.debug_bounds("sidebar-Workspace").is_some());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn narrow_toolbar_keeps_the_selected_case_visible_in_both_modes(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(820.), px(600.)));
    find_story(cx, "Inspector");
    let selector = cx.debug_bounds("case-selector").unwrap();
    let composition = cx.debug_bounds("composition").unwrap();
    assert!(selector.right() < composition.left());
    click(cx, "case-selector");
    click(cx, "picker-option-4");
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("case-selector"), Some(selector));
    assert!(cx.debug_bounds("slot-Entity extension").is_some());
    cx.simulate_resize(size(px(1400.), px(780.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("case-selector").is_none());
    assert!(cx.debug_bounds("case-Proposed changes").is_some());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.case, 4);
        assert!(g.structure);
    });
}

#[cfg(debug_assertions)]
#[gpui::test]
fn sidebar_search_finds_only_the_grouped_views(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(1160.), px(1100.)));
    let stories = [
        ("story-Workspace", "sidebar-Workspace"),
        ("story-Search", "sidebar-Search"),
        ("story-Changes sidebar", "sidebar-Changes"),
        ("story-Commit", "sidebar-Commit"),
        ("story-Branches", "sidebar-Branches"),
        ("story-Inspector", "sidebar-Inspector"),
    ];
    for (story, panel) in stories {
        find_story(cx, story.strip_prefix("story-").unwrap());
        assert!(cx.debug_bounds(panel).is_some(), "{panel}");
        assert_eq!(
            cx.debug_bounds("sidebar-navigation"),
            cx.debug_bounds("story-stage")
        );
        assert!(cx.debug_bounds("layout-activity-bar").is_none());
        assert!(cx.debug_bounds("layout-tabs").is_none());
    }
    click(cx, "group-Sidebar");
    for (story, _) in stories {
        assert!(cx.debug_bounds(story).is_none());
    }
    assert!(cx.debug_bounds("story-Window layout").is_some());
    assert!(cx.debug_bounds("story-Agent chat").is_some());

    cx.simulate_keystrokes("ctrl-k s i d e b a r");
    assert!(cx.debug_bounds("story-Sidebar").is_none());
    assert!(cx.debug_bounds("story-Changes").is_none());
    for (story, _) in stories {
        assert!(cx.debug_bounds(story).is_some(), "{story}");
    }
    click(cx, "story-Changes sidebar");
    gallery.read_with(cx, |g, _| {
        assert!(g.story.definition.section == Section::Views);
        assert_eq!(g.story.definition.group, "Sidebar");
        assert_eq!(g.story.definition.name, "Changes sidebar");
    });
    assert!(cx.debug_bounds("story-Commit").is_some());
    cx.simulate_keystrokes("ctrl-k s i d e b a r enter");
    gallery.read_with(cx, |g, _| {
        assert!(g.story.definition.section == Section::Views);
        assert_eq!(g.story.definition.name, "Workspace");
    });
    assert_eq!(
        cx.debug_bounds("sidebar-navigation"),
        cx.debug_bounds("story-stage")
    );
}

#[cfg(debug_assertions)]
#[gpui::test]
fn preview_dimensions_follow_the_canvas_independently(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace");
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let canvas = cx.debug_bounds("preview-canvas").unwrap();
    assert_eq!(cx.debug_bounds("sidebar-navigation"), Some(canvas));
    click(cx, "preview-size");
    click(cx, "preview-width");
    cx.simulate_input("280");
    let narrow = cx.debug_bounds("story-stage").unwrap();
    assert_eq!(narrow.size, size(px(280.), canvas.size.height));
    assert_eq!(narrow.center(), canvas.center());
    assert_eq!(cx.debug_bounds("sidebar-navigation"), Some(narrow));
    click(cx, "preview-height");
    cx.simulate_input("360");
    let fixed = cx.debug_bounds("story-stage").unwrap();
    assert_eq!(fixed.size, size(px(280.), px(360.)));
    assert_eq!(cx.debug_bounds("sidebar-navigation"), Some(fixed));
    cx.simulate_keystrokes("escape");
    find_story(cx, "Changes sidebar");
    assert_eq!(
        cx.debug_bounds("sidebar-navigation").unwrap().size,
        fixed.size
    );
    click(cx, "preview-size");
    click(cx, "preview-width");
    cx.simulate_keystrokes("ctrl-a backspace");
    let wide = cx.debug_bounds("preview-canvas").unwrap();
    let stage = cx.debug_bounds("story-stage").unwrap();
    assert_eq!(stage.size, size(wide.size.width, px(360.)));
    assert_eq!(cx.debug_bounds("sidebar-navigation"), Some(stage));
    click(cx, "preview-height-slider");
    assert!(
        (cx.debug_bounds("story-stage").unwrap().size.height - wide.size.height * 0.5).abs()
            <= px(1.)
    );
    click(cx, "reset-size");
    assert_eq!(cx.debug_bounds("story-stage"), Some(wide));
    assert_eq!(cx.debug_bounds("sidebar-navigation"), Some(wide));
    gallery.read_with(cx, |g, _| assert_eq!(g.preview_size, Size::default()));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn larger_preview_scrolls_and_keeps_its_size_for_comparison(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace");
    let dimensions = size(px(960.), px(800.));
    cx.simulate_resize(size(px(820.), px(600.)));
    gallery.update(cx, |g, cx| {
        g.preview_size = dimensions.map(Some);
        cx.notify();
    });
    cx.run_until_parked();
    let canvas = cx.debug_bounds("preview-canvas").unwrap();
    let stage = cx.debug_bounds("story-stage").unwrap();
    assert_eq!(stage.origin, canvas.origin);
    assert_eq!(stage.size, dimensions);
    gallery.update(cx, |g, cx| {
        let max = g.preview_scroll.max_offset();
        assert_eq!(max.x, dimensions.width - canvas.size.width);
        assert_eq!(max.y, dimensions.height - canvas.size.height);
        g.preview_scroll.set_offset(-max);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "Compare");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.stage_bounds().bottom_right(), canvas.bottom_right());
        assert_eq!(g.stage_bounds().size, dimensions);
    });
    assert_eq!(
        cx.debug_bounds("sidebar-navigation").unwrap().size,
        dimensions
    );
    if baseline::COMMIT.is_some() {
        let divider = cx.debug_bounds("comparison-divider").unwrap();
        assert_eq!(
            divider.center(),
            cx.debug_bounds("story-stage").unwrap().center()
        );
        click(cx, "comparison-divider");
        assert_eq!(cx.debug_bounds("comparison-divider"), Some(divider));
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn toggling_the_story_list_keeps_the_preview_and_activity_bar(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |g, _| g.story.set("Disabled", 1));
    for visible in [false, true] {
        cx.simulate_keystrokes("tab tab enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert_eq!(cx.debug_bounds("story-Button").is_some(), visible);
        assert!(cx.debug_bounds("section-Views").is_some());
        gallery.read_with(cx, |g, _| assert!(g.story.enabled("Disabled")));
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn global_search_switches_the_sidebar_to_the_selected_section(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_keystrokes("ctrl-k w i n d o w");
    assert!(cx.debug_bounds("story-Window layout").is_some());
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Window layout");
        assert!(g.query.is_empty());
    });
    assert!(cx.debug_bounds("story-Window layout").is_some());
    assert!(cx.debug_bounds("story-Button").is_none());
    cx.simulate_keystrokes("ctrl-k t r a c e enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Trace");
        assert!(g.query.is_empty());
    });
    assert!(cx.debug_bounds("story-Trace").is_some());
    assert!(cx.debug_bounds("story-Window layout").is_none());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn changed_filter_combines_sources_and_previews_across_sections(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.changes.sources = ["Colors", "Typography", "Button", "Window layout"]
            .map(String::from)
            .into();
        gallery.changes.previews = ["Button", "Trace", "Changes sidebar", "Changes"]
            .map(String::from)
            .into();
        gallery
    });
    cx.run_until_parked();
    for (selector, story, visible) in [
        ("filter-Changed", "story-Button", true),
        ("section-Views", "story-Window layout", true),
        ("story-Changes sidebar", "story-Agent chat", false),
        ("section-Screens", "story-Changes", true),
        ("section-Foundations", "story-Icons", false),
        ("story-Colors", "story-Typography", true),
        ("section-Components", "story-Accordion", false),
    ] {
        click(cx, selector);
        assert_eq!(cx.debug_bounds(story).is_some(), visible, "{story}");
    }
    assert!(cx.debug_bounds("story-Colors").is_none());
    assert!(cx.debug_bounds("story-Trace").is_some());
    let all = cx.debug_bounds("filter-All").unwrap();
    cx.simulate_click(all.center(), gpui::Modifiers::none());
    assert!(cx.debug_bounds("story-Accordion").is_some());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn global_search_only_opens_matches_in_the_changed_filter(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.changes.previews.insert("Window layout".into());
        gallery
    });
    cx.run_until_parked();
    let changed = cx.debug_bounds("filter-Changed").unwrap();
    cx.simulate_click(changed.center(), gpui::Modifiers::none());
    cx.simulate_keystrokes("ctrl-k s e l e c t enter");
    assert!(cx.debug_bounds("story-Select").is_none());
    gallery.read_with(cx, |g, _| assert_eq!(g.query, "select"));
    cx.simulate_keystrokes("ctrl-k w i n d o w enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Window layout");
        assert!(g.query.is_empty());
        assert!(g.changed_only);
    });
}

#[gpui::test]
fn scroll_area_responds_to_navigation_keys(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Scroll area");
    let handle = gallery.update(cx, |g, cx| {
        g.story.state::<ScrollHandle>(cx).read(cx).clone()
    });
    assert!(handle.max_offset().y > px(0.));
    cx.simulate_keystrokes("end");
    assert_eq!(handle.offset().y, -handle.max_offset().y);
    cx.simulate_keystrokes("home");
    assert_eq!(handle.offset().y, px(0.));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn divider_respects_both_panel_minimums(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = focus_story(cx, "Resizable");
    let bounds = cx.debug_bounds("resize-example").unwrap();
    let y = bounds.center().y;
    let handle = point(bounds.left() + bounds.size.width * 0.35, y);
    let far = point(bounds.right(), y);
    cx.simulate_mouse_down(handle, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(far, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(far, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Split"), 70));
    cx.simulate_keystrokes("home");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Split"), 20));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn swipe_and_arrow_navigation_stop_at_the_last_slide(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = focus_story(cx, "Carousel");
    let start = cx.debug_bounds("slides").unwrap().center();
    let end = start - point(px(52.), px(0.));
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Slide"), 1));
    cx.simulate_keystrokes("right right");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.value("Slide"), 2);
        assert_eq!(g.story.actions.len(), 2);
    });
}

#[cfg(debug_assertions)]
#[gpui::test]
fn button_press_keeps_its_hit_target_and_activates_once_on_release(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = focus_story(cx, "Button");
    let bounds = cx.debug_bounds("example-button-0").unwrap();
    let edge = point(bounds.left() + px(1.), bounds.center().y);
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("example-button-0"), Some(bounds));
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
    gallery.update(cx, |g, cx| {
        assert_eq!(g.story.actions.len(), 1);
        g.story.set("Disabled", 1);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_click(bounds.center(), Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.actions.len(), 1));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn disabled_toggle_ignores_clicks(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Toggle");
    let center = cx.debug_bounds("bold-toggle").unwrap().center();
    cx.simulate_click(center, gpui::Modifiers::none());
    gallery.update(cx, |g, cx| {
        assert!(g.story.enabled("Pressed"));
        g.story.set("Disabled", 1);
        cx.notify();
    });
    cx.simulate_click(center, gpui::Modifiers::none());
    gallery.read_with(cx, |g, _| {
        assert!(g.story.enabled("Pressed"));
        assert_eq!(g.story.actions.len(), 1);
    });
}

#[cfg(debug_assertions)]
#[gpui::test]
fn checkbox_indicator_and_label_share_one_action(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Checkbox");
    let row = cx.debug_bounds("include-dependencies").unwrap();
    assert_eq!(row.size.height, px(16.));
    cx.simulate_keystrokes("space");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").unwrap(),
    });
    gallery.read_with(cx, |g, _| assert!(g.story.enabled("Checked")));
    cx.simulate_click(row.center(), gpui::Modifiers::none());
    gallery.read_with(cx, |g, _| assert!(!g.story.enabled("Checked")));
    let indicator = gpui::point(row.left() + px(8.), row.center().y);
    cx.simulate_click(indicator, gpui::Modifiers::none());
    gallery.update(cx, |g, cx| {
        assert!(g.story.enabled("Checked"));
        g.story.set("Disabled", 1);
        cx.notify();
    });
    cx.simulate_click(row.center(), gpui::Modifiers::none());
    cx.simulate_click(indicator, gpui::Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.actions.len(), 3));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn input_group_keeps_the_input_height_with_a_submit_button(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, "Input group");
    let bounds = cx.debug_bounds("search-group").unwrap();
    assert_eq!(
        bounds.size,
        size(px(384.), px(components::Theme::CONTROL_HEIGHT))
    );
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("search-group").unwrap(), bounds);
    assert_eq!(
        cx.debug_bounds("field-ring").unwrap(),
        bounds.dilate(px(3.))
    );
}

#[cfg(debug_assertions)]
#[gpui::test]
fn chart_readout_follows_keyboard_and_pointer_inside_plot(cx: &mut TestAppContext) {
    use gpui::{Modifiers, point};
    let (_, cx) = focus_story(cx, "Chart");
    let plot = cx.debug_bounds("chart-plot").unwrap();
    let first = cx
        .debug_bounds("chart-readout")
        .expect("first bar on focus");
    assert_eq!(first.size, size(px(128.), px(46.)));
    cx.simulate_keystrokes("right");
    let second = cx.debug_bounds("chart-readout").unwrap();
    assert!((second.left() - first.left() - plot.size.width / 5.).abs() <= px(1.));
    cx.simulate_keystrokes("left left");
    assert_eq!(cx.debug_bounds("chart-readout").unwrap(), first);
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("chart-readout").is_none());
    cx.simulate_mouse_move(
        point(plot.right() - px(2.), plot.bottom() - px(2.)),
        None,
        Modifiers::none(),
    );
    let last = cx.debug_bounds("chart-readout").unwrap();
    assert!(last.right() < plot.right() && last.bottom() < plot.bottom());
    cx.simulate_mouse_move(
        point(plot.right(), plot.bottom() + px(10.)),
        None,
        Modifiers::none(),
    );
    assert!(cx.debug_bounds("chart-readout").is_none());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn divider_uses_its_axis_and_double_click_restores_the_initial_split(cx: &mut TestAppContext) {
    use gpui::{MouseDownEvent, MouseUpEvent, point};
    let (gallery, cx) = focus_story(cx, "Resizable");
    cx.simulate_keystrokes("right down");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Split"), 40));
    let bounds = cx.debug_bounds("resize-example").unwrap();
    let position = point(bounds.left() + bounds.size.width * 0.4, bounds.center().y);
    cx.simulate_event(MouseDownEvent {
        position,
        click_count: 2,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        position,
        click_count: 2,
        ..Default::default()
    });
    gallery.update(cx, |g, cx| {
        assert_eq!(g.story.value("Split"), 35);
        g.story.set("Vertical", 1);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("up left");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Split"), 30));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn scroll_track_centers_thumb_and_continues_dragging(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = focus_story(cx, "Scroll area");
    let handle = gallery.update(cx, |g, cx| {
        g.story.state::<ScrollHandle>(cx).read(cx).clone()
    });
    let track = cx.debug_bounds("scrollbar").unwrap();
    let end = point(track.center().x, track.bottom());
    cx.simulate_mouse_down(track.center(), MouseButton::Left, Modifiers::none());
    // The browser subtracts both track insets when centering the thumb.
    assert!((handle.offset().y + handle.max_offset().y / 2.).abs() < px(4.));
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    assert_eq!(handle.offset().y, -handle.max_offset().y);
    cx.simulate_keystrokes("home down");
    assert_eq!(handle.offset().y, px(-40.));
}
