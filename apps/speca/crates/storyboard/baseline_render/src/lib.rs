//! Compile the committed UI in its own crate, sharing GPUI with the viewer.
#![cfg(not(test))]

// Keep the original imports local to this revision.
extern crate self as components;
include!(concat!(env!("STORYBOARD_COMPONENTS"), "/lib.rs"));

#[cfg(storyboard_app)]
extern crate self as app;
#[cfg(storyboard_app)]
include!(env!("STORYBOARD_APP"));

#[cfg(storyboard_fixtures)]
extern crate self as fixtures;
#[cfg(storyboard_fixtures)]
include!(env!("STORYBOARD_FIXTURES"));

#[allow(dead_code, clippy::all)]
mod catalog {
    include!(concat!(env!("STORYBOARD_SRC"), "/catalog.rs"));
}
#[allow(dead_code, clippy::all)]
mod stories {
    include!(concat!(env!("STORYBOARD_SRC"), "/stories/mod.rs"));
}
#[allow(clippy::all)]
mod stage {
    include!(concat!(env!("STORYBOARD_SRC"), "/stage.rs"));
}

use catalog::{Control, StoryState};
use gpui::{Context, Window, div, prelude::*, px};
use std::collections::VecDeque;

pub const COMMIT: Option<&str> = option_env!("STORYBOARD_COMMIT");

pub struct Gallery {
    story: StoryState,
    theme: Theme,
    grid: bool,
}

impl Gallery {
    pub fn new(name: &str, case: Option<&str>, dark: bool, grid: bool) -> Option<Self> {
        COMMIT?;
        let definition = stories::STORIES.iter().find(|s| s.name == name)?;
        let case = match case {
            Some(label) => definition.cases.iter().position(|&s| s == label)?,
            None => 0,
        };
        Some(Self {
            story: StoryState::new(definition, case),
            theme: if dark { Theme::dark() } else { Theme::light() },
            grid,
        })
    }

    pub fn cases(&self) -> &'static [&'static str] {
        self.story.definition.cases
    }

    pub fn set_appearance(&mut self, dark: bool, grid: bool) {
        self.theme = if dark { Theme::dark() } else { Theme::light() };
        self.grid = grid;
    }

    fn control(&self, key: &str) -> Option<&'static Control> {
        self.story.definition.controls.iter().find(|c| match c {
            Control::Choice(name, ..) | Control::Toggle(name, _) => *name == key,
        })
    }

    pub fn set_choice(&mut self, key: &str, label: &str) {
        if let Some(Control::Choice(name, options, _)) = self.control(key)
            && let Some(index) = options.iter().position(|&s| s == label)
        {
            self.story.set(name, index);
        }
    }

    pub fn set_enabled(&mut self, key: &str, enabled: bool) {
        if let Some(Control::Toggle(name, _)) = self.control(key) {
            self.story.set(name, enabled.into());
        }
    }

    pub fn choice(&self, key: &str) -> Option<&'static str> {
        match self.control(key)? {
            Control::Choice(name, options, _) => options.get(self.story.value(name)).copied(),
            _ => None,
        }
    }

    pub fn enabled(&self, key: &str) -> Option<bool> {
        match self.control(key)? {
            Control::Toggle(name, _) => Some(self.story.enabled(name)),
            _ => None,
        }
    }

    pub fn actions(&self) -> &VecDeque<String> {
        &self.story.actions
    }

    pub fn clear_actions(&mut self) {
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
