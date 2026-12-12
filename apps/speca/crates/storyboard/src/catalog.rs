use crate::Gallery;
use components::Icon;
use gpui::{AnyElement, Context, Window};
use std::collections::{HashMap, VecDeque};

type RenderStory = fn(&Gallery, &mut Window, &mut Context<Gallery>) -> AnyElement;

pub struct Story {
    pub group: &'static str,
    pub name: &'static str,
    pub icon: Icon,
    pub description: &'static str,
    pub render: RenderStory,
    pub cases: &'static [&'static str],
    pub controls: &'static [Control],
    pub full: bool,
    pub interactive: bool,
}

impl Story {
    pub const fn component(
        name: &'static str,
        icon: Icon,
        description: &'static str,
        render: RenderStory,
    ) -> Self {
        Self {
            group: "Components",
            name,
            icon,
            description,
            render,
            cases: &[],
            controls: &[],
            full: false,
            interactive: true,
        }
    }

    pub const fn page(
        group: &'static str,
        name: &'static str,
        icon: Icon,
        description: &'static str,
        render: RenderStory,
    ) -> Self {
        Self {
            group,
            full: true,
            ..Self::component(name, icon, description, render)
        }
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

    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        self.name.to_lowercase().contains(&query) || self.group.to_lowercase().contains(&query)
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
}

impl StoryState {
    pub fn new(definition: &'static Story, case: usize) -> Self {
        Self {
            definition,
            case,
            actions: VecDeque::new(),
            values: definition.controls.iter().map(Control::initial).collect(),
        }
    }

    pub fn value(&self, key: &'static str) -> usize {
        self.values.get(key).copied().unwrap_or_default()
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
    fn stories_have_unique_names_and_valid_controls() {
        let mut names = HashSet::new();
        for story in STORIES {
            assert!(names.insert(story.name), "Duplicate story {}", story.name);
            assert!(
                !story.full || story.controls.is_empty(),
                "Full pages have no control panel"
            );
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
        assert!(names.contains(DEFAULT.name));
    }

    #[test]
    fn search_finds_names_and_groups() {
        assert!(DEFAULT.matches("  bUTTon "));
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
        state.log("Clicked");
        state = StoryState::new(state.definition, state.case);
        assert!(state.actions.is_empty());
        assert!(!state.enabled("Disabled"));
        assert_eq!(state.value("Icon"), 1);
    }
}
