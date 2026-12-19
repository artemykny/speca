use super::*;
use crate::{catalog::StoryState, stories::left_sidebar::click, tests::focus_story};
use gpui::{Modifiers, TestAppContext, VisualTestContext, point, size};

fn start_edit(cx: &mut VisualTestContext, selector: &'static str) {
    click(cx, selector);
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("entity-editor").is_some());
}

fn save(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(cx.debug_bounds("entity-editor").is_none());
}

#[test]
fn each_workspace_entry_has_a_view_and_a_unique_name() {
    let mut names = std::collections::HashSet::new();
    for &path in ENTRIES {
        let name = file_name(path);
        assert!(names.insert(name), "Duplicate entity name {name}");
        if let Some(parent) = parent(path) {
            assert!(ENTRIES.contains(&parent), "Missing parent for {path}");
        }
        let kind = Inspector::kind(name);
        if kind == "Entity type" {
            sample::schema(name);
        } else if sample::fields(name).1.is_some() {
            sample::schema(kind);
        }
    }
}

#[gpui::test]
fn parent_and_child_navigation_show_only_direct_children(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(960.), px(800.)));
    cx.run_until_parked();
    click(cx, "entity-Outdated");
    assert!(cx.debug_bounds("popover").is_some());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_keystrokes("escape");
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("entity-Design/").is_some());
    assert!(cx.debug_bounds("field-Body").is_none());
    assert!(cx.debug_bounds("child-Design/Receipt").is_some());
    assert!(cx.debug_bounds("child-Product/Checkout").is_none());
    click(cx, "entity-parent");
    click(cx, "child-Product/");
    assert!(
        cx.debug_bounds("child-Product/Emails/Order emails")
            .is_none()
    );
    click(cx, "child-Product/Emails/");
    click(cx, "child-Product/Emails/Order emails");
    assert!(
        cx.debug_bounds("entity-Product/Emails/Order emails")
            .is_some()
    );
    assert!(cx.debug_bounds("field-Summary").is_some());
}

#[gpui::test]
fn edit_or_cancel_and_reset_without_changing_siblings(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(960.), px(800.)));
    cx.run_until_parked();
    click(cx, "entity-parent");
    click(cx, "child-Design/Receipt");
    start_edit(cx, "edit-Intent");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Discard this change.");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("entity-Fresh").is_some());
    start_edit(cx, "edit-Intent");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Show an itemized receipt.");
    save(cx);
    assert!(cx.debug_bounds("entity-Outdated").is_some());
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("entity-Fresh").is_some());
    click(cx, "child-Design/Receipt");
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story
                .state::<Inspector>(cx)
                .read(cx)
                .text("Receipt", "Intent", ""),
            "Show an itemized receipt."
        );
        g.story = StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "entity-parent");
    click(cx, "child-Design/Receipt");
    assert!(cx.debug_bounds("entity-Fresh").is_some());
}

#[gpui::test]
fn workspace_updates_the_inspector_and_tracks_comments_by_entity(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1380.), px(910.)));
    cx.run_until_parked();
    click(cx, "file-Product/Cart");
    start_edit(cx, "edit-Summary");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Update the total immediately.");
    save(cx);
    assert!(cx.debug_bounds("entity-Fresh").is_some());
    click(cx, "file-Product/Checkout");
    assert!(cx.debug_bounds("entity-Outdated").is_some());
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("tab-Product").is_some());
    click(cx, "child-Product/Orders");
    assert!(cx.debug_bounds("status-Fresh").is_some());
    start_edit(cx, "add-comment");
    cx.simulate_input("   ");
    let dialog = cx.debug_bounds("dialog-panel").unwrap();
    cx.simulate_click(
        point(dialog.right() - px(64.), dialog.bottom() - px(42.)),
        Modifiers::none(),
    );
    assert!(cx.debug_bounds("entity-editor").is_some());
    click(cx, "entity-editor");
    cx.simulate_input("  Include the tracking number. ");
    save(cx);
    assert!(cx.debug_bounds("status-Outdated").is_some());
    assert!(cx.debug_bounds("comment-0").is_some());
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story.state::<Inspector>(cx).read(cx).comments("Orders"),
            ["Include the tracking number."]
        );
    });
    click(cx, "Back");
    assert!(cx.debug_bounds("comment-0").is_none());
    click(cx, "Forward");
    assert!(cx.debug_bounds("comment-0").is_some());
}
