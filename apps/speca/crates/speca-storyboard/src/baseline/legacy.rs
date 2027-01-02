#[cfg(storyboard_fixtures)]
extern crate self as fixtures;
#[cfg(storyboard_fixtures)]
include!(env!("STORYBOARD_FIXTURES"));

#[allow(clippy::all)]
mod stage {
    include!(concat!(env!("STORYBOARD_SRC"), "/stage.rs"));
}

use catalog::{Control, StoryState};
use gpui::{Context, Window, div, prelude::*, px};
use std::collections::VecDeque;

// Revisions from before the mode toggle have no Story::modes. Rust prefers the
// inherent method when present, so the archived catalog owns the answer thereafter.
#[allow(dead_code)]
trait LegacyModes {
    fn modes(&self) -> &'static [bool];
}

impl LegacyModes for catalog::Story {
    fn modes(&self) -> &'static [bool] {
        if self.name == "Window layout" {
            &[true]
        } else {
            &[false]
        }
    }
}

pub struct Gallery {
    story: StoryState,
    #[allow(dead_code)] // Only newer stage implementations read this.
    structure: bool,
    theme: Theme,
    grid: bool,
}

impl Gallery {
    fn definition(section: &str, name: &str) -> Option<&'static catalog::Story> {
        COMMIT?;
        stories::STORIES.iter().find(|s| {
            // Foundations used to live inside Components. The old Changes view
            // must never appear as the baseline for the new Changes screen.
            let previous_section = if s.group == "Foundations" {
                s.group
            } else {
                s.section.name()
            };
            previous_section == section && s.name == name
        })
    }
}

impl storyboard::Baseline for Gallery {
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
        _cx: &gpui::App,
    ) -> Option<Self> {
        let definition = Self::definition(section, name)?;
        if !definition.modes().contains(&structure) {
            return None;
        }
        let case = match case {
            Some(label) => definition.cases.iter().position(|&s| s == label)?,
            None => 0,
        };
        Some(Self {
            story: StoryState::new(definition, case),
            structure,
            theme: if dark { Theme::dark() } else { Theme::light() },
            grid,
        })
    }

    fn cases(&self) -> &'static [&'static str] {
        self.story.definition.cases
    }

    fn set_appearance(&mut self, dark: bool, grid: bool) {
        self.theme = if dark { Theme::dark() } else { Theme::light() };
        self.grid = grid;
    }

    fn control(&self, key: &str) -> Option<storyboard::Control> {
        self.story
            .definition
            .controls
            .iter()
            .find_map(|control| match *control {
                Control::Choice(name, options, index) if name == key => {
                    Some(storyboard::Control::Choice(name, options, index))
                }
                Control::Toggle(name, on) if name == key => {
                    Some(storyboard::Control::Toggle(name, on))
                }
                _ => None,
            })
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

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(self.theme.background)
            .text_color(self.theme.foreground)
            .text_size(px(14.))
            .line_height(px(20.))
            .child(self.stage(window, cx))
    }
}
