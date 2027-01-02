use super::*;
use crate::models::{
    fields::Kind::{self, Array, Choice, Entity, Markdown, Number, Text},
    inspector::Group::{Brief, Content},
};
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use std::{cell::Cell, rc::Rc};

fn package(name: &'static str, types: &[&'static str]) -> Package {
    Package {
        name,
        types: types
            .iter()
            .map(|&name| {
                let (fields, children) = match name {
                    "Project" => (
                        vec![
                            Field::new(Brief, "Goal", Markdown),
                            Field::new(
                                Content,
                                "Stage",
                                Choice(&["Planning", "In progress", "Done"]),
                            ),
                        ],
                        vec![
                            ("Next release", "Release", true),
                            ("Backlog", "Feature", false),
                            ("Initiatives", "Initiative", false),
                        ],
                    ),
                    "Feature" => (
                        vec![
                            Field::new(Brief, "Intent", Markdown),
                            Field::new(Brief, "Audience", Text),
                            Field::new(Brief, "Success metric", Text),
                            Field::new(Content, "Summary", Markdown),
                            Field::new(Content, "Status", Choice(&["Draft", "In review", "Ready"])),
                            Field::new(Content, "Priority", Choice(&["High", "Medium", "Low"])),
                            Field::new(Content, "Estimate", Number),
                            Field::new(Content, "Acceptance criteria", Markdown),
                            Field::new(Content, "Labels", Array(&Kind::Text)),
                        ],
                        vec![
                            ("Overview", "Specification", true),
                            ("Steps", "Specification", false),
                            ("Rules", "Specification", false),
                        ],
                    ),
                    "Service" => (vec![Field::new(Content, "Source", Entity("Code"))], vec![]),
                    _ => (vec![], vec![]),
                };
                RootType {
                    name,
                    fields,
                    children: children
                        .into_iter()
                        .map(|(name, kind, named)| ChildField {
                            name,
                            kind: Some(kind),
                            named,
                        })
                        .collect(),
                }
            })
            .collect(),
    }
}

fn options() -> SetupOptions {
    SetupOptions {
        folder: "checkout",
        repository: Repository::Folder { has_files: true },
        check_brief: Box::new(|_| false),
        install_package: Box::new(|_, _| Ok(())),
        marketplaces: vec![
            Marketplace {
                name: "Community".into(),
                packages: vec![
                    package(
                        "Product",
                        &[
                            "Project",
                            "Product roadmap",
                            "Feature",
                            "Release",
                            "Initiative",
                            "Experiment",
                        ],
                    ),
                    package(
                        "Engineering",
                        &["Application", "Service", "API", "Database"],
                    ),
                    package("Design", &["Prototype"]),
                    package("Documentation", &["Handbook"]),
                ],
            },
            Marketplace {
                name: "Internal company".into(),
                packages: vec![
                    package("Research", &["Study", "Survey"]),
                    package("Delivery", &["Milestone"]),
                    package("Content", &["Article"]),
                    package("Operations", &["Deployment"]),
                ],
            },
        ],
        connect: |_| vec![package("Team projects", &["Project"])],
        marketplace_url: "https://git.example.com/team/marketplace.git",
        marketplace_name: "Team",
    }
}

fn setup(
    cx: &mut TestAppContext,
    options: SetupOptions,
) -> (gpui::Entity<WorkspaceSetup>, &mut VisualTestContext) {
    let (setup, cx) = cx.add_window_view(|_, _| WorkspaceSetup::new(options, Theme::light()));
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    (setup, cx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let target = cx.debug_bounds(selector).expect(selector);
    cx.simulate_click(target.center(), Modifiers::none());
}

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn labels(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
}

#[gpui::test]
fn edits_the_initial_branch_and_finishes_setup(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx, options());
    assert!(cx.debug_bounds("untracked-files").is_some());
    assert!(labels(cx).contains("Workspace (new local type)"));
    click(cx, "edit-initial-branch");
    frame(cx);
    cx.simulate_input("bad..branch");
    cx.simulate_keystrokes("enter");
    assert!(labels(cx).contains("Enter a valid branch name."));
    click(cx, "initialize-workspace");
    assert!(cx.debug_bounds("setup-opened").is_none());
    click(cx, "setup-branch-input");
    cx.simulate_keystrokes("escape");
    assert!(labels(cx).contains("Change initial branch, main"));
    click(cx, "edit-initial-branch");
    frame(cx);
    cx.simulate_input("trunk");
    cx.simulate_keystrokes("enter");
    assert!(labels(cx).contains("Change initial branch, trunk"));
    click(cx, "initialize-workspace");
    assert!(labels(cx).contains("Workspace initialized"));
    assert!(!labels(cx).contains("trunk"));
    let finished = Rc::new(Cell::new(false));
    let event = finished.clone();
    let _subscription =
        cx.update(|_, cx| cx.subscribe(&view, move |_, _: &SetupFinished, _| event.set(true)));
    click(cx, "finish-setup");
    assert!(finished.get());
}

#[gpui::test]
fn only_new_repositories_allow_branch_edits(cx: &mut TestAppContext) {
    let (_, cx) = setup(
        cx,
        SetupOptions {
            repository: Repository::Git { branch: "develop" },
            ..options()
        },
    );
    assert!(cx.debug_bounds("edit-initial-branch").is_none());
    click(cx, "current-branch");
    assert!(cx.debug_bounds("setup-branch-input").is_none());
    click(cx, "local-types");
    assert!(cx.debug_bounds("choose-root").is_some());
    assert!(cx.debug_bounds("dialog-panel").is_none());
    click(cx, "initialize-workspace");
    assert!(labels(cx).contains("Workspace initialized"));
    assert!(!labels(cx).contains("develop"));
}

#[gpui::test]
fn canceling_setup_in_an_empty_folder_returns_to_the_initial_branch(cx: &mut TestAppContext) {
    let (_, cx) = setup(
        cx,
        SetupOptions {
            repository: Repository::Folder { has_files: false },
            ..options()
        },
    );
    assert!(cx.debug_bounds("untracked-files").is_none());
    click(cx, "edit-initial-branch");
    frame(cx);
    cx.simulate_input("trunk");
    cx.simulate_keystrokes("enter");
    click(cx, "cancel-setup");
    click(cx, "return-to-setup");
    assert!(labels(cx).contains("Change initial branch, main"));
}

#[gpui::test]
fn existing_brief_blocks_initialization(cx: &mut TestAppContext) {
    let (_, cx) = setup(
        cx,
        SetupOptions {
            repository: Repository::Git { branch: "develop" },
            check_brief: Box::new(|_| true),
            ..options()
        },
    );
    assert!(labels(cx).contains("brief.md already exists"));
    click(cx, "initialize-workspace");
    assert!(cx.debug_bounds("current-branch").is_some());
}

#[gpui::test]
fn brief_conflict_during_initialization_preserves_branch_and_root_type(cx: &mut TestAppContext) {
    let brief = Rc::new(Cell::new(false));
    let observed = brief.clone();
    let (_, cx) = setup(
        cx,
        SetupOptions {
            check_brief: Box::new(move |folder| {
                assert_eq!(folder, "checkout");
                observed.get()
            }),
            ..options()
        },
    );
    click(cx, "edit-initial-branch");
    frame(cx);
    cx.simulate_input("trunk");
    cx.simulate_keystrokes("tab");
    frame(cx);
    assert!(labels(cx).contains("Change initial branch, trunk"));
    click(cx, "choose-root");
    click(cx, "package-Product");
    click(cx, "select-Project");
    frame(cx);
    assert!(cx.debug_bounds("brief-conflict").is_none());
    brief.set(true);
    click(cx, "initialize-workspace");
    assert!(labels(cx).contains("brief.md already exists"));
    assert!(labels(cx).contains("Change initial branch, trunk"));
    click(cx, "initialize-workspace");
    assert!(labels(cx).contains("Project · Product"));
    assert!(cx.debug_bounds("setup-opened").is_none());
}

#[gpui::test]
fn selects_on_the_row_and_only_previews_with_the_zoom_button(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx, options());
    let initial = cx.debug_bounds("choose-root").unwrap();
    let files = cx.debug_bounds("local-types").unwrap();
    click(cx, "choose-root");
    frame(cx);
    click(cx, "package-Product");
    let project = cx.debug_bounds("select-Project").unwrap();
    let zoom = cx.debug_bounds("preview-Project").unwrap();
    assert!(project.right() <= zoom.left());
    assert_eq!(project.center().y, zoom.center().y);
    assert!(!labels(cx).contains("Expand Project"));
    assert!(labels(cx).contains("Preview Project"));
    click(cx, "preview-Project");
    frame(cx);
    assert!(cx.debug_bounds("type-list").is_none());
    let details = labels(cx);
    assert!(details.contains("Named child, Next release, Release"));
    assert!(details.contains("Collection, Backlog, Feature"));
    assert!(details.contains("Collection, Initiatives, Initiative"));
    assert!(
        cx.debug_bounds("detail-Next release").unwrap().bottom()
            <= cx.debug_bounds("detail-Backlog").unwrap().top()
    );
    assert!(labels(cx).contains("Content, Stage, Select one of Planning, In progress, Done"));
    click(cx, "back-to-types");
    assert_eq!(cx.debug_bounds("select-Project").unwrap(), project);
    click(cx, "close-picker");
    assert!(labels(cx).contains("Workspace (new local type)"));
    click(cx, "choose-root");
    click(cx, "package-Product");
    click(cx, "select-Project");
    frame(cx);
    assert!(cx.debug_bounds("dialog-panel").is_none());
    assert!(labels(cx).contains("Project · Product"));
    assert_eq!(cx.debug_bounds("choose-root").unwrap(), initial);
    assert_eq!(cx.debug_bounds("local-types").unwrap(), files);
    click(cx, "choose-root");
    frame(cx);
    assert!(cx.debug_bounds("select-Project").is_none());
    click(cx, "package-Product");
    click(cx, "preview-Feature");
    frame(cx);
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert!(cx.debug_bounds("type-list").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("type-list").is_none());
    assert!(labels(cx).contains("Project · Product"));
    click(cx, "initialize-workspace");
    assert!(labels(cx).contains("Workspace initialized"));
    assert!(!labels(cx).contains("Project · Product"));
    assert!(cx.debug_bounds("local-types").is_none());
}

#[gpui::test]
fn previews_all_fields_and_preserves_the_picker_until_selection(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx, options());
    click(cx, "choose-root");
    frame(cx);
    cx.simulate_input("feature");
    click(cx, "preview-Feature");
    frame(cx);
    assert!(cx.debug_bounds("type-list").is_none());
    let fields = labels(cx);
    assert_eq!(fields.matches("Brief, ").count(), 3);
    assert_eq!(fields.matches("Content, ").count(), 6);
    assert!(!fields.contains("example"));
    assert!(fields.contains("Brief, Intent, Markdown"));
    assert!(fields.contains("Content, Labels, Array · String"));
    assert!(fields.contains("Content, Estimate, Number"));
    assert!(fields.contains("Content, Status, Select one of Draft, In review, Ready"));
    assert!(fields.contains("Named child, Overview, Specification"));
    assert!(fields.contains("Collection, Steps, Specification"));
    assert!(fields.contains("Collection, Rules, Specification"));
    assert!(!fields.contains("TextInput"));
    assert!(
        cx.debug_bounds("detail-Intent").unwrap().bottom()
            <= cx.debug_bounds("detail-Summary").unwrap().top()
    );
    cx.simulate_resize(size(px(820.), px(420.)));
    frame(cx);
    let list = cx.debug_bounds("type-fields").unwrap();
    let action = cx.debug_bounds("use-type").unwrap();
    assert!(action.top() >= list.bottom());
    let last = cx.debug_bounds("detail-Labels").unwrap();
    assert!(
        last.bottom() > list.bottom(),
        "last {last:?}, list {list:?}, button {action:?}"
    );
    cx.simulate_keystrokes("end");
    frame(cx);
    assert!(list.contains(&cx.debug_bounds("detail-Labels").unwrap().center()));
    assert!(list.contains(&cx.debug_bounds("detail-Rules").unwrap().center()));
    assert_eq!(cx.debug_bounds("use-type").unwrap(), action);
    cx.simulate_resize(size(px(820.), px(600.)));
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert!(cx.debug_bounds("preview-Feature").is_some());
    assert!(cx.debug_bounds("preview-Project").is_none());
    assert!(labels(cx).contains("Workspace (new local type)"));
    click(cx, "preview-Feature");
    click(cx, "back-to-types");
    assert!(cx.debug_bounds("preview-Feature").is_some());
    click(cx, "preview-Feature");
    click(cx, "use-type");
    assert!(labels(cx).contains("Feature · Product"));
    assert!(cx.debug_bounds("dialog-panel").is_none());
}

#[gpui::test]
fn opens_marketplaces_with_packages_collapsed(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx, options());
    click(cx, "choose-root");
    frame(cx);
    let community = cx.debug_bounds("marketplace-Community").unwrap();
    let internal = cx.debug_bounds("marketplace-Internal company").unwrap();
    assert!(community.bottom() <= cx.debug_bounds("package-Product").unwrap().top());
    assert!(cx.debug_bounds("package-Documentation").unwrap().bottom() <= internal.top());
    assert!(internal.bottom() <= cx.debug_bounds("package-Research").unwrap().top());
    assert!(cx.debug_bounds("preview-Project").is_none());
    assert!(cx.debug_bounds("preview-Study").is_none());
    click(cx, "marketplace-Community");
    assert!(cx.debug_bounds("package-Product").is_none());
    click(cx, "package-Research");
    click(cx, "preview-Study");
    assert!(labels(cx).contains("Use Study"));
    click(cx, "back-to-types");
    click(cx, "preview-Survey");
    assert!(labels(cx).contains("Children, None"));
    click(cx, "back-to-types");
    click(cx, "package-Research");
    assert!(cx.debug_bounds("select-Study").is_none());
    click(cx, "marketplace-Community");
    click(cx, "package-Product");
    let product = cx.debug_bounds("package-Product").unwrap();
    let engineering = cx.debug_bounds("package-Engineering").unwrap();
    for id in ["preview-Project", "preview-Feature", "preview-Experiment"] {
        let row = cx.debug_bounds(id).unwrap();
        assert!(product.bottom() <= row.top() && row.bottom() <= engineering.top());
    }
    assert!(cx.debug_bounds("preview-Application").is_none());
    click(cx, "close-picker");
    click(cx, "choose-root");
    assert!(cx.debug_bounds("marketplace-Community").is_some());
    assert!(cx.debug_bounds("package-Product").is_some());
    assert!(cx.debug_bounds("preview-Project").is_none());
}

#[gpui::test]
fn searches_across_marketplaces_and_reveals_matching_packages(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx, options());
    click(cx, "choose-root");
    frame(cx);
    cx.simulate_input("engineering");
    assert!(cx.debug_bounds("package-Product").is_none());
    assert!(cx.debug_bounds("preview-Project").is_none());
    assert!(cx.debug_bounds("preview-API").is_some());
    assert!(cx.debug_bounds("preview-Database").is_some());
    assert!(cx.debug_bounds("marketplace-Internal company").is_none());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("roadmap");
    assert!(cx.debug_bounds("package-Product").is_some());
    assert!(cx.debug_bounds("preview-Product roadmap").is_some());
    assert!(cx.debug_bounds("preview-Project").is_none());
    assert!(cx.debug_bounds("package-Engineering").is_none());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("internal company");
    assert!(cx.debug_bounds("marketplace-Community").is_none());
    assert!(cx.debug_bounds("preview-Study").is_some());
    cx.simulate_keystrokes("ctrl-a backspace");
    assert!(cx.debug_bounds("marketplace-Community").is_some());
    assert!(cx.debug_bounds("package-Research").is_some());
    assert!(cx.debug_bounds("preview-Study").is_none());
}

#[gpui::test]
fn keyboard_navigation_highlights_types_and_enter_selects(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx, options());
    click(cx, "choose-root");
    frame(cx);
    cx.simulate_keystrokes("up");
    let list = cx.debug_bounds("type-list").unwrap();
    assert!(list.contains(&cx.debug_bounds("select-Deployment").unwrap().center()));
    assert!(cx.debug_bounds("type-fields").is_none());
    cx.simulate_keystrokes("down");
    assert!(list.contains(&cx.debug_bounds("select-Project").unwrap().center()));
    cx.simulate_keystrokes("enter");
    assert!(labels(cx).contains("Project · Product"));
    click(cx, "choose-root");
    frame(cx);
    cx.simulate_input("service");
    click(cx, "preview-Service");
    assert!(labels(cx).contains("Content, Source, Code"));
    click(cx, "back-to-types");
    frame(cx);
    cx.simulate_keystrokes("enter");
    assert!(labels(cx).contains("Service · Engineering"));
}

#[gpui::test]
fn connects_a_catalog_and_recovers_from_a_failed_install(cx: &mut TestAppContext) {
    let attempts = Rc::new(Cell::new(0));
    let counter = attempts.clone();
    let (_, cx) = setup(
        cx,
        SetupOptions {
            install_package: Box::new(move |market, package| {
                assert_eq!(market.name, "Team");
                assert_eq!(package.name, "Team projects");
                counter.set(counter.get() + 1);
                if counter.get() == 1 {
                    Err("The package repository didn’t respond.")
                } else {
                    Ok(())
                }
            }),
            ..options()
        },
    );
    click(cx, "choose-root");
    click(cx, "connect-marketplace");
    frame(cx);
    cx.simulate_input("invalid");
    click(cx, "connect");
    assert!(cx.debug_bounds("market-url").is_some());
    click(cx, "market-url");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("https://git.example.com/team/catalog.git");
    click(cx, "connect");
    assert!(cx.debug_bounds("marketplace-Team").is_some());
    assert!(cx.debug_bounds("marketplace-Community").is_some());
    assert!(cx.debug_bounds("preview-Project").is_none());
    click(cx, "package-Team projects");
    click(cx, "select-Project");
    assert!(cx.debug_bounds("type-list").is_some());
    assert!(cx.debug_bounds("install-failed").is_some());
    assert!(cx.debug_bounds("setup-opened").is_none());
    assert!(labels(cx).contains("Try again"));
    assert_eq!(attempts.get(), 1);
    click(cx, "use-type");
    assert_eq!(attempts.get(), 2);
    assert!(labels(cx).contains("Project · Team projects"));
    click(cx, "choose-root");
    click(cx, "use-local");
    assert!(labels(cx).contains("Workspace (new local type)"));
    assert!(cx.debug_bounds("dialog-panel").is_none());
}
