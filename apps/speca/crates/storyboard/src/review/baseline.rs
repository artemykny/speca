use crate::{Catalog, Control, Gallery, Story};
use gpui::{App, Render};
use std::collections::VecDeque;

/// A committed preview. Revisions share only labels, declared controls and actions.
/// [`Gallery`] implements this for catalogs built with this library.
pub trait Baseline: Render {
    fn modes(section: &str, name: &str) -> Option<&'static [bool]>;
    fn open(
        section: &str,
        name: &str,
        case: Option<&str>,
        dark: bool,
        grid: bool,
        structure: bool,
        cx: &App,
    ) -> Option<Self>;
    fn cases(&self) -> &'static [&'static str];
    fn set_appearance(&mut self, dark: bool, grid: bool);
    fn control(&self, key: &str) -> Option<Control>;
    fn control_index(&self, key: &'static str) -> usize;
    fn set_control_index(&mut self, key: &'static str, value: usize);
    fn actions(&self) -> &VecDeque<String>;
    fn clear_actions(&mut self);

    fn choice(&self, key: &str) -> Option<&'static str> {
        match self.control(key)? {
            Control::Choice(name, options, _) => options.get(self.control_index(name)).copied(),
            _ => None,
        }
    }

    fn toggle(&self, key: &str) -> Option<bool> {
        match self.control(key)? {
            Control::Toggle(name, _) => Some(self.control_index(name) != 0),
            _ => None,
        }
    }
}

impl<C: Catalog> Gallery<C> {
    fn definition(section: &str, name: &str) -> Option<&'static Story<C>> {
        C::STORIES
            .iter()
            .find(|s| s.section.name() == section && s.name == name)
    }
}

impl<C: Catalog> Baseline for Gallery<C> {
    fn modes(section: &str, name: &str) -> Option<&'static [bool]> {
        Some(Self::definition(section, name)?.modes())
    }

    fn open(
        section: &str,
        name: &str,
        case: Option<&str>,
        dark: bool,
        grid: bool,
        structure: bool,
        cx: &App,
    ) -> Option<Self> {
        let story = Self::definition(section, name)?;
        if !story.modes().contains(&structure) {
            return None;
        }
        let case = match case {
            Some(label) => story.cases.iter().position(|&s| s == label)?,
            None => 0,
        };
        let mut gallery = Self::for_story(story, case, dark, cx);
        gallery.structure = structure;
        gallery.grid = grid;
        Some(gallery)
    }

    fn cases(&self) -> &'static [&'static str] {
        self.story.definition.cases
    }

    fn set_appearance(&mut self, dark: bool, grid: bool) {
        if self.theme.dark != dark {
            self.set_dark(dark);
        }
        self.grid = grid;
    }

    fn control(&self, key: &str) -> Option<Control> {
        self.story
            .definition
            .controls
            .iter()
            .find(|c| c.name() == key)
            .copied()
    }

    fn control_index(&self, key: &'static str) -> usize {
        self.story.value(key)
    }

    fn set_control_index(&mut self, key: &'static str, value: usize) {
        self.story.set(key, value);
    }

    fn actions(&self) -> &VecDeque<String> {
        &self.story.actions
    }

    fn clear_actions(&mut self) {
        self.story.actions.clear();
    }
}
