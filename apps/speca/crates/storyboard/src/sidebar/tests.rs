#![cfg(debug_assertions)]

use crate::{Catalog, Project, Story, tests::Demo};
use gpui::{AnyElement, Context, TestAppContext, Window, div, prelude::*};

struct Nested;
type Gallery = crate::Gallery<Nested>;

fn render(_: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    div().into_any_element()
}

impl Catalog for Nested {
    type Icon = ();
    type Before = Gallery;
    const PROJECT: Option<Project<'static>> = Demo::PROJECT;
    const STORIES: &'static [Story<Self>] = &[
        Story::component("Badge", (), "", render),
        Story::component("Icon", (), "", render).group("Symbols"),
        Story::component("Card", (), "", render).uses(&["Icon", "Badge"]),
        Story::component("Panel", (), "", render).uses(&["Card", "Badge", "Label"]),
        Story::component("Label", (), "", render),
        Story::component("A", (), "", render).uses(&["B"]),
        Story::component("B", (), "", render).uses(&["A"]),
        Story::view("Editor", (), "", render).uses(&["Label"]),
    ];
}

fn click(cx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect(selector);
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
}

#[gpui::test]
fn nested_stories_follow_their_only_parent_and_cycles_remain_reachable(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.run_until_parked();
    let mut top = |name| cx.debug_bounds(name).expect(name).top();
    assert!(top("story-Panel") < top("story-Card"));
    assert!(top("story-Card") < top("story-Icon"));
    for name in ["story-A", "story-B"] {
        assert!(cx.debug_bounds(name).is_some());
    }

    click(cx, "disclosure-Card");
    assert!(cx.debug_bounds("story-Icon").is_none());
    cx.simulate_keystrokes("right");
    assert!(cx.debug_bounds("story-Icon").is_some());
    cx.simulate_keystrokes("left");
    assert!(cx.debug_bounds("story-Icon").is_none());
    click(cx, "disclosure-Panel");
    assert!(cx.debug_bounds("story-Card").is_none());
    assert!(cx.debug_bounds("story-Badge").is_some());
    assert!(cx.debug_bounds("story-Label").is_some());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.definition.name, "Badge"));

    click(cx, "story-Panel");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.definition.name, "Panel"));
    cx.simulate_keystrokes("ctrl-k b a s i c");
    assert!(cx.debug_bounds("story-Icon").is_some());
    cx.simulate_keystrokes("ctrl-k i c o n enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story_path(), ["Panel", "Card", "Icon"])
    });
    for name in ["story-Panel", "story-Card", "story-Icon"] {
        assert!(cx.debug_bounds(name).is_some(), "{name}");
    }
}

#[gpui::test]
fn changed_filter_finds_a_descendant_under_a_collapsed_parent(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.changes.sources.insert("Icon".into());
        gallery
    });
    cx.run_until_parked();
    click(cx, "disclosure-Panel");
    click(cx, "filter-Changed");
    assert!(cx.debug_bounds("story-Icon").is_some());
    assert!(cx.debug_bounds("story-Card").is_none());
    assert!(cx.debug_bounds("story-Panel").is_none());
    click(cx, "filter-All");
    assert!(cx.debug_bounds("story-Icon").is_some());
    click(cx, "disclosure-Panel");
    click(cx, "filter-Changed");
    click(cx, "filter-All");
    assert!(cx.debug_bounds("story-Icon").is_some());
}
