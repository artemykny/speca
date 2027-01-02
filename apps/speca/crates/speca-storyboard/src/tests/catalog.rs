use crate::stories::{DEFAULT, STORIES};
use std::collections::HashSet;
use storyboard::{Control, Section};

#[test]
fn sections_and_groups_are_contiguous_in_the_sidebar() {
    let sections = STORIES.chunk_by(|a, b| a.section == b.section);
    assert_eq!(
        sections.clone().map(|s| s[0].section).collect::<Vec<_>>(),
        Section::ALL
    );
    for section in sections {
        let mut labels = HashSet::new();
        for group in section.chunk_by(|a, b| a.group_label() == b.group_label()) {
            let label = group[0].group_label();
            assert!(labels.insert(label), "Split group {label}");
        }
    }
}

#[test]
fn stories_have_unique_names_and_valid_controls() {
    let mut names = HashSet::new();
    for story in STORIES {
        assert!(
            names.insert(story.name.to_lowercase()),
            "Duplicate story {}",
            story.name
        );
        assert!(
            story.matches(story.name),
            "Unsearchable story {}",
            story.name
        );
        assert!(
            !story.full || story.controls.is_empty(),
            "Full pages have no control panel"
        );
        if story.section == Section::Views {
            assert_ne!(story.group, "Views", "Ungrouped view {}", story.name);
            assert!(
                !story
                    .cases
                    .iter()
                    .any(|case| matches!(*case, "Structure" | "Composed")),
                "Composition case in {}",
                story.name
            );
        } else {
            assert!(!story.composable, "{}", story.name);
        }
        if story.section == Section::Screens {
            assert!(story.cases.is_empty(), "{}", story.name);
        }
        let mut cases = HashSet::new();
        for case in story.cases {
            assert!(cases.insert(case), "Duplicate case in {}", story.name);
        }
        let mut keys = HashSet::new();
        for control in story.controls {
            let (name, default) = control.initial();
            assert!(keys.insert(name), "Duplicate control in {}", story.name);
            if let Control::Choice(_, choices, _) = control {
                assert!(default < choices.len(), "{} / {name}", story.name);
            }
        }
    }
    assert!(names.contains(&DEFAULT.name.to_lowercase()));
}

#[test]
fn every_control_has_a_preview() {
    let directory =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../components/src/controls");
    let previews = STORIES
        .iter()
        .filter(|s| !s.full)
        .map(|s| s.name.to_lowercase().replace(' ', "_"))
        .collect::<HashSet<_>>();
    let mut missing = vec![];
    for entry in directory.read_dir().unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            let name = path.file_stem().unwrap().to_str().unwrap();
            if !previews.contains(name) {
                missing.push(name.to_owned());
            }
        }
    }
    assert!(missing.is_empty(), "Missing previews for {missing:?}");
}
