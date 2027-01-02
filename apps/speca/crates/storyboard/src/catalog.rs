use crate::Gallery;
use components::Icon;
use gpui::{AnyElement, AnyEntity, App, AppContext, Context, Entity, Window};
use std::any::TypeId;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

type RenderStory = fn(&Gallery, &mut Window, &mut Context<Gallery>) -> AnyElement;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Foundations,
    Components,
    Views,
    Screens,
}

impl Section {
    pub const ALL: [Self; 4] = [
        Self::Foundations,
        Self::Components,
        Self::Views,
        Self::Screens,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Foundations => "Foundations",
            Self::Components => "Components",
            Self::Views => "Views",
            Self::Screens => "Screens",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Foundations => Icon::Colors,
            Self::Components => Icon::Box,
            Self::Views => Icon::Grid,
            Self::Screens => Icon::Sidebar,
        }
    }
}

pub fn composition_name(structure: bool) -> &'static str {
    if structure { "Structure" } else { "Composed" }
}

pub struct Story {
    pub source_file: &'static str,
    pub section: Section,
    pub group: &'static str,
    pub name: &'static str,
    pub icon: Icon,
    pub description: &'static str,
    pub render: RenderStory,
    pub composable: bool,
    pub cases: &'static [&'static str],
    pub controls: &'static [Control],
    pub full: bool,
    pub interactive: bool,
}

impl Story {
    #[track_caller]
    const fn new(
        section: Section,
        name: &'static str,
        icon: Icon,
        description: &'static str,
        render: RenderStory,
    ) -> Self {
        Self {
            source_file: std::panic::Location::caller().file(),
            section,
            group: section.name(),
            name,
            icon,
            description,
            render,
            composable: false,
            cases: &[],
            controls: &[],
            full: !matches!(section, Section::Components),
            interactive: matches!(section, Section::Components),
        }
    }

    #[track_caller]
    pub const fn foundation(
        name: &'static str,
        icon: Icon,
        description: &'static str,
        render: RenderStory,
    ) -> Self {
        Self::new(Section::Foundations, name, icon, description, render)
    }

    #[track_caller]
    pub const fn component(
        name: &'static str,
        icon: Icon,
        description: &'static str,
        render: RenderStory,
    ) -> Self {
        Self::new(Section::Components, name, icon, description, render)
    }

    #[track_caller]
    pub const fn view(
        name: &'static str,
        icon: Icon,
        description: &'static str,
        render: RenderStory,
    ) -> Self {
        Self::new(Section::Views, name, icon, description, render)
    }

    #[track_caller]
    pub const fn screen(
        name: &'static str,
        icon: Icon,
        description: &'static str,
        render: RenderStory,
    ) -> Self {
        Self::new(Section::Screens, name, icon, description, render)
    }

    pub const fn composable(mut self) -> Self {
        assert!(matches!(self.section, Section::Views));
        self.composable = true;
        self
    }

    /// The toolbar, committed catalog and visual scan use the same structure flags.
    pub fn modes(&self) -> &'static [bool] {
        if self.composable {
            &[true, false]
        } else {
            &[false]
        }
    }

    pub const fn group(mut self, name: &'static str) -> Self {
        self.group = name;
        self
    }

    pub const fn passive(mut self) -> Self {
        self.interactive = false;
        self
    }

    pub const fn cases(mut self, cases: &'static [&'static str]) -> Self {
        self.cases = cases;
        self
    }

    pub const fn controls(mut self, controls: &'static [Control]) -> Self {
        self.controls = controls;
        self
    }

    pub fn group_label(&self) -> &'static str {
        if self.group == Section::Components.name() {
            "Basic components"
        } else {
            self.group
        }
    }

    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().replace(['-', '_'], " ").to_lowercase();
        [self.name, self.group_label(), self.section.name()]
            .iter()
            .any(|label| label.to_lowercase().contains(&query))
    }
}

pub enum Control {
    Choice(&'static str, &'static [&'static str], usize),
    Toggle(&'static str, bool),
}

impl Control {
    fn initial(&self) -> (&'static str, usize) {
        match *self {
            Self::Choice(name, _, index) => (name, index),
            Self::Toggle(name, on) => (name, on.into()),
        }
    }
}

pub struct StoryState {
    pub definition: &'static Story,
    pub case: usize,
    pub actions: VecDeque<String>,
    values: HashMap<&'static str, usize>,
    entities: RefCell<HashMap<TypeId, AnyEntity>>,
}

impl StoryState {
    pub fn new(definition: &'static Story, case: usize) -> Self {
        Self {
            definition,
            case,
            actions: VecDeque::new(),
            values: definition.controls.iter().map(Control::initial).collect(),
            entities: RefCell::default(),
        }
    }

    /// Preserve local control state until the case changes or the preview resets.
    pub fn state<T: Default + 'static>(&self, cx: &mut App) -> Entity<T> {
        self.state_with(cx, T::default)
    }

    pub fn state_with<T: 'static>(&self, cx: &mut App, init: impl FnOnce() -> T) -> Entity<T> {
        self.entities
            .borrow_mut()
            .entry(TypeId::of::<T>())
            .or_insert_with(|| cx.new(|_| init()).into_any())
            .clone()
            .downcast::<T>()
            .expect("story model stored by type")
    }

    pub fn value(&self, key: &'static str) -> usize {
        self.value_or(key, 0)
    }

    pub fn value_or(&self, key: &'static str, initial: usize) -> usize {
        self.values.get(key).copied().unwrap_or(initial)
    }

    pub fn enabled(&self, key: &'static str) -> bool {
        self.value(key) != 0
    }

    pub fn set(&mut self, key: &'static str, value: usize) {
        self.values.insert(key, value);
    }

    pub fn log(&mut self, message: impl Into<String>) {
        self.actions.push_front(message.into());
        self.actions.truncate(100);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stories::{DEFAULT, STORIES};
    use std::collections::HashSet;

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

    #[test]
    fn search_finds_names_and_groups() {
        assert!(DEFAULT.matches("  bUTTon "));
        assert!(DEFAULT.matches("basic components"));
        assert!(DEFAULT.matches("components"));
        assert!(!DEFAULT.matches("workSpace"));
        assert!(STORIES.iter().all(|story| story.matches("")));
    }

    #[test]
    fn actions_keep_most_recent_first() {
        let mut state = StoryState::new(DEFAULT, 0);
        for i in 0..110 {
            state.log(i.to_string());
        }
        assert_eq!(state.actions.len(), 100);
        assert_eq!(state.actions[0], "109");
        assert_eq!(state.actions[99], "10");
    }

    #[test]
    fn reset_rebuilds_the_selected_case() {
        let mut state = StoryState::new(DEFAULT, 0);
        state.set("Disabled", 1);
        state.set("Icon", 1);
        state.log("Clicked");
        state = StoryState::new(state.definition, state.case);
        assert!(state.actions.is_empty());
        assert!(!state.enabled("Disabled"));
        assert_eq!(state.value("Icon"), 0);
    }
}
