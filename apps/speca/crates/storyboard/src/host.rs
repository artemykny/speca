use crate::{Catalog, Gallery, Theme};
use gpui::{App, Entity};

/// The host supplies controls and keeps each example's state until reset.
pub trait Host: 'static {
    fn palette(&self) -> Theme;
    fn case(&self) -> usize;
    fn structure(&self) -> bool;
    fn value_or(&self, key: &'static str, initial: usize) -> usize;
    fn set(&mut self, key: &'static str, value: usize);
    fn log(&mut self, message: impl Into<String>);
    fn state_with<T: 'static>(&self, cx: &mut App, init: impl FnOnce() -> T) -> Entity<T>;

    fn value(&self, key: &'static str) -> usize {
        self.value_or(key, 0)
    }

    fn enabled(&self, key: &'static str) -> bool {
        self.value(key) != 0
    }

    fn state<T: Default + 'static>(&self, cx: &mut App) -> Entity<T> {
        self.state_with(cx, T::default)
    }
}

impl<C: Catalog> Host for Gallery<C> {
    fn palette(&self) -> Theme {
        self.theme
    }

    fn case(&self) -> usize {
        self.story.case
    }

    fn structure(&self) -> bool {
        self.story.definition.composable && self.structure
    }

    fn value_or(&self, key: &'static str, initial: usize) -> usize {
        self.story.value_or(key, initial)
    }

    fn set(&mut self, key: &'static str, value: usize) {
        self.story.set(key, value);
    }

    fn log(&mut self, message: impl Into<String>) {
        self.story.log(message);
    }

    fn state_with<T: 'static>(&self, cx: &mut App, init: impl FnOnce() -> T) -> Entity<T> {
        self.story.state_with(cx, init)
    }
}
