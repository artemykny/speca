use crate::{
    Gallery,
    tests::{click, open_case},
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};

fn open<'a>(
    cx: &'a mut TestAppContext,
    title: &str,
    case: &str,
) -> (Entity<Gallery>, &'a mut VisualTestContext) {
    let (gallery, cx) = open_case(cx, title, (!case.is_empty()).then_some(case));
    cx.simulate_resize(size(px(820.), px(600.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    (gallery, cx)
}

fn labels(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
}

#[gpui::test]
fn install_failure_and_retry_are_visible_without_input(cx: &mut TestAppContext) {
    let (gallery, cx) = open(cx, "Root type picker", "Install failed");
    let panel = cx.debug_bounds("dialog-panel").unwrap();
    let alert = cx.debug_bounds("install-failed").unwrap();
    let retry = cx.debug_bounds("use-type").unwrap();
    let results = cx.debug_bounds("type-list").unwrap();
    assert!(alert.contains(&retry.center()));
    let delivery = cx.debug_bounds("package-Delivery").unwrap();
    assert!(delivery.bottom() <= results.bottom());
    assert!(alert.top() >= results.bottom());
    assert!(panel.contains(&alert.center()));
    for text in [
        "Couldn’t install Product",
        "The package repository didn’t respond.",
        "Try again",
    ] {
        assert!(labels(cx).contains(text), "{text}");
    }

    for button in [
        "use-type",
        "select-Project",
        "connect-marketplace",
        "close-picker",
    ] {
        click(cx, button);
        assert_eq!(cx.debug_bounds("install-failed"), Some(alert));
        assert_eq!(cx.debug_bounds("use-type"), Some(retry));
        assert_eq!(cx.debug_bounds("type-list"), Some(results));
    }

    gallery.update(cx, |g, cx| g.set_structure(true, cx));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("dialog-panel"), Some(panel));
    assert_eq!(cx.debug_bounds("install-failed"), Some(alert));
    assert_eq!(cx.debug_bounds("slot-Marketplace tree"), Some(results));
    assert!(cx.debug_bounds("type-list").is_none());
}

#[gpui::test]
fn setup_screen_keeps_the_initial_folder_review(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, "Workspace setup", "");
    assert!(cx.debug_bounds("workspace-setup").is_some());
    assert!(cx.debug_bounds("composition").is_none());
    assert!(cx.debug_bounds("structure-placeholder").is_none());
    let field = cx.debug_bounds("choose-root").unwrap();
    for button in [
        "edit-initial-branch",
        "choose-root",
        "cancel-setup",
        "initialize-workspace",
    ] {
        click(cx, button);
        assert_eq!(cx.debug_bounds("choose-root"), Some(field));
        assert!(cx.debug_bounds("setup-branch-input").is_none());
        assert!(cx.debug_bounds("dialog-panel").is_none());
        assert!(cx.debug_bounds("setup-opened").is_none());
        assert!(labels(cx).contains("Workspace (new local type)"));
    }
}

#[gpui::test]
fn folder_review_preserves_the_conflict_in_both_modes(cx: &mut TestAppContext) {
    let (gallery, cx) = open(cx, "Folder review", "Brief conflict");
    let conflict = cx.debug_bounds("brief-conflict").unwrap();
    let confirm = cx.debug_bounds("initialize-workspace").unwrap();
    assert!(labels(cx).contains("brief.md already exists"));
    assert!(cx.debug_bounds("choose-root").is_some());
    gallery.update(cx, |g, cx| g.set_structure(true, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("slot-Root entity type").is_some());
    assert!(cx.debug_bounds("choose-root").is_none());
    assert_eq!(cx.debug_bounds("brief-conflict"), Some(conflict));
    assert_eq!(cx.debug_bounds("initialize-workspace"), Some(confirm));
}

#[gpui::test]
fn root_type_details_show_fields_and_children_without_a_picker(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, "Root type details", "");
    let content = labels(cx);
    assert!(content.contains("Content, Stage, Select one of Planning, In progress, Done"));
    assert!(content.contains("Named child, Next release, Release"));
    assert!(content.contains("Collection, Backlog, Feature"));
    assert!(cx.debug_bounds("type-list").is_none());
    click(cx, "back-to-types");
    assert!(cx.debug_bounds("type-fields").is_some());
}

#[gpui::test]
fn connection_form_does_not_open_a_marketplace(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, "Marketplace connection", "Default");
    click(cx, "connect");
    assert!(cx.debug_bounds("market-url").is_some());
    assert!(cx.debug_bounds("market-name").is_some());
    assert!(cx.debug_bounds("type-list").is_none());
}

#[gpui::test]
fn invalid_branch_shows_its_editor_and_warning(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, "Folder review", "Invalid branch");
    assert!(cx.debug_bounds("setup-branch-input").is_some());
    assert!(labels(cx).contains("Enter a valid branch name."));
}

#[gpui::test]
fn invalid_url_shows_its_warning_without_submitting(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, "Marketplace connection", "Invalid URL");
    assert!(labels(cx).contains("Enter a Git repository URL."));
}

#[gpui::test]
fn no_results_shows_the_query_without_running_a_search(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, "Root type picker", "No results");
    assert!(cx.debug_bounds("no-matching-types").is_some());
    assert!(labels(cx).contains("Invoice"));
    assert!(cx.debug_bounds("select-Project").is_none());
}
